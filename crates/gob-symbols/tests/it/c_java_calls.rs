//! C and Java calls resolve to their own definitions, not through the Rust-only path.

use gob_symbols::{FileSymbols, Status, SymbolGraph, extract_file};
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

/// The targets of every resolved call edge in `files`, printed.
fn targets(files: &[(&str, &str)]) -> Vec<(String, Status)> {
    let g = SymbolGraph::from_files(files.iter().map(|(p, t)| extract(p, t)).collect());
    g.edges_with_status()
        .iter()
        .filter_map(|e| e.to.as_ref().map(|t| (t.to_string(), e.status)))
        .collect()
}

// frob:ticket 01M7BSMQWJ77EENS87BQBQWFB4
// frob:tests crates/gob-symbols/src/graph/flat.rs::SymbolGraph.resolve_flat
#[test]
fn c_bare_call_resolves_to_same_file_function() {
    let t = targets(&[(
        "a.c",
        "static int helper(void) { return 1; }\nint caller(void) { return helper(); }\n",
    )]);
    assert!(t.iter().any(|(to, _)| to.ends_with("::helper")), "{t:?}");
}

// frob:ticket 01M9R5GPVRPV6929Q6M1DQDKNX
// frob:tests crates/gob-symbols/src/view.rs::collect_pending
#[test]
fn java_method_symref_round_trips_through_parse() {
    let f = extract("A.java", "class A {\n  void notify() {}\n}\n");
    let m = f
        .symbols
        .iter()
        .find(|s| s.symref.to_string() == "A.java::A.notify")
        .expect("method symbol");
    assert_eq!(m.symref.segments(), ["A", "notify"], "{:?}", m.symref);
    let parsed = gob_symbols::Symref::parse("A.java::A.notify").expect("parses");
    assert_eq!(parsed, m.symref);
}

// frob:ticket 01M7BSMQWJ77EENS87BQBQWFB4
// frob:tests crates/gob-symbols/src/graph/flat.rs::SymbolGraph.resolve_flat
#[test]
fn java_bare_call_resolves_to_private_method() {
    let t = targets(&[(
        "A.java",
        "class A {\n  private int helper() { return 1; }\n  int caller() { return helper(); }\n}\n",
    )]);
    assert!(t.iter().any(|(to, _)| to.ends_with("helper")), "{t:?}");
}

/// The status edges of the call named `callee`, as (target or none, status, basis).
fn call_edges(files: &[(&str, &str)], callee: &str) -> Vec<(Option<String>, Status, String)> {
    let g = SymbolGraph::from_files(files.iter().map(|(p, t)| extract(p, t)).collect());
    g.edges_with_status()
        .iter()
        .filter(|e| {
            e.name.as_deref() == Some(callee)
                || e.to
                    .as_ref()
                    .is_some_and(|t| t.to_string().ends_with(&format!(".{callee}")))
        })
        .map(|e| {
            (
                e.to.as_ref().map(ToString::to_string),
                e.status,
                format!("{:?}", e.basis),
            )
        })
        .collect()
}

const WIDGET: (&str, &str) = (
    "w.hpp",
    "class Widget { public: void run() {} };\nclass Other { public: void run() {} };\n",
);

// frob:ticket 01MAF11NH81ZR09V1632CR30H9
// frob:tests crates/gob-symbols/src/graph/flat.rs::SymbolGraph.resolve_typed
#[test]
fn cpp_typed_member_call_resolves_to_that_class_not_every_method_of_the_name() {
    let e = call_edges(
        &[WIDGET, ("a.cpp", "void f() { Widget w; w.run(); }\n")],
        "run",
    );
    let hit: Vec<_> = e
        .iter()
        .filter(|(to, ..)| to.as_deref() == Some("w.hpp::Widget.run"))
        .collect();
    assert_eq!(hit.len(), 1, "{e:?}");
    assert_eq!(
        hit[0].1,
        Status::May,
        "another class defines run, so a derived override is possible"
    );
    assert_eq!(hit[0].2, "Symbolic", "{e:?}");
    assert!(
        !e.iter()
            .any(|(to, ..)| to.as_deref() == Some("w.hpp::Other.run")),
        "typed receiver must not match the unrelated class: {e:?}"
    );
}

