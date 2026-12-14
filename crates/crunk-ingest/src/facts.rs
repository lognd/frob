//! Value facts: the colors, lengths and `var()` references of one declaration value, each with
//! its own span. Judgment-free; rules decide what they mean.

// frob:ticket 01M43ARY91XZ35DN9SCHRHS033
// frob:ticket 01M48NF9E0WTVHPA4XQ3200J6N

use crunk_values::{Color, Length, LengthKind};

use crate::lex::{Kind, Tok, inner_tokens, tokenize, unescape};
use crate::model::{LocatedColor, LocatedLength, LocatedVarRef, Span};

/// The facts of one value.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ValueFacts {
    /// Colors found.
    pub colors: Vec<LocatedColor>,
    /// Lengths found.
    pub lengths: Vec<LocatedLength>,
    /// `var()` references found.
    pub var_refs: Vec<LocatedVarRef>,
    /// Spans of colour-looking literals that could not be read (an unsupported function form, a
    /// malformed hex run); a rule must report these as unresolved, never as clean.
    pub unreadable_colors: Vec<Span>,
}

/// The first identifier among the top-level arguments of the `var(` function token `tok`.
fn var_name(src: &str, tok: &Tok) -> Option<String> {
    inner_tokens(src, tok)
        .iter()
        .find(|t| t.kind == Kind::Ident)
        .map(|t| unescape(t.text(src)))
}

/// How many function levels [`nested_var_refs`] descends: each level re-tokenizes its arguments,
/// so unbounded nesting is quadratic work and a stack overflow on adversarial input.
const MAX_NESTING: usize = 64;

/// Every `var(--name)` nested in the arguments of `tok`, down to [`MAX_NESTING`] function levels.
fn nested_var_refs(src: &str, tok: &Tok, out: &mut Vec<LocatedVarRef>) {
    nested_var_refs_at(src, tok, out, 0);
}

/// [`nested_var_refs`] at function depth `depth`.
fn nested_var_refs_at(src: &str, tok: &Tok, out: &mut Vec<LocatedVarRef>, depth: usize) {
    if depth >= MAX_NESTING {
        tracing::debug!(
            depth,
            "value facts: nesting too deep; inner var() references skipped"
        );
        return;
    }
    for arg in inner_tokens(src, tok) {
        if arg.kind != Kind::Function {
            continue;
        }
        if is_var(src, &arg) {
            if let Some(name) = var_name(src, &arg) {
                out.push(LocatedVarRef {
                    name,
                    span: (arg.start, arg.end),
                });
            }
        } else {
            nested_var_refs_at(src, &arg, out, depth + 1);
        }
    }
}

/// Colour function names whose literals must be readable or reported.
const COLOR_FUNCTIONS: &[&str] = &[
    "rgb",
    "rgba",
    "hsl",
    "hsla",
    "hwb",
    "lab",
    "lch",
    "oklab",
    "oklch",
    "color",
    "color-mix",
];

/// True when `text` is a colour literal by shape (a colour function, or a `#` hex run) so a parse
/// failure means "could not read it" rather than "not a colour".
fn looks_like_color(kind: Kind, text: &str) -> bool {
    match kind {
        Kind::Function => text.split_once('(').is_some_and(|(name, _)| {
            COLOR_FUNCTIONS.contains(&name.trim().to_ascii_lowercase().as_str())
        }),
        Kind::Hash => text.len() > 1 && text[1..].bytes().all(|b| b.is_ascii_hexdigit()),
        _ => false,
    }
}

fn is_var(src: &str, tok: &Tok) -> bool {
    tok.kind == Kind::Function
        && src
            .get(tok.start..tok.start + 4)
            .is_some_and(|p| p.eq_ignore_ascii_case("var("))
}

/// True when the function token `tok` has a nested `var()` (so its colour is a token use, not unreadable).
fn contains_var(src: &str, tok: &Tok) -> bool {
    let mut nested = Vec::new();
    nested_var_refs(src, tok, &mut nested);
    !nested.is_empty()
}

