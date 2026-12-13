//! Loading `crunk.toml`: parse, locate, deserialize, validate, assemble the [`DesignSpec`].

// frob:ticket 01M43ARX764095Q4VWABWXXV5H

use std::path::{Path, PathBuf};

use toml_edit::{Document, Item, TableLike};

use crate::error::{Location, SpecError};
use crate::model::DesignSpec;
use crate::table::{RawSpec, RosterEntry};
use crate::unknown_keys;
use crate::validate::{self, Problem, Seg, nearest};

/// The top-level tables crunk itself owns.
pub const OWN_TABLES: &[&str] = &[
    "project",
    "palette",
    "scales",
    "typography",
    "layers",
    "org",
    "lint",
    "tokens",
    "jsx",
    "tailwind",
    "breakpoints",
    "platform",
    "screen",
    "session",
    "mock_set",
    "review",
    "packs",
    "figma",
    "game",
    "decisions",
    "rules",
];

/// The one top-level key that is a value, not a table: the project phase (`crate::phase`).
const PHASE_KEY: &str = "phase";

// test_ok spec_required_sections
// [project]
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16
//
// [palette]
// ink = "#111111"
// paper = "#ffffff"
//
// [scales]
// spacing = [0, 8, 16]
// font_sizes = [12, 16]
// radii = [0, 8]
//
// [typography]
// families = ["monospace"]
// weights = [400, 700]
//
// [org]
// buckets = ["base", "components"]
// class_case = "kebab"

// test_ok spec_with_layers
// [project]
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16
//
// [palette]
// ink = "#111111"
// paper = "#ffffff"
//
// [scales]
// spacing = [0, 8, 16]
// font_sizes = [12, 16]
// radii = [0, 8]
//
// [typography]
// families = ["monospace"]
// weights = [400, 700]
//
// [org]
// buckets = ["base", "components"]
// class_case = "kebab"
//
// [layers]
// base = 0
// toast = 300

// test_ok spec_with_lint
// [project]
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16
//
// [palette]
// ink = "#111111"
// paper = "#ffffff"
//
// [scales]
// spacing = [0, 8, 16]
// font_sizes = [12, 16]
// radii = [0, 8]
//
// [typography]
// families = ["monospace"]
// weights = [400, 700]
//
// [org]
// buckets = ["base", "components"]
// class_case = "kebab"
//
// [lint]
// fix_tolerance = 0.15
// color_tolerance = 8.0

// test_ok spec_palette_roles
// [project]
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16
//
// [palette]
// ink = "#111111"
// paper = "#ffffff"
//
// [scales]
// spacing = [0, 8, 16]
// font_sizes = [12, 16]
// radii = [0, 8]
//
// [typography]
// families = ["monospace"]
// weights = [400, 700]
//
// [org]
// buckets = ["base", "components"]
// class_case = "kebab"
//
// [palette.roles]
// body = ["ink", "paper"]

// test_ok spec_snake_class_case
// [project]
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16
//
// [palette]
// ink = "#111111"
// paper = "#ffffff"
//
// [scales]
// spacing = [0, 8, 16]
// font_sizes = [12, 16]
// radii = [0, 8]
//
// [typography]
// families = ["monospace"]
// weights = [400, 700]
//
// [org]
// buckets = ["base", "components"]
// class_case = "snake"

// test_err spec_invalid_toml
// [project
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16

// test_err spec_missing_sections
// [project]
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16

// test_err spec_unknown_top_level_table
// [project]
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16
//
// [palette]
// ink = "#111111"
// paper = "#ffffff"
//
// [scales]
// spacing = [0, 8, 16]
// font_sizes = [12, 16]
// radii = [0, 8]
//
// [typography]
// families = ["monospace"]
// weights = [400, 700]
//
// [org]
// buckets = ["base", "components"]
// class_case = "kebab"
//
// [pallet_x]
// ink = "#111111"

// test_err spec_wrong_type
// [project]
// css_root = 7
// tokens_file = "tokens.css"
// root_font_size = 16
//
// [palette]
// ink = "#111111"
// paper = "#ffffff"
//
// [scales]
// spacing = [0, 8, 16]
// font_sizes = [12, 16]
// radii = [0, 8]
//
// [typography]
// families = ["monospace"]
// weights = [400, 700]
//
// [org]
// buckets = ["base", "components"]
// class_case = "kebab"

