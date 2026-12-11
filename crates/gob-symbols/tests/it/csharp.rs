//! The C# adapter end to end: a small Unity-shaped repo folded and linked into the graph.

use std::path::{Path, PathBuf};

use gob_symbols::{
    Adapter, CSharpAdapter, EdgeKind, Fidelity, FileSymbols, ParseStatus, SymbolGraph, SymbolKind,
    Symref, UseKind, Visibility, adapter_for_path, extract_file,
};
use gob_walk::{Digest, FileEntry, LanguageHint};

fn repo_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/csharp/repo")
}

fn entry(path: &str, text: &str) -> FileEntry {
    FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    }
}

/// Every fixture file extracted under its repo-relative path.
fn files() -> Vec<FileSymbols> {
    let mut out = Vec::new();
    let mut stack = vec![repo_dir()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).expect("read_dir").flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let rel =
                gob_path::Shown::with_home(p.strip_prefix(repo_dir()).expect("under repo"), None)
                    .to_string()
                    .replace('\\', "/");
            let text = std::fs::read_to_string(&p).expect("read");
            out.push(extract_file(&entry(&rel, &text), &text));
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

fn graph() -> SymbolGraph {
    SymbolGraph::from_files(files())
}

fn sym(s: &str) -> Symref {
    Symref::parse(s).expect("symref")
}

fn extract(path: &str, text: &str) -> FileSymbols {
    extract_file(&entry(path, text), text)
}

fn file<'a>(fs: &'a [FileSymbols], path: &str) -> &'a FileSymbols {
    fs.iter().find(|f| f.path == path).expect("fixture file")
}

const KINDS: &str = "Assets/Scripts/Kinds.cs";
const SHIP: &str = "Assets/Scripts/ShipController.cs";
const EDITOR: &str = "Assets/Editor/HudPrefabBuilder.cs";
const GAPS: &str = "Assets/Scripts/Gaps.cs";

#[test]
// frob:tests crates/gob-symbols/src/fold.rs::fold_adapter_tree
fn namespaces_types_and_members_are_units_with_kinds() {
    let fs = files();
    let got: Vec<(String, SymbolKind)> = file(&fs, KINDS)
        .symbols
        .iter()
        .map(|s| {
            (
                s.symref.to_string().replace(&format!("{KINDS}::"), ""),
                s.kind,
            )
        })
        .collect();
    let want: Vec<(&str, SymbolKind)> = vec![
        ("Hullbreach", SymbolKind::Namespace),
        ("Hullbreach.Core", SymbolKind::Namespace),
        ("Hullbreach.Core.BlockKey", SymbolKind::Record),
        ("Hullbreach.Core.IShip", SymbolKind::Interface),
        ("Hullbreach.Core.IShip.Hull", SymbolKind::Property),
        ("Hullbreach.Core.IShip.Repair", SymbolKind::Method),
        ("Hullbreach.Core.BlockType", SymbolKind::Enum),
        ("Hullbreach.Core.BlockType.Core", SymbolKind::Variant),
        ("Hullbreach.Core.BlockType.Hull", SymbolKind::Variant),
        ("Hullbreach.Core.BlockType.Debug", SymbolKind::Variant),
        ("Hullbreach.Core.Hit", SymbolKind::Delegate),
        ("Hullbreach.Core.Grid", SymbolKind::Class),
        ("Hullbreach.Core.Grid.Size", SymbolKind::Const),
        ("Hullbreach.Core.Grid.this", SymbolKind::Indexer),
        ("Hullbreach.Core.Grid.operator+", SymbolKind::Operator),
        (
            "Hullbreach.Core.Grid.operator-implicit[int]",
            SymbolKind::Operator,
        ),
        ("Hullbreach.Core.Grid.~Grid", SymbolKind::Method),
        ("Hullbreach.Core.Grid.$cctor", SymbolKind::Constructor),
        ("Hullbreach.Core.Grid.Grid", SymbolKind::Constructor),
        ("Hullbreach.Core.Grid.Dispose", SymbolKind::Method),
        ("Hullbreach.Core.Grid.Total", SymbolKind::Method),
        ("Hullbreach.Core.Grid.Total.Sum", SymbolKind::Function),
    ];
    let want: Vec<(String, SymbolKind)> =
        want.into_iter().map(|(n, k)| (n.to_owned(), k)).collect();
    assert_eq!(got, want);
    assert!(file(&fs, KINDS).parse_status.is_complete());
}

#[test]
// frob:tests crates/gob-symbols/src/fold.rs::fold_adapter_tree
fn fields_events_and_properties_carry_visibility_and_declarators() {
    let fs = files();
    let ship = file(&fs, SHIP);
    assert_eq!(
        ship_unit(ship, "AuthoredBlock.typeId").kind,
        SymbolKind::Field
    );
    assert_eq!(
        ship_unit(ship, "AuthoredBlock.modifiers").kind,
        SymbolKind::Field
    );
    assert_eq!(
        ship_unit(ship, "ShipController.body").visibility,
        Visibility::Private
    );
    assert_eq!(
        ship_unit(ship, "ShipController.Lives").kind,
        SymbolKind::Property
    );
    assert_eq!(
        ship_unit(ship, "ShipController.Destroyed").kind,
        SymbolKind::Event
    );
    assert_eq!(
        ship_unit(ship, "ShipController.Awake").visibility,
        Visibility::Private
    );
    assert_eq!(
        ship_unit(ship, "ShipController.Thrust").visibility,
        Visibility::Public
    );
    assert_eq!(
        ship_unit(ship, "ShipController.Thrust.Scale").kind,
        SymbolKind::Function
    );
    assert_eq!(
        ship_unit(ship, "ShipController")
            .parent
            .as_ref()
            .map(ToString::to_string),
        Some(format!("{SHIP}::Hullbreach.Game"))
    );
}

