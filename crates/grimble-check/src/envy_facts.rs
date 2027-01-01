//! The facts COH005 judges, read from the per-unit accesses of the symbol graph (the decision lives in `grimble-arch`).
//!
//! This step drops what the rule never judges: test code, units marked `frob:shell`, `frob:trusted` or
//! `frob:dispatcher`, and methods of impls of traits declared outside the repository. Each remaining unit keeps its
//! own, foreign, unresolved and external access counts.

// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV

use std::collections::{BTreeSet, HashMap};

use gob_symbols::{AccessOwner, SymbolGraph, SymbolKind, SymbolRecord, UnitAccess};
use grimble_arch::{EnvyFacts, EnvyUnit, ForeignAccess};

/// The markers above a unit that exempt it.
const EXEMPT: [&str; 3] = ["frob:shell", "frob:trusted", "frob:dispatcher"];

/// The simple names of the traits declared in the repository.
fn local_traits(graph: &SymbolGraph) -> BTreeSet<String> {
    graph
        .records()
        .filter(|r| r.kind == SymbolKind::Trait)
        .filter_map(|r| r.symref.name().map(str::to_owned))
        .collect()
}

/// The trait of an impl as its bare name (`std::fmt::Display`, `From<X>` become `Display`, `From`).
fn trait_name(text: &str) -> &str {
    let bare = text.split('<').next().unwrap_or(text);
    bare.rsplit("::").next().unwrap_or(bare)
}

/// True when the comment and attribute lines right above byte `start` of `text` carry an exempting marker.
fn marked_exempt(text: &str, start: usize) -> bool {
    let head = text.get(..start).unwrap_or("");
    head.lines()
        .rev()
        .skip(usize::from(!head.ends_with('\n')))
        .map(str::trim)
        .take_while(|l| l.starts_with("//") || l.starts_with("#["))
        .any(|l| l.starts_with("//") && EXEMPT.iter().any(|m| l.contains(m)))
}

/// True when `rec` is a unit COH005 never judges.
fn excluded(
    rec: &SymbolRecord,
    traits: &BTreeSet<String>,
    read: &dyn Fn(&str) -> Option<String>,
    texts: &mut HashMap<String, Option<String>>,
) -> bool {
    if !matches!(rec.kind, SymbolKind::Function | SymbolKind::Method)
        || rec.test
        || grimble_bind::eval::is_test_unit(&rec.symref.to_string())
    {
        return true;
    }
    if rec
        .implements
        .as_deref()
        .is_some_and(|t| !traits.contains(trait_name(t)))
    {
        return true;
    }
    let text = texts
        .entry(rec.symref.path().to_owned())
        .or_insert_with(|| read(rec.symref.path()));
    text.as_deref()
        .is_some_and(|t| marked_exempt(t, offset(rec.span.start())))
}

// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV
/// A byte offset as `usize`.
fn offset(at: gob_text::TextSize) -> usize {
    usize::try_from(u32::from(at)).unwrap_or(usize::MAX)
}

/// Fold one unit's accesses into counts.
fn tally(rec: &SymbolRecord, accesses: &[UnitAccess]) -> EnvyUnit {
    let mut unit = EnvyUnit {
        name: rec.symref.to_string(),
        file: rec.symref.path().to_owned(),
        range: (offset(rec.span.start()), offset(rec.span.end())),
        own: 0,
        foreign: Vec::new(),
        unresolved: 0,
        external: 0,
    };
    for a in accesses {
        match &a.owner {
            AccessOwner::Unresolved => unit.unresolved += 1,
            AccessOwner::External => unit.external += 1,
            AccessOwner::Type(_) if a.own => unit.own += 1,
            AccessOwner::Type(t) => unit.foreign.push(ForeignAccess {
                module: t.path().to_owned(),
                member: a.member.clone(),
            }),
        }
    }
    unit
}

/// The COH005 facts of the walk: one row per judged unit with at least one resolved access.
// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV
pub fn envy_facts(graph: &SymbolGraph, read: &dyn Fn(&str) -> Option<String>) -> EnvyFacts {
    let traits = local_traits(graph);
    let mut texts = HashMap::new();
    let all = graph.unit_accesses();
    let mut units = Vec::new();
    let mut at = 0;
    while at < all.len() {
        let end = at
            + all[at..]
                .iter()
                .take_while(|a| a.unit == all[at].unit)
                .count();
        if let Some(rec) = graph.get(&all[at].unit)
            && !excluded(rec, &traits, read, &mut texts)
        {
            let unit = tally(rec, &all[at..end]);
            if unit.own + unit.foreign.len() > 0 {
                units.push(unit);
            }
        }
        at = end;
    }
    EnvyFacts { units }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble-check/src/envy_facts.rs::marked_exempt
    #[test]
    fn a_marker_above_the_unit_exempts_it() {
        let text = "fn a() {}\n\n// frob:shell\n#[inline]\nfn b() {}\n";
        assert!(marked_exempt(text, text.find("fn b").unwrap()));
        assert!(!marked_exempt(text, text.find("fn a").unwrap()));
        let plain = "// frob:ticket X\nfn c() {}\n";
        assert!(!marked_exempt(plain, plain.find("fn c").unwrap()));
    }

    // frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV
    // frob:tests crates/grimble-check/src/envy_facts.rs::envy_facts
    #[test]
    fn a_unit_keeps_its_own_and_foreign_counts_and_an_exempt_unit_is_dropped() {
        use gob_symbols::extract_file;
        use gob_walk::{Digest, FileEntry, LanguageHint};
        let path = "c/src/lib.rs";
        let text = "pub struct A { pub x: u32 }\npub struct B { pub p: u32, pub q: u32 }\nimpl A {\n    pub fn envy(&self, b: &B) -> u32 { self.x + b.p + b.q }\n    // frob:shell\n    pub fn shell(&self, b: &B) -> u32 { b.p + b.q }\n}\n";
        let entry = FileEntry {
            path: path.to_owned(),
            size: text.len() as u64,
            digest: Digest::of(text.as_bytes()),
            language: LanguageHint::from_path(path),
        };
        let graph = SymbolGraph::from_files(vec![extract_file(&entry, text)]);
        let read = |p: &str| (p == path).then(|| text.to_owned());
        let facts = envy_facts(&graph, &read);
        assert_eq!(facts.units.len(), 1, "{:?}", facts.units);
        let unit = &facts.units[0];
        assert_eq!((unit.own, unit.foreign.len()), (1, 2), "{unit:?}");
        assert!(unit.name.ends_with("envy"), "{}", unit.name);
    }

    // frob:tests crates/grimble-check/src/envy_facts.rs::trait_name
    #[test]
    fn a_trait_is_named_without_path_or_generics() {
        assert_eq!(trait_name("std::fmt::Display"), "Display");
        assert_eq!(trait_name("From<Foo>"), "From");
    }
}
