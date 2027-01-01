//! Per-unit field, associated-constant and method-receiver accesses resolved to an owning type (COH005's input).
//!
//! Unproven bases are recorded as unresolved, never guessed.

// frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR

use gob_symbols::{
    AccessOwner, FileSymbols, SymbolGraph, Symref, UnitAccess, UnitAccessKind, extract_file,
};
use gob_walk::{Digest, FileEntry, LanguageHint};

fn extract(path: &str, text: &str) -> FileSymbols {
    let entry = FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    };
    extract_file(&entry, text)
}

const SRC: &str = "\
pub struct Mine { pub a: u32, pub b: u32, pub pair: (u32, u32) }
pub struct Other { pub x: u32, pub y: u32, pub z: u32, pub w: Vec<u32> }
pub struct Third { pub t: u32 }
pub enum Mode { Fast, Slow }
impl Other { pub const LIMIT: u32 = 3; pub fn poke(&self) {} }
pub struct Tup(pub u32, pub u32);
impl Mine {
    pub const CAP: u32 = 9;
    pub fn envy(&mut self, o: &Other, t: &Third) -> u32 {
        self.a = self.b + self.a;
        self.a += 1;
        o.poke();
        Self::CAP + Other::LIMIT + o.x + o.y + o.z + t.t
    }
    pub fn mode(&self) -> Mode { let _m = Mode::Fast; Mode::Slow }
    pub fn tuple(&self, p: &Tup) -> u32 { self.pair.0 + p.0 }
    pub fn lens(&self, o: &Other) -> usize { o.w.len() }
    pub fn shadow(&self, o: &Other) -> u32 {
        let o = unknown_thing();
        o.x
    }
    pub fn untyped(&self, q: &Other) -> u32 {
        let r = make();
        r.x + q.x
    }
}
";

fn graph() -> SymbolGraph {
    SymbolGraph::from_files(vec![extract("c/src/lib.rs", SRC)])
}

fn unit(name: &str) -> Symref {
    Symref::parse(&format!("c/src/lib.rs::Mine.{name}")).expect("symref")
}

fn ty(name: &str) -> AccessOwner {
    AccessOwner::Type(Symref::parse(&format!("c/src/lib.rs::{name}")).expect("symref"))
}

/// (kind, member, owner, own) of the unit's accesses, in source order.
fn facts(g: &SymbolGraph, name: &str) -> Vec<(UnitAccessKind, String, AccessOwner, bool)> {
    g.unit_accesses_of(&unit(name))
        .iter()
        .map(|a: &UnitAccess| (a.kind, a.member.clone(), a.owner.clone(), a.own))
        .collect()
}

fn count(
    g: &SymbolGraph,
    name: &str,
    f: impl Fn(&(UnitAccessKind, String, AccessOwner, bool)) -> bool,
) -> usize {
    facts(g, name).iter().filter(|a| f(a)).count()
}

#[test]
fn a_method_reading_foreign_fields_counts_them_per_unit() {
    let g = graph();
    let all = facts(&g, "envy");
    let of = |o: &AccessOwner| all.iter().filter(|a| &a.2 == o).count();
    // own: self.a (write), self.b, self.a, self.a += (read-write), Self::CAP
    assert_eq!(of(&ty("Mine")), 5, "{all:?}");
    assert!(
        all.iter().filter(|a| a.2 == ty("Mine")).all(|a| a.3),
        "own-type accesses are own"
    );
    // foreign Other: poke receiver, LIMIT, x, y, z
    assert_eq!(of(&ty("Other")), 5, "{all:?}");
    assert_eq!(of(&ty("Third")), 1, "{all:?}");
    assert!(all.iter().filter(|a| a.2 != ty("Mine")).all(|a| !a.3));
}

#[test]
fn reads_writes_and_compound_assignments_are_told_apart() {
    let g = graph();
    let all = facts(&g, "envy");
    let kinds = |member: &str| -> Vec<UnitAccessKind> {
        all.iter().filter(|a| a.1 == member).map(|a| a.0).collect()
    };
    assert_eq!(
        kinds("a"),
        vec![
            UnitAccessKind::FieldWrite,
            UnitAccessKind::FieldRead,
            UnitAccessKind::FieldReadWrite
        ]
    );
    assert_eq!(kinds("x"), vec![UnitAccessKind::FieldRead]);
}

