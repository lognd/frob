//! Per-element mapping of resolved CSS declarations to one taffy [`Style`].

// frob:ticket 01M5XCWXYNXW0RW8VRDQPY31M6

use std::collections::BTreeMap;

use taffy::style_helpers::{TaffyGridLine, TaffyGridSpan};
use taffy::{
    AlignContent, AlignItems, BoxSizing, Dimension, Display, FlexDirection, FlexWrap, GridAutoFlow,
    GridPlacement, GridTemplateArea, GridTemplateAreas, GridTemplateComponent,
    GridTemplateRepetition, LengthPercentage, LengthPercentageAuto, Line, MaxTrackSizingFunction,
    MinTrackSizingFunction, Position, Rect, RepetitionCount, Size, Style, TrackSizingFunction,
};

use super::error::{FindingKind, StyleError, StyleFinding};
use super::tokens::{TokenMap, VarError, resolve_vars};
use super::value::{Len, expand_box, parse_len, parse_num, split_commas, split_top};

/// Which element a declaration list belongs to, for error and finding text.
#[derive(Debug, Clone, Copy)]
pub struct ElementRef<'a> {
    /// The element's `data-id`.
    pub data_id: &'a str,
    /// 1-based line of its start tag.
    pub line: u32,
}

/// Whether the parent gives each axis a definite size (decides percent-size handling).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParentCtx {
    /// The parent's content width is definite.
    pub width_definite: bool,
    /// The parent's content height is definite.
    pub height_definite: bool,
}

impl ParentCtx {
    /// A parent with both axes definite (a fixed-size viewport root).
    pub const DEFINITE: Self = Self {
        width_definite: true,
        height_definite: true,
    };
}

/// The result of mapping one element's declarations.
#[derive(Debug, Clone)]
pub struct MappedStyle {
    /// The taffy style.
    pub style: Style,
    /// Non-fatal problems found on the way.
    pub findings: Vec<StyleFinding>,
    /// `display:none` was set: the node is removed from layout.
    pub hidden: bool,
    /// The definiteness this element's own children see.
    pub child_ctx: ParentCtx,
    /// The CSS `order` value (default 0); siblings are laid out in ascending order.
    pub order: i32,
}

/// Map `(property, value)` declarations (document order, later wins) to a taffy style.
///
/// # Errors
/// An undefined token, a token cycle or an unsupported/malformed value, each naming the element.
pub fn map_declarations(
    el: ElementRef<'_>,
    decls: &[(String, String)],
    tokens: &TokenMap,
    parent: ParentCtx,
) -> Result<MappedStyle, StyleError> {
    let mut m = Mapper::new(el);
    for (prop, raw) in decls {
        let prop = prop.trim().to_ascii_lowercase();
        let resolved = resolve_vars(tokens, raw).map_err(|e| m.var_error(&prop, e))?;
        let value = strip_important(&resolved).to_ascii_lowercase();
        tracing::trace!(element = el.data_id, %prop, %value, "mapping declaration");
        m.apply(&prop, &value)?;
    }
    Ok(m.finish(parent))
}

fn strip_important(v: &str) -> &str {
    let v = v.trim();
    v.strip_suffix("!important").map_or(v, str::trim)
}

#[derive(Clone, Copy)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

const SIDES: [Side; 4] = [Side::Top, Side::Right, Side::Bottom, Side::Left];

fn side_mut<T>(r: &mut Rect<T>, s: Side) -> &mut T {
    match s {
        Side::Top => &mut r.top,
        Side::Right => &mut r.right,
        Side::Bottom => &mut r.bottom,
        Side::Left => &mut r.left,
    }
}

/// Most explicit tracks one axis may expand to (and the largest grid span or line index): the
/// solver allocates a cell per row-column pair, so an unbounded `repeat()` count is a memory bomb.
const MAX_GRID_TRACKS: usize = 1_000;
/// [`MAX_GRID_TRACKS`] as the `u16` bound of spans and line indices.
const MAX_GRID_TRACKS_U16: u16 = 1_000;

/// Layout properties recognised but not mapped yet; they produce a finding.
const UNMAPPED: &[&str] = &["grid-template", "grid"];

struct Mapper<'a> {
    el: ElementRef<'a>,
    style: Style,
    findings: Vec<StyleFinding>,
    hidden: bool,
    size: [Len; 2],
    min: [Len; 2],
    max: [Len; 2],
    /// An intrinsic-size keyword for `width`/`height` (it replaces the length in `size`).
    size_kw: [Option<Dimension>; 2],
    order: i32,
}

impl<'a> Mapper<'a> {
    fn new(el: ElementRef<'a>) -> Self {
        let style = Style {
            display: Display::Block,
            box_sizing: BoxSizing::BorderBox,
            ..Style::default()
        };
        Self {
            el,
            style,
            findings: Vec::new(),
            hidden: false,
            size: [Len::Auto; 2],
            min: [Len::Auto; 2],
            max: [Len::Auto; 2],
            size_kw: [None; 2],
            order: 0,
        }
    }

    fn var_error(&self, prop: &str, e: VarError) -> StyleError {
        let (element, line, property) = (self.el.data_id.to_owned(), self.el.line, prop.to_owned());
        match e {
            VarError::Undefined(token) => StyleError::UndefinedToken {
                element,
                line,
                property,
                token,
            },
            VarError::Cycle(token) => StyleError::TokenCycle {
                element,
                line,
                property,
                token,
            },
            VarError::TooDeep(token) => StyleError::BadValue {
                element,
                line,
                property,
                value: String::new(),
                reason: format!(
                    "token aliases nest more than 32 levels deep at `{token}`; flatten the chain"
                ),
            },
            VarError::TooLong(token) => StyleError::BadValue {
                element,
                line,
                property,
                value: String::new(),
                reason: format!(
                    "token substitution grows past 1 MiB at `{token}`; shorten the aliases"
                ),
            },
            VarError::Malformed(reason) => StyleError::BadValue {
                element,
                line,
                property,
                value: String::new(),
                reason,
            },
        }
    }

