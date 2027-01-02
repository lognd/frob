//! Model-file unit aliases: `unit rps = req/s;`, `unit krps = 1000[req/s];` (units rank 7).
//!
//! An alias names a unit expression with an optional exact scale. It adds no dimension: the
//! row it makes has the dimension of its right side. Aliases may name earlier or later aliases;
//! the table is built to a fixpoint, so what is left is a cycle (rule UNIT008).

// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q

use std::collections::BTreeSet;

use crate::ast::{Item, UnitAlias};
use crate::quantity_check::unknown_message;
use crate::span::Span;
use crate::units::{Rational, Resolved, UnitTable};

/// One alias with the file it was written in.
#[derive(Clone, Copy)]
pub struct Decl<'a> {
    /// Index of the file in its root.
    pub file: usize,
    /// The alias.
    pub alias: &'a UnitAlias,
}

/// A finding about an alias, for the checker to raise.
#[derive(Debug, PartialEq, Eq)]
pub struct Issue {
    /// Index of the file in its root.
    pub file: usize,
    /// The alias item.
    pub span: Span,
    /// The rule: `UNIT008`, or `UNIT001` / `UNIT004` for a right side the table cannot read.
    pub rule: &'static str,
    /// The message.
    pub message: String,
    /// The alias name, for the anchor.
    pub name: String,
}

/// The aliases of `items`, in source order.
// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
// frob:ticket 01MAN76VDAR02EM75NCR67PVHD
pub fn collect<'a>(file: usize, items: &'a [Item], out: &mut Vec<Decl<'a>>) {
    for item in items {
        if let Item::Unit(alias) = item {
            out.push(Decl { file, alias });
        }
    }
}

/// The symbols a unit expression names: its runs of letters and `%`.
// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
fn symbols(unit: &str) -> Vec<&str> {
    unit.split(|c: char| !(c.is_ascii_alphabetic() || c == '%'))
        .filter(|s| !s.is_empty())
        .collect()
}

/// The resolved value of an alias against `table`, or the issue that stops it.
// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
fn resolve_alias(table: &UnitTable, d: &Decl<'_>) -> Result<(Resolved, Option<String>), Issue> {
    let a = d.alias;
    let issue = |rule, message: String| Issue {
        file: d.file,
        span: a.span,
        rule,
        message,
        name: a.name.text.clone(),
    };
    let r = table.resolve(&a.unit).map_err(|e| {
        let q = crate::ast::Quantity {
            number: String::new(),
            unit: a.unit.clone(),
            span: a.span,
        };
        issue(
            crate::quantity_check::unknown_rule(&e),
            unknown_message(&q, &e),
        )
    })?;
    let kind = table.unit_kind(&a.unit).map(str::to_owned);
    let Some(n) = &a.number else {
        return Ok((r, kind));
    };
    let overflow = || {
        issue(
            "UNIT004",
            format!(
                "`unit {} = {}` does not fit exact arithmetic",
                a.name.text,
                crate::unit_expr::glue(n, &a.unit)
            ),
        )
    };
    let num = Rational::parse_decimal(n).ok_or_else(overflow)?;
    if num.is_zero() {
        let msg = format!(
            "`unit {} = {n} ...` scales by zero; an alias scale is positive",
            a.name.text
        );
        return Err(issue("UNIT008", msg));
    }
    let scale = r.scale.checked_mul(num).ok_or_else(overflow)?;
    Ok((Resolved { dim: r.dim, scale }, kind))
}

/// The issue for a name that is already a table symbol or an earlier alias.
// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
fn clash(base: &UnitTable, seen: &BTreeSet<&str>, d: &Decl<'_>) -> Option<Issue> {
    let name = d.alias.name.text.as_str();
    let message = if base.lookup(name).is_ok() {
        format!(
            "unit alias `{name}` collides with the table symbol `{name}`. Pick another name; an alias never shadows a table unit or a prefixed one such as `ms` or `KiB`"
        )
    } else if seen.contains(name) {
        format!("unit alias `{name}` is declared twice. Keep one `unit {name} = ...;`")
    } else {
        return None;
    };
    Some(Issue {
        file: d.file,
        span: d.alias.span,
        rule: "UNIT008",
        message,
        name: name.to_owned(),
    })
}

