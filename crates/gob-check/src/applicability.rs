//! The one applicability resolver (D107, `docs/design/shared/rules.md section 11.3`).
//!
//! [`resolve`] is pure: a rule's declared [`Applies`] plus the facts of one file give
//! `Examine`, `NotApplicable(reason)` or `Unresolved(reason)`. The reasons are data, so
//! the pipeline can count and print them.
//!
//! Until the `#[rule]` attribute lands (`~N88H9SY`) a rule carries no `applies`, so
//! [`temporary_applies`] is the single table that expresses each existing rule's
//! `applies` as data, keyed by its `RuleMeta`. It is temporary: the migration tickets
//! delete one row per rule as they move it onto the attribute.

use gob_caps::{Capability, Fidelity, Lang, Precision};
use gob_rules::{RuleDef, RuleMeta};
use gob_symbols::{FileInfo, ParseStatus};

use crate::status::SubjectStatus;

/// What a rule declares about the files it can examine (the declaration's own type).
pub use gob_rules::Applies;

/// One rule as the resolver and the fidelity accounting see it: id, family and declared `applies`.
///
/// Legacy rules get theirs from [`temporary_applies`]; a `RuleDef` carries its own.
#[derive(Debug, Clone, Copy)]
pub struct RuleRef {
    /// Rule id.
    pub id: &'static str,
    /// Family prefix.
    pub family: &'static str,
    /// What the rule declares about the files it can examine.
    pub applies: Applies,
}

impl RuleRef {
    /// A legacy rule, through the temporary `applies` table.
    pub fn of_meta(meta: &RuleMeta) -> Self {
        Self {
            id: meta.id,
            family: meta.family,
            applies: temporary_applies(meta),
        }
    }

    /// A declared rule, through its own `applies`.
    pub fn of_def(def: &RuleDef) -> Self {
        Self {
            id: def.id,
            family: def.family,
            applies: def.applies,
        }
    }
}

/// The facts of one file that applicability reads.
#[derive(Debug, Clone, Copy)]
pub struct FileFacts<'a> {
    /// The built-in language, or `None` for a tag outside the closed list.
    pub lang: Option<Lang>,
    /// True for an adapter-less file (one opaque F0 unit).
    pub opaque: bool,
    /// For an opaque file: true when its comments are scanned anyway (TOML).
    pub scanned: bool,
    /// The fidelity the file was folded at.
    pub fidelity: Fidelity,
    /// How the parse went.
    pub parse: &'a ParseStatus,
}

impl<'a> FileFacts<'a> {
    /// The facts of `info`; `binary` marks non-text bytes and `scanned` an opaque file whose comments are read.
    pub fn of(info: &'a FileInfo, binary: bool, scanned: bool) -> Self {
        let opaque = info.is_opaque();
        let lang = if opaque {
            Some(match (binary, scanned) {
                (true, _) => Lang::Binary,
                (false, true) => Lang::Toml,
                (false, false) => Lang::OpaqueText,
            })
        } else {
            Lang::from_tag(&info.language)
        };
        Self {
            lang,
            opaque,
            scanned,
            fidelity: info.fidelity,
            parse: &info.parse_status,
        }
    }

    /// The facts of an unscanned, non-binary opaque text file.
    pub fn opaque_text(parse: &'a ParseStatus) -> Self {
        Self {
            lang: Some(Lang::OpaqueText),
            opaque: true,
            scanned: false,
            fidelity: Fidelity::F0,
            parse,
        }
    }
}

/// The precision of (`facts`, `cap`) for the pseudo-language rows (D106).
///
/// The matrix is the answer: a gap (adapter-less text, scanned TOML) is Unresolved, a declared
/// not-applicable cell (binary, TOML style) is `NotApplicable`. The one exception: the matrix
/// credits adapter-less text with comments, but the scanner reads only the languages it knows,
/// so an unscanned text file's comments were not read (`None`).
fn opaque_precision(facts: &FileFacts<'_>, cap: Capability) -> Precision {
    match (facts.lang, cap) {
        (Some(Lang::OpaqueText), Capability::Comments) | (None, _) => Precision::None,
        (Some(lang), _) => gob_caps::precision(lang, cap),
    }
}