    fn bad(&self, prop: &str, value: &str, reason: impl Into<String>) -> StyleError {
        StyleError::BadValue {
            element: self.el.data_id.to_owned(),
            line: self.el.line,
            property: prop.to_owned(),
            value: value.to_owned(),
            reason: reason.into(),
        }
    }

    fn find(&mut self, kind: FindingKind, prop: &str, message: String) {
        tracing::debug!(element = self.el.data_id, line = self.el.line, %prop, ?kind, %message, "style finding");
        self.findings.push(StyleFinding {
            kind,
            element: self.el.data_id.to_owned(),
            line: self.el.line,
            property: prop.to_owned(),
            message,
        });
    }

    fn len(&self, prop: &str, value: &str, tok: &str) -> Result<Len, StyleError> {
        parse_len(tok).map_err(|r| self.bad(prop, value, r))
    }

    /// Clamp a negative length to zero, recording a finding.
    fn nonneg(&mut self, prop: &str, l: Len) -> Len {
        if l.is_negative() {
            self.find(
                FindingKind::NegativeValue,
                prop,
                format!("negative `{prop}` clamped to 0"),
            );
            Len::Px(0.0)
        } else {
            l
        }
    }

    fn lp(&self, prop: &str, value: &str, l: Len) -> Result<LengthPercentage, StyleError> {
        match l {
            Len::Px(v) => Ok(LengthPercentage::length(v)),
            Len::Pct(v) => Ok(LengthPercentage::percent(v)),
            Len::Auto => Err(self.bad(prop, value, "`auto` is not allowed here")),
        }
    }

    fn apply(&mut self, prop: &str, value: &str) -> Result<(), StyleError> {
        let toks = split_top(value);
        match prop {
            "display" => self.display(prop, value)?,
            "position" => {
                self.style.position = match value {
                    "static" => Position::Static,
                    "relative" => Position::Relative,
                    "absolute" | "fixed" => Position::Absolute,
                    _ => {
                        return Err(self.bad(
                            prop,
                            value,
                            "expected static, relative, absolute or fixed",
                        ));
                    }
                }
            }
            "top" | "right" | "bottom" | "left" => {
                let l = self.single_len(prop, value, &toks)?;
                let side = side_of(prop);
                *side_mut(&mut self.style.inset, side) = lpa(l);
            }
            "inset" => {
                for (s, l) in SIDES.into_iter().zip(self.box_lens(prop, value, &toks)?) {
                    *side_mut(&mut self.style.inset, s) = lpa(l);
                }
            }
            "width" | "height" | "min-width" | "min-height" | "max-width" | "max-height" => {
                self.sizing(prop, value, &toks)?;
            }
            "margin" => {
                for (s, l) in SIDES.into_iter().zip(self.box_lens(prop, value, &toks)?) {
                    *side_mut(&mut self.style.margin, s) = lpa(l);
                }
            }
            "margin-top" | "margin-right" | "margin-bottom" | "margin-left" => {
                let l = self.single_len(prop, value, &toks)?;
                *side_mut(&mut self.style.margin, side_of(&prop[7..])) = lpa(l);
            }
            "padding" => {
                for (s, l) in SIDES.into_iter().zip(self.box_lens(prop, value, &toks)?) {
                    self.set_padding(prop, value, s, l)?;
                }
            }
            "padding-top" | "padding-right" | "padding-bottom" | "padding-left" => {
                let l = self.single_len(prop, value, &toks)?;
                self.set_padding(prop, value, side_of(&prop[8..]), l)?;
            }
            "border" | "border-top" | "border-right" | "border-bottom" | "border-left" => {
                let w = Self::border_shorthand(&toks);
                let sides: Vec<Side> = if prop == "border" {
                    SIDES.to_vec()
                } else {
                    vec![side_of(&prop[7..])]
                };
                for s in sides {
                    self.set_border(prop, value, s, w)?;
                }
            }
            "border-width" => {
                for (s, l) in SIDES.into_iter().zip(self.box_lens(prop, value, &toks)?) {
                    self.set_border(prop, value, s, l)?;
                }
            }
            "border-top-width"
            | "border-right-width"
            | "border-bottom-width"
            | "border-left-width" => {
                let l = self.single_len(prop, value, &toks)?;
                let side = side_of(&prop[7..prop.len() - 6]);
                self.set_border(prop, value, side, l)?;
            }
            "gap" | "row-gap" | "column-gap" | "grid-gap" | "grid-row-gap" | "grid-column-gap" => {
                self.gap(prop, value, &toks)?;
            }
            _ => return self.apply_flex_grid(prop, value, &toks),
        }
        Ok(())
    }