// test_err spec_bad_color
// [project]
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16
//
// [palette]
// ink = "not-a-color"
// paper = "#ffffff"
//
// [scales]
// spacing = [0, 8, 16]
// font_sizes = [12, 16]
// radii = [0, 8]
//
// [typography]
// families = ["monospace"]
// weights = [400, 700]
//
// [org]
// buckets = ["base", "components"]
// class_case = "kebab"

// test_err spec_duplicate_key
// [project]
// css_root = "styles"
// tokens_file = "tokens.css"
// root_font_size = 16
// css_root = "other"
//
// [palette]
// ink = "#111111"
// paper = "#ffffff"
//
// [scales]
// spacing = [0, 8, 16]
// font_sizes = [12, 16]
// radii = [0, 8]
//
// [typography]
// families = ["monospace"]
// weights = [400, 700]
//
// [org]
// buckets = ["base", "components"]
// class_case = "kebab"

/// The sections a valid file must declare.
const REQUIRED: &[&str] = &["project", "palette", "scales", "typography", "org"];

/// Read `<root>/crunk.toml` and validate it into a [`DesignSpec`].
///
/// # Errors
///
/// [`SpecError::Missing`] when the file is absent or unreadable, [`SpecError::Malformed`] for
/// invalid TOML and [`SpecError::Invalid`] for a schema violation, with a line and column.
pub fn load_spec(root: &Path) -> Result<DesignSpec, SpecError> {
    load_spec_file(&root.join("crunk.toml"), root)
}

/// Read an arbitrary `crunk.toml` at `path`, resolving relative paths against `root`.
///
/// # Errors
///
/// See [`load_spec`].
pub fn load_spec_file(path: &Path, root: &Path) -> Result<DesignSpec, SpecError> {
    let text = match crate::read_file::read_design_file(path) {
        Ok(text) => text,
        Err(e) => {
            tracing::info!(path = %path.display(), error = %e, "spec load reject: unreadable");
            let reason = (e.kind() != std::io::ErrorKind::NotFound).then(|| e.to_string());
            return Err(SpecError::Missing {
                path: path.to_owned(),
                reason,
            });
        }
    };
    parse_spec(&text, path, root)
}

/// Validate `text` (the content of the file at `source`) into a [`DesignSpec`] rooted at `root`.
///
/// # Errors
///
/// [`SpecError::Malformed`] for invalid TOML and [`SpecError::Invalid`] for a schema violation.
pub fn parse_spec(text: &str, source: &Path, root: &Path) -> Result<DesignSpec, SpecError> {
    let ctx = Ctx::new(text, source)?;
    let spec = ctx.build(root);
    match &spec {
        Ok(_) => tracing::debug!(path = %source.display(), "spec load ok"),
        Err(e) => tracing::info!(path = %source.display(), error = %e, "spec load reject"),
    }
    spec
}

/// Names a top-level key may take: crunk's own tables, the `phase` key, and every table a linked
/// crate registered.
fn allowed_top_level() -> Vec<String> {
    let mut names: Vec<String> = OWN_TABLES.iter().map(|s| (*s).to_owned()).collect();
    names.push(PHASE_KEY.to_owned());
    for table in gob_config::frob_tables() {
        let head = table.table.split('.').next().unwrap_or_default().to_owned();
        if !names.contains(&head) {
            names.push(head);
        }
    }
    names
}

struct Ctx<'a> {
    text: &'a str,
    source: PathBuf,
    doc: Document<String>,
}

impl<'a> Ctx<'a> {
    fn new(text: &'a str, source: &Path) -> Result<Self, SpecError> {
        match Document::parse(text.to_owned()) {
            Ok(doc) => Ok(Self {
                text,
                source: source.to_owned(),
                doc,
            }),
            Err(e) => Err(SpecError::Malformed {
                path: source.to_owned(),
                at: e.span().map(|s| location(text, s.start)),
                message: e.message().to_owned(),
            }),
        }
    }

    fn at_offset(&self, offset: usize) -> Location {
        location(self.text, offset)
    }

    fn invalid(&self, at: Option<Location>, detail: String) -> SpecError {
        SpecError::Invalid {
            path: self.source.clone(),
            at,
            detail,
            key: None,
            suggestion: None,
            also: Vec::new(),
        }
    }

    /// Turn a validation [`Problem`] into a located error.
    fn problem(&self, p: Problem) -> SpecError {
        let at = self.locate(&p.path).map(|offset| self.at_offset(offset));
        SpecError::Invalid {
            path: self.source.clone(),
            at,
            detail: p.detail,
            key: p.key,
            suggestion: p.suggestion,
            also: Vec::new(),
        }
    }