#[test]
// frob:tests crates/gob-symbols/src/model.rs::merge_partials
fn a_partial_class_over_two_files_is_one_unit_with_two_spans() {
    let g = graph();
    let kept = sym("Assets/Scripts/Ship.Part1.cs::Hullbreach.Game.Ship");
    let dropped = sym("Assets/Scripts/Ship.Part2.cs::Hullbreach.Game.Ship");
    assert!(g.get(&kept).is_some());
    assert!(
        g.get(&dropped).is_none(),
        "the later part is not a unit of its own"
    );
    let facts = &g.extras(&kept).expect("extras").facts;
    let spans: Vec<&str> = facts.spans.iter().map(|s| s.path.as_str()).collect();
    assert_eq!(
        spans,
        [
            "Assets/Scripts/Ship.Part1.cs",
            "Assets/Scripts/Ship.Part2.cs"
        ]
    );
    assert_eq!(facts.bases, ["IShip", "Component"]);
    let attrs: Vec<&str> = facts.attributes.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(attrs, ["Serializable", "Obsolete"]);
    // The member declared in the second file hangs under the merged unit.
    let damage = g
        .get(&sym(
            "Assets/Scripts/Ship.Part2.cs::Hullbreach.Game.Ship.Damage",
        ))
        .expect("member of part two");
    assert_eq!(damage.parent.as_ref(), Some(&kept));
    assert!(
        g.reach(&kept, EdgeKind::Contains)
            .iter()
            .any(|s| s.to_string().ends_with("Ship.Damage"))
    );
    assert!(
        g.reach(&kept, EdgeKind::Contains)
            .iter()
            .any(|s| s.to_string().ends_with("Ship.Repair"))
    );
}