    /// Flex, alignment, aspect-ratio and grid properties.
    fn apply_flex_grid(
        &mut self,
        prop: &str,
        value: &str,
        toks: &[&str],
    ) -> Result<(), StyleError> {
        match prop {
            "flex-direction" => {
                self.style.flex_direction = match value {
                    "row" => FlexDirection::Row,
                    "row-reverse" => FlexDirection::RowReverse,
                    "column" => FlexDirection::Column,
                    "column-reverse" => FlexDirection::ColumnReverse,
                    _ => return Err(self.bad(prop, value, "unknown flex-direction")),
                }
            }
            "flex-wrap" => self.style.flex_wrap = self.wrap(prop, value)?,
            "flex-flow" => {
                for t in toks {
                    match *t {
                        "row" | "row-reverse" | "column" | "column-reverse" => {
                            self.apply("flex-direction", t)?;
                        }
                        _ => self.style.flex_wrap = self.wrap(prop, t)?,
                    }
                }
            }
            "flex" => self.flex(prop, value, toks)?,
            "flex-grow" | "flex-shrink" => {
                let n = self.factor(prop, value)?;
                if prop == "flex-grow" {
                    self.style.flex_grow = n;
                } else {
                    self.style.flex_shrink = n;
                }
            }
            "flex-basis" => {
                let l = self.single_len(prop, value, toks)?;
                let l = if l.is_negative() { Len::Auto } else { l };
                self.style.flex_basis = dim(l);
            }
            "align-items" => self.style.align_items = self.align_items(prop, value)?,
            "justify-items" => self.style.justify_items = self.align_items(prop, value)?,
            "align-self" | "justify-self" => {
                let v = if value == "auto" {
                    None
                } else {
                    Some(self.align_items(prop, value)?)
                };
                if prop == "align-self" {
                    self.style.align_self = v;
                } else {
                    self.style.justify_self = v;
                }
            }
            "align-content" => self.style.align_content = self.align_content(prop, value)?,
            "justify-content" => {
                self.style.justify_content = self.align_content(prop, value)?;
            }
            "aspect-ratio" => self.style.aspect_ratio = self.aspect(prop, value)?,
            "box-sizing" => {
                self.style.box_sizing = match value {
                    "border-box" => BoxSizing::BorderBox,
                    "content-box" => BoxSizing::ContentBox,
                    _ => return Err(self.bad(prop, value, "expected border-box or content-box")),
                }
            }
            "grid-template-columns" => {
                let (tracks, names) = self.template(prop, value)?;
                self.style.grid_template_columns = tracks.into_iter().collect();
                self.style.grid_template_column_names = names;
            }
            "grid-template-rows" => {
                let (tracks, names) = self.template(prop, value)?;
                self.style.grid_template_rows = tracks.into_iter().collect();
                self.style.grid_template_row_names = names;
            }
            "grid-auto-columns" => {
                self.style.grid_auto_columns = self.auto_tracks(prop, value)?.into_iter().collect();
            }
            "grid-auto-rows" => {
                self.style.grid_auto_rows = self.auto_tracks(prop, value)?.into_iter().collect();
            }
            "grid-auto-flow" => self.style.grid_auto_flow = self.auto_flow(prop, value)?,
            "grid-template-areas" => self.template_areas(prop, value)?,
            "grid-area" => self.grid_area(prop, value)?,
            "order" => self.order = self.order_value(prop, value)?,
            "place-items" | "place-self" | "place-content" => self.place(prop, value, toks)?,
            "grid-column" | "grid-row" | "grid-column-start" | "grid-column-end"
            | "grid-row-start" | "grid-row-end" => self.placement(prop, value)?,
            p if UNMAPPED.contains(&p) => self.find(
                FindingKind::UnmappedProperty,
                p,
                format!("`{p}` is not mapped to the solver yet"),
            ),
            p => tracing::debug!(
                element = self.el.data_id,
                property = p,
                "non-layout property ignored"
            ),
        }
        Ok(())
    }

    fn display(&mut self, prop: &str, value: &str) -> Result<(), StyleError> {
        self.hidden = value == "none";
        self.style.display = match value {
            "block" => Display::Block,
            "flex" => Display::Flex,
            "grid" => Display::Grid,
            "none" => Display::None,
            _ => return Err(self.bad(prop, value, "expected block, flex, grid or none")),
        };
        Ok(())
    }

    fn single_len(&self, prop: &str, value: &str, toks: &[&str]) -> Result<Len, StyleError> {
        match toks {
            [t] => self.len(prop, value, t),
            _ => Err(self.bad(prop, value, "expected exactly one value")),
        }
    }

    fn box_lens(&self, prop: &str, value: &str, toks: &[&str]) -> Result<[Len; 4], StyleError> {
        let lens = toks
            .iter()
            .map(|t| self.len(prop, value, t))
            .collect::<Result<Vec<_>, _>>()?;
        expand_box(&lens).ok_or_else(|| self.bad(prop, value, "expected 1 to 4 values"))
    }

    fn set_padding(&mut self, prop: &str, value: &str, s: Side, l: Len) -> Result<(), StyleError> {
        self.set_box_side(prop, value, s, l, |st| &mut st.padding)
    }

    fn set_border(&mut self, prop: &str, value: &str, s: Side, l: Len) -> Result<(), StyleError> {
        self.set_box_side(prop, value, s, l, |st| &mut st.border)
    }

    /// Set one side of the rect chosen by `rect`, clamping negatives first.
    fn set_box_side(
        &mut self,
        prop: &str,
        value: &str,
        s: Side,
        l: Len,
        rect: fn(&mut Style) -> &mut Rect<LengthPercentage>,
    ) -> Result<(), StyleError> {
        let l = self.nonneg(prop, l);
        let lp = self.lp(prop, value, l)?;
        *side_mut(rect(&mut self.style), s) = lp;
        Ok(())
    }

    /// The width a `border` shorthand implies (`medium` is 3px when a style is given).
    fn border_shorthand(toks: &[&str]) -> Len {
        if let Some(l) = toks.iter().find_map(|t| parse_len(t).ok()) {
            return l;
        }
        if toks
            .iter()
            .any(|t| matches!(*t, "solid" | "dashed" | "dotted" | "double"))
        {
            return Len::Px(3.0);
        }
        Len::Px(0.0)
    }