/// A term of a `calc()` sum: a length in px, or a bare number.
#[derive(Clone, Copy)]
enum Term {
    Length(f64),
    Number(f64),
}

// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
/// The term of one operand token, `None` for anything but a px, rem, zero or bare number.
fn calc_term(src: &str, tok: &Tok, root_font_size: f64) -> Option<Term> {
    let text = tok.text(src);
    match tok.kind {
        Kind::Dimension => Length::parse(text, root_font_size)
            .ok()
            .and_then(|l| l.px)
            .map(Term::Length),
        Kind::Number => text.parse().ok().map(Term::Number),
        _ => None,
    }
}

// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
/// `left op right` for the four calc operators, `None` when the units do not fit.
fn calc_apply(op: &str, left: Term, right: Term) -> Option<Term> {
    use Term::{Length as L, Number as N};
    match (op, left, right) {
        ("+", L(a), L(b)) => Some(L(a + b)),
        ("-", L(a), L(b)) => Some(L(a - b)),
        ("+", N(a), N(b)) => Some(N(a + b)),
        ("-", N(a), N(b)) => Some(N(a - b)),
        ("*", L(a), N(b)) | ("*", N(b), L(a)) => Some(L(a * b)),
        ("*", N(a), N(b)) => Some(N(a * b)),
        ("/", L(a), N(b)) if b != 0.0 => Some(L(a / b)),
        ("/", N(a), N(b)) if b != 0.0 => Some(N(a / b)),
        _ => None,
    }
}

// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
/// The px value of the `calc(` token `tok` when it is plain arithmetic over px, rem and bare
/// numbers (no nested function, percentage or other unit), `None` otherwise.
///
/// `*` and `/` bind tighter than `+` and `-`; the result must be a length.
fn calc_px(src: &str, tok: &Tok, root_font_size: f64) -> Option<f64> {
    let parts: Vec<Tok> = inner_tokens(src, tok)
        .into_iter()
        .filter(|t| !t.is_trivia())
        .collect();
    let mut sum: Option<Term> = None;
    let mut sum_op = "+";
    let mut product: Option<Term> = None;
    let mut product_op = "*";
    let mut want_operand = true;
    for part in &parts {
        if want_operand {
            let term = calc_term(src, part, root_font_size)?;
            product = Some(match product {
                None => term,
                Some(p) => calc_apply(product_op, p, term)?,
            });
            want_operand = false;
            continue;
        }
        if part.kind != Kind::Literal {
            return None;
        }
        match part.text(src) {
            op @ ("*" | "/") => product_op = if op == "*" { "*" } else { "/" },
            op @ ("+" | "-") => {
                let done = product.take()?;
                sum = Some(match sum {
                    None => done,
                    Some(s) => calc_apply(sum_op, s, done)?,
                });
                sum_op = if op == "+" { "+" } else { "-" };
                product_op = "*";
            }
            _ => return None,
        }
        want_operand = true;
    }
    if want_operand {
        return None;
    }
    let done = product?;
    let total = match sum {
        None => done,
        Some(s) => calc_apply(sum_op, s, done)?,
    };
    match total {
        Term::Length(px) if px.is_finite() => Some(px),
        _ => None,
    }
}

// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
/// The colours and `var()` references of the fallback of the `var(` token `tok` (the text after
/// its first top-level comma), merged into `facts`: `var(--x, #f00)` carries a literal colour.
fn fallback_facts(src: &str, tok: &Tok, base: usize, root_font_size: f64, facts: &mut ValueFacts) {
    let Some((_, hi)) = tok.inner else {
        return;
    };
    let Some(comma) = inner_tokens(src, tok)
        .into_iter()
        .find(|t| t.kind == Kind::Literal && t.text(src) == ",")
    else {
        return;
    };
    let inner = value_facts(&src[comma.end..hi], base + comma.end, root_font_size);
    facts.colors.extend(inner.colors);
    facts.var_refs.extend(inner.var_refs);
    facts.unreadable_colors.extend(inner.unreadable_colors);
}