/// Why a declared not-applicable cell is not applicable (today's wording for opaque files).
fn not_applicable_reason(facts: &FileFacts<'_>, cap: Capability) -> String {
    if facts.lang == Some(Lang::Binary) && cap == Capability::Comments {
        "binary artifact holds no text".to_owned()
    } else if facts.opaque {
        "no adapter: the file has no parsed items".to_owned()
    } else {
        format!(
            "{} has no {} (declared not applicable)",
            facts.lang.map_or("the language", Lang::name),
            cap.name()
        )
    }
}

/// Decide what a rule declaring `applies` may do with the file described by `facts`.
///
/// Pure. Order: project rules examine; a language outside the rule's set is not applicable;
/// each need's cell (declared not-applicable, then gap) for opaque files; a failed parse and a
/// fidelity below the minimum are unresolved; otherwise examine.
pub fn resolve(applies: &Applies, facts: &FileFacts<'_>) -> SubjectStatus {
    let (needs, min_fidelity) = match applies {
        Applies::Project => return SubjectStatus::Examine,
        Applies::Universal {
            needs,
            min_fidelity,
        } => (*needs, *min_fidelity),
        Applies::Languages {
            langs,
            needs,
            min_fidelity,
        } => {
            if !facts.lang.is_some_and(|l| langs.contains(&l)) {
                let wanted: Vec<&str> = langs.iter().map(|l| l.name()).collect();
                return SubjectStatus::NotApplicable(format!(
                    "rule is for {}; file is {}",
                    wanted.join(","),
                    facts.lang.map_or("another language", Lang::name)
                ));
            }
            (*needs, *min_fidelity)
        }
    };
    if facts.opaque {
        return resolve_opaque(facts, needs);
    }
    resolve_parsed(facts, needs, min_fidelity)
}

/// The status of an opaque file: its matrix cells decide, a gap is unresolved.
fn resolve_opaque(facts: &FileFacts<'_>, needs: &[Capability]) -> SubjectStatus {
    let cells: Vec<(Capability, Precision)> = needs
        .iter()
        .map(|&c| (c, opaque_precision(facts, c)))
        .collect();
    if let Some((cap, _)) = cells.iter().find(|(_, p)| *p == Precision::NotApplicable) {
        return SubjectStatus::NotApplicable(not_applicable_reason(facts, *cap));
    }
    if let Some((cap, _)) = cells.iter().find(|(_, p)| *p == Precision::None) {
        tracing::debug!(?cap, "opaque file lacks a capability the rule needs");
        return SubjectStatus::Unresolved(if *cap == Capability::Comments {
            "no adapter for this file (opaque F0): its comments and directives were not read"
                .to_owned()
        } else {
            format!("no adapter for this file (opaque F0): its {cap:?} cannot be read")
        });
    }
    SubjectStatus::Examine
}

/// The status of a parsed file.
///
/// A parsed file's matrix cells are static too (universal-model.md 4.4, grl-spec.md 7.0.7):
/// a declared not-applicable cell decides before the parse is looked at, a gap is unresolved.
fn resolve_parsed(
    facts: &FileFacts<'_>,
    needs: &[Capability],
    min_fidelity: Fidelity,
) -> SubjectStatus {
    let cells: Vec<(Capability, Precision)> = facts.lang.map_or_else(Vec::new, |lang| {
        needs
            .iter()
            .map(|&c| (c, gob_caps::precision(lang, c)))
            .collect()
    });
    if let Some((cap, _)) = cells.iter().find(|(_, p)| *p == Precision::NotApplicable) {
        return SubjectStatus::NotApplicable(not_applicable_reason(facts, *cap));
    }
    if let ParseStatus::Failed { reason } = facts.parse {
        return SubjectStatus::Unresolved(format!("the file failed to parse ({reason})"));
    }
    if let Some((cap, _)) = cells.iter().find(|(_, p)| *p == Precision::None) {
        tracing::debug!(?cap, "parsed file lacks a capability the rule needs");
        return SubjectStatus::Unresolved(format!("capability gap: {}", cap.name()));
    }
    if facts.fidelity < min_fidelity {
        return SubjectStatus::Unresolved(format!(
            "file fidelity {} is below the {} the rule needs",
            facts.fidelity, min_fidelity
        ));
    }
    SubjectStatus::Examine
}