    fn gap(&mut self, prop: &str, value: &str, toks: &[&str]) -> Result<(), StyleError> {
        let parse = |this: &mut Self, t: &str| -> Result<LengthPercentage, StyleError> {
            let l = if t == "normal" {
                Len::Px(0.0)
            } else {
                this.len(prop, value, t)?
            };
            let l = this.nonneg(prop, l);
            this.lp(prop, value, l)
        };
        match (prop, toks) {
            ("row-gap" | "grid-row-gap", [t]) => self.style.gap.height = parse(self, t)?,
            ("column-gap" | "grid-column-gap", [t]) => self.style.gap.width = parse(self, t)?,
            ("gap" | "grid-gap", [t]) => {
                let g = parse(self, t)?;
                self.style.gap = Size {
                    width: g,
                    height: g,
                };
            }
            ("gap" | "grid-gap", [r, c]) => {
                self.style.gap.height = parse(self, r)?;
                self.style.gap.width = parse(self, c)?;
            }
            _ => return Err(self.bad(prop, value, "wrong number of values")),
        }
        Ok(())
    }

    fn sizing(&mut self, prop: &str, value: &str, toks: &[&str]) -> Result<(), StyleError> {
        let axis = usize::from(prop.ends_with("height"));
        if let Some(d) = Self::size_keyword(value) {
            if prop.starts_with("min-") || prop.starts_with("max-") {
                return Err(self.bad(
                    prop,
                    value,
                    "the solver takes only lengths for min-*/max-*; use width/height for \
                     min-content, max-content and fit-content",
                ));
            }
            self.size_kw[axis] = Some(d);
            return Ok(());
        }
        let l = match (value, prop.starts_with("max-")) {
            ("none", true) => Len::Auto,
            _ => self.single_len(prop, value, toks)?,
        };
        let l = if l.is_negative() {
            self.find(
                FindingKind::NegativeValue,
                prop,
                format!("negative `{prop}` treated as auto"),
            );
            Len::Auto
        } else {
            l
        };
        if prop.starts_with("min-") {
            self.min[axis] = l;
        } else if prop.starts_with("max-") {
            self.max[axis] = l;
        } else {
            self.size[axis] = l;
            self.size_kw[axis] = None;
        }
        Ok(())
    }

    /// An intrinsic-size keyword: `min-content`, `max-content`, `fit-content` or `fit-content(<len>)`.
    fn size_keyword(value: &str) -> Option<Dimension> {
        match value {
            "min-content" => return Some(Dimension::min_content()),
            "max-content" => return Some(Dimension::max_content()),
            "fit-content" => return Some(Dimension::fit_content()),
            _ => {}
        }
        let inner = value.strip_prefix("fit-content(")?.strip_suffix(')')?;
        match parse_len(inner.trim()).ok()? {
            Len::Px(v) if v >= 0.0 => Some(Dimension::fit_content_px(v)),
            Len::Pct(v) if v >= 0.0 => Some(Dimension::fit_content_percent(v)),
            _ => None,
        }
    }

    fn order_value(&self, prop: &str, value: &str) -> Result<i32, StyleError> {
        value
            .parse::<i32>()
            .map_err(|_| self.bad(prop, value, "order must be an integer"))
    }

    /// `place-items`, `place-self` and `place-content`: `<align> [<justify>]`.
    fn place(&mut self, prop: &str, value: &str, toks: &[&str]) -> Result<(), StyleError> {
        let (align, justify) = match toks {
            [a] => (*a, *a),
            [a, j] => (*a, *j),
            _ => return Err(self.bad(prop, value, "expected one or two values")),
        };
        match prop {
            "place-items" => {
                self.style.align_items = self.align_items(prop, align)?;
                self.style.justify_items = self.align_items(prop, justify)?;
            }
            "place-self" => {
                let one = |this: &Self, v: &str| -> Result<Option<AlignItems>, StyleError> {
                    if v == "auto" {
                        Ok(None)
                    } else {
                        this.align_items(prop, v).map(Some)
                    }
                };
                self.style.align_self = one(self, align)?;
                self.style.justify_self = one(self, justify)?;
            }
            _ => {
                self.style.align_content = self.align_content(prop, align)?;
                self.style.justify_content = self.align_content(prop, justify)?;
            }
        }
        Ok(())
    }

    fn wrap(&self, prop: &str, value: &str) -> Result<FlexWrap, StyleError> {
        match value {
            "nowrap" => Ok(FlexWrap::NoWrap),
            "wrap" => Ok(FlexWrap::Wrap),
            "wrap-reverse" => Ok(FlexWrap::WrapReverse),
            _ => Err(self.bad(prop, value, "expected nowrap, wrap or wrap-reverse")),
        }
    }

    fn factor(&mut self, prop: &str, tok: &str) -> Result<f32, StyleError> {
        let n = parse_num(tok).ok_or_else(|| self.bad(prop, tok, "expected a number"))?;
        if n < 0.0 {
            self.find(
                FindingKind::NegativeValue,
                prop,
                format!("negative `{prop}` clamped to 0"),
            );
            return Ok(0.0);
        }
        Ok(n)
    }

    fn flex(&mut self, prop: &str, value: &str, toks: &[&str]) -> Result<(), StyleError> {
        let (grow, shrink, basis) = match toks {
            ["none"] => (0.0, 0.0, Dimension::auto()),
            ["auto"] => (1.0, 1.0, Dimension::auto()),
            ["initial"] => (0.0, 1.0, Dimension::auto()),
            _ => {
                let (mut grow, mut shrink, mut basis) = (None, None, None);
                for t in toks {
                    let bare = parse_num(t).is_some();
                    if bare && grow.is_none() {
                        grow = Some(self.factor(prop, t)?);
                    } else if bare && shrink.is_none() && basis.is_none() {
                        shrink = Some(self.factor(prop, t)?);
                    } else if basis.is_none() {
                        let l = self.len(prop, value, t)?;
                        basis = Some(dim(if l.is_negative() { Len::Auto } else { l }));
                    } else {
                        return Err(self.bad(prop, value, "too many values"));
                    }
                }
                if toks.is_empty() {
                    return Err(self.bad(prop, value, "empty value"));
                }
                (
                    grow.unwrap_or(1.0),
                    shrink.unwrap_or(1.0),
                    basis.unwrap_or(Dimension::percent(0.0)),
                )
            }
        };
        self.style.flex_grow = grow;
        self.style.flex_shrink = shrink;
        self.style.flex_basis = basis;
        Ok(())
    }