#[test]
// frob:tests crates/gob-symbols/src/model.rs::merge_partials
fn a_change_in_any_part_changes_the_merged_digest() {
    let part1 =
        std::fs::read_to_string(repo_dir().join("Assets/Scripts/Ship.Part1.cs")).expect("read");
    let part2 =
        std::fs::read_to_string(repo_dir().join("Assets/Scripts/Ship.Part2.cs")).expect("read");
    let digest = |p2: &str| {
        let g = SymbolGraph::from_files(vec![
            extract("a/Ship.Part1.cs", &part1),
            extract("a/Ship.Part2.cs", p2),
        ]);
        g.get(&sym("a/Ship.Part1.cs::Hullbreach.Game.Ship"))
            .expect("merged")
            .digests
            .body
    };
    let base = digest(&part2);
    assert_eq!(base, digest(&part2), "stable");
    assert_ne!(
        base,
        digest(&part2.replace("Hull -= amount;", "Hull -= amount * 2;"))
    );
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.attributes
fn attributes_keep_names_arguments_and_targets() {
    let fs = files();
    let attrs = |path: &str, tail: &str| {
        let f = file(&fs, path);
        let i = f
            .symbols
            .iter()
            .position(|s| s.symref.to_string().ends_with(tail))
            .unwrap_or_else(|| panic!("no unit {tail}"));
        f.extras[i]
            .facts
            .attributes
            .iter()
            .map(|a| (a.name.clone(), a.args.clone(), a.target.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        attrs(EDITOR, "RebuildDefaultHudPrefabsMenuItem"),
        [(
            "MenuItem".to_owned(),
            "\"Hullbreach/UI/Rebuild default HUD prefabs\"".to_owned(),
            None
        )]
    );
    let field = attrs(SHIP, "ShipController.thrustPerBlock");
    assert_eq!(
        field.iter().map(|a| a.0.as_str()).collect::<Vec<_>>(),
        ["Header", "Tooltip", "SerializeField"]
    );
    assert_eq!(field[0].1, "\"Tuning\"");
    assert_eq!(
        attrs(SHIP, "ShipController.Lives"),
        [(
            "SerializeField".to_owned(),
            String::new(),
            Some("field".to_owned())
        )]
    );
    assert_eq!(
        attrs(
            "Assets/Tests/UndoStackTests.cs",
            "UndoStackTests.Undo_TenDeep_RestoresExactBlocks"
        ),
        [("Test".to_owned(), String::new(), None)]
    );
    assert_eq!(
        attrs(SHIP, "Hullbreach.Game.ShipController")[1],
        (
            "RequireComponent".to_owned(),
            "typeof(Rigidbody2D)".to_owned(),
            None
        )
    );
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.make_unit
fn an_attribute_change_changes_only_the_attr_and_sig_digests() {
    let a = extract("A.cs", "class C { [Obsolete] void M() { } }");
    let b = extract("A.cs", "class C { [Obsolete(\"x\")] void M() { } }");
    let (ma, mb) = (&a.symbols[1], &b.symbols[1]);
    assert_ne!(ma.digests.attr, mb.digests.attr);
    assert_ne!(ma.digests.sig, mb.digests.sig);
    assert_eq!(ma.digests.body, mb.digests.body);
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.conditional
fn both_branches_of_an_if_yield_units_and_carry_their_condition() {
    let fs = files();
    let f = file(&fs, EDITOR);
    assert_eq!(
        conditions_of(f, "Editor.HudPrefabBuilder"),
        ["UNITY_EDITOR"]
    );
    assert_eq!(conditions_of(f, "HudPrefabBuilder.Run"), ["UNITY_EDITOR"]);
    assert_eq!(
        conditions_of(f, "Editor.HudPrefabBuilder[dup2]"),
        ["!(UNITY_EDITOR)"]
    );
    assert_eq!(
        conditions_of(f, "HudPrefabBuilder.Build[dup2]"),
        ["!(UNITY_EDITOR)"]
    );
    // A conditional member list keeps its units: the enum member under `#if` is still there.
    let kinds = file(&fs, KINDS);
    let i = kinds
        .symbols
        .iter()
        .position(|s| s.symref.to_string().ends_with("BlockType.Debug"))
        .expect("conditional variant");
    assert_eq!(kinds.extras[i].facts.conditions, ["UNITY_EDITOR"]);
    assert!(f.parse_status.is_complete());
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.conditional
fn elif_and_else_branches_negate_the_earlier_conditions() {
    let f = extract(
        "A.cs",
        "class C {\n#if A\n void One() {}\n#elif B\n void Two() {}\n#else\n void Three() {}\n#endif\n}\n",
    );
    let conds: Vec<(String, Vec<String>)> = f
        .symbols
        .iter()
        .zip(&f.extras)
        .map(|(s, e)| (s.symref.to_string(), e.facts.conditions.clone()))
        .collect();
    assert_eq!(conds[1], ("A.cs::C.One".to_owned(), vec!["A".to_owned()]));
    assert_eq!(
        conds[2],
        (
            "A.cs::C.Two".to_owned(),
            vec!["!(A)".to_owned(), "B".to_owned()]
        )
    );
    assert_eq!(
        conds[3],
        (
            "A.cs::C.Three".to_owned(),
            vec!["!(A)".to_owned(), "!(B)".to_owned()]
        )
    );
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.tr
// frob:ticket 01M5F1GHZYYC90BNTF9TGMC3A2
fn a_conditional_inside_a_member_body_folds_whole_with_no_hole() {
    let f = extract(
        "A.cs",
        "class C {\n int Pick() {\n#if A\n return 1;\n#elif B\n return 2;\n#else\n return 3;\n#endif\n }\n}\n",
    );
    assert!(matches!(f.parse_status, ParseStatus::Complete));
    assert!(f.extras.iter().all(|e| e.unknown.is_empty()));
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.members
fn top_level_statements_are_unmodelled_and_the_gate_reads_partial() {
    let g = graph();
    let info = g.file_info(GAPS).expect("file info");
    assert!(!info.parse_status.is_complete());
    assert_eq!(info.fidelity, Fidelity::F1);
    assert!(matches!(
        info.parse_status,
        ParseStatus::Partial { holes: 1 }
    ));
    let clean = g.file_info(SHIP).expect("file info");
    assert!(clean.parse_status.is_complete());
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.hole
fn a_syntax_error_is_a_hole_never_a_clean_file() {
    let f = extract("A.cs", "class C { void M( { } }\nclass D { }\n");
    assert!(matches!(f.parse_status, ParseStatus::Partial { .. }));
    assert!(f.symbols.iter().any(|s| s.symref.to_string() == "A.cs::D"));
}

#[test]
// frob:tests crates/gob-symbols/src/fold.rs::fold_adapter_tree
fn comments_and_layout_never_change_digests() {
    let a = extract("A.cs", "class C {\n  void M() { var x = 1; }\n}\n");
    let b = extract(
        "A.cs",
        "class C {\n  // note\n  void M()\n  {\n    var   x = 1; // trailing\n  }\n}\n",
    );
    let c = extract("A.cs", "class C { void M() { var x = 2; } }");
    assert_eq!(a.symbols[1].digests.body, b.symbols[1].digests.body);
    assert_eq!(a.symbols[1].digests.sig, b.symbols[1].digests.sig);
    assert_ne!(a.symbols[1].digests.body, c.symbols[1].digests.body);
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.namespace_chain
fn block_namespaces_nest_and_siblings_share_no_parent() {
    let f = extract(
        "A.cs",
        "namespace A.B { class X {} }\nnamespace C { class Y {} }\n",
    );
    let names: Vec<String> = f.symbols.iter().map(|s| s.symref.to_string()).collect();
    assert_eq!(
        names,
        [
            "A.cs::A",
            "A.cs::A.B",
            "A.cs::A.B.X",
            "A.cs::C",
            "A.cs::C.Y"
        ]
    );
    assert_eq!(
        f.symbols[2]
            .parent
            .as_ref()
            .map(ToString::to_string)
            .as_deref(),
        Some("A.cs::A.B")
    );
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.type_unit
fn base_types_are_facts_on_the_type_unit() {
    let f = extract(
        "A.cs",
        "class C<T> : Base, IFoo<int> where T : class { }\nrecord R(int X) : Base(X);\n",
    );
    assert_eq!(f.extras[0].facts.bases, ["Base", "IFoo<int>"]);
    assert_eq!(f.extras[1].facts.bases, ["Base"]);
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::visibility_of
fn accessibility_follows_keywords_and_container_defaults() {
    let f = extract(
        "A.cs",
        "class A { int a; public int b; protected int c; internal int d; private protected int e; }\ninterface I { void M(); }\npublic class P { }\n",
    );
    let v: Vec<(String, Visibility)> = f
        .symbols
        .iter()
        .map(|s| (s.symref.to_string().replace("A.cs::", ""), s.visibility))
        .collect();
    assert_eq!(v[0], ("A".to_owned(), Visibility::Crate));
    assert_eq!(v[1].1, Visibility::Private);
    assert_eq!(v[2].1, Visibility::Public);
    assert_eq!(v[3].1, Visibility::Public);
    assert_eq!(v[4].1, Visibility::Crate);
    assert_eq!(v[5].1, Visibility::Crate);
    assert_eq!(v[6], ("I".to_owned(), Visibility::Crate));
    assert_eq!(v[7].1, Visibility::Public);
    assert_eq!(v[8].1, Visibility::Public);
}

#[test]
// frob:tests crates/gob-symbols/src/registry.rs::adapter_for_path
fn cs_files_are_claimed_by_the_csharp_adapter() {
    let a = adapter_for_path("Assets/Scripts/Player.CS").expect("adapter");
    assert_eq!(a.language(), "csharp");
    assert_eq!(a.fidelity(), Fidelity::F1);
    assert_eq!(CSharpAdapter.language(), "csharp");
    assert!(gob_symbols::is_csharp_path("x/Y.cs"));
    assert!(!gob_symbols::is_csharp_path("x/Y.csx"));
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::CsFold.collapse
fn deep_nesting_past_the_parse_cap_is_reported_failed() {
    let depth = 20_040;
    let mut src = String::from("class C { void M() { ");
    src.push_str(&"{ ".repeat(depth));
    src.push_str("void Local() {}");
    src.push_str(&" }".repeat(depth));
    src.push_str(" } }\n");
    let f = extract("A.cs", &src);
    assert!(
        matches!(f.parse_status, ParseStatus::Failed { .. }),
        "nesting past the parse cap is reported failed"
    );
    let plain = format!(
        "class C {{ void M() {{ {} int x; {} }} }}\n",
        "{ ".repeat(depth),
        " }".repeat(depth)
    );
    let g = extract("A.cs", &plain);
    assert!(
        matches!(g.parse_status, ParseStatus::Failed { .. }),
        "units-free depth past the cap is refused too"
    );
}

// frob:ticket 01M44YQTCDPH87ASRMSJEN2C8Q

use gob_symbols::{GapReason, Status, StatusEdge};

fn graph_of(srcs: &[(&str, &str)]) -> SymbolGraph {
    SymbolGraph::from_files(srcs.iter().map(|(p, t)| extract(p, t)).collect())
}

/// The call edges leaving the unit `from` (a dotted unit path inside `path`).
fn calls_from<'a>(g: &'a SymbolGraph, path: &str, from: &str) -> Vec<&'a StatusEdge> {
    let from = sym(&format!("{path}::{from}"));
    g.edges_with_status()
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls && e.from == from)
        .collect()
}

/// The printed callee (or `?reason`) of each call edge leaving `from` in `A.cs`.
fn targets_from(g: &SymbolGraph, from: &str) -> Vec<String> {
    calls_from(g, "A.cs", from)
        .iter()
        .map(|e| {
            e.to.as_ref()
                .map_or_else(|| format!("?{:?}", e.reason), ToString::to_string)
        })
        .collect()
}

/// The `Hullbreach.Game.{n}` unit of the ship file; panics when absent.
fn ship_unit<'a>(ship: &'a FileSymbols, n: &str) -> &'a gob_symbols::SymbolRecord {
    ship.symbols
        .iter()
        .find(|s| s.symref.to_string() == format!("{SHIP}::Hullbreach.Game.{n}"))
        .unwrap_or_else(|| panic!("no unit {n}"))
}

/// The preprocessor conditions of the first unit in `f` whose symref ends with `sym_tail`.
fn conditions_of(f: &FileSymbols, sym_tail: &str) -> Vec<String> {
    let i = f
        .symbols
        .iter()
        .position(|s| s.symref.to_string().ends_with(sym_tail))
        .unwrap_or_else(|| panic!("no unit {sym_tail}"));
    f.extras[i].facts.conditions.clone()
}

const LIB: &str = "Lib.cs";
const LIB_SRC: &str = "namespace Lib.Util
{
    public static class Maths
    {
        public static int Twice(int x) { return x * 2; }
        public static int Helper() { return 1; }
    }
    public class Box
    {
        public Box(int v) { }
        public int Get() { return 1; }
    }
    public class Plain { public int Run() { return 0; } }
}
";

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::SymbolGraph.resolve_csharp
fn calls_resolve_across_namespaces_through_using_and_using_static() {
    let app = "using Lib.Util;
using static Lib.Util.Maths;
namespace App
{
    public class Prog
    {
        public int Run()
        {
            Box c = new Box(2);
            var d = new Plain();
            return Maths.Twice(3) + Helper() + c.Get() + d.Run();
        }
    }
}
";
    let g = graph_of(&[(LIB, LIB_SRC), ("App.cs", app)]);
    let edges = calls_from(&g, "App.cs", "App.Prog.Run");
    let to: Vec<String> = edges
        .iter()
        .map(|e| {
            assert_eq!(e.status, Status::Must, "{e:?}");
            e.to.as_ref().expect("resolved").to_string()
        })
        .collect();
    for want in [
        "Lib.cs::Lib.Util.Box.Box",
        "Lib.cs::Lib.Util.Maths.Twice",
        "Lib.cs::Lib.Util.Maths.Helper",
        "Lib.cs::Lib.Util.Box.Get",
        "Lib.cs::Lib.Util.Plain",
        "Lib.cs::Lib.Util.Plain.Run",
    ] {
        assert!(to.iter().any(|t| t == want), "missing {want} in {to:?}");
    }
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::SymbolGraph.resolve_csharp
fn this_base_and_constructor_chains_resolve() {
    let src = "namespace N
{
    public class Base { public Base(int a) { } public void Hello() { } }
    public class Kid : Base
    {
        public Kid() : this(1) { }
        public Kid(int a) : base(a) { }
        public void Go() { this.Own(); base.Hello(); Hello(); }
        void Own() { }
    }
}
";
    let g = graph_of(&[("A.cs", src)]);
    assert_eq!(
        targets_from(&g, "N.Kid.Go"),
        vec![
            "A.cs::N.Kid.Own",
            "A.cs::N.Base.Hello",
            "A.cs::N.Base.Hello"
        ]
    );
    assert_eq!(targets_from(&g, "N.Kid.Kid"), vec!["A.cs::N.Kid.Kid[dup2]"]);
    assert_eq!(
        targets_from(&g, "N.Kid.Kid[dup2]"),
        vec!["A.cs::N.Base.Base"]
    );
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::SymbolGraph.resolve_csharp
fn unknown_receivers_are_unresolved_and_never_clean() {
    let src = "namespace N
{
    public class Svc { public void Frob() { } }
    public class User
    {
        Svc field;
        public void Run(int p)
        {
            var x = Make();
            x.Frob();
            Make().Frob();
            field.Frob();
        }
        Svc Make() { return null; }
    }
}
";
    let g = graph_of(&[("A.cs", src)]);
    let edges = calls_from(&g, "A.cs", "N.User.Run");
    let unknown: Vec<&&StatusEdge> = edges
        .iter()
        .filter(|e| e.status == Status::Unknown)
        .collect();
    assert_eq!(unknown.len(), 2, "{edges:?}");
    assert!(unknown.iter().all(|e| e.reason == Some(GapReason::Dynamic)));
    assert!(unknown.iter().all(|e| matches!(
        e.qualifier,
        Some(gob_symbols::CallQualifier::Receiver { .. })
    )));
    // The typed field and the same-class `Make` resolve; nothing else is claimed.
    assert!(edges.iter().any(|e| e.to == Some(sym("A.cs::N.Svc.Frob"))));
    assert!(
        g.reach(&sym("A.cs::N.User.Run"), EdgeKind::Calls)
            .contains(&sym("A.cs::N.User.Make"))
    );
}

#[test]
// frob:tests crates/gob-symbols/src/fold.rs::fold_adapter_tree
fn global_and_alias_usings_are_listed_with_kind_and_target() {
    let src = "global using System.Linq;
global using static System.Math;
using System;
using static System.Console;
using Json = System.Text.Json.JsonSerializer;
namespace N { using System.IO; class C { } }
";
    let f = extract("A.cs", src);
    let targets: Vec<&str> = f.imports.iter().map(|i| i.target.as_str()).collect();
    assert_eq!(
        targets,
        vec![
            "global System.Linq",
            "global static System.Math",
            "System",
            "static System.Console",
            "Json = System.Text.Json.JsonSerializer",
            "System.IO",
        ]
    );
    let uses: Vec<(&str, &str, bool, bool)> = f
        .uses
        .iter()
        .map(|u| {
            (
                u.local.as_str(),
                u.target.as_str(),
                u.public,
                u.container.is_some(),
            )
        })
        .collect();
    assert_eq!(uses[1], ("*static", "System.Math", true, false));
    assert_eq!(
        uses[4],
        ("Json", "System.Text.Json.JsonSerializer", false, false)
    );
    assert_eq!(uses[5], ("*", "System.IO", false, true));
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::SymbolGraph.resolve_csharp
fn framework_calls_are_external_and_clean_but_unknown_names_are_not() {
    let src = "using System;
namespace N
{
    public class C
    {
        public void Run(string s)
        {
            Console.WriteLine(s.Trim());
            Unknown.Thing();
        }
    }
}
";
    let g = graph_of(&[("A.cs", src)]);
    let edges = calls_from(&g, "A.cs", "N.C.Run");
    assert_eq!(edges.len(), 1, "{edges:?}");
    assert_eq!(edges[0].status, Status::Unknown);
    assert_eq!(edges[0].reason, Some(GapReason::Unbound));
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::SymbolGraph.cs_extensions
fn extension_methods_resolve_only_for_a_known_receiver_type() {
    let ext = "namespace Ext
{
    public static class Shouts { public static string Shout(this string s) { return s; } }
}
";
    let app = "using Ext;
namespace App
{
    public class P
    {
        public void Run(string s, int n)
        {
            s.Shout();
            Other().Shout();
        }
        string Other() { return \"\"; }
    }
}
";
    let g = graph_of(&[("Ext.cs", ext), ("App.cs", app)]);
    let edges = calls_from(&g, "App.cs", "App.P.Run");
    assert!(
        edges
            .iter()
            .any(|e| e.to == Some(sym("Ext.cs::Ext.Shouts.Shout")) && e.status == Status::Must)
    );
    assert!(edges.iter().any(|e| e.status == Status::Unknown));
}

// frob:ticket 01M44YQV7C3FYXB3QH20R4E5N8
const FRAMEWORKS: &str = r#"using System.Collections;
using NUnit.Framework;
using UnityEngine.TestTools;
using Xunit;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Acme.Tests
{
    public class NUnitCases
    {
        [SetUp] public void Init() { }
        [TearDown]
        public void Done() { }
        [UnitySetUp]
        public IEnumerator Boot() { yield return null; }

        [Test, Category("fast")]
        public void Plain() { }

        [TestCase(1)]
        [TestCase(2)]
        public void Cases(int n) { }

        [TestCaseSource(nameof(Data))]
        public void Sourced(int n) { }

        [NUnit.Framework.TestAttribute]
        public void Qualified() { }

        [UnityTest]
        public IEnumerator Coroutine() { yield return null; }

        [Test]
        // a comment between the attribute and the declaration
        public void Commented() { }

        public void Helper() { }
    }

    public class XUnitCases
    {
        [Fact(DisplayName = "a [Fact]")]
        public void Fact1() { }

        [Theory]
        [InlineData(1, "x")]
        public void Theory1(int n, string s) { }
    }

    [TestClass]
    public class MsTestCases
    {
        [TestMethod]
        public void Method1() { }

        [method: TestMethod]
        public void Targeted() { }
    }
}
"#;

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::csharp_test
fn nunit_xunit_and_mstest_methods_are_tests_with_their_qualified_name() {
    use gob_symbols::{CsharpTestFramework as F, csharp_test};
    let fs = extract("Assets/Tests/Frameworks.cs", FRAMEWORKS);
    let found: Vec<(String, F, bool)> = fs
        .symbols
        .iter()
        .filter_map(|s| csharp_test(s, FRAMEWORKS))
        .map(|t| (t.id, t.framework, t.play_mode_capable))
        .collect();
    let want = [
        ("Acme.Tests.NUnitCases.Plain", F::NUnit, false),
        ("Acme.Tests.NUnitCases.Cases", F::NUnit, false),
        ("Acme.Tests.NUnitCases.Sourced", F::NUnit, false),
        ("Acme.Tests.NUnitCases.Qualified", F::NUnit, false),
        ("Acme.Tests.NUnitCases.Coroutine", F::NUnit, true),
        ("Acme.Tests.NUnitCases.Commented", F::NUnit, false),
        ("Acme.Tests.XUnitCases.Fact1", F::XUnit, false),
        ("Acme.Tests.XUnitCases.Theory1", F::NUnit, false),
        ("Acme.Tests.MsTestCases.Method1", F::MsTest, false),
        ("Acme.Tests.MsTestCases.Targeted", F::MsTest, false),
    ];
    let want: Vec<(String, F, bool)> = want
        .into_iter()
        .map(|(i, f, p)| (i.to_owned(), f, p))
        .collect();
    assert_eq!(found, want);
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::csharp_test
fn fixtures_and_helpers_are_not_tests_and_a_theory_without_nunit_is_xunit() {
    use gob_symbols::{CsharpTestFramework as F, csharp_test, is_csharp_test_fn};
    let fs = extract("Assets/Tests/Frameworks.cs", FRAMEWORKS);
    for name in ["Init", "Done", "Boot", "Helper"] {
        let rec = fs
            .symbols
            .iter()
            .find(|s| s.symref.name() == Some(name))
            .unwrap_or_else(|| panic!("no unit {name}"));
        assert!(!is_csharp_test_fn(rec, FRAMEWORKS), "{name}");
    }
    let xunit = "using Xunit;\nclass C { [Theory] public void T() { } }\n";
    let fs = extract("T.cs", xunit);
    let t = fs
        .symbols
        .iter()
        .find_map(|s| csharp_test(s, xunit))
        .expect("theory");
    assert_eq!((t.id.as_str(), t.framework), ("C.T", F::XUnit));
}

// frob:ticket 01M67XMFG8F77JHFRM7ST6HAEZ
#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::csharp_test
fn a_theory_is_nunit_only_when_a_using_directive_names_nunit() {
    use gob_symbols::{CsharpTestFramework as F, csharp_test};
    let framework = |text: &str| {
        let fs = extract("T.cs", text);
        fs.symbols
            .iter()
            .find_map(|s| csharp_test(s, text))
            .expect("theory")
            .framework
    };
    let body = "class C { [Theory] public void T() { } }\n";
    for decoy in [
        "using Xunit;\n// NUnit is not used here\n",
        "using Xunit;\nclass NUnitHelper { string s = \"NUnit\"; }\n",
    ] {
        assert_eq!(framework(&format!("{decoy}{body}")), F::XUnit, "{decoy}");
    }
    assert_eq!(
        framework(&format!("using NUnit.Framework;\n{body}")),
        F::NUnit
    );
}

#[test]
// frob:tests crates/gob-symbols/src/csharp.rs::is_csharp_test_text
fn a_test_file_is_recognised_by_its_attributes_not_by_path_alone() {
    use gob_symbols::{is_csharp_test_file, is_csharp_test_text};
    assert!(is_csharp_test_text(FRAMEWORKS));
    assert!(is_csharp_test_text("class C { [Test] void M() { } }"));
    assert!(!is_csharp_test_text(
        "class C { [SerializeField] int x; [SetUp] void S() { } }"
    ));
    // Path alone is only a hint for callers with no text.
    assert!(is_csharp_test_file("Assets/Tests/EditMode/Foo.cs"));
    assert!(is_csharp_test_file("src/FooTests.cs"));
    assert!(!is_csharp_test_file("Assets/Scripts/Foo.cs"));
    assert!(!is_csharp_test_file("Assets/Tests/readme.md"));
}

// frob:ticket 01M44YQYKX1PTSGQE3TMVX4GEN
const DYNAMIC_SRC: &str = "using UnityEngine;
public class Door : MonoBehaviour
{
    void Start()
    {
        Invoke(\"Reload\", 1f);
        SendMessage(\"Reload\");
        BroadcastMessage(name);
        StartCoroutine(\"Reload\" + suffix);
        CancelInvoke();
        Reload();
        gameObject.SendMessageUpwards(\"Reload\", SendMessageOptions.DontRequireReceiver);
        var go = GameObject.Find(\"Hero\");
        list.Find(x => x.Ok);
        del.Invoke(arg);
        Resources.Load<Sprite>(\"ui/icon\");
    }
    void Reload() { }
}
";

/// The pack's dynamic vocabulary, as `packs/unity.toml` declares it (the classes this ticket adds).
fn dynamic_vocab() -> gob_ir::engine::EngineVocab {
    use gob_ir::engine::{CLASS_DYNAMIC_CALL, CLASS_DYNAMIC_LOOKUP, EngineVocab};
    let names = |ns: &[&str]| ns.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let mut v = EngineVocab::default();
    assert!(v.add_class(
        CLASS_DYNAMIC_CALL,
        names(&[
            "SendMessage",
            "SendMessageUpwards",
            "BroadcastMessage",
            "Invoke",
            "InvokeRepeating",
            "StartCoroutine",
            "CancelInvoke"
        ])
    ));
    assert!(v.add_class(
        CLASS_DYNAMIC_LOOKUP,
        names(&["GameObject.Find", "Resources.Load"])
    ));
    v
}

#[test]
// frob:tests csharp_dynamic_calls
fn a_literal_invoke_is_an_unresolved_edge_that_never_reaches_the_named_method() {
    let g = graph_of(&[("Door.cs", DYNAMIC_SRC)]);
    let edges = calls_from(&g, "Door.cs", "Door.Start");
    let invoke = edges
        .iter()
        .find(|e| e.name.as_deref() == Some("Invoke") && e.line == Some(6))
        .expect("Invoke edge");
    assert_eq!((invoke.to.as_ref(), invoke.status), (None, Status::Unknown));
    // Only the typed `Reload()` reaches Reload; the literal "Reload" strings add no edge.
    let to_reload: Vec<_> = edges
        .iter()
        .filter(|e| {
            e.to.as_ref()
                .is_some_and(|t| t.to_string().ends_with("Door.Reload"))
        })
        .collect();
    assert_eq!(to_reload.len(), 1, "{to_reload:?}");
    assert_eq!(to_reload[0].line, Some(11));
}

#[test]
// frob:tests csharp_dynamic_calls
fn a_literal_invoke_is_an_unresolved_edge_that_never_reaches_the_named_method_part_2() {
    let dynamic =
        gob_symbols::csharp_dynamic_calls(&extract("Door.cs", DYNAMIC_SRC), &dynamic_vocab());
    let first = dynamic
        .iter()
        .find(|d| d.line == 6)
        .expect("Invoke classified");
    assert!(first.call.literal);
    assert_eq!(first.callee, "Invoke");
}

#[test]
// frob:tests csharp_dynamic_calls
fn send_message_with_a_string_name_is_unresolved_with_the_reason_named() {
    let dynamic =
        gob_symbols::csharp_dynamic_calls(&extract("Door.cs", DYNAMIC_SRC), &dynamic_vocab());
    let at = |line: u32| dynamic.iter().find(|d| d.line == line);
    let send = at(7).expect("SendMessage classified");
    assert!(
        send.call.reason().contains("literal method name"),
        "{}",
        send.call.reason()
    );
    assert!(
        at(8).is_some_and(|d| !d.call.literal),
        "computed name on this object"
    );
    assert!(
        at(9).is_some_and(|d| !d.call.literal),
        "concatenation is not a literal"
    );
    assert!(at(10).is_none(), "CancelInvoke() has no name");
    assert!(
        at(12).is_some_and(|d| d.call.literal),
        "receiver does not matter for a literal"
    );
    assert!(at(13).is_some_and(|d| d.call.reason().contains("lookup")));
    assert!(at(14).is_none(), "an unrelated Find is an ordinary call");
    assert!(
        at(15).is_none(),
        "a delegate Invoke on another receiver is ordinary"
    );
    assert!(
        at(16).is_some(),
        "Resources.Load<T>(\"..\") is a string-keyed lookup"
    );
}

#[test]
// frob:tests csharp_dynamic_calls
fn send_message_with_a_string_name_is_unresolved_with_the_reason_named_part_2() {
    // Each classified call is still an Unresolved edge in the graph.
    let g = graph_of(&[("Door.cs", DYNAMIC_SRC)]);
    let edges = calls_from(&g, "Door.cs", "Door.Start");
    let send_edge = edges
        .iter()
        .find(|e| e.name.as_deref() == Some("SendMessage"))
        .expect("edge");
    assert_eq!(send_edge.status, Status::Unknown);
}

#[test]
// frob:tests csharp_dynamic_calls
fn send_message_with_a_string_name_is_unresolved_with_the_reason_named_part_3() {
    // Pack disabled: the empty vocabulary classifies nothing.
    let none = gob_symbols::csharp_dynamic_calls(
        &extract("Door.cs", DYNAMIC_SRC),
        &gob_ir::engine::EngineVocab::default(),
    );
    assert!(none.is_empty());
}

#[test]
// frob:tests csharp_dynamic_calls
fn typed_method_calls_resolve_as_before_with_the_pack_loaded() {
    let g = graph_of(&[("Door.cs", DYNAMIC_SRC)]);
    let reload = calls_from(&g, "Door.cs", "Door.Start")
        .into_iter()
        .find(|e| e.line == Some(11))
        .expect("Reload() edge");
    assert_eq!(reload.status, Status::Must);
    assert_eq!(
        reload.to.as_ref().map(ToString::to_string).as_deref(),
        Some("Door.cs::Door.Reload")
    );
    let dynamic =
        gob_symbols::csharp_dynamic_calls(&extract("Door.cs", DYNAMIC_SRC), &dynamic_vocab());
    assert!(
        dynamic.iter().all(|d| d.line != 11),
        "Reload() is not dynamic"
    );
}

#[test]
// frob:ticket 01M47SE72KECMSYSGSVZDT6Q6X
// frob:tests crates/gob-symbols/src/csharp.rs::file_sites
fn using_directives_carry_a_typed_kind() {
    let f = extract(
        "A.cs",
        "using System;\nusing static System.Math;\nusing L = System.Collections.Generic.List<int>;\nclass C {}\n",
    );
    let kinds: Vec<UseKind> = f.uses.iter().map(|u| u.kind).collect();
    assert_eq!(
        kinds,
        vec![UseKind::Namespace, UseKind::Static, UseKind::Alias]
    );
}

#[test]
// frob:ticket 01M47SE72KECMSYSGSVZDT6Q6X
// frob:tests crates/gob-symbols/src/model.rs::UseKind
fn use_binding_without_a_kind_deserializes_as_plain() {
    let f = extract("A.cs", "using static System.Math;\n");
    let mut v = serde_json::to_value(&f.uses[0]).expect("serialize");
    v.as_object_mut().expect("object").remove("kind");
    let back: gob_symbols::UseBinding = serde_json::from_value(v).expect("deserialize");
    assert_eq!(back.kind, UseKind::Plain);
}

/// Writes `files` under a fresh temp repo and builds the graph with the .NET project model on.
fn project_graph(csproj: &str, srcs: &[(&str, &str)]) -> SymbolGraph {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("App.csproj"), csproj).expect("write csproj");
    let files = srcs.iter().map(|(p, t)| extract(p, t)).collect();
    let mut deps = gob_symbols::CrateDeps::new(dir.path());
    SymbolGraph::from_files_with_deps(files, &mut deps)
}

const IMPLICIT_PROJECT: &str = "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><ImplicitUsings>enable</ImplicitUsings></PropertyGroup></Project>";
const PLAIN_PROJECT: &str = "<Project Sdk=\"Microsoft.NET.Sdk\"></Project>";
const IMPLICIT_APP: &str = "namespace App
{
    public class Prog { public int Run() { return Tool.Go(); } }
}
";

/// The statuses of the call edges leaving `App.Prog.Run` in `App.cs`.
fn run_statuses(g: &SymbolGraph) -> Vec<Status> {
    calls_from(g, "App.cs", "App.Prog.Run")
        .iter()
        .map(|e| e.status)
        .collect()
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::CsIndex.build
fn implicit_usings_resolve_a_repo_type_from_an_implicit_namespace() {
    let tool = "namespace System.Threading { public static class Tool { public static int Go() { return 1; } } }\n";
    let g = project_graph(
        IMPLICIT_PROJECT,
        &[("Tool.cs", tool), ("App.cs", IMPLICIT_APP)],
    );
    assert_eq!(run_statuses(&g), [Status::Must]);
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::CsIndex.build
fn without_implicit_usings_the_namespace_is_not_in_scope() {
    let tool = "namespace System.Threading { public static class Tool { public static int Go() { return 1; } } }\n";
    let g = project_graph(
        PLAIN_PROJECT,
        &[("Tool.cs", tool), ("App.cs", IMPLICIT_APP)],
    );
    assert_eq!(run_statuses(&g), [Status::Unknown]);
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::CsIndex.build
fn a_using_item_adds_and_a_remove_item_drops_an_implicit_namespace() {
    let tool = "namespace Acme.Tools { public static class Tool { public static int Go() { return 1; } } }\n";
    let add = "<Project Sdk=\"Microsoft.NET.Sdk\"><ItemGroup><Using Include=\"Acme.Tools\" /></ItemGroup></Project>";
    let g = project_graph(add, &[("Tool.cs", tool), ("App.cs", IMPLICIT_APP)]);
    assert_eq!(run_statuses(&g), [Status::Must]);
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::CsIndex.build
fn a_using_item_adds_and_a_remove_item_drops_an_implicit_namespace_part_2() {
    let sys = "namespace System.Threading { public static class Tool { public static int Go() { return 1; } } }\n";
    let drop = "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><ImplicitUsings>enable</ImplicitUsings></PropertyGroup><ItemGroup><Using Remove=\"System.Threading\" /></ItemGroup></Project>";
    let g = project_graph(drop, &[("Tool.cs", sys), ("App.cs", IMPLICIT_APP)]);
    assert_eq!(run_statuses(&g), [Status::Unknown]);
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::CsIndex.build
fn an_enclosing_namespace_type_shadows_an_implicit_namespace_and_two_implicit_hits_are_ambiguous() {
    let a = "namespace System.Threading { public static class Tool { public static int Go() { return 1; } } }\n";
    let b = "namespace System.IO { public static class Tool { public static int Go() { return 2; } } }\n";
    let own =
        "namespace App { public static class Tool { public static int Go() { return 3; } } }\n";
    let g = project_graph(
        IMPLICIT_PROJECT,
        &[
            ("A.cs", a),
            ("B.cs", b),
            ("Own.cs", own),
            ("App.cs", IMPLICIT_APP),
        ],
    );
    let edges = calls_from(&g, "App.cs", "App.Prog.Run");
    assert_eq!(edges.len(), 1, "{edges:?}");
    assert_eq!(
        edges[0].to.as_ref().expect("resolved").to_string(),
        "Own.cs::App.Tool.Go"
    );
    let g = project_graph(
        IMPLICIT_PROJECT,
        &[("A.cs", a), ("B.cs", b), ("App.cs", IMPLICIT_APP)],
    );
    assert_eq!(run_statuses(&g), [Status::May, Status::May]);
}

#[test]
// frob:tests crates/gob-symbols/src/graph/csharp.rs::CsIndex.build
fn implicit_system_makes_core_types_framework_clean() {
    let src =
        "namespace N { public class C { public void Run(string s) { Console.WriteLine(s); } } }\n";
    let with = project_graph(IMPLICIT_PROJECT, &[("A.cs", src)]);
    let without = project_graph(PLAIN_PROJECT, &[("A.cs", src)]);
    assert!(
        calls_from(&with, "A.cs", "N.C.Run")
            .iter()
            .all(|e| e.status != Status::Unknown)
    );
    assert!(
        calls_from(&without, "A.cs", "N.C.Run")
            .iter()
            .all(|e| e.status == Status::Unknown)
    );
}

#[test]
// frob:ticket 01M5F1GJ2FJC4CPAM2SDKZXTCN
// frob:tests crates/gob-symbols/src/model.rs::merge_partials
fn a_call_in_one_partial_part_resolves_to_a_method_of_the_other_part() {
    let part1 =
        "namespace Acme.App { public partial class Widget { public void Run() { Decorate(); } } }";
    let part2 = "namespace Acme.App { public partial class Widget { public void Decorate() { } } }";
    let g = graph_of(&[("Widget.Part1.cs", part1), ("Widget.Part2.cs", part2)]);
    let callees = g.reach(
        &sym("Widget.Part1.cs::Acme.App.Widget.Run"),
        EdgeKind::Calls,
    );
    assert!(
        callees.contains(&sym("Widget.Part2.cs::Acme.App.Widget.Decorate")),
        "{callees:?}"
    );
}