/// The matrix cell names `derive_cell` understands; mirrors `gob_mdtest::matrix::CELLS`.
pub const MATRIX_CELLS: [&str; 8] = [
    "rust",
    "python",
    "typescript",
    "csharp",
    "markdown",
    "text",
    "binary",
    "island",
];

/// A complete parse, for the matrix cells' facts.
static COMPLETE: ParseStatus = ParseStatus::Complete;

/// The facts of one language-matrix cell (docs/design/shared/rules.md section 12.4): the language at its fidelity, or a pseudo-cell.
fn cell_facts(cell: &str) -> Option<FileFacts<'static>> {
    let adapter = |lang, fidelity| FileFacts {
        lang: Some(lang),
        opaque: false,
        scanned: false,
        fidelity,
        parse: &COMPLETE,
    };
    Some(match cell {
        "rust" => adapter(Lang::Rust, Fidelity::F3),
        "python" => adapter(Lang::Python, Fidelity::F2),
        "typescript" => adapter(Lang::TypeScript, Fidelity::F2),
        "csharp" => adapter(Lang::CSharp, Fidelity::F1),
        "markdown" => adapter(Lang::Markdown, Fidelity::F4),
        "text" => FileFacts::opaque_text(&COMPLETE),
        "binary" => FileFacts {
            lang: Some(Lang::Binary),
            opaque: true,
            scanned: false,
            fidelity: Fidelity::F0,
            parse: &COMPLETE,
        },
        _ => return None,
    })
}

/// The status a rule declaring `applies` derives for the matrix `cell`, or `None` for an unknown cell.
///
/// The `island` cell is a lexically scanned code region inside another file (a fenced block in
/// markdown): lexical rules (comments only) examine it, any rule needing symbols cannot decide.
pub fn derive_cell(applies: &Applies, cell: &str) -> Option<SubjectStatus> {
    if cell == "island" {
        let lexical = applies.needs().iter().all(|c| *c == Capability::Comments);
        tracing::debug!(lexical, "island cell derived from the rule's needs");
        return Some(if lexical {
            SubjectStatus::Examine
        } else {
            SubjectStatus::Unresolved(
                "island text has no symbols: only its comments are scanned".to_owned(),
            )
        });
    }
    let status = resolve(applies, &cell_facts(cell)?);
    tracing::debug!(cell, ?status, "matrix cell derived");
    Some(status)
}

/// Text rules: read comments and directives of every text artifact.
const TEXT: Applies = Applies::Universal {
    needs: &[Capability::Comments],
    min_fidelity: Fidelity::F1,
};

/// Rules over documented or invariant-bearing symbols.
const SYMBOLS: Applies = Applies::Universal {
    needs: &[Capability::Visibility],
    min_fidelity: Fidelity::F1,
};

// frob:ticket 01M5J45YZ60A5R1DWZG2ZQDW75
/// Rules over markdown links: markdown only (grl-spec `lang markdown`), with no capability need
/// because the markdown adapter lowers no markup elements (its `markup` cell is not applicable)
/// and links are the language's own content, not a symbol or markup capability.
const MARKDOWN_LINKS: Applies = Applies::Languages {
    langs: &[Lang::Markdown],
    needs: &[],
    min_fidelity: Fidelity::F1,
};

/// Rules over test items and call targets, which need resolved references (F2).
const REACH: Applies = Applies::Universal {
    needs: &[Capability::TestItems],
    min_fidelity: Fidelity::F2,
};