    fn align_items(&self, prop: &str, value: &str) -> Result<AlignItems, StyleError> {
        let table = [
            ("normal", AlignItems::NORMAL),
            ("start", AlignItems::START),
            ("end", AlignItems::END),
            ("flex-start", AlignItems::FLEX_START),
            ("flex-end", AlignItems::FLEX_END),
            ("self-start", AlignItems::SELF_START),
            ("self-end", AlignItems::SELF_END),
            ("center", AlignItems::CENTER),
            ("baseline", AlignItems::BASELINE),
            ("stretch", AlignItems::STRETCH),
        ];
        self.keyword(prop, value, &table, "unknown alignment keyword")
    }

    fn align_content(&self, prop: &str, value: &str) -> Result<AlignContent, StyleError> {
        let table = [
            ("normal", AlignContent::NORMAL),
            ("start", AlignContent::START),
            ("end", AlignContent::END),
            ("flex-start", AlignContent::FLEX_START),
            ("flex-end", AlignContent::FLEX_END),
            ("center", AlignContent::CENTER),
            ("stretch", AlignContent::STRETCH),
            ("space-between", AlignContent::SPACE_BETWEEN),
            ("space-around", AlignContent::SPACE_AROUND),
            ("space-evenly", AlignContent::SPACE_EVENLY),
        ];
        self.keyword(prop, value, &table, "unknown content-distribution keyword")
    }

    /// Look `value` up in a keyword table, or fail with `reason`.
    fn keyword<T: Copy>(
        &self,
        prop: &str,
        value: &str,
        table: &[(&str, T)],
        reason: &str,
    ) -> Result<T, StyleError> {
        table
            .iter()
            .find_map(|(k, v)| (*k == value).then_some(*v))
            .ok_or_else(|| self.bad(prop, value, reason))
    }

    fn aspect(&self, prop: &str, value: &str) -> Result<Option<f32>, StyleError> {
        let v = value.strip_prefix("auto").map_or(value, str::trim);
        if v.is_empty() {
            return Ok(None);
        }
        let parts: Vec<&str> = v.split('/').map(str::trim).collect();
        let nums: Option<Vec<f32>> = parts.iter().map(|p| parse_num(p)).collect();
        match nums.as_deref() {
            Some([a]) if *a > 0.0 => Ok(Some(*a)),
            Some([a, b]) if *a > 0.0 && *b > 0.0 => Ok(Some(a / b)),
            _ => Err(self.bad(
                prop,
                value,
                "expected `auto`, `<n>` or `<w> / <h>` (positive)",
            )),
        }
    }

    fn auto_flow(&self, prop: &str, value: &str) -> Result<GridAutoFlow, StyleError> {
        Ok(match value {
            "row" => GridAutoFlow::Row,
            "column" => GridAutoFlow::Column,
            "row dense" | "dense row" | "dense" => GridAutoFlow::RowDense,
            "column dense" | "dense column" => GridAutoFlow::ColumnDense,
            _ => return Err(self.bad(prop, value, "unknown grid-auto-flow")),
        })
    }

    fn track_min(
        &self,
        prop: &str,
        value: &str,
        t: &str,
    ) -> Result<MinTrackSizingFunction, StyleError> {
        Ok(match t {
            "auto" => MinTrackSizingFunction::auto(),
            "min-content" => MinTrackSizingFunction::min_content(),
            "max-content" => MinTrackSizingFunction::max_content(),
            _ => match self.track_len(prop, value, t)? {
                Len::Px(v) => MinTrackSizingFunction::length(v),
                Len::Pct(v) => MinTrackSizingFunction::percent(v),
                Len::Auto => MinTrackSizingFunction::auto(),
            },
        })
    }

    fn track_max(
        &self,
        prop: &str,
        value: &str,
        t: &str,
    ) -> Result<MaxTrackSizingFunction, StyleError> {
        if let Some(n) = t.strip_suffix("fr") {
            return match parse_num(n) {
                Some(v) if v >= 0.0 => Ok(MaxTrackSizingFunction::fr(v)),
                _ => Err(self.bad(prop, value, format!("`{t}` is not a valid fr track"))),
            };
        }
        if let Some(inner) = t
            .strip_prefix("fit-content(")
            .and_then(|r| r.strip_suffix(')'))
        {
            return match self.track_len(prop, value, inner.trim())? {
                Len::Px(v) => Ok(MaxTrackSizingFunction::fit_content_px(v)),
                Len::Pct(v) => Ok(MaxTrackSizingFunction::fit_content_percent(v)),
                Len::Auto => Err(self.bad(prop, value, "fit-content needs a length")),
            };
        }
        Ok(match t {
            "auto" => MaxTrackSizingFunction::auto(),
            "min-content" => MaxTrackSizingFunction::min_content(),
            "max-content" => MaxTrackSizingFunction::max_content(),
            _ => match self.track_len(prop, value, t)? {
                Len::Px(v) => MaxTrackSizingFunction::length(v),
                Len::Pct(v) => MaxTrackSizingFunction::percent(v),
                Len::Auto => MaxTrackSizingFunction::auto(),
            },
        })
    }