    /// Byte offset of the key (or table) at `path`.
    fn locate(&self, path: &[Seg]) -> Option<usize> {
        let mut item: &Item = self.doc.as_item();
        for (i, seg) in path.iter().enumerate() {
            let last = i + 1 == path.len();
            match seg {
                Seg::Key(k) => {
                    let table = item.as_table_like()?;
                    if last {
                        let (key, value) = table.get_key_value(k)?;
                        return key.span().or_else(|| value.span()).map(|s| s.start);
                    }
                    item = table.get(k)?;
                }
                Seg::Idx(n) => {
                    item = item.get(*n)?;
                    if last {
                        return item.span().map(|s| s.start);
                    }
                }
            }
        }
        item.span().map(|s| s.start)
    }

    /// Dotted path of the table that directly holds the key written at `offset`.
    fn section_at(&self, offset: usize) -> String {
        fn descend(table: &dyn TableLike, offset: usize, path: &mut Vec<String>) -> bool {
            for (key, child) in table.iter() {
                let key_hit = table
                    .get_key_value(key)
                    .and_then(|(k, _)| k.span())
                    .is_some_and(|s| s.contains(&offset));
                // A value that is itself the error (a table where an integer belongs) starts at
                // the offset: it is a problem of the table that holds it.
                let value_hit = child.span().is_some_and(|s| s.start == offset);
                if key_hit || value_hit {
                    return true;
                }
                let inners: Vec<&dyn TableLike> = match child {
                    Item::ArrayOfTables(aot) => aot.iter().map(|t| t as &dyn TableLike).collect(),
                    other => other.as_table_like().into_iter().collect(),
                };
                for inner in inners {
                    path.push(key.to_owned());
                    if descend(inner, offset, path) {
                        return true;
                    }
                    path.pop();
                }
            }
            false
        }
        let mut path = Vec::new();
        descend(self.doc.as_table(), offset, &mut path);
        path.join(".")
    }

    // frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
    /// Every unknown top-level key, then every missing required section, in document order.
    fn top_level_problems(&self) -> Vec<SpecError> {
        let allowed = allowed_top_level();
        let unknown = self
            .doc
            .as_table()
            .iter()
            .map(|(name, _)| name)
            .filter(|name| !allowed.iter().any(|a| a == name))
            .map(|name| {
                let at = self
                    .locate(&[Seg::Key(name.to_owned())])
                    .map(|o| self.at_offset(o));
                SpecError::Invalid {
                    path: self.source.clone(),
                    at,
                    detail: format!("unknown top-level key `{name}`"),
                    key: Some(name.to_owned()),
                    suggestion: nearest(name, allowed.iter().map(String::as_str)),
                    also: Vec::new(),
                }
            });
        let missing = REQUIRED
            .iter()
            .filter(|name| !self.doc.as_table().contains_key(name))
            .map(|name| self.invalid(None, format!("missing required section [{name}]")));
        unknown.chain(missing).collect()
    }

    // frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
    fn check_top_level(&self) -> Result<(), SpecError> {
        if let Some(first) = merged(self.top_level_problems()) {
            return Err(first);
        }
        if self.doc.as_table().contains_key(PHASE_KEY) {
            crate::phase::read_phase(self.text, &self.source)?;
        }
        Ok(())
    }

    // frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
    /// Map a serde error from the typed pass to a located error, naming unknown keys.
    fn serde_error(&self, e: &toml_edit::de::Error) -> SpecError {
        let span = e.span().filter(|s| !(s.start == 0 && s.end == 0));
        let message = e.message().to_owned();
        let at = span.clone().map(|s| self.at_offset(s.start));
        let section = span.as_ref().map(|s| self.section_at(s.start));
        let in_section = |detail: String| match section.as_deref() {
            Some(sec) if !sec.is_empty() => format!("[{sec}]: {detail}"),
            _ => detail,
        };
        if let Some((unknown, suggestion)) = unknown_keys::unknown_field(&message) {
            return SpecError::Invalid {
                path: self.source.clone(),
                at,
                detail: in_section(format!("unknown key `{unknown}`")),
                key: Some(unknown),
                suggestion,
                also: span.map_or_else(Vec::new, |s| self.later_unknown_keys(s.start)),
            };
        }
        self.invalid(at, in_section(message))
    }

    // frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
    /// The unknown keys after the one written at `first`, each described by
    /// [`Self::describe_unknown`]: the key is taken out of a copy of the file and the copy read again.
    fn later_unknown_keys(&self, first: usize) -> Vec<String> {
        let mut found = Vec::new();
        let mut text = self.text.to_owned();
        let mut offset = first;
        while found.len() < unknown_keys::MAX_REPORTED {
            let Some(path) = unknown_keys::key_path_in(&text, offset) else {
                break;
            };
            let Some(without) = unknown_keys::without_key(&text, &path) else {
                break;
            };
            text = without;
            let Err(e) = toml_edit::de::from_str::<RawSpec>(&text) else {
                break;
            };
            let Some((unknown, suggestion)) = unknown_keys::unknown_field(e.message()) else {
                break;
            };
            let Some(span) = e.span().filter(|s| !(s.start == 0 && s.end == 0)) else {
                break;
            };
            let Some(next) = unknown_keys::key_path_in(&text, span.start) else {
                break;
            };
            found.push(self.describe_unknown(&next, &unknown, suggestion.as_deref()));
            offset = span.start;
        }
        found
    }

    // frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
    /// One further unknown key as "line:column: [section]: unknown key, did you mean ...".
    fn describe_unknown(&self, path: &[Seg], unknown: &str, suggestion: Option<&str>) -> String {
        let at = self.locate(path).map(|o| self.at_offset(o));
        let mut section: Vec<&str> = path
            .iter()
            .filter_map(|seg| match seg {
                Seg::Key(k) => Some(k.as_str()),
                Seg::Idx(_) => None,
            })
            .collect();
        section.pop();
        let place = at.map_or_else(String::new, |l| format!("{}:{}: ", l.line, l.column));
        let section = if section.is_empty() {
            String::new()
        } else {
            format!("[{}]: ", section.join("."))
        };
        let hint = suggestion.map_or_else(String::new, |s| format!("; did you mean `{s}`?"));
        format!("{place}{section}unknown key `{unknown}`{hint}")
    }

    fn build(&self, root: &Path) -> Result<DesignSpec, SpecError> {
        self.check_top_level()?;
        let raw: RawSpec = toml_edit::de::from_str(self.text).map_err(|e| self.serde_error(&e))?;
        Self::assemble(root, raw).map_err(|p| self.problem(p))
    }