/// Extract the colors, lengths and `var()` references of the value `src`, spans shifted by
/// `base` so they address the owning source file.
///
/// A `var()` at the top level is a reference and nothing else; a color function is a color; a
/// `calc()` that does not fold to one length contributes only its nested `var()` references; any
/// other function (`linear-gradient`, `drop-shadow`, `light-dark`, `clamp`, `min`, ...) is read
/// through to its arguments, so the colours and lengths nested in it are facts of the value too
/// (inside a function only a px or rem dimension is a length: not `45deg`, `1fr` or a bare number), except
/// `url()`, whose argument is a path.
// frob:ticket 01M9R5GDGQC5KSYXHW143KZDSH
pub fn value_facts(src: &str, base: usize, root_font_size: f64) -> ValueFacts {
    value_facts_at(src, base, root_font_size, 0)
}

/// [`value_facts`] at function depth `depth`; `depth > 0` means the text is a function's arguments.
// frob:ticket 01M9R5GDGQC5KSYXHW143KZDSH
fn value_facts_at(src: &str, base: usize, root_font_size: f64, depth: usize) -> ValueFacts {
    let mut facts = ValueFacts::default();
    let shift = |t: &Tok| -> Span { (t.start + base, t.end + base) };
    for tok in tokenize(src) {
        if is_var(src, &tok) {
            if let Some(name) = var_name(src, &tok) {
                facts.var_refs.push(LocatedVarRef {
                    name,
                    span: shift(&tok),
                });
            }
            fallback_facts(src, &tok, base, root_font_size, &mut facts);
            continue;
        }
        if matches!(tok.kind, Kind::Hash | Kind::Function | Kind::Ident) {
            match Color::parse(tok.text(src)) {
                Ok(color) => {
                    facts.colors.push(LocatedColor {
                        color,
                        span: shift(&tok),
                    });
                    continue;
                }
                Err(error) if looks_like_color(tok.kind, tok.text(src)) => {
                    // Falls through: a `var()` nested in the literal is still a reference.
                    if tok.kind == Kind::Function && contains_var(src, &tok) {
                        tracing::debug!(%error, "value facts: colour literal built from var(); a token use");
                    } else {
                        tracing::debug!(%error, "value facts: unreadable colour literal");
                        facts.unreadable_colors.push(shift(&tok));
                    }
                }
                Err(_) => {
                    tracing::trace!(kind = ?tok.kind, "value facts: token is not a colour literal");
                }
            }
        }
        if tok.kind == Kind::Function {
            if src
                .get(tok.start..tok.start + 5)
                .is_some_and(|p| p.eq_ignore_ascii_case("calc("))
                && let Some(px) = calc_px(src, &tok, root_font_size)
            {
                facts.lengths.push(LocatedLength {
                    length: Length {
                        raw: tok.text(src).to_owned(),
                        px: Some(px),
                        kind: LengthKind::Px,
                    },
                    span: shift(&tok),
                });
            }
            if reads_through(src, &tok) && depth < MAX_NESTING {
                if let Some((lo, hi)) = tok.inner {
                    let inner = value_facts_at(&src[lo..hi], base + lo, root_font_size, depth + 1);
                    facts.colors.extend(inner.colors);
                    facts.lengths.extend(inner.lengths);
                    facts.var_refs.extend(inner.var_refs);
                    facts.unreadable_colors.extend(inner.unreadable_colors);
                }
                continue;
            }
            let mut nested = Vec::new();
            nested_var_refs(src, &tok, &mut nested);
            facts.var_refs.extend(nested.into_iter().map(|mut r| {
                r.span = (r.span.0 + base, r.span.1 + base);
                r
            }));
            continue;
        }
        if matches!(tok.kind, Kind::Dimension | Kind::Number | Kind::Percentage)
            && let Ok(length) = Length::parse(tok.text(src), root_font_size)
            // Inside a function only a px or rem length is a fact: `45deg`, `1fr` and bare
            // numbers there are not lengths a scale could judge.
            && (depth == 0 || length.px.is_some() && tok.kind == Kind::Dimension)
        {
            facts.lengths.push(LocatedLength {
                length,
                span: shift(&tok),
            });
        }
    }
    facts
}