// frob:ticket 01MAF11NH81ZR09V1632CR30H9
// frob:tests crates/gob-symbols/src/graph/flat.rs::SymbolGraph.resolve_typed
#[test]
fn cpp_typed_member_call_on_unique_method_is_must() {
    let e = call_edges(
        &[
            ("w.hpp", "class Widget { public: void spin() {} };\n"),
            (
                "a.cpp",
                "class A { Widget* w_; void g() { w_->spin(); } };\n",
            ),
        ],
        "spin",
    );
    assert!(
        e.iter()
            .any(|(to, st, b)| to.as_deref() == Some("w.hpp::Widget.spin")
                && *st == Status::Must
                && b == "Symbolic"),
        "{e:?}"
    );
}

// frob:ticket 01MAF11NH81ZR09V1632CR30H9
// frob:tests crates/gob-symbols/src/graph/flat.rs::SymbolGraph.resolve_typed
#[test]
fn cpp_library_typed_member_call_is_not_name_only_to_repository_methods() {
    let e = call_edges(
        &[
            (
                "w.hpp",
                "class Widget { public: void push_back(int) {} };\n",
            ),
            (
                "a.cpp",
                "void f() { std::vector<int> v; v.push_back(1); }\n",
            ),
        ],
        "push_back",
    );
    assert!(
        !e.iter()
            .any(|(to, ..)| to.as_deref() == Some("w.hpp::Widget.push_back")),
        "std::vector::push_back is not Widget::push_back: {e:?}"
    );
    assert!(
        e.iter()
            .any(|(to, st, _)| to.is_none() && *st == Status::Unknown),
        "stays an unresolved gap: {e:?}"
    );
}

// frob:ticket 01MAF11NH81ZR09V1632CR30H9
// frob:tests crates/gob-symbols/src/graph/flat.rs::SymbolGraph.resolve_typed
#[test]
fn cpp_untyped_or_unprovable_receiver_stays_name_only() {
    for src in [
        "void f() { auto w = make(); w.run(); }\n",
        "void f() { std::unique_ptr<Widget> w; w->run(); }\n",
    ] {
        let e = call_edges(&[WIDGET, ("a.cpp", src)], "run");
        let name_only: Vec<_> = e
            .iter()
            .filter(|(to, _, b)| to.is_some() && b == "NameOnly")
            .collect();
        assert_eq!(name_only.len(), 2, "{src}: {e:?}");
        assert!(
            name_only.iter().all(|(_, st, _)| *st == Status::May),
            "{e:?}"
        );
    }
}

// frob:ticket 01MAF11NH81ZR09V1632CR30H9
// frob:tests crates/gob-symbols/src/graph/flat.rs::SymbolGraph.resolve_typed
#[test]
fn cpp_typed_receiver_of_repository_class_without_the_method_falls_back_to_name_only() {
    let e = call_edges(
        &[
            WIDGET,
            ("d.hpp", "class Derived : public Widget {};\n"),
            ("a.cpp", "void f() { Derived d; d.run(); }\n"),
        ],
        "run",
    );
    assert!(
        e.iter().any(|(to, _, b)| to.is_some() && b == "NameOnly"),
        "inherited method: {e:?}"
    );
}

// frob:ticket 01MAF11NH81ZR09V1632CR30H9
// frob:tests crates/gob-symbols/src/c.rs::unit
#[test]
fn cpp_members_are_method_symbols() {
    let f = extract(
        "a.cpp",
        "namespace n { class A { public: void run() {} }; }\nvoid A::g() {}\nvoid free_fn() {}\n",
    );
    let kind = |n: &str| {
        f.symbols
            .iter()
            .find(|s| s.symref.to_string() == n)
            .map(|s| s.kind)
    };
    assert_eq!(kind("a.cpp::A.run"), Some(gob_symbols::SymbolKind::Method));
    assert_eq!(kind("a.cpp::A.g"), Some(gob_symbols::SymbolKind::Method));
    assert_eq!(
        kind("a.cpp::free_fn"),
        Some(gob_symbols::SymbolKind::Function)
    );
}
