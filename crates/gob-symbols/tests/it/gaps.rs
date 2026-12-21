//! One test per landed-code gap closed by the U adapters (universal-model.md 7,
//! lint-requirements.md section 9), each named after its gap.

use gob_ir::{Operator, Universal};
use gob_symbols::{
    CallEdge, EdgeKind, Fidelity, FileSymbols, GapReason, ParseStatus, RefKind, Status,
    SymbolGraph, Symref, build_graph_with_stats, extract_file, fold_file,
};
use gob_walk::{Digest, FileEntry, LanguageHint};

fn entry(path: &str, text: &str) -> FileEntry {
    FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    }
}

fn extract(path: &str, text: &str) -> FileSymbols {
    extract_file(&entry(path, text), text)
}

fn graph_of(files: &[(&str, &str)]) -> SymbolGraph {
    SymbolGraph::from_files(files.iter().map(|(p, t)| extract(p, t)).collect())
}

/// The status of the first edge in `g` whose target prints as `to`.
fn status_of(g: &SymbolGraph, to: &str) -> Option<Status> {
    g.edges_with_status()
        .iter()
        .find(|e| e.to.as_ref().is_some_and(|t| t.to_string() == to))
        .map(|e| e.status)
}

/// The gap reasons of the Unknown edges leaving `from` in `g`.
fn gaps(g: &SymbolGraph, from: &str) -> Vec<GapReason> {
    g.edges_with_status()
        .iter()
        .filter(|e| e.from.to_string() == from && e.status == Status::Unknown)
        .filter_map(|e| e.reason)
        .collect()
}

fn sym(s: &str) -> Symref {
    Symref::parse(s).unwrap()
}