    fn track_len(&self, prop: &str, value: &str, t: &str) -> Result<Len, StyleError> {
        let l = self.len(prop, value, t)?;
        if l.is_negative() {
            return Err(self.bad(prop, value, "track sizes cannot be negative"));
        }
        Ok(l)
    }

    fn track(&self, prop: &str, value: &str, t: &str) -> Result<TrackSizingFunction, StyleError> {
        if t.starts_with('[') {
            return Err(self.bad(prop, value, "named grid lines are not supported"));
        }
        if let Some(inner) = t.strip_prefix("minmax(").and_then(|r| r.strip_suffix(')')) {
            return match split_commas(inner).as_slice() {
                [a, b] => Ok(TrackSizingFunction {
                    min: self.track_min(prop, value, a)?,
                    max: self.track_max(prop, value, b)?,
                }),
                _ => Err(self.bad(prop, value, "minmax() takes two arguments")),
            };
        }
        if t.ends_with("fr") || t.starts_with("fit-content(") {
            return Ok(TrackSizingFunction {
                min: MinTrackSizingFunction::auto(),
                max: self.track_max(prop, value, t)?,
            });
        }
        Ok(TrackSizingFunction {
            min: self.track_min(prop, value, t)?,
            max: self.track_max(prop, value, t)?,
        })
    }

    fn auto_tracks(&self, prop: &str, value: &str) -> Result<Vec<TrackSizingFunction>, StyleError> {
        split_top(value)
            .into_iter()
            .map(|t| self.track(prop, value, t))
            .collect()
    }

    /// Refuses a template that expands to more than [`MAX_GRID_TRACKS`] explicit tracks: the solver
    /// allocates a cell per row-column pair, so `repeat(65535, 1px)` on both axes is a memory bomb.
    fn check_track_count(
        &self,
        prop: &str,
        value: &str,
        parts: &[GridTemplateComponent<String>],
    ) -> Result<(), StyleError> {
        let total = parts.iter().fold(0usize, |sum, part| {
            sum.saturating_add(match part {
                GridTemplateComponent::Single(_) => 1,
                GridTemplateComponent::Repeat(r) => {
                    let times = match r.count {
                        RepetitionCount::Count(c) => usize::from(c),
                        RepetitionCount::AutoFill | RepetitionCount::AutoFit => 1,
                    };
                    times.saturating_mul(r.tracks.len())
                }
            })
        });
        if total > MAX_GRID_TRACKS {
            return Err(self.bad(
                prop,
                value,
                format!("a track list may expand to at most {MAX_GRID_TRACKS} tracks"),
            ));
        }
        Ok(())
    }

    /// Parse a track list; also returns the per-line names (one entry per line, empty when no
    /// `[name]` was written).
    fn template(&self, prop: &str, value: &str) -> Result<TemplateParts, StyleError> {
        if value == "none" {
            return Ok((Vec::new(), Vec::new()));
        }
        let (stripped, named) = self.extract_line_names(prop, value)?;
        let value = stripped.as_str();
        let mut out = Vec::new();
        for t in split_top(value) {
            if let Some(inner) = t.strip_prefix("repeat(").and_then(|r| r.strip_suffix(')')) {
                let args = split_commas(inner);
                let [count, list] = args.as_slice() else {
                    return Err(self.bad(prop, value, "repeat() takes a count and a track list"));
                };
                let count = match *count {
                    "auto-fill" => RepetitionCount::AutoFill,
                    "auto-fit" => RepetitionCount::AutoFit,
                    n => match n.parse::<u16>() {
                        Ok(c) if c >= 1 => RepetitionCount::Count(c),
                        _ => {
                            return Err(self.bad(
                                prop,
                                value,
                                "repeat count must be a positive integer",
                            ));
                        }
                    },
                };
                let tracks = self.auto_tracks(prop, list)?;
                if tracks.is_empty() {
                    return Err(self.bad(prop, value, "repeat() needs at least one track"));
                }
                out.push(GridTemplateComponent::Repeat(GridTemplateRepetition {
                    count,
                    tracks,
                    line_names: Vec::new(),
                }));
            } else {
                out.push(GridTemplateComponent::Single(self.track(prop, value, t)?));
            }
        }
        self.check_track_count(prop, value, &out)?;
        let mut line_names: Vec<Vec<String>> = Vec::new();
        if !named.is_empty() {
            line_names.resize(out.len() + 1, Vec::new());
            for (line, name) in named {
                line_names[line].push(name);
            }
        }
        Ok((out, line_names))
    }