/// True when the function token `tok` is one whose arguments are read for colours and lengths:
/// not `calc()` (a non-foldable one is exempt), a colour function (read whole) or `url()`.
// frob:ticket 01M9R5GDGQC5KSYXHW143KZDSH
fn reads_through(src: &str, tok: &Tok) -> bool {
    let name = tok
        .text(src)
        .split_once('(')
        .map_or("", |(n, _)| n.trim())
        .to_ascii_lowercase();
    name != "calc" && name != "url" && !COLOR_FUNCTIONS.contains(&name.as_str())
}

/// A custom property whose value is exactly three bare integers 0-255 reads as an opaque color
/// (the `--x-rgb: 230 232 239` channel-triplet convention).
pub fn channel_triplet(src: &str, value_span: Span) -> Option<LocatedColor> {
    let significant: Vec<Tok> = tokenize(src)
        .into_iter()
        .filter(|t| !t.is_trivia())
        .collect();
    if significant.len() != 3 {
        return None;
    }
    let mut channels = [0.0f64; 3];
    for (slot, tok) in channels.iter_mut().zip(&significant) {
        if tok.kind != Kind::Number {
            return None;
        }
        let text = tok.text(src);
        if text.contains(['.', 'e', 'E']) {
            return None;
        }
        let n: i64 = text.parse().ok()?;
        if !(0..=255).contains(&n) {
            return None;
        }
        #[allow(clippy::cast_precision_loss, reason = "n is 0..=255")]
        {
            *slot = n as f64 / 255.0;
        }
    }
    Some(LocatedColor {
        color: Color {
            r: channels[0],
            g: channels[1],
            b: channels[2],
            a: 1.0,
        },
        span: value_span,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn colors_lengths_and_vars_with_spans() {
        let src = "1px solid var(--line, #ccc) #fff";
        let f = value_facts(src, 10, 16.0);
        assert_eq!(f.var_refs.len(), 1);
        assert_eq!(f.var_refs[0].name, "--line");
        assert_eq!(f.var_refs[0].span, (10 + 10, 10 + 27));
        assert_eq!(f.colors.len(), 2, "the #ccc fallback is read as well");
        assert_eq!(f.colors[0].span, (10 + 22, 10 + 26));
        assert_eq!(f.colors[1].span, (10 + 28, 10 + 32));
        assert_eq!(f.lengths.len(), 1);
        assert_eq!(f.lengths[0].length.px, Some(1.0));
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn nested_function_vars_and_slash_split_lengths() {
        let f = value_facts("calc(var(--a) * 2) 1px/2px", 0, 16.0);
        assert_eq!(f.var_refs.len(), 1);
        assert_eq!(f.lengths.len(), 2);
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn color_mix_over_var_is_a_token_use_not_unreadable() {
        let f = value_facts(
            "color-mix(in srgb, var(--color-ink) 50%, transparent)",
            0,
            16.0,
        );
        assert!(f.unreadable_colors.is_empty());
        assert_eq!(f.var_refs.len(), 1);
        assert_eq!(f.var_refs[0].name, "--color-ink");
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn absurdly_nested_functions_end_without_exhausting_the_stack() {
        let deep = 20_000;
        let src = format!("{}var(--x){}", "a(".repeat(deep), ")".repeat(deep));
        let f = value_facts(&src, 0, 16.0);
        assert!(f.var_refs.is_empty());
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn a_shallow_nest_of_functions_still_finds_its_var() {
        let shallow = value_facts("a(b(var(--x)))", 0, 16.0);
        assert_eq!(shallow.var_refs.len(), 1);
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn malformed_color_without_var_stays_unreadable() {
        let g = value_facts("rgb(zz)", 0, 16.0);
        assert_eq!(g.unreadable_colors.len(), 1);
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::fallback_facts
    #[test]
    fn a_var_fallback_colour_is_read_with_its_own_span() {
        let f = value_facts("var(--ink, #f00)", 5, 16.0);
        assert_eq!(f.colors.len(), 1);
        assert_eq!(f.colors[0].span, (5 + 11, 5 + 15));
        assert_eq!(f.var_refs.len(), 1);
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::fallback_facts
    #[test]
    fn a_var_fallback_that_is_a_var_keeps_both_references() {
        let f = value_facts("var(--a, var(--b, rgb(zz)))", 0, 16.0);
        assert_eq!(f.var_refs.len(), 2);
        assert_eq!(f.unreadable_colors.len(), 1);
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::calc_px
    #[test]
    fn a_literal_calc_sum_is_one_length_over_the_call() {
        let f = value_facts("calc(13px + 2px)", 4, 16.0);
        assert_eq!(f.lengths.len(), 1);
        assert_eq!(f.lengths[0].length.px, Some(15.0));
        assert_eq!(f.lengths[0].span, (4, 4 + 16));
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::calc_px
    #[test]
    fn calc_multiplication_binds_tighter_than_addition() {
        let f = value_facts("calc(1px + 2px * 3 - 1rem)", 0, 16.0);
        assert_eq!(f.lengths[0].length.px, Some(1.0 + 6.0 - 16.0));
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::calc_px
    #[test]
    fn calc_over_a_var_a_percentage_or_mixed_units_is_not_evaluated() {
        for src in [
            "calc(var(--a) * 2)",
            "calc(100% - 13px)",
            "calc(1em + 2px)",
            "calc(1px * 2px)",
            "calc(1px +)",
        ] {
            assert!(value_facts(src, 0, 16.0).lengths.is_empty(), "{src}");
        }
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    // frob:tests crates/crunk-ingest/src/facts.rs::reads_through
    #[test]
    fn colours_nested_in_a_gradient_are_facts_with_their_spans() {
        let f = value_facts("linear-gradient(#123456, #654321)", 3, 16.0);
        assert_eq!(f.colors.len(), 2);
        assert_eq!(f.colors[0].span, (3 + 16, 3 + 23));
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn a_colour_and_a_length_nested_in_drop_shadow_are_facts() {
        let f = value_facts("drop-shadow(0 0 4px #abcdef)", 0, 16.0);
        assert_eq!(f.colors.len(), 1);
        assert!(f.lengths.iter().any(|l| l.length.px == Some(4.0)));
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn colours_in_light_dark_are_facts() {
        let f = value_facts("light-dark(#123456, rgb(1 2 3))", 0, 16.0);
        assert_eq!(f.colors.len(), 2);
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn lengths_nested_in_clamp_and_min_are_facts() {
        let f = value_facts("clamp(11px, 3vw, 37px)", 0, 16.0);
        let px: Vec<_> = f.lengths.iter().map(|l| l.length.px).collect();
        assert!(
            px.contains(&Some(11.0)) && px.contains(&Some(37.0)),
            "{px:?}"
        );
        let f = value_facts("min(13px, 5%)", 0, 16.0);
        assert!(f.lengths.iter().any(|l| l.length.px == Some(13.0)));
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn an_unreadable_colour_and_a_var_ref_in_a_gradient_are_reported() {
        let f = value_facts("radial-gradient(circle, rgb(zz), var(--a, #fff))", 0, 16.0);
        assert_eq!(f.unreadable_colors.len(), 1);
        assert_eq!(f.var_refs.len(), 1);
        assert_eq!(f.colors.len(), 1);
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::value_facts
    #[test]
    fn bare_numbers_and_url_arguments_in_functions_are_not_facts() {
        let f = value_facts("cubic-bezier(0.1, 0.7, 1, 0.1)", 0, 16.0);
        assert!(f.lengths.is_empty());
        let f = value_facts("image-set(url(a-13px.png) 1x)", 0, 16.0);
        assert!(f.lengths.is_empty() && f.colors.is_empty());
    }

    // frob:tests crates/crunk-ingest/src/facts.rs::channel_triplet
    #[test]
    fn channel_triplet_needs_three_bare_bytes() {
        assert!(channel_triplet("230 232 239", (0, 11)).is_some());
        assert!(channel_triplet("230 232", (0, 7)).is_none());
        assert!(channel_triplet("256 0 0", (0, 7)).is_none());
        assert!(channel_triplet("1.5 0 0", (0, 7)).is_none());
    }
}
