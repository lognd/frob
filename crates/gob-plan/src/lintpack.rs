//! The GRL lint pack's input: a parsed pack exposed as side relations (GRL v2 chapter 05 section 5, slice S16).
//!
//! [`tables`] turns a parsed `.grl` file into `model.grl_rules`, `model.grl_clauses` and `model.grl_examples`, one
//! row per rule, clause and example. Lint rules written in GRL (`packs/std/lint`) read them like any other side
//! relation, so a policy lint over GRL is an ordinary rule. The advisory lints that need the whole tree stay in
//! Rust; only the policy lints move (chapter 05 section 5).

use crate::catalog::side_relation;
use crate::exec::Scalar;
use crate::exec::relations::{SideData, SideError, SideTable};
use crate::grl::ast::{ClauseKind, Example, ExpectKind, File, LangSet, Rule};

/// The side tables of the lint relations for `file`, parsed from `src`.
///
/// # Errors
/// [`SideError`] when a table does not fit the catalog's columns (a defect of this module, not of the input).
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
pub fn tables(src: &str, file: &File) -> Result<SideData, SideError> {
    let mut side = SideData::new();
    fill(&mut side, src, file)?;
    Ok(side)
}

/// Supplies the lint relations of `file` (parsed from `src`) to `side`.
///
/// # Errors
/// [`SideError`] when a table does not fit the catalog's columns.
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
pub fn fill(side: &mut SideData, src: &str, file: &File) -> Result<(), SideError> {
    let mut rules = Vec::new();
    let mut clauses = Vec::new();
    let mut examples = Vec::new();
    for rule in &file.rules {
        let id = rule.id.text.clone();
        rules.push(vec![
            Scalar::Str(id.clone()),
            Scalar::Str(rule.slug.value.clone()),
            Scalar::Str(lang_of(rule)),
            line(src, at(rule.span.range.start())),
            Scalar::Int(count_examples(rule, ExpectKind::Clean)),
            Scalar::Int(count_examples(rule, ExpectKind::Fire)),
            Scalar::Int(
                rule.clauses
                    .iter()
                    .filter(|c| matches!(c.node, ClauseKind::Report(_)))
                    .count()
                    .try_into()
                    .unwrap_or(i64::MAX),
            ),
        ]);
        for c in &rule.clauses {
            clauses.push(vec![
                Scalar::Str(id.clone()),
                Scalar::Str(clause_word(&c.node).to_owned()),
                line(src, at(c.span.range.start())),
                Scalar::Str(slice(src, at(c.span.range.start()), at(c.span.range.end()))),
            ]);
        }
        for e in &rule.examples {
            examples.push(example_row(src, &id, e));
        }
    }
    for (name, rows) in [
        ("model.grl_rules", rules),
        ("model.grl_clauses", clauses),
        ("model.grl_examples", examples),
    ] {
        let cols = side_relation(name)
            .map(crate::catalog::SideRelation::typed_columns)
            .unwrap_or_default();
        side.insert(name, SideTable::new(cols, rows))?;
    }
    Ok(())
}

/// How many of `rule`'s examples expect `kind`.
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn count_examples(rule: &Rule, kind: ExpectKind) -> i64 {
    let n = rule
        .examples
        .iter()
        .filter(|e| e.expect.kind == kind)
        .count();
    i64::try_from(n).unwrap_or(i64::MAX)
}

// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn example_row(src: &str, rule: &str, e: &Example) -> Vec<Scalar> {
    let outcome = match e.expect.kind {
        ExpectKind::Fire => "fire",
        ExpectKind::Clean => "clean",
        ExpectKind::Unresolved => "unresolved",
        ExpectKind::NotApplicable => "notapplicable",
        ExpectKind::KnownGap => "known-gap",
    };
    vec![
        Scalar::Str(rule.to_owned()),
        Scalar::Str(outcome.to_owned()),
        Scalar::Str(e.lang.as_ref().map(|w| w.text.clone()).unwrap_or_default()),
        line(src, at(e.span.range.start())),
    ]
}

// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn lang_of(rule: &Rule) -> String {
    use crate::grl::ast::HeaderKind;
    rule.headers
        .iter()
        .find_map(|h| match &h.node {
            HeaderKind::Lang(LangSet::Any { .. }) => Some("*".to_owned()),
            HeaderKind::Lang(LangSet::Nothing) => Some("-".to_owned()),
            HeaderKind::Lang(LangSet::One(w)) => Some(w.text.clone()),
            HeaderKind::Lang(LangSet::List(ws)) => Some(
                ws.iter()
                    .map(|w| w.text.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            _ => None,
        })
        .unwrap_or_default()
}

// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn clause_word(k: &ClauseKind) -> &'static str {
    match k {
        ClauseKind::Find(_) => "find",
        ClauseKind::For(_) => "for",
        ClauseKind::Where(_) => "where",
        ClauseKind::Forbid(_) => "forbid",
        ClauseKind::Require(_) => "require",
        ClauseKind::Quant { quant, .. } => match quant {
            crate::grl::ast::Quant::Some => "some",
            crate::grl::ast::Quant::No => "no",
        },
        ClauseKind::Def(_) => "def",
        ClauseKind::Report(_) => "report",
        ClauseKind::Note(_) => "note",
        ClauseKind::Fix(_) => "fix",
        ClauseKind::Unresolved(_) => "unresolved",
    }
}

/// The 1-based line of byte `offset` in `src`.
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn line(src: &str, offset: usize) -> Scalar {
    let end = offset.min(src.len());
    let n = src.get(..end).map_or(0, |head| head.matches('\n').count());
    Scalar::Int(i64::try_from(n).unwrap_or(i64::MAX).saturating_add(1))
}

/// `src[start..end]`, or empty when the range is not on character boundaries.
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn slice(src: &str, start: usize, end: usize) -> String {
    src.get(start..end).unwrap_or_default().to_owned()
}

/// A text offset as an index.
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn at(o: gob_text::TextSize) -> usize {
    usize::try_from(u32::from(o)).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::Datum;
    use crate::grl::parse;

    /// The side tables of a GRL source that must parse.
    // frob:ticket 01MAEWKPBX7MNH100VCD7WPN5K
    // frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
    // frob:ticket 01MAF0KRKE9TF89MB3C01RNT7A
    fn side_tables(src: &str) -> SideData {
        tables(src, &parsed_file(src)).expect("tables")
    }

    /// The syntax tree of a GRL source that must parse.
    // frob:ticket 01MAF0KRKE9TF89MB3C01RNT7A
    fn parsed_file(src: &str) -> File {
        let parsed = parse(gob_text::FileInterner::new().intern("p.grl"), src);
        assert!(parsed.is_ok(), "{:?}", parsed.errors);
        parsed.file
    }

    // frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
    // frob:tests crates/gob-plan/src/lintpack.rs::tables
    #[test]
    fn rule_rows_carry_slug_lang_line_and_counts() {
        let src = "rule A001 \"a\" {\n  lang rust\n  find c: comment\n  report c \"m\"\n  explain \"\"\"\n    e\n  \"\"\"\n}\n\nrule B001 \"b\" {\n  lang [rust, python]\n  find c: comment\n  report c \"m\"\n  example fire { diff [\"a\"] }\n  explain \"\"\"\n    e\n  \"\"\"\n}\n";
        let side = side_tables(src);
        let t = side.get("model.grl_rules").expect("rules");
        let known = |v: Scalar| Datum::Known(v);
        assert_eq!(t.cell(0, "lang"), known(Scalar::Str("rust".into())));
        assert_eq!(t.cell(0, "line"), known(Scalar::Int(1)));
        assert_eq!(t.cell(0, "clean_examples"), known(Scalar::Int(0)));
        assert_eq!(t.cell(0, "reports"), known(Scalar::Int(1)));
        assert_eq!(t.cell(1, "lang"), known(Scalar::Str("rust,python".into())));
        assert_eq!(t.cell(1, "line"), known(Scalar::Int(10)));
        assert_eq!(t.cell(1, "fire_examples"), known(Scalar::Int(1)));
        let c = side.get("model.grl_clauses").expect("clauses");
        assert_eq!(c.cell(1, "kind"), known(Scalar::Str("report".into())));
        assert_eq!(c.cell(1, "line"), known(Scalar::Int(4)));
    }
}