    #[allow(
        clippy::too_many_lines,
        reason = "one linear pass over the sections, as in the format"
    )]
    fn assemble(root: &Path, raw: RawSpec) -> Result<DesignSpec, Problem> {
        let project = raw
            .project
            .unwrap_or_else(|| unreachable!("required sections are checked first"));
        let palette_raw = raw
            .palette
            .unwrap_or_else(|| unreachable!("required sections are checked first"));
        let scales = raw
            .scales
            .unwrap_or_else(|| unreachable!("required sections are checked first"));
        let typography = raw
            .typography
            .unwrap_or_else(|| unreachable!("required sections are checked first"));
        let org = raw
            .org
            .unwrap_or_else(|| unreachable!("required sections are checked first"));

        let (palette, roles_raw, palette_modes) = validate::palette(&palette_raw.entries)?;
        let roles = validate::roles(&roles_raw, &palette)?;
        validate::scales(&scales)?;
        validate::typography(&typography)?;
        validate::org(&org)?;
        let lint = validate::lint(raw.lint.as_ref().map(|t| &t.entries))?;
        validate::project(&project)?;
        let raw_tokens = raw.tokens.unwrap_or_default();
        validate::contained(&["tokens", "json_file"], &raw_tokens.json_file)?;
        let tokens = validate::tokens(&raw_tokens)?;
        let tailwind = raw.tailwind.unwrap_or_default();
        validate::contained(&["tailwind", "config"], &tailwind.config)?;
        validate::contained(&["tailwind", "css_entry"], &tailwind.css_entry)?;
        validate::contained(&["tailwind", "tokens_file"], &tailwind.tokens_file)?;
        let breakpoints = validate::breakpoints(
            raw.breakpoints.as_ref().map(|t| &t.entries),
            !tailwind.config.is_empty(),
        )?;
        let platforms = validate::platforms(&raw.platform.unwrap_or_default())?;
        let sessions = validate::rosters("session", &raw.session.unwrap_or_default())?;
        let mock_sets = validate::rosters(
            "mock_set",
            &raw.mock_set
                .unwrap_or_default()
                .into_iter()
                .map(RosterEntry::from)
                .collect::<Vec<_>>(),
        )?;
        // frob:ticket 01M5EF4AH2KXS5K18WQPAQ4JC0
        let mut screen_tables = raw.screen.unwrap_or_default();
        let (from_files, load_problems) = crate::screen_file::load_screen_files_located(root);
        tracing::debug!(
            count = from_files.len(),
            "merging screen files into screens"
        );
        // frob:ticket 01M9PTHPVGRNGWDG3SPRPFHRNA
        let mut origins: Vec<String> =
            vec!["crunk.toml [[screen]]".to_owned(); screen_tables.len()];
        for (path, screen) in from_files {
            origins.push(path);
            screen_tables.push(screen);
        }
        duplicate_screen_origin(&screen_tables, &origins)?;
        let screens = validate::screens(
            &screen_tables,
            &validate::Platforms::new(&platforms),
            &sessions,
            &mock_sets,
        )?;
        let review = raw.review.unwrap_or_default();
        validate::review(&review)?;
        // frob:ticket 01M50AQ6XHV6Z8GS0V8J66M9GD
        let packs = raw.packs.unwrap_or_default();
        tracing::debug!(
            crunk_web = packs.crunk_web,
            design_cycle = packs.design_cycle,
            "[packs] resolved"
        );
        // frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
        let figma = raw.figma;
        if let Some(f) = &figma {
            validate::figma(f)?;
        }
        // frob:ticket 01M4D95WWXAWJF1M9ST8RX5YZG
        let game = raw.game;
        if let Some(g) = &game {
            validate::game(g)?;
        }
        // frob:ticket 01M4CXT4Z45GR5QE71B10FRR8N
        let decisions = raw.decisions.unwrap_or_default().entries;
        validate::decisions(&decisions)?;
        Ok(DesignSpec {
            root: root.to_owned(),
            project,
            palette,
            palette_modes,
            roles,
            scales,
            typography,
            layers: raw.layers.unwrap_or_default().entries,
            org,
            lint,
            tokens,
            jsx: raw.jsx.unwrap_or_default(),
            tailwind,
            breakpoints,
            platforms,
            screens,
            sessions,
            mock_sets,
            review,
            packs,
            figma,
            game,
            decisions,
            load_problems,
        })
    }
}

// frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
/// The first of `problems` carrying the others as its `also` list, `None` for no problem.
// frob:ticket 01M9PTHPVGRNGWDG3SPRPFHRNA
/// Fail on the first screen id defined twice, naming both places it is defined: screens live in
/// `crunk.toml` `[[screen]]` tables and in `design/screens/*.screen.toml` files, one id per place.
fn duplicate_screen_origin(
    screens: &[crate::table::ScreenConfig],
    origins: &[String],
) -> Result<(), Problem> {
    for (i, screen) in screens.iter().enumerate() {
        let Some(first) = screens[..i].iter().position(|s| s.id == screen.id) else {
            continue;
        };
        return Err(validate::fail(
            vec![
                Seg::Key("screen".to_owned()),
                Seg::Idx(i),
                Seg::Key("id".to_owned()),
            ],
            format!(
                "duplicate screen id `{}`: defined in both {} and {}; keep it in one place",
                screen.id, origins[first], origins[i]
            ),
        ));
    }
    Ok(())
}

fn merged(problems: Vec<SpecError>) -> Option<SpecError> {
    let mut problems = problems.into_iter();
    let mut first = problems.next()?;
    let rest: Vec<String> = problems
        .map(|p| match p.location() {
            Some(l) => format!("{}:{}: {}", l.line, l.column, detail_of(&p)),
            None => detail_of(&p),
        })
        .collect();
    if let SpecError::Invalid { also, .. } = &mut first {
        also.extend(rest);
    }
    Some(first)
}

/// The what-is-wrong text of `error`, without file, location or suggestion.
fn detail_of(error: &SpecError) -> String {
    match error {
        SpecError::Invalid { detail, .. } => detail.clone(),
        other => other.to_string(),
    }
}

/// 1-based line and character column of byte `offset` in `text`.
pub(crate) fn location(text: &str, offset: usize) -> Location {
    let offset = offset.min(text.len());
    let before = &text[..offset];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    Location {
        line,
        column: before[line_start..].chars().count() + 1,
    }
}