/// The cycle issue for an alias whose right side never resolves.
// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
fn cycle(d: &Decl<'_>, stuck: &[String]) -> Issue {
    Issue {
        file: d.file,
        span: d.alias.span,
        rule: "UNIT008",
        message: format!(
            "unit alias `{}` is part of, or depends on, a cycle among aliases ({}); an alias must end in table symbols",
            d.alias.name.text,
            stuck.join(", ")
        ),
        name: d.alias.name.text.clone(),
    }
}

/// One pass: add every pending alias whose right side no longer names a pending alias.
// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
// frob:ticket 01MAEQRTMVZBA0SGTKEWMGWXXS
fn pass<'a>(
    table: &mut UnitTable,
    pending: &[Decl<'a>],
    issues: &mut Vec<Issue>,
) -> (Vec<Decl<'a>>, bool) {
    let names: BTreeSet<&str> = pending.iter().map(|d| d.alias.name.text.as_str()).collect();
    let (ready, blocked): (Vec<_>, Vec<_>) = pending
        .iter()
        .partition(|d| !symbols(&d.alias.unit).iter().any(|s| names.contains(s)));
    let progress = !ready.is_empty();
    for d in ready {
        match resolve_alias(table, d) {
            Ok((r, kind)) => {
                if let Err(e) = table.add_alias(&d.alias.name.text, r, kind) {
                    // `clash` rejects a taken name first; an error here is still reported, not dropped
                    issues.push(Issue {
                        file: d.file,
                        span: d.alias.span,
                        rule: "UNIT008",
                        message: format!("unit alias `{}` was not added: {e}", d.alias.name.text),
                        name: d.alias.name.text.clone(),
                    });
                }
            }
            Err(i) => issues.push(i),
        }
    }
    (blocked.into_iter().copied().collect(), progress)
}