fn digests(fs: &FileSymbols, s: &str) -> gob_symbols::Digests {
    fs.symbols
        .iter()
        .find(|r| r.symref.to_string() == s)
        .unwrap_or_else(|| panic!("missing {s}"))
        .digests
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.reach_with_status
#[test]
fn g01_unresolved_calls_poison_reach_instead_of_being_dropped() {
    let g = graph_of(&[(
        "c/src/lib.rs",
        "fn a() { b(); mystery(); }\nfn b() {}\nfn clean() { b(); }\n",
    )]);
    let a = sym("c/src/lib.rs::a");
    let reach = g.reach_with_status(&a, &[EdgeKind::Calls]);
    assert_eq!(reach.reached[&sym("c/src/lib.rs::b")], Status::Must);
    assert!(!reach.is_complete(), "mystery() may reach anything");
    assert!(reach.poisoned_by.contains(&a));
    let clean = g.reach_with_status(&sym("c/src/lib.rs::clean"), &[EdgeKind::Calls]);
    assert!(clean.is_complete());
    let unknown: Vec<_> = g
        .edges_with_status()
        .iter()
        .filter(|e| e.status == Status::Unknown)
        .collect();
    assert_eq!(unknown.len(), 1);
    assert_eq!(unknown[0].name.as_deref(), Some("mystery"));
    assert_eq!(unknown[0].reason, Some(GapReason::Unbound));
    assert!(unknown[0].to.is_none());
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.reach_with_status
#[test]
fn g01_unresolved_calls_poison_reach_instead_of_being_dropped_part_2() {
    // The poison travels: a caller of `a` has an incomplete reach too.
    let g2 = graph_of(&[("c/src/lib.rs", "fn top() { a(); }\nfn a() { mystery(); }\n")]);
    let top = g2.reach_with_status(&sym("c/src/lib.rs::top"), &[EdgeKind::Calls]);
    assert!(top.poisoned_by.contains(&sym("c/src/lib.rs::a")));
}

// frob:ticket 01M9GNEFYWF8KTPV3HZ0APFXK1
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.poisoned_by_reach
#[test]
fn one_walk_poisoned_by_reach_is_the_union_of_the_per_root_walks() {
    let g = graph_of(&[(
        "c/src/lib.rs",
        "fn top() { a(); }\nfn a() { mystery(); }\nfn clean() { b(); }\nfn b() {}\n",
    )]);
    let roots = [sym("c/src/lib.rs::top"), sym("c/src/lib.rs::clean")];
    let mut want = std::collections::HashSet::new();
    for r in &roots {
        want.extend(g.reach_with_status(r, &[EdgeKind::Calls]).poisoned_by);
    }
    assert_eq!(g.poisoned_by_reach(&roots, &[EdgeKind::Calls]), want);
    assert!(want.contains(&sym("c/src/lib.rs::a")));
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.edges_with_status
#[test]
fn g02_edges_carry_must_may_unknown_status() {
    let src = "struct A;\nimpl A { fn go(&self) {} }\n\
               fn free() {}\nfn user() { free(); make().go(); other(); }\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    assert_eq!(status_of(&g, "c/src/lib.rs::free"), Some(Status::Must));
    assert_eq!(status_of(&g, "c/src/lib.rs::A.go"), Some(Status::May));
    // A single May candidate is still not "Resolved" in the compatibility view.
    assert!(g.call_edges().iter().any(|e| matches!(
        e,
        CallEdge::Ambiguous { candidates, .. } if candidates.len() == 1
    )));
    assert!(
        g.call_edges()
            .iter()
            .any(|e| matches!(e, CallEdge::Resolved { .. }))
    );
}

#[test]
fn g03_calls_of_function_values_are_unknown_not_dropped() {
    let src = "fn run(f: fn()) { f(); }\nfn dynamic() { (make())(); }\nfn make() -> fn() { || {} }\n\
               fn nested() { fn inner() {} inner(); }\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    assert_eq!(gaps(&g, "c/src/lib.rs::run"), [GapReason::LocalValue]);
    assert_eq!(gaps(&g, "c/src/lib.rs::dynamic"), [GapReason::Dynamic]);
    // A nested fn item is a static, local callee: no edge and no poison.
    assert!(gaps(&g, "c/src/lib.rs::nested").is_empty());
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.affects_with_status
#[test]
fn g04_function_passed_as_value_is_a_may_reference_edge() {
    let src = "fn helper() {}\nfn apply(f: fn()) { f(); }\nfn main() { apply(helper); }\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    let helper = sym("c/src/lib.rs::helper");
    let edge = g
        .edges_with_status()
        .iter()
        .find(|e| e.kind == EdgeKind::References && e.to.as_ref() == Some(&helper))
        .expect("reference edge to helper");
    assert_eq!(edge.status, Status::May);
    assert_eq!(edge.from, sym("c/src/lib.rs::main"));
    assert!(g.affects(&helper).contains(&sym("c/src/lib.rs::main")));
    assert_eq!(
        g.affects_with_status(&helper)[&sym("c/src/lib.rs::main")],
        Status::May
    );
    // References are a superset of calls.
    let refs = g.reach(&sym("c/src/lib.rs::main"), EdgeKind::References);
    assert!(refs.contains(&sym("c/src/lib.rs::apply")) && refs.contains(&helper));
    let fs = extract("c/src/lib.rs", src);
    assert!(
        fs.refs
            .iter()
            .any(|r| r.kind == RefKind::Value && r.name == "helper")
    );
}

// frob:ticket 01M9BFKSHJDYGD554H60WQ2V2F
// frob:tests crates/gob-symbols/src/rust.rs::push_value
#[test]
fn a_bound_identifier_is_not_a_function_value_reference() {
    let src = "fn text() {}
fn take(_: &str) {}
fn main() { let text = String::new(); take(&text); }
";
    let fs = extract("c/src/lib.rs", src);
    assert!(
        !fs.refs
            .iter()
            .any(|r| r.kind == RefKind::Value && r.name == "text"),
        "a let binding is not a function value"
    );
}

// frob:tests crates/gob-symbols/src/rust.rs::RustFold.attr_with_module_sites
// frob:ticket 01M61DFC5ZCSJTKMNBP88AKFVS
#[test]
fn serde_with_module_attribute_references_both_functions() {
    let src = "mod codec {\n    pub fn serialize() {}\n    pub fn deserialize() {}\n}\n\
               struct S {\n    #[serde(with = \"codec\")]\n    x: u8,\n}\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    for f in ["serialize", "deserialize"] {
        let to = sym(&format!("c/src/lib.rs::codec.{f}"));
        assert!(
            g.edges_with_status()
                .iter()
                .any(|e| e.kind == EdgeKind::References && e.to.as_ref() == Some(&to)),
            "no reference edge to {f}"
        );
    }
}

#[test]
fn g07_outer_attributes_are_in_sig_and_attr_digests() {
    let plain = extract("x.rs", "pub fn f() {}\n");
    let deprecated = extract("x.rs", "#[deprecated]\npub fn f() {}\n");
    let (a, b) = (digests(&plain, "x.rs::f"), digests(&deprecated, "x.rs::f"));
    assert_ne!(a.sig, b.sig, "attributes feed the sig stream");
    assert_ne!(a.attr, b.attr, "attributes have their own facet");
    assert_eq!(a.body, b.body);
    assert_eq!(a.doc, b.doc);
}

#[test]
fn g08_comments_in_a_body_do_not_change_the_body_digest() {
    let a = extract("x.rs", "pub fn f() -> u32 {\n    1 + 2\n}\n");
    let with_comments =
        "pub fn f() -> u32 {\n    // frob:todo T-1\n    1 /* two */ + 2 // trailing\n}\n";
    let b = extract("x.rs", with_comments);
    assert_eq!(digests(&a, "x.rs::f").body, digests(&b, "x.rs::f").body);
    let c = extract("x.rs", "pub fn f() -> u32 {\n    1 + 3\n}\n");
    assert_ne!(digests(&a, "x.rs::f").body, digests(&c, "x.rs::f").body);
}

#[test]
fn g09_markdown_body_is_section_local_with_a_separate_subtree_digest() {
    let a = "# Top\n\nintro\n\n## Child\n\nchild text\n";
    let b = "# Top\n\nintro\n\n## Child\n\nchild text EDITED\n";
    let (fa, fb) = (extract("d.md", a), extract("d.md", b));
    assert_eq!(digests(&fa, "d.md#top").body, digests(&fb, "d.md#top").body);
    assert_ne!(
        digests(&fa, "d.md#child").body,
        digests(&fb, "d.md#child").body
    );
    let sub = |fs: &FileSymbols, s: &str| {
        fs.extras
            .iter()
            .find(|e| e.symref.to_string() == s)
            .and_then(|e| e.subtree)
            .unwrap()
    };
    assert_ne!(sub(&fa, "d.md#top"), sub(&fb, "d.md#top"));
    assert_ne!(sub(&fa, "d.md#child"), sub(&fb, "d.md#child"));
    // Editing the parent's own text leaves the child's digests alone.
    let c = "# Top\n\nintro EDITED\n\n## Child\n\nchild text\n";
    let fc = extract("d.md", c);
    assert_eq!(sub(&fa, "d.md#child"), sub(&fc, "d.md#child"));
    assert_ne!(digests(&fa, "d.md#top").body, digests(&fc, "d.md#top").body);
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.public_api
#[test]
fn g10_public_api_follows_pub_use_reexports() {
    let src = "mod inner { pub fn helper() {} pub fn other() {} }\npub use self::inner::helper;\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    let api: Vec<String> = g
        .public_api()
        .iter()
        .map(|r| r.symref.to_string())
        .collect();
    assert!(
        api.contains(&"c/src/lib.rs::inner.helper".to_owned()),
        "{api:?}"
    );
    assert!(
        !api.contains(&"c/src/lib.rs::inner.other".to_owned()),
        "{api:?}"
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.public_api
#[test]
fn g10_public_api_follows_pub_use_reexports_part_2() {
    let globbed = "mod inner { pub fn helper() {} pub fn other() {} }\npub use self::inner::*;\n";
    let g = graph_of(&[("c/src/lib.rs", globbed)]);
    let api: Vec<String> = g
        .public_api()
        .iter()
        .map(|r| r.symref.to_string())
        .collect();
    assert!(
        api.contains(&"c/src/lib.rs::inner.other".to_owned()),
        "{api:?}"
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.public_api
#[test]
fn g10_public_api_follows_pub_use_reexports_part_3() {
    // A private `use` is not a re-export.
    let private = "mod inner { pub fn helper() {} }\nuse self::inner::helper;\n";
    let g = graph_of(&[("c/src/lib.rs", private)]);
    assert!(
        g.public_api()
            .iter()
            .all(|r| r.symref.name() != Some("helper"))
    );
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.file_info
#[test]
fn g11_parse_errors_are_holes_and_parse_status_is_a_query() {
    let broken = "fn ok() {}\nfn broken( {\nfn after() {}\n";
    let folded = fold_file(&entry("x.rs", broken), broken).unwrap();
    let holes = folded
        .term
        .ids()
        .filter(|&n| {
            matches!(
                folded.term.operator(n),
                Operator::Universal(Universal::Hole { .. })
            )
        })
        .count();
    assert!(holes > 0, "syntax errors become hole nodes");
    assert!(matches!(
        folded.file.parse_status,
        ParseStatus::Partial { holes: h } if h as usize == holes
    ));
    let g = SymbolGraph::from_files(vec![folded.file]);
    let info = g.file_info("x.rs").unwrap();
    assert!(!info.parse_status.is_complete());
    assert!(!info.degraded, "a tree exists: partial, not degraded");
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.file_info
#[test]
fn g11_parse_errors_are_holes_and_parse_status_is_a_query_part_2() {
    let clean = extract("x.rs", "fn ok() {}\n");
    assert_eq!(clean.parse_status, ParseStatus::Complete);
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.file_info
#[test]
fn g11_parse_errors_are_holes_and_parse_status_is_a_query_part_3() {
    // A unit that holds a hole cannot claim a digest for the facet containing it.
    let inner = "fn ok() {}\nfn broken() { let = ; call(; }\n";
    let g = SymbolGraph::from_files(vec![extract("y.rs", inner)]);
    let broken = g.extras(&sym("y.rs::broken")).unwrap();
    assert_eq!(broken.unknown, ["body"]);
    assert!(g.extras(&sym("y.rs::ok")).unwrap().unknown.is_empty());
}

// frob:tests crates/gob-symbols/src/graph.rs::FileInfo.is_opaque
#[test]
fn g19_unknown_language_is_one_opaque_f0_unit() {
    let text = "a,b\n1,2\n";
    let folded = fold_file(&entry("data.csv", text), text).unwrap();
    let root = folded.term.root();
    let kids = folded.term.children(root);
    assert_eq!(kids.len(), 1);
    assert!(matches!(
        folded.term.operator(kids[0]),
        Operator::Universal(Universal::Opaque { reason, .. }) if reason == "no-adapter"
    ));
    let fs = folded.file;
    assert_eq!(fs.fidelity, Fidelity::F0);
    assert_eq!(fs.parse_status, ParseStatus::NotParsed);
    assert!(fs.symbols.is_empty() && !fs.degraded);
    let g = SymbolGraph::from_files(vec![fs]);
    let info = g.file_info("data.csv").unwrap();
    assert!(info.is_opaque(), "distinguishable from an empty Rust file");
}

// frob:tests crates/gob-symbols/src/graph.rs::FileInfo.is_opaque
#[test]
fn g19_unknown_language_is_one_opaque_f0_unit_part_2() {
    let empty_rs = SymbolGraph::from_files(vec![extract("e.rs", "")]);
    assert!(!empty_rs.file_info("e.rs").unwrap().is_opaque());
}

// frob:tests crates/gob-symbols/src/graph.rs::FileInfo.is_opaque
#[test]
fn g19_unknown_language_is_one_opaque_f0_unit_part_3() {
    // TOML has a grammar but no adapter: still opaque.
    let toml = extract("Cargo.toml", "[package]\n");
    assert_eq!(toml.fidelity, Fidelity::F0);
}

// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.files
#[test]
fn g19_walked_files_without_an_adapter_are_counted_opaque() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("notes.txt"), "x").unwrap();
    let e = entry("notes.txt", "x");
    let cache_dir = tempfile::tempdir().unwrap();
    let cache = gob_cache::Cache::open(cache_dir.path());
    let (g, stats) = build_graph_with_stats(root.path(), &[e], &cache);
    assert_eq!((stats.opaque, stats.extracted), (1, 0));
    assert!(g.files().any(|(p, i)| p == "notes.txt" && i.is_opaque()));
}

#[test]
fn contract_digest_erases_names_but_sig_keeps_them() {
    let a = extract("x.rs", "pub fn first(a: u32) -> u32 { a }\n");
    let b = extract("x.rs", "pub fn second(zed: u32) -> u32 { zed }\n");
    let (da, db) = (digests(&a, "x.rs::first"), digests(&b, "x.rs::second"));
    assert_eq!(da.contract, db.contract, "contract is name-erased");
    assert_eq!(da.body, db.body);
    let c = extract("x.rs", "pub fn first(a: u64) -> u32 { a }\n");
    assert_ne!(da.contract, digests(&c, "x.rs::first").contract);
}

#[test]
fn imports_pick_the_callee_among_same_named_functions() {
    let g = graph_of(&[
        (
            "c/src/lib.rs",
            "mod a;\nmod b;\nuse crate::a::run;\npub fn go() { run(); }\n",
        ),
        ("c/src/a.rs", "pub fn run() {}\n"),
        ("c/src/b.rs", "pub fn run() {}\n"),
    ]);
    let edge = g
        .edges_with_status()
        .iter()
        .find(|e| e.kind == EdgeKind::Calls)
        .expect("call edge");
    assert_eq!(edge.to, Some(sym("c/src/a.rs::run")));
    assert_eq!(edge.status, Status::Must);
}

#[test]
fn imports_pick_the_callee_among_same_named_functions_part_2() {
    // Without the import the same call is an ambiguous May.
    let g = graph_of(&[
        ("c/src/lib.rs", "mod a;\nmod b;\npub fn go() { run(); }\n"),
        ("c/src/a.rs", "pub fn run() {}\n"),
        ("c/src/b.rs", "pub fn run() {}\n"),
    ]);
    let calls: Vec<_> = g
        .edges_with_status()
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls)
        .collect();
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|e| e.status == Status::May));
}

#[test]
fn markdown_links_resolve_to_anchors_or_are_broken_unknown_edges() {
    let g = graph_of(&[
        (
            "a.md",
            "# A\n\nSee [b](b.md#target), [gone](gone.md), [x](https://x.y).\n",
        ),
        ("b.md", "# B\n\n## Target\n\ntext\n"),
    ]);
    let links: Vec<_> = g
        .edges_with_status()
        .iter()
        .filter(|e| e.kind == EdgeKind::Links)
        .collect();
    assert_eq!(links.len(), 2, "external links make no edge");
    let ok = links.iter().find(|e| e.status == Status::Must).unwrap();
    assert_eq!(ok.to, Some(Symref::anchor("b.md", "target")));
    let broken = links.iter().find(|e| e.status == Status::Unknown).unwrap();
    assert_eq!(broken.reason, Some(GapReason::BrokenLink));
}

// frob:ticket 01M421PY49MQ5WX8RGQ36ZXTMR
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.from_files
#[test]
fn graph_is_identical_at_one_and_many_threads() {
    let files: Vec<(String, String)> = (0..40)
        .map(|i| {
            let text = format!(
                "use crate::helper;\nstruct S{i};\nimpl S{i} {{ fn m(&self) {{ helper(); self.n(); }} fn n(&self) {{}} }}\n\
                 fn helper() {{}}\nfn f{i}() {{ helper(); mystery{i}(); S{i}.m(); f{}(); }}\n",
                (i + 1) % 40
            );
            (format!("c/src/m{i}.rs"), text)
        })
        .collect();
    let build = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        pool.install(|| SymbolGraph::from_files(files.iter().map(|(p, t)| extract(p, t)).collect()))
    };
    let one = build(1);
    for n in [2, 4, 8] {
        let many = build(n);
        assert_eq!(one.call_edges(), many.call_edges(), "calls at {n} threads");
        assert_eq!(
            one.edges_with_status(),
            many.edges_with_status(),
            "status edges at {n}"
        );
        assert_eq!(one.imports(), many.imports(), "imports at {n}");
        assert_eq!(one.graph_digest(), many.graph_digest(), "digest at {n}");
        assert!(one.records().eq(many.records()), "records at {n}");
    }
    assert!(!one.call_edges().is_empty());
}

// frob:ticket 01M42M1KK02KFZG39CXKAD47SZ
// frob:tests crates/gob-symbols/src/pipeline.rs::build_graph_with_stats
#[test]
fn an_undecodable_file_is_listed_with_its_reason_not_only_counted() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("bad.md"), [0xff, 0xfe, b'\n']).unwrap();
    let e = entry("bad.md", "x");
    let cache = gob_cache::Cache::null();
    let (g, stats) = build_graph_with_stats(root.path(), &[e], &cache);
    assert_eq!(stats.skipped, 1);
    assert_eq!(stats.unreadable.len(), 1);
    assert_eq!(stats.unreadable[0].path, "bad.md");
    assert_eq!(stats.unreadable[0].kind, gob_symbols::SkipKind::Encoding);
    assert!(
        stats.unreadable[0].detail.contains("utf-8"),
        "{:?}",
        stats.unreadable
    );
    assert!(
        g.file_info("bad.md").is_none(),
        "no file node for an unread file"
    );
}

// frob:ticket 01M4CXV1896SWK19F3YYF7EC9A
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.relation
#[test]
fn relation_lowers_status_edges_into_lo_hi() {
    let src = "fn free() {}\nfn user() { free(); other(); }\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    let r = g.relation(&[EdgeKind::Calls]);
    let user = g
        .edges_with_status()
        .iter()
        .find(|e| e.from.to_string().ends_with("user"))
        .unwrap();
    let free = user.to.clone().expect("free resolves");
    assert!(r.lo(&user.from, &free));
    assert!(r.hi(&user.from, &free));
    // `other()` is unbound: user is on the Unknown frontier, so anything is in hi but not lo.
    assert!(r.is_unknown_out(&user.from));
    assert!(r.hi(&user.from, &sym("c/src/lib.rs::zzz")));
    assert!(!r.lo(&user.from, &sym("c/src/lib.rs::zzz")));
}

// frob:ticket 01M4D94Y2JVPYCGCZQJF0RDFDA
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.hot_context
#[test]
fn hot_context_reaches_helpers_and_poisons_on_unknown_calls() {
    let src = "fn leaf() {}\nfn helper() { leaf(); }\nfn update() { helper(); }\nfn cold() {}\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    let root = sym("c/src/lib.rs::update");
    let h = g.hot_context(std::slice::from_ref(&root), true);
    assert_eq!(
        h.answer(&sym("c/src/lib.rs::leaf")),
        gob_ir::Answer::Exact(true)
    );
    assert_eq!(
        h.answer(&sym("c/src/lib.rs::cold")),
        gob_ir::Answer::Exact(false)
    );
    let off = g.hot_context(&[root], false);
    assert_eq!(
        off.answer(&sym("c/src/lib.rs::leaf")),
        gob_ir::Answer::NotApplicable
    );
}

// frob:ticket 01M4D94Y2JVPYCGCZQJF0RDFDA
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.hot_context
#[test]
fn hot_context_reaches_helpers_and_poisons_on_unknown_calls_part_2() {
    let src2 = "fn cold() {}\nfn update() { mystery(); }\n";
    let g2 = graph_of(&[("c/src/lib.rs", src2)]);
    let h2 = g2.hot_context(&[sym("c/src/lib.rs::update")], true);
    assert_eq!(
        h2.answer(&sym("c/src/lib.rs::cold")),
        gob_ir::Answer::Unknown
    );
}

// frob:ticket 01M9BFRZJEESEY3SMD525JP5VE
// frob:tests crates/gob-symbols/src/rust.rs::RustFold.receiver_of
#[test]
fn a_tuple_field_receiver_resolves_to_the_field_type() {
    let src = "struct Add(Inner);
struct Inner;
impl Inner { fn run(&self) {} }
struct Other;
impl Other { fn run(&self) {} }
impl Add { fn go(&self) { self.0.run() } }
";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    assert_eq!(status_of(&g, "c/src/lib.rs::Inner.run"), Some(Status::Must));
    assert_eq!(status_of(&g, "c/src/lib.rs::Other.run"), None);
}

// frob:ticket 01M9BH5NYEM13WE4E3QVQJNESK
// frob:tests crates/gob-symbols/src/graph.rs::Index.is_alias
#[test]
fn an_own_crate_type_is_not_an_alias_through_a_glob_import() {
    let a = "use std::io::*;
pub struct Cache;
impl Cache { fn with(&self) {} fn go(&self) { self.with() } }
";
    let b = "type Cache = u8;
";
    let g = graph_of(&[("crates/a/src/lib.rs", a), ("crates/b/src/lib.rs", b)]);
    assert_eq!(
        status_of(&g, "crates/a/src/lib.rs::Cache.with"),
        Some(Status::Must)
    );
}

// frob:ticket 01M9BHWD69Z3PTGCX962WXJF1E
// frob:tests crates/gob-symbols/src/rust.rs::RustFold.macro_call
#[test]
fn an_item_level_macro_calls_what_it_spells_from_the_module() {
    let src = "mod t {
    fn gen_value() {}
    proptest! { fn p(e in gen_value()) {} }
}
";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    assert!(status_of(&g, "c/src/lib.rs::t.gen_value").is_some());
}

// frob:ticket 01M9BHWD69Z3PTGCX962WXJF1E
// frob:tests crates/gob-symbols/src/rust.rs::RustFold.macro_call
#[test]
fn a_file_level_macro_calls_what_it_spells_from_the_file() {
    let src = "fn gen_value() {}
proptest! { fn p(e in gen_value()) {} }
";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    assert!(status_of(&g, "c/src/lib.rs::gen_value").is_some());
}

/// The status of the first edge in `g` from `from` to `to`.
fn status_between(g: &SymbolGraph, from: &str, to: &str) -> Option<Status> {
    g.edges_with_status()
        .iter()
        .find(|e| e.from.to_string() == from && e.to.as_ref().is_some_and(|t| t.to_string() == to))
        .map(|e| e.status)
}

/// A crate whose macro `adapter!` spells `body`, invoked by two modules that each define their own `fold_tree`.
fn adapter_macro_crate(body: &str) -> SymbolGraph {
    let lib = format!("macro_rules! adapter {{ () => {{ {body} }}; }}\nmod a;\nmod b;\n");
    let module = "fn fold_tree() {}\nadapter!();\n";
    graph_of(&[
        ("c/src/lib.rs", &lib),
        ("c/src/a.rs", module),
        ("c/src/b.rs", module),
    ])
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/graph/expand.rs::SymbolGraph.expansions
#[test]
fn a_macro_body_call_is_made_from_each_invoking_module() {
    let g = adapter_macro_crate("fn run() { fold_tree(); }");
    for m in ["a", "b"] {
        assert_eq!(
            status_between(
                &g,
                &format!("c/src/{m}.rs"),
                &format!("c/src/{m}.rs::fold_tree")
            ),
            Some(Status::Must),
            "module {m} reaches its own fold_tree through the macro"
        );
    }
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/graph/expand.rs::SymbolGraph.expansions
#[test]
fn a_macro_body_call_is_not_made_from_the_declaration() {
    let g = adapter_macro_crate("fn run() { fold_tree(); }");
    assert!(
        gaps(&g, "c/src/lib.rs::adapter").is_empty(),
        "the declaration's scope sees no fold_tree, so the body call is not an unresolved call of the macro"
    );
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/graph/expand.rs::expanded
#[test]
fn a_macro_body_name_it_also_declares_stays_possible() {
    let g = adapter_macro_crate("fn fold_tree() {} fn run() { fold_tree(); }");
    assert_eq!(
        status_between(&g, "c/src/a.rs", "c/src/a.rs::fold_tree"),
        Some(Status::May)
    );
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/rust.rs::RustFold.pointer_inner
#[test]
fn a_method_called_through_an_arc_field_reaches_the_pointee() {
    let g = graph_of(&[(
        "c/src/lib.rs",
        "pub struct Shared;\nimpl Shared { pub fn write(&self) {} }\npub struct Lock { shared: std::sync::Arc<Shared> }\nimpl Lock { pub fn go(&self) { self.shared.write(); } }\n",
    )]);
    assert_eq!(
        status_between(&g, "c/src/lib.rs::Lock.go", "c/src/lib.rs::Shared.write"),
        Some(Status::Must)
    );
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/rust.rs::RustFold.macro_receiver
#[test]
fn a_method_called_on_a_typed_local_inside_a_macro_reaches_its_type() {
    let g = graph_of(&[(
        "c/src/lib.rs",
        "pub struct B;\nimpl B { pub fn as_str(&self) -> &str { \"\" } }\npub fn line(b: B) -> String { json!({ \"k\": b.as_str() }).to_string() }\n",
    )]);
    assert!(
        status_between(&g, "c/src/lib.rs::line", "c/src/lib.rs::B.as_str").is_some(),
        "the receiver of a macro-argument method call is typed from the local"
    );
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/rust.rs::RustFold.attr_field_calls
#[test]
fn a_method_an_error_attribute_calls_on_a_field_is_reached() {
    let g = graph_of(&[(
        "c/src/lib.rs",
        "pub struct Scale;\nimpl Scale { fn describe(&self) -> &str { \"\" } }\n#[derive(thiserror::Error)]\n#[error(\"bad {}\", .scale.describe())]\npub struct Bad { pub scale: Scale }\n",
    )]);
    assert!(
        status_between(&g, "c/src/lib.rs::Bad", "c/src/lib.rs::Scale.describe").is_some(),
        "the derive calls describe on the scale field"
    );
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/graph/expand.rs::param_call
#[test]
fn a_macro_body_calling_a_parameter_calls_the_function_each_invocation_passes() {
    let lib =
        "macro_rules! verbs { ($p:literal, $r:path) => { fn go() { $r(1); } }; }\nmod a;\nmod b;\n";
    let g = graph_of(&[
        ("c/src/lib.rs", lib),
        (
            "c/src/a.rs",
            "fn render(x: u8) {}\nverbs!(\"a\", render);\n",
        ),
        ("c/src/b.rs", "fn show(x: u8) {}\nverbs!(\"b\", show);\n"),
    ]);
    for (m, f) in [("a", "render"), ("b", "show")] {
        assert_eq!(
            status_between(&g, &format!("c/src/{m}.rs"), &format!("c/src/{m}.rs::{f}")),
            Some(Status::Must),
            "module {m} calls the function it passes"
        );
    }
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/rust.rs::RustFold.macro_call_receiver
#[test]
fn a_method_chained_on_a_call_inside_a_macro_reaches_the_returned_type() {
    let g = graph_of(&[(
        "c/src/lib.rs",
        "pub struct W;\nimpl W { pub fn word(&self) -> &str { \"\" } }\npub struct X;\nimpl X { pub fn word(&self) -> &str { \"\" } }\npub struct Q;\nimpl Q { pub fn pick(&self) -> W { W } }\npub fn line(q: Q) -> String { json!({ \"k\": q.pick().word() }).to_string() }\n",
    )]);
    assert!(
        status_between(&g, "c/src/lib.rs::line", "c/src/lib.rs::W.word").is_some(),
        "the chained receiver is typed by what pick returns"
    );
    assert_eq!(
        status_between(&g, "c/src/lib.rs::line", "c/src/lib.rs::X.word"),
        None,
        "another type's word is not a candidate"
    );
}

// frob:ticket 01M9BQE8A59S0RQPDC2P3KPVNZ
// frob:tests crates/gob-symbols/src/rust.rs::RustFold.token_let
#[test]
fn a_local_a_macro_body_binds_to_a_constructor_is_typed() {
    let src = "pub struct Q;\nimpl Q { pub fn push(&self) {} }\nmacro_rules! m { () => { fn run() { let (mut a, mut b) = (Vec::new(), Vec::new()); let mut c = Vec::new(); a.push(1); b.push(2); c.push(3); } }; }\nm!();\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    for from in ["c/src/lib.rs", "c/src/lib.rs::m"] {
        assert_eq!(
            status_between(&g, from, "c/src/lib.rs::Q.push"),
            None,
            "a Vec local's push is not Q's push ({from})"
        );
    }
    let untyped = src.replace("let mut c = Vec::new();", "let mut c = make();");
    let g = graph_of(&[("c/src/lib.rs", untyped.as_str())]);
    assert!(
        status_between(&g, "c/src/lib.rs", "c/src/lib.rs::Q.push").is_some(),
        "a local of unknown type may be a Q"
    );
}

// frob:ticket 01M9BQE8A59S0RQPDC2P3KPVNZ
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.is_own_self_method
#[test]
fn self_method_of_the_callers_own_impl_is_certain_though_another_type_shares_the_name() {
    let g = graph_of(&[
        (
            "c/src/a.rs",
            "pub struct Flow;\nimpl Flow { pub fn go(&self) { self.callee(); }\n    fn callee(&self) {} }\n",
        ),
        (
            "c/src/b.rs",
            "pub struct Flow;\nimpl Flow { pub fn other(&self) {} }\n",
        ),
    ]);
    assert_eq!(
        status_between(&g, "c/src/a.rs::Flow.go", "c/src/a.rs::Flow.callee"),
        Some(Status::Must)
    );
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.innermost_in_scope
#[test]
fn a_typed_receiver_means_the_type_of_the_innermost_enclosing_module() {
    let src = "mod rust {\n    struct Cx;\n    impl Cx { fn visit(&self) {} }\n    pub fn scan(cx: Cx) { cx.visit(); }\n}\nmod python {\n    struct Cx;\n    impl Cx { fn visit(&self) {} }\n}\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    let own = status_between(&g, "c/src/lib.rs::rust.scan", "c/src/lib.rs::rust.Cx.visit");
    let other = status_between(
        &g,
        "c/src/lib.rs::rust.scan",
        "c/src/lib.rs::python.Cx.visit",
    );
    assert_eq!(own, Some(Status::Must));
    assert_eq!(other, None);
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.prefer_child_module
#[test]
fn a_module_qualifier_means_the_callers_own_child_module() {
    let g = graph_of(&[
        (
            "c/src/neat/mod.rs",
            "mod model;\npub fn scan() { model::spans(); }\n",
        ),
        ("c/src/neat/model.rs", "pub fn spans() {}\n"),
        ("c/src/testq/model.rs", "pub fn spans() {}\n"),
    ]);
    assert_eq!(
        status_between(&g, "c/src/neat/mod.rs::scan", "c/src/neat/model.rs::spans"),
        Some(Status::Must)
    );
}

// frob:ticket 01MAD95A3DMZ051F86JQVE362S
// frob:tests crates/gob-symbols/src/graph.rs::SymbolGraph.edges_with_status
#[test]
fn a_local_called_inside_a_std_macro_is_a_value_gap_not_a_dynamic_one() {
    let src = "fn run(f: fn() -> u8) { assert_eq!(f(), 1); }\n\
               fn closure() { let g = |x: u8| x; assert_eq!(g(1), 1); }\n\
               fn nested() { fn inner() -> u8 { 1 } assert_eq!(inner(), 1); }\n\
               fn item() -> u8 { 1 }\nfn named() { assert_eq!(item(), 1); }\n\
               fn dynamic() { assert_eq!((make())(), 1); }\nfn make() -> fn() -> u8 { item }\n";
    let g = graph_of(&[("c/src/lib.rs", src)]);
    assert_eq!(gaps(&g, "c/src/lib.rs::closure"), [GapReason::LocalValue]);
    // A nested fn item is a static, local callee.
    assert!(gaps(&g, "c/src/lib.rs::nested").is_empty());
    // A call of a repository fn by name is still resolved to it.
    assert!(gaps(&g, "c/src/lib.rs::named").is_empty());
    assert_eq!(status_of(&g, "c/src/lib.rs::item"), Some(Status::Must));
    // A call of an expression stays a dynamic gap.
    assert_eq!(gaps(&g, "c/src/lib.rs::dynamic"), [GapReason::Dynamic]);
}