// TEMPORARY (~60SBHYV): one table of existing rules' `applies`, keyed by `RuleMeta`, until the
// `#[rule]` attribute (~N88H9SY) carries it; the migration tickets delete rows. A rule outside
// the table is a project rule and is always examined.
/// The declared applicability of `meta` (TEMPORARY table, see the module docs).
pub fn temporary_applies(meta: &RuleMeta) -> Applies {
    // frob:ticket 01M3ZX86MA30ABW915Z943BQYB
    match meta.id {
        "TODO001" | "REF001" | "TICK006" | "TEST001" | "INV001" | "DRIFT001" | "DRIFT002"
        | "DRIFT003" | "DRIFT004" | "DRIFT005" | "DRIFT006" | "DRIFT007" | "DRIFT008"
        | "DRIFT009" | "GEN001" => TEXT,
        "DOC001" | "INV002" => SYMBOLS,
        "DOC002" => MARKDOWN_LINKS,
        "COV001" | "AFFECT001" => REACH,
        _ => Applies::Project,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The matrix cell for (`a`, `c`) as a stable word.
    fn cell_class(a: &Applies, c: &str) -> &'static str {
        match derive_cell(a, c).expect("known cell") {
            SubjectStatus::Examine => "examine",
            SubjectStatus::Unresolved(_) => "unresolved",
            SubjectStatus::NotApplicable(_) => "notapplicable",
        }
    }

    /// A universal rule needing exactly `caps` at fidelity F1.
    fn needs(caps: &'static [Capability]) -> Applies {
        Applies::Universal {
            needs: caps,
            min_fidelity: Fidelity::F1,
        }
    }

    // frob:tests crates/gob-check/src/applicability.rs::derive_cell
    #[test]
    fn matrix_cells_derive_from_needs_and_capabilities() {
        let text: Vec<_> = MATRIX_CELLS.iter().map(|c| cell_class(&TEXT, c)).collect();
        assert_eq!(
            text,
            [
                "examine",
                "examine",
                "examine",
                "examine",
                "examine",
                "unresolved",
                "notapplicable",
                "examine"
            ]
        );
        assert_eq!(cell_class(&REACH, "csharp"), "unresolved");
        assert_eq!(cell_class(&REACH, "island"), "unresolved");
        assert_eq!(cell_class(&REACH, "rust"), "examine");
        assert!(derive_cell(&TEXT, "cobol").is_none());
    }

    // frob:ticket 01M5J45YZ60A5R1DWZG2ZQDW75
    // frob:tests crates/gob-check/src/applicability.rs::derive_cell
    #[test]
    fn markdown_link_rules_examine_markdown_only() {
        let class = |c: &str| cell_class(&MARKDOWN_LINKS, c);
        assert_eq!(class("markdown"), "examine");
        assert_eq!(class("rust"), "notapplicable");
        assert_eq!(class("text"), "notapplicable");
        assert_eq!(class("binary"), "notapplicable");
    }

    // frob:tests crates/gob-check/src/applicability.rs::resolve
    #[test]
    fn languages_outside_the_set_are_not_applicable_with_a_reason() {
        let applies = Applies::Languages {
            langs: &[Lang::Rust, Lang::Python],
            needs: &[],
            min_fidelity: Fidelity::F1,
        };
        let parse = ParseStatus::Complete;
        let facts = FileFacts {
            lang: Some(Lang::Css),
            opaque: false,
            scanned: false,
            fidelity: Fidelity::F2,
            parse: &parse,
        };
        assert_eq!(
            resolve(&applies, &facts),
            SubjectStatus::NotApplicable("rule is for rust,python; file is css".to_owned())
        );
    }

    #[test]
    fn opaque_text_gaps_are_unresolved_and_binary_is_not_applicable() {
        let parse = ParseStatus::NotParsed;
        let text = FileFacts::opaque_text(&parse);
        assert!(matches!(
            resolve(&TEXT, &text),
            SubjectStatus::Unresolved(w) if w.contains("opaque F0")
        ));
        assert!(matches!(
            resolve(&SYMBOLS, &text),
            SubjectStatus::Unresolved(w) if w.contains("no adapter")
        ));
        let binary = FileFacts {
            lang: Some(Lang::Binary),
            ..text
        };
        assert_eq!(
            resolve(&TEXT, &binary),
            SubjectStatus::NotApplicable("binary artifact holds no text".to_owned())
        );
        let toml = FileFacts {
            lang: Some(Lang::Toml),
            scanned: true,
            ..text
        };
        assert_eq!(resolve(&TEXT, &toml), SubjectStatus::Examine);
        // Scanned TOML (comments read) still has no visibility: a gap, Unresolved.
        assert!(matches!(
            resolve(&SYMBOLS, &toml),
            SubjectStatus::Unresolved(_)
        ));
        // A declared not-applicable cell (TOML has no markup) stays NotApplicable.
        let markup = Applies::Universal {
            needs: &[Capability::Markup],
            min_fidelity: Fidelity::F1,
        };
        assert!(matches!(
            resolve(&markup, &toml),
            SubjectStatus::NotApplicable(_)
        ));
        assert!(matches!(
            resolve(&markup, &binary),
            SubjectStatus::NotApplicable(_)
        ));
    }

    /// The facts of a completely parsed file in `lang` at `fidelity`.
    fn parsed(lang: Lang, fidelity: Fidelity, parse: &ParseStatus) -> FileFacts<'_> {
        FileFacts {
            lang: Some(lang),
            opaque: false,
            scanned: false,
            fidelity,
            parse,
        }
    }

    // frob:tests crates/gob-check/src/applicability.rs::resolve
    // frob:ticket 01M4CXV36WX1C2T64J454ECDV7
    #[test]
    fn a_parsed_file_reads_the_matrix_cell_for_each_need() {
        let parse = ParseStatus::Complete;
        // CSS declares no test items: statically not applicable, never a runtime value.
        let css = parsed(Lang::Css, Fidelity::F2, &parse);
        assert!(matches!(
            resolve(&needs(&[Capability::TestItems]), &css),
            SubjectStatus::NotApplicable(w) if w.contains("css has no test_items")
        ));
        // Go has a gap for effects: unresolved with the capability named, not examined.
        let go = parsed(Lang::Go, Fidelity::F1, &parse);
        assert_eq!(
            resolve(&needs(&[Capability::Effects]), &go),
            SubjectStatus::Unresolved("capability gap: effects".to_owned())
        );
        let rust = parsed(Lang::Rust, Fidelity::F3, &parse);
        // A provided cell still examines; a not-applicable cell wins over a gap.
        assert_eq!(
            resolve(&needs(&[Capability::Visibility]), &rust),
            SubjectStatus::Examine
        );
        assert!(matches!(
            resolve(&needs(&[Capability::Effects, Capability::TestItems]), &css),
            SubjectStatus::NotApplicable(_)
        ));
    }

    // frob:tests crates/gob-check/src/applicability.rs::resolve
    // frob:ticket 01M4CXV36WX1C2T64J454ECDV7
    #[test]
    fn a_not_applicable_cell_decides_even_when_the_parse_failed() {
        // A not-applicable cell is static: it decides even when the parse failed.
        let failed = ParseStatus::Failed {
            reason: "x".to_owned(),
        };
        let css_failed = parsed(Lang::Css, Fidelity::F2, &failed);
        assert!(matches!(
            resolve(&needs(&[Capability::TestItems]), &css_failed),
            SubjectStatus::NotApplicable(_)
        ));
    }

    #[test]
    fn project_rules_always_examine() {
        let parse = ParseStatus::NotParsed;
        assert_eq!(
            resolve(&Applies::Project, &FileFacts::opaque_text(&parse)),
            SubjectStatus::Examine
        );
    }

    #[test]
    fn symbol_subjects_derive_from_needs() {
        assert!(REACH.symbol_subjects());
        assert!(SYMBOLS.symbol_subjects());
        assert!(!TEXT.symbol_subjects());
        assert!(!MARKDOWN_LINKS.symbol_subjects());
    }
}