/// The table with every alias added, and the issues found. A clashing alias is skipped, so one
/// bad alias does not hide the rest.
// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
pub fn extend(base: &UnitTable, decls: &[Decl<'_>]) -> (UnitTable, Vec<Issue>) {
    let mut table = base.clone();
    let mut issues = Vec::new();
    let mut seen = BTreeSet::new();
    let mut pending = Vec::new();
    for d in decls {
        if let Some(i) = clash(base, &seen, d) {
            issues.push(i);
        } else {
            seen.insert(d.alias.name.text.as_str());
            pending.push(*d);
        }
    }
    loop {
        let (rest, progress) = pass(&mut table, &pending, &mut issues);
        pending = rest;
        if pending.is_empty() || !progress {
            break;
        }
    }
    let stuck: Vec<String> = pending
        .iter()
        .map(|d| format!("`{}`", d.alias.name.text))
        .collect();
    issues.extend(pending.iter().map(|d| cycle(d, &stuck)));
    (table, issues)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Ident;
    use crate::units::builtin;

    fn alias(name: &str, number: Option<&str>, unit: &str) -> UnitAlias {
        UnitAlias {
            id: 1,
            name: Ident {
                text: name.into(),
                raw: false,
                span: Span::default(),
            },
            number: number.map(str::to_owned),
            unit: unit.into(),
            span: Span::default(),
        }
    }

    fn build(items: &[UnitAlias]) -> (UnitTable, Vec<Issue>) {
        let decls: Vec<Decl<'_>> = items.iter().map(|alias| Decl { file: 0, alias }).collect();
        extend(builtin(), &decls)
    }

    fn rules(issues: &[Issue]) -> Vec<&'static str> {
        issues.iter().map(|i| i.rule).collect()
    }

    // frob:tests crates/grimble-model/src/unit_alias.rs::extend
    #[test]
    fn a_plain_and_a_scaled_alias_resolve_exactly() {
        let (t, issues) = build(&[
            alias("rps", None, "req/s"),
            alias("krps", Some("1000"), "req/s"),
            alias("sprint", Some("14"), "d"),
        ]);
        assert!(issues.is_empty(), "{issues:?}");
        let rps = t.resolve("rps").unwrap();
        let krps = t.resolve("krps").unwrap();
        assert_eq!(rps.dim, t.resolve("req/s").unwrap().dim);
        assert_eq!(
            krps.scale,
            rps.scale
                .checked_mul(Rational::new(1000, 1).unwrap())
                .unwrap()
        );
        let sprint = t.resolve("sprint").unwrap();
        assert_eq!(sprint.scale, Rational::new(14 * 86_400, 1).unwrap());
        assert_eq!(t.unit_kind("sprint"), t.unit_kind("d"));
        assert!(
            builtin().resolve("rps").is_err(),
            "the built-in table is unchanged"
        );
    }

    // frob:tests crates/grimble-model/src/unit_alias.rs::extend
    #[test]
    fn a_decimal_scale_and_a_chain_in_any_order_resolve() {
        let (t, issues) = build(&[
            alias("fortnight", Some("2"), "week"),
            alias("week", Some("7"), "d"),
            alias("tiny", Some("0.5"), "ms"),
        ]);
        assert!(issues.is_empty(), "{issues:?}");
        assert_eq!(
            t.resolve("fortnight").unwrap().scale,
            Rational::new(14 * 86_400, 1).unwrap()
        );
        assert_eq!(
            t.resolve("tiny").unwrap().scale,
            Rational::new(1, 2000).unwrap()
        );
    }

    // frob:tests crates/grimble-model/src/unit_alias.rs::extend
    #[test]
    fn a_table_symbol_a_prefixed_one_and_a_repeat_collide() {
        let (t, issues) = build(&[
            alias("s", Some("14"), "d"),
            alias("KiB", None, "B"),
            alias("ms", None, "s"),
            alias("rps", None, "req/s"),
            alias("rps", None, "op/s"),
        ]);
        assert_eq!(rules(&issues), ["UNIT008"; 4]);
        assert!(issues[0].message.contains("collides with the table symbol"));
        assert!(issues[3].message.contains("declared twice"));
        assert_eq!(
            t.resolve("rps").unwrap().dim,
            builtin().resolve("req/s").unwrap().dim
        );
        assert_eq!(t.resolve("s").unwrap().scale, Rational::ONE);
    }

    // frob:tests crates/grimble-model/src/unit_alias.rs::extend
    #[test]
    fn a_cycle_names_every_member_and_leaves_the_rest_alone() {
        let (t, issues) = build(&[
            alias("ca", None, "cb"),
            alias("cb", None, "ca"),
            alias("me", None, "me"),
            alias("ok", None, "s"),
        ]);
        assert_eq!(rules(&issues), ["UNIT008"; 3]);
        assert!(
            issues[0].message.contains("`ca`, `cb`, `me`"),
            "{}",
            issues[0].message
        );
        assert!(t.resolve("ok").is_ok());
        assert!(t.resolve("ca").is_err());
    }

    // frob:tests crates/grimble-model/src/unit_alias.rs::extend
    #[test]
    fn an_unreadable_right_side_a_zero_scale_and_an_overflow_are_refused() {
        let big = "9".repeat(39);
        let (t, issues) = build(&[
            alias("odd", Some("3"), "frob"),
            alias("zero", Some("0"), "d"),
            alias("huge", Some(&big), "d"),
            alias("dep", None, "odd"),
        ]);
        assert_eq!(rules(&issues), ["UNIT001", "UNIT008", "UNIT004", "UNIT001"]);
        assert!(t.resolve("odd").is_err() && t.resolve("zero").is_err());
    }

    // frob:tests crates/grimble-model/src/unit_alias.rs::collect
    #[test]
    fn collect_finds_every_alias_in_source_order() {
        let parsed = crate::parse::parse_file(
            "m.grmb",
            b"grimble = \"2\";\nmodule m;\nunit rps = req/s;\nunit sprint = 14d;\n",
        );
        let mut out = Vec::new();
        collect(0, &parsed.items, &mut out);
        let names: Vec<&str> = out.iter().map(|d| d.alias.name.text.as_str()).collect();
        assert_eq!(names, ["rps", "sprint"]);
        assert_eq!(out[1].alias.number.as_deref(), Some("14"));
        assert_eq!(out[0].alias.number, None);
        assert_eq!(out[0].alias.written(), "unit rps = req/s;");
    }
}