#[test]
fn associated_consts_resolve_and_enum_variants_are_not_accesses() {
    let g = graph();
    let all = facts(&g, "envy");
    assert!(all.contains(&(UnitAccessKind::AssocConst, "CAP".into(), ty("Mine"), true)));
    assert!(all.contains(&(
        UnitAccessKind::AssocConst,
        "LIMIT".into(),
        ty("Other"),
        false
    )));
    assert!(
        facts(&g, "mode")
            .iter()
            .all(|a| a.0 != UnitAccessKind::AssocConst),
        "Mode::Fast is a variant"
    );
}

#[test]
fn tuple_fields_and_method_receivers_resolve() {
    let g = graph();
    let t = facts(&g, "tuple");
    // `self.pair` is an own field read; the `.0` on the tuple value it holds has no declared type owner.
    assert!(
        t.contains(&(UnitAccessKind::FieldRead, "pair".into(), ty("Mine"), true)),
        "{t:?}"
    );
    assert!(
        t.contains(&(
            UnitAccessKind::FieldRead,
            "0".into(),
            AccessOwner::Unresolved,
            false
        )),
        "{t:?}"
    );
    assert!(
        t.contains(&(UnitAccessKind::FieldRead, "0".into(), ty("Tup"), false)),
        "{t:?}"
    );
    let e = facts(&g, "envy");
    assert!(e.contains(&(
        UnitAccessKind::MethodReceiver,
        "poke".into(),
        ty("Other"),
        false
    )));
}

#[test]
fn std_receivers_are_external_not_foreign_types() {
    let g = graph();
    let l = facts(&g, "lens");
    assert!(
        l.contains(&(UnitAccessKind::FieldRead, "w".into(), ty("Other"), false)),
        "{l:?}"
    );
    assert!(
        l.contains(&(
            UnitAccessKind::MethodReceiver,
            "len".into(),
            AccessOwner::External,
            false
        )),
        "{l:?}"
    );
}

#[test]
fn shadowed_and_untyped_bases_are_unresolved() {
    let g = graph();
    let s = facts(&g, "shadow");
    assert_eq!(
        s,
        vec![(
            UnitAccessKind::FieldRead,
            "x".into(),
            AccessOwner::Unresolved,
            false
        )],
        "a shadowing untyped let hides the parameter's type"
    );
    let u = facts(&g, "untyped");
    assert!(
        u.contains(&(UnitAccessKind::FieldRead, "x".into(), ty("Other"), false)),
        "{u:?}"
    );
    assert_eq!(
        count(&g, "untyped", |a| a.2 == AccessOwner::Unresolved),
        1,
        "{u:?}"
    );
}

#[test]
fn accesses_are_ordered_and_stable() {
    let a = graph();
    let b = SymbolGraph::from_files(vec![extract("c/src/lib.rs", SRC)]);
    assert_eq!(a.unit_accesses(), b.unit_accesses());
    let units: Vec<&Symref> = a.unit_accesses().iter().map(|x| &x.unit).collect();
    assert!(units.windows(2).all(|w| w[0] <= w[1]));
}

// frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR
// frob:tests crates/gob-symbols/src/graph/accesses.rs::UnitAccess.owner_module
#[test]
fn the_owner_module_is_the_declaring_file_of_a_resolved_type_only() {
    let g = graph();
    let mods: Vec<Option<&str>> = g
        .unit_accesses_of(&unit("shadow"))
        .iter()
        .map(UnitAccess::owner_module)
        .collect();
    assert_eq!(mods, vec![None], "an unresolved base has no module");
    let of_other: Vec<Option<&str>> = g
        .unit_accesses_of(&unit("lens"))
        .iter()
        .filter(|a| a.owner != AccessOwner::External)
        .map(UnitAccess::owner_module)
        .collect();
    assert_eq!(of_other, vec![Some("c/src/lib.rs")]);
}