    /// Remove top-level `[a b]` groups from a track list, returning the rest and `(line, name)`
    /// pairs. Names are refused beside `repeat()`, whose line numbering the solver input cannot
    /// express here.
    fn extract_line_names(
        &self,
        prop: &str,
        value: &str,
    ) -> Result<(String, Vec<(usize, String)>), StyleError> {
        let mut rest = String::new();
        let mut named = Vec::new();
        let mut depth = 0usize;
        let mut chars = value.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            match c {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                '[' if depth == 0 => {
                    let Some(len) = value[i..].find(']') else {
                        return Err(self.bad(prop, value, "unclosed `[` in line names"));
                    };
                    let line = split_top(&rest).len();
                    for name in value[i + 1..i + len].split_whitespace() {
                        if !is_ident(name) {
                            return Err(self.bad(
                                prop,
                                value,
                                format!("`{name}` is not a line name"),
                            ));
                        }
                        named.push((line, name.to_owned()));
                    }
                    rest.push(' ');
                    while chars.next_if(|&(at, _)| at <= i + len).is_some() {}
                    continue;
                }
                _ => {}
            }
            rest.push(c);
        }
        if !named.is_empty() && rest.contains("repeat(") {
            return Err(self.bad(
                prop,
                value,
                "named grid lines cannot be combined with repeat()",
            ));
        }
        Ok((rest, named))
    }

    /// `grid-template-areas`: quoted rows of area names, `.` for an empty cell.
    fn template_areas(&mut self, prop: &str, value: &str) -> Result<(), StyleError> {
        if value == "none" {
            self.style.grid_template_areas = None;
            return Ok(());
        }
        // `"a b" "c d"` splits into ["", "a b", " ", "c d", ""]: rows at odd indices, blanks between.
        let parts: Vec<&str> = value.split('"').collect();
        if parts.len() < 3
            || parts.len().is_multiple_of(2)
            || parts.iter().step_by(2).any(|p| !p.trim().is_empty())
        {
            return Err(self.bad(prop, value, "expected one quoted string per row"));
        }
        let rows: Vec<Vec<&str>> = parts
            .iter()
            .skip(1)
            .step_by(2)
            .map(|row| row.split_whitespace().collect())
            .collect();
        let cols = rows.first().map_or(0, Vec::len);
        if cols == 0 || rows.iter().any(|r| r.len() != cols) {
            return Err(self.bad(prop, value, "every row needs the same non-zero cell count"));
        }
        if rows.len() > MAX_GRID_TRACKS || cols > MAX_GRID_TRACKS {
            return Err(self.bad(
                prop,
                value,
                format!("a template may name at most {MAX_GRID_TRACKS} rows and columns"),
            ));
        }
        let mut areas: Vec<GridTemplateArea<String>> = Vec::new();
        let mut slot_of: BTreeMap<&str, usize> = BTreeMap::new();
        let mut cells_of: Vec<usize> = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            for (c, cell) in row.iter().enumerate() {
                if cell.chars().all(|ch| ch == '.') {
                    continue;
                }
                if !is_ident(cell) {
                    return Err(self.bad(prop, value, format!("`{cell}` is not an area name")));
                }
                let (r1, c1) = (to_u16(r + 1), to_u16(c + 1));
                let (r2, c2) = (r1.saturating_add(1), c1.saturating_add(1));
                if let Some(&at) = slot_of.get(cell) {
                    let a = &mut areas[at];
                    a.row_start = a.row_start.min(r1);
                    a.row_end = a.row_end.max(r2);
                    a.column_start = a.column_start.min(c1);
                    a.column_end = a.column_end.max(c2);
                    cells_of[at] += 1;
                } else {
                    slot_of.insert(cell, areas.len());
                    cells_of.push(1);
                    areas.push(GridTemplateArea {
                        name: (*cell).to_owned(),
                        row_start: r1,
                        row_end: r2,
                        column_start: c1,
                        column_end: c2,
                    });
                }
            }
        }
        for (a, cells) in areas.iter().zip(&cells_of) {
            let rect =
                usize::from(a.row_end - a.row_start) * usize::from(a.column_end - a.column_start);
            if *cells != rect {
                return Err(self.bad(prop, value, format!("area `{}` is not a rectangle", a.name)));
            }
        }
        self.style.grid_template_areas = Some(GridTemplateAreas {
            areas: areas.into_iter().collect(),
            row_count: to_u16(rows.len()),
            column_count: to_u16(cols),
        });
        Ok(())
    }

    /// `grid-area`: `<row-start> [/ <col-start> [/ <row-end> [/ <col-end>]]]`.
    fn grid_area(&mut self, prop: &str, value: &str) -> Result<(), StyleError> {
        let parts = value
            .split('/')
            .map(|p| self.one_placement(prop, value, p))
            .collect::<Result<Vec<_>, _>>()?;
        let named = |p: &GridPlacement<String>| matches!(p, GridPlacement::NamedLine(_, 0));
        if parts.len() > 4 {
            return Err(self.bad(prop, value, "grid-area takes at most four values"));
        }
        let copy = |first: &GridPlacement<String>| {
            if named(first) {
                first.clone()
            } else {
                GridPlacement::Auto
            }
        };
        let row_start = parts[0].clone();
        let col_start = parts.get(1).cloned().unwrap_or_else(|| copy(&row_start));
        let row_end = parts.get(2).cloned().unwrap_or_else(|| copy(&row_start));
        let col_end = parts.get(3).cloned().unwrap_or_else(|| copy(&col_start));
        self.style.grid_row = Line {
            start: row_start,
            end: row_end,
        };
        self.style.grid_column = Line {
            start: col_start,
            end: col_end,
        };
        Ok(())
    }

    fn one_placement(
        &self,
        prop: &str,
        value: &str,
        part: &str,
    ) -> Result<GridPlacement<String>, StyleError> {
        let part = part.trim();
        if part == "auto" {
            return Ok(GridPlacement::Auto);
        }
        let words = split_top(part);
        match words.as_slice() {
            ["span", n] | [n, "span"] if is_ident(n) => {
                Ok(GridPlacement::NamedSpan((*n).to_owned(), 1))
            }
            ["span", n] | [n, "span"] => match n.parse::<u16>() {
                Ok(s) if (1..=MAX_GRID_TRACKS_U16).contains(&s) => Ok(GridPlacement::from_span(s)),
                _ => Err(self.bad(
                    prop,
                    value,
                    "span must be a positive integer within the track limit",
                )),
            },
            ["span", n, name] | [n, "span", name] | ["span", name, n] | [name, "span", n]
                if is_ident(name)
                    && n.parse::<u16>()
                        .is_ok_and(|s| (1..=MAX_GRID_TRACKS_U16).contains(&s)) =>
            {
                Ok(GridPlacement::NamedSpan(
                    (*name).to_owned(),
                    n.parse().unwrap_or(1),
                ))
            }
            [n] if is_ident(n) => Ok(GridPlacement::NamedLine((*n).to_owned(), 0)),
            [n] => match n.parse::<i16>() {
                Ok(l) if l != 0 && l.unsigned_abs() <= MAX_GRID_TRACKS_U16 => {
                    Ok(GridPlacement::from_line_index(l))
                }
                _ => Err(self.bad(
                    prop,
                    value,
                    "line must be a name or a non-zero integer within the track limit",
                )),
            },
            [name, n] | [n, name]
                if is_ident(name)
                    && n.parse::<i16>()
                        .is_ok_and(|i| i != 0 && i.unsigned_abs() <= MAX_GRID_TRACKS_U16) =>
            {
                Ok(GridPlacement::NamedLine(
                    (*name).to_owned(),
                    n.parse().unwrap_or(1),
                ))
            }
            _ => Err(self.bad(prop, value, "expected `auto`, `<line>` or `span <n>`")),
        }
    }

    fn placement(&mut self, prop: &str, value: &str) -> Result<(), StyleError> {
        let parts: Vec<&str> = value.split('/').collect();
        let (start, end) = match parts.as_slice() {
            [s] => {
                let start = self.one_placement(prop, value, s)?;
                let end = match &start {
                    GridPlacement::NamedLine(_, 0) => start.clone(),
                    _ => GridPlacement::Auto,
                };
                (start, end)
            }
            [s, e] => (
                self.one_placement(prop, value, s)?,
                self.one_placement(prop, value, e)?,
            ),
            _ => return Err(self.bad(prop, value, "expected `<start> / <end>`")),
        };
        let col = prop.contains("column");
        let line: &mut Line<GridPlacement<String>> = if col {
            &mut self.style.grid_column
        } else {
            &mut self.style.grid_row
        };
        if prop.ends_with("-start") {
            line.start = start;
        } else if prop.ends_with("-end") {
            line.end = start;
        } else {
            line.start = start;
            line.end = end;
        }
        Ok(())
    }

    /// Apply the cross-property rules and fold the tracked sizes into the style.
    fn finish(mut self, parent: ParentCtx) -> MappedStyle {
        let definite = [parent.width_definite, parent.height_definite];
        let names = [
            ["width", "min-width", "max-width"],
            ["height", "min-height", "max-height"],
        ];
        for axis in 0..2 {
            for (slot, name) in [
                (0, names[axis][0]),
                (1, names[axis][1]),
                (2, names[axis][2]),
            ] {
                let l = match slot {
                    0 => self.size[axis],
                    1 => self.min[axis],
                    _ => self.max[axis],
                };
                if matches!(l, Len::Pct(_)) && !definite[axis] {
                    self.find(
                        FindingKind::PercentUnderIndefiniteParent,
                        name,
                        format!("percentage `{name}` under an indefinite parent treated as auto"),
                    );
                    match slot {
                        0 => self.size[axis] = Len::Auto,
                        1 => self.min[axis] = Len::Auto,
                        _ => self.max[axis] = Len::Auto,
                    }
                }
            }
            match (self.min[axis], self.max[axis]) {
                (Len::Px(a), Len::Px(b)) | (Len::Pct(a), Len::Pct(b)) if a > b => {
                    let name = names[axis][2];
                    self.find(
                        FindingKind::MinExceedsMax,
                        name,
                        format!("`{name}` is below its minimum; the minimum wins"),
                    );
                    self.max[axis] = self.min[axis];
                }
                _ => {}
            }
        }
        if self.style.aspect_ratio.is_some()
            && self.size[0] != Len::Auto
            && self.size[1] != Len::Auto
        {
            self.style.aspect_ratio = None;
            self.find(
                FindingKind::AspectRatioIgnored,
                "aspect-ratio",
                "aspect-ratio ignored because both width and height are set".to_owned(),
            );
        }
        self.style.size = Size {
            width: self.size_kw[0].unwrap_or_else(|| dim(self.size[0])),
            height: self.size_kw[1].unwrap_or_else(|| dim(self.size[1])),
        };
        self.style.min_size = Size {
            width: lpa(self.min[0]),
            height: lpa(self.min[1]),
        };
        self.style.max_size = Size {
            width: lpa(self.max[0]),
            height: lpa(self.max[1]),
        };
        let in_flow = self.style.position != Position::Absolute;
        let child_ctx = ParentCtx {
            width_definite: matches!(self.size[0], Len::Px(_) | Len::Pct(_))
                || (self.size[0] == Len::Auto && in_flow && parent.width_definite),
            height_definite: matches!(self.size[1], Len::Px(_) | Len::Pct(_)),
        };
        MappedStyle {
            style: self.style,
            findings: self.findings,
            hidden: self.hidden,
            child_ctx,
            order: self.order,
        }
    }
}

/// Parsed track list plus its per-line names.
type TemplateParts = (Vec<GridTemplateComponent<String>>, Vec<Vec<String>>);

/// Whether `s` is a usable custom identifier (an area or line name, not a CSS keyword).
fn is_ident(s: &str) -> bool {
    let mut cs = s.chars();
    cs.next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && cs.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && !matches!(s, "auto" | "span" | "none" | "min-content" | "max-content")
}

fn to_u16(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

fn side_of(name: &str) -> Side {
    match name {
        "top" => Side::Top,
        "right" => Side::Right,
        "bottom" => Side::Bottom,
        _ => Side::Left,
    }
}

fn dim(l: Len) -> Dimension {
    match l {
        Len::Auto => Dimension::auto(),
        Len::Px(v) => Dimension::length(v),
        Len::Pct(v) => Dimension::percent(v),
    }
}

fn lpa(l: Len) -> LengthPercentageAuto {
    match l {
        Len::Auto => LengthPercentageAuto::auto(),
        Len::Px(v) => LengthPercentageAuto::length(v),
        Len::Pct(v) => LengthPercentageAuto::percent(v),
    }
}
