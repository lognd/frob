//! The CYCLE001, LARGE001, DEAD001, VIS001 and DUP001 rule pages as an mdtest corpus, plus the acceptance tests.

// frob:ticket 01M3Z7141TW2H3HXJRK1QBHP7T

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_rules::{Finding, Severity, UnresolvedReason};
use gob_symbols::CrateDeps;
use gob_text::FileInterner;
use grimble_arch::{ArchInput, Verdict, analyze};
use grimble_bind::code::Code;

/// Write `text` at `rel` under `root`.
fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().expect("a file has a parent")).expect("mkdir");
    std::fs::write(p, text).expect("write");
}

/// A crate `name` depending on `dep` (when given) and calling its `f`.
fn krate(root: &Path, name: &str, dep: Option<&str>) {
    let deps = dep
        .map(|d| format!("{d} = {{ path = \"../{d}\" }}\n"))
        .unwrap_or_default();
    write(
        root,
        &format!("{name}/Cargo.toml"),
        &format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{deps}"
        ),
    );
    let body = match dep {
        Some(d) => format!("use {d}::f;\n\npub fn g() {{\n    f();\n}}\n\npub fn f() {{}}\n"),
        None => "pub fn f() {}\n".to_owned(),
    };
    write(root, &format!("{name}/src/lib.rs"), &body);
}

/// A crate `name` with a library file and a path dependency on each of `deps`.
// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
fn crate_with(root: &Path, name: &str, deps: &[&str]) {
    let table: Vec<String> = deps
        .iter()
        .map(|d| format!("{d} = {{ path = \"../{d}\" }}\n"))
        .collect();
    let table = table.concat();
    write(
        root,
        &format!("{name}/Cargo.toml"),
        &format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{table}"
        ),
    );
    write(root, &format!("{name}/src/lib.rs"), "pub fn f() {}\n");
}

/// `app` is leaned on by three crates (I 0.25) and depends on `core`, which depends on three leaves (I 0.75).
// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
fn unstable_core(root: &Path) {
    for user in ["p", "q", "r"] {
        crate_with(root, user, &["app"]);
    }
    crate_with(root, "core", &["x", "y", "z"]);
    for leaf in ["x", "y", "z"] {
        crate_with(root, leaf, &[]);
    }
}

/// The body shared by the owner crate's `clamp_sum` and the examples' copies (about 40 tokens).
const OWNER_BODY: &str = "    let lo = a.min(b);\n    let hi = a.max(b);\n    let mid = lo + (hi - lo) / 2;\n    mid.clamp(lo, hi)\n";

/// A package `own` whose `pub fn clamp_sum` an example may copy, and the package `app` that holds the copy.
fn owner_crate(root: &Path) {
    for name in ["own", "app"] {
        write(
            root,
            &format!("{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
    }
    write(
        root,
        "own/src/lib.rs",
        &format!("pub fn clamp_sum(a: i64, b: i64) -> i64 {{\n{OWNER_BODY}}}\n"),
    );
}

/// Analyze the repository at `root` with the `large_lines` knob.
fn run(root: &Path, large_lines: usize) -> Vec<Verdict> {
    run_dup(root, large_lines, 50, 3, &BTreeSet::new(), false)
}

/// Analyze the repository at `root` with every knob.
fn run_dup(
    root: &Path,
    large_lines: usize,
    dup_min_tokens: usize,
    dup_min_occurrences: usize,
    changed: &BTreeSet<String>,
    dup_scan: bool,
) -> Vec<Verdict> {
    run_owned(
        root,
        large_lines,
        dup_min_tokens,
        dup_min_occurrences,
        changed,
        dup_scan,
        &[],
    )
}

/// Analyze the repository at `root` with every knob and the `dup_owners` crates.
fn run_owned(
    root: &Path,
    large_lines: usize,
    dup_min_tokens: usize,
    dup_min_occurrences: usize,
    changed: &BTreeSet<String>,
    dup_scan: bool,
    owners: &[String],
) -> Vec<Verdict> {
    run_floor(
        root,
        large_lines,
        dup_min_tokens,
        dup_min_occurrences,
        changed,
        dup_scan,
        owners,
        30,
    )
}

/// Like [`run_owned`] with the `dup_min_fn_tokens` floor given.
#[allow(clippy::too_many_arguments)]
fn run_floor(
    root: &Path,
    large_lines: usize,
    dup_min_tokens: usize,
    dup_min_occurrences: usize,
    changed: &BTreeSet<String>,
    dup_scan: bool,
    owners: &[String],
    dup_min_fn_tokens: usize,
) -> Vec<Verdict> {
    let walked = gob_walk::walk(root, &gob_walk::WalkConfig::default()).expect("walk");
    let code = Code::build(root, &walked.files);
    let graph = grimble_bind::edges::build_graph(root, &code);
    let mut deps = CrateDeps::new(root);
    let crates: BTreeMap<String, String> = walked
        .files
        .iter()
        .filter_map(|f| deps.crate_of(&f.path).map(|c| (f.path.clone(), c)))
        .collect();
    let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
    let index = root.join(".git/frob/dup-index");
    let edges = grimble_arch::manifest_edges(root, &mut deps, &crates.values().cloned().collect());
    analyze(&ArchInput {
        graph: &graph,
        crates: &crates,
        crate_edges: &edges,
        large_lines,
        dup_min_tokens,
        dup_min_occurrences,
        read: &read,
        dup_index: index.is_dir().then_some(index.as_path()),
        changed,
        dup_scan,
        dup_owners: owners,
        dup_min_fn_tokens,
        is_engine_entry: &|_| false,
    })
    .findings
}

/// A repository where `a` and `b` import each other.
fn cyclic(root: &Path) {
    krate(root, "a", Some("b"));
    krate(root, "b", Some("a"));
}

/// Run one example and keep the findings of the page's rule.
fn runner(case: &gob_mdtest::Case) -> Vec<Finding> {
    // frob:tests crates/grimble-arch/src/rules/cycle001.rs::Cycle001
    // frob:tests crates/grimble-arch/src/rules/large001.rs::Large001
    // frob:tests crates/grimble-arch/src/rules/dead001.rs::Dead001
    // frob:tests crates/grimble-arch/src/rules/vis001.rs::Vis001
    // frob:tests crates/grimble-arch/src/rules/dup001.rs::Dup001
    // frob:tests crates/grimble-arch/src/rules/dup003.rs::Dup003
    // frob:tests crates/grimble-arch/src/rules/dup004.rs::Dup004
    // frob:tests crates/grimble-arch/src/rules/dup006.rs::Dup006
    // frob:tests crates/grimble-arch/src/rules/dup005.rs::Dup005
    // frob:tests crates/grimble-arch/src/rules/stab001.rs::Stab001
    // frob:tests crates/grimble-arch/src/rules/hist001.rs::Hist001
    // frob:tests crates/grimble-arch/src/rules/hist002.rs::Hist002
    // frob:tests crates/grimble-arch/src/rules/hist003.rs::Hist003
    // frob:tests crates/grimble-arch/src/rules/hist004.rs::Hist004
    if case.rule.as_str().starts_with("HIST") {
        return hist_runner(case);
    }
    // frob:tests crates/grimble-arch/src/rules/dup007.rs::Dup007
    if case.rule.as_str() == "DUP007" {
        return alone_runner(case);
    }
    // frob:tests crates/grimble-arch/src/rules/coh005.rs::Coh005
    if case.rule.as_str() == "COH005" {
        return envy_runner(case);
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    let words = case.config.as_deref().unwrap_or("");
    let has = |w: &str| words.split_whitespace().any(|x| x == w);
    if has("cycle") {
        cyclic(root);
    } else if has("chain") {
        krate(root, "a", Some("b"));
        krate(root, "b", None);
    }
    if has("unstable") {
        unstable_core(root);
    } else if has("stable") {
        crate_with(root, "core", &[]);
    }
    let owners = if has("owner") {
        owner_crate(root);
        vec!["own".to_owned()]
    } else {
        Vec::new()
    };
    write(root, &case.file_name, &case.text);
    let limit = if has("small") || has("big") { 3 } else { 400 };
    let mut files = FileInterner::new();
    // DUP004 is scoped to changed files: the example's own file is the changed one.
    let changed = BTreeSet::from([case.file_name.clone()]);
    run_owned(root, limit, 50, 3, &changed, true, &owners)
        .into_iter()
        .filter(|f| f.rule == case.rule.as_str())
        .filter_map(|f| f.into_finding(&mut files))
        .collect()
}

// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
/// The history a HIST example describes, as transactions of the nodes `app` and `billing` in a busy window.
///
/// `hidden` and `claim` give 12 shared transactions (and 10 alone each), `quiet` none; `related` declares a flow,
/// `tests` makes `billing` part of `app`, `shallow` makes the history unreadable.
fn hist_facts(words: &str) -> grimble_arch::CochangeFacts {
    let has = |w: &str| words.split_whitespace().any(|x| x == w);
    if has("hub") || has("few") {
        return hub_facts(words);
    }
    if has("fixy") || has("steady") {
        return fix_facts(words);
    }
    let tx = |i: usize, nodes: &[&str]| grimble_arch::HistTx {
        key: format!("T{i}"),
        nodes: nodes.iter().map(|n| (*n).to_owned()).collect(),
        fix: false,
        conventional: true,
    };
    let mut window = Vec::new();
    let shared = if has("quiet") { 0 } else { 12 };
    let alone = if has("quiet") { 22 } else { 10 };
    for i in 0..shared {
        window.push(tx(i, &["app", "billing"]));
    }
    for i in 0..alone {
        window.push(tx(100 + i, &["app"]));
        window.push(tx(200 + i, &["billing"]));
    }
    for i in 0..200 {
        window.push(tx(300 + i, &["elsewhere"]));
    }
    let file = "design/model.grmb";
    grimble_arch::CochangeFacts {
        history: if has("shallow") {
            grimble_arch::History::Unresolved("history-shallow".to_owned())
        } else {
            grimble_arch::History::Window(window)
        },
        nodes: ["app", "billing"]
            .iter()
            .map(|n| ((*n).to_owned(), file.to_owned()))
            .collect(),
        edges: if has("related") {
            BTreeSet::from([("app".to_owned(), "billing".to_owned())])
        } else {
            BTreeSet::new()
        },
        contained: if has("tests") {
            BTreeSet::from([("billing".to_owned(), "app".to_owned())])
        } else {
            BTreeSet::new()
        },
        claims: if has("claim") {
            vec![grimble_arch::ClaimPair {
                claim: "apart".to_owned(),
                stated: "never app depends on billing".to_owned(),
                from: "app".to_owned(),
                to: "billing".to_owned(),
                file: file.to_owned(),
            }]
        } else {
            Vec::new()
        },
        bug_hotspot: false,
    }
}

// frob:ticket 01MB9EGAQZAWRN1Q6XMPRQCD2E
/// The history a HIST003 example describes: node `core` changes with four partners (`hub`) or three (`few`), each pair
/// sharing 12 transactions, in a window of 200 more transactions of `elsewhere`; `shallow` makes it unreadable.
fn hub_facts(words: &str) -> grimble_arch::CochangeFacts {
    let has = |w: &str| words.split_whitespace().any(|x| x == w);
    let partners: Vec<String> = (0..if has("hub") { 4 } else { 3 })
        .map(|p| format!("part{p}"))
        .collect();
    let tx = |i: usize, nodes: &[&str]| grimble_arch::HistTx {
        key: format!("T{i}"),
        nodes: nodes.iter().map(|n| (*n).to_owned()).collect(),
        fix: false,
        conventional: true,
    };
    let mut window = Vec::new();
    for (p, name) in partners.iter().enumerate() {
        for i in 0..12 {
            window.push(tx(p * 100 + i, &["core", name]));
        }
        for i in 12..22 {
            window.push(tx(p * 100 + i, &[name]));
        }
    }
    for i in 0..10 {
        window.push(tx(900 + i, &["core"]));
    }
    for i in 0..200 {
        window.push(tx(1000 + i, &["elsewhere"]));
    }
    let file = "design/model.grmb";
    grimble_arch::CochangeFacts {
        history: if has("shallow") {
            grimble_arch::History::Unresolved("history-shallow".to_owned())
        } else {
            grimble_arch::History::Window(window)
        },
        nodes: partners
            .iter()
            .map(String::as_str)
            .chain(["core"])
            .map(|n| (n.to_owned(), file.to_owned()))
            .collect(),
        edges: BTreeSet::new(),
        contained: BTreeSet::new(),
        claims: Vec::new(),
        bug_hotspot: false,
    }
}

// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
/// The history a HIST004 example describes: four nodes of 40 transactions each, fixes 10, 12, 14 and (`fixy`) 30 or
/// (`steady`) 16 for `core`; `plain` gives no Conventional Commits subject; `shallow` makes the history unreadable.
fn fix_facts(words: &str) -> grimble_arch::CochangeFacts {
    let has = |w: &str| words.split_whitespace().any(|x| x == w);
    let names = ["core", "api", "store", "ui"];
    let fixes = [if has("fixy") { 30 } else { 16 }, 10, 12, 14];
    let mut window = Vec::new();
    for (n, (name, f)) in names.iter().zip(fixes).enumerate() {
        for i in 0..40 {
            window.push(grimble_arch::HistTx {
                key: format!("T{}", n * 100 + i),
                nodes: BTreeSet::from([(*name).to_owned()]),
                fix: i < f,
                conventional: !has("plain"),
            });
        }
    }
    let file = "design/model.grmb";
    grimble_arch::CochangeFacts {
        history: if has("shallow") {
            grimble_arch::History::Unresolved("history-shallow".to_owned())
        } else {
            grimble_arch::History::Window(window)
        },
        nodes: names
            .iter()
            .map(|n| ((*n).to_owned(), file.to_owned()))
            .collect(),
        edges: BTreeSet::new(),
        contained: BTreeSet::new(),
        claims: Vec::new(),
        bug_hotspot: true,
    }
}

// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
/// Run one HIST example: the page's words describe the history, so no git repository is needed.
fn hist_runner(case: &gob_mdtest::Case) -> Vec<Finding> {
    let facts = hist_facts(case.config.as_deref().unwrap_or(""));
    let mut report = grimble_arch::ArchReport::default();
    grimble_arch::analyze_history(&facts, &mut report);
    let mut files = FileInterner::new();
    report
        .findings
        .into_iter()
        .filter(|f| f.rule == case.rule.as_str())
        .filter_map(|f| f.into_finding(&mut files))
        .collect()
}

// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV
/// Run one COH005 example: the page's words describe the unit's accesses, so no symbol graph is needed.
///
/// `envy` is a unit with 1 own and 6 foreign accesses (5 distinct members of `order.rs`, 1 of `other.rs`), `own` one
/// that only uses its own members, `hidden` adds 40 accesses whose owner is unresolved.
fn envy_runner(case: &gob_mdtest::Case) -> Vec<Finding> {
    let words = case.config.as_deref().unwrap_or("");
    let has = |w: &str| words.split_whitespace().any(|x| x == w);
    let access = |module: &str, member: &str| grimble_arch::ForeignAccess {
        module: module.to_owned(),
        member: member.to_owned(),
    };
    let foreign = if has("envy") {
        vec![
            access("order.rs", "id"),
            access("order.rs", "name"),
            access("order.rs", "total"),
            access("order.rs", "tax"),
            access("order.rs", "ship"),
            access("other.rs", "0"),
        ]
    } else {
        Vec::new()
    };
    let facts = grimble_arch::EnvyFacts {
        units: vec![grimble_arch::EnvyUnit {
            name: format!("{}::report", case.file_name),
            file: case.file_name.clone(),
            range: (0, 0),
            own: usize::from(has("envy")) + 2 * usize::from(has("own")),
            foreign,
            unresolved: if has("hidden") { 40 } else { 0 },
            external: 0,
        }],
    };
    let mut report = grimble_arch::ArchReport::default();
    grimble_arch::analyze_envy(&facts, &mut report);
    let mut files = FileInterner::new();
    report
        .findings
        .into_iter()
        .filter(|f| f.rule == case.rule.as_str())
        .filter_map(|f| f.into_finding(&mut files))
        .collect()
}

// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK
/// Run one DUP007 example: the page's words say which of two clones changed (`alone` the first only, `both` both).
fn alone_runner(case: &gob_mdtest::Case) -> Vec<Finding> {
    let words = case.config.as_deref().unwrap_or("");
    let has = |w: &str| words.split_whitespace().any(|x| x == w);
    let unit = |name: &str, changed: bool| grimble_arch::CloneUnit {
        name: format!("{}::{name}", case.file_name),
        file: case.file_name.clone(),
        range: (0, 0),
        base_shape: 7,
        changed,
    };
    let facts = grimble_arch::CloneAloneFacts {
        units: vec![
            unit("first", has("alone") || has("both")),
            unit("second", has("both")),
        ],
    };
    let mut report = grimble_arch::ArchReport::default();
    grimble_arch::analyze_clone_alone(&facts, &mut report);
    let mut files = FileInterner::new();
    report
        .findings
        .into_iter()
        .filter(|f| f.rule == case.rule.as_str())
        .filter_map(|f| f.into_finding(&mut files))
        .collect()
}

gob_mdtest::mdtest!(dir = "src/rules", runner = runner);

#[test]
fn cycle_names_both_crates() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let dir = tempfile::tempdir().expect("tempdir");
    cyclic(dir.path());
    let found: Vec<_> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "CYCLE001")
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert!(
        found[0].message.contains('a') && found[0].anchor.contains("a,b"),
        "{found:?}"
    );
}

// frob:ticket 01M61G1Y62DQKF195X9JWEYWT8
#[test]
fn dead001_counts_a_sole_function_value_as_reached() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "src/lib.rs",
        "fn double(x: u32) -> u32 {\n    x * 2\n}\n\npub fn run(v: Vec<u32>) -> Vec<u32> {\n    v.into_iter().map(double).collect()\n}\n",
    );
    let found: Vec<_> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "DEAD001")
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

// frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
#[test]
fn dead001_counts_a_function_named_in_an_object_table_as_reached() {
    // frob:tests crates/grimble-arch/src/dead.rs::check
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "src/h.mjs",
        "function runA(r) { return r; }\nfunction runB(r) { return r; }\nfunction lone(r) { return r; }\nconst RUNNERS = { a: runA, runB };\nexport function respond(r) { return RUNNERS[r.mode](r); }\n",
    );
    let found: Vec<String> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "DEAD001")
        .map(|f| f.message)
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("lone"), "{found:?}");
}

// frob:ticket 01M98T29CWQZNV6MDHM7YTFTZP
#[test]
fn dead001_counts_a_call_site_with_one_candidate_as_reached() {
    // frob:tests crates/grimble-arch/src/dead.rs::name_only_fanout
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "src/m.py",
        "class A:\n    def _hook(self):\n        pass\n\ndef run(x):\n    x._hook()\n",
    );
    let found: Vec<_> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "DEAD001")
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn dead_through_may_edge_is_unresolved() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "src/m.py",
        "class A:\n    def _hook(self):\n        pass\n\nclass B:\n    def _hook(self):\n        pass\n\ndef run(x):\n    x._hook()\n",
    );
    let found: Vec<_> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "DEAD001")
        .collect();
    assert!(!found.is_empty(), "no verdict at all");
    for f in &found {
        assert_eq!(f.severity, Severity::Unresolved, "{f:?}");
        assert!(matches!(
            f.reason,
            Some(UnresolvedReason::EdgeMay | UnresolvedReason::EdgeUnknown)
        ));
    }
}

#[test]
fn called_unexported_go_function_is_not_dead() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "a.go",
        "package a\n\nfunc helper() int {\n\treturn 1\n}\n\nfunc caller() int {\n\treturn helper()\n}\n\nfunc main() {\n\tcaller()\n}\n",
    );
    let found: Vec<_> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "DEAD001")
        .collect();
    assert!(
        found.iter().all(|f| !f.message.contains("`helper`")),
        "{found:?}"
    );
}

// frob:ticket 01M7BSMQWJ77EENS87BQBQWFB4
#[test]
fn called_private_c_and_java_functions_are_not_dead() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "a.c",
        "static int chelper(void) { return 1; }\nint ccaller(void) { return chelper(); }\nint main(void) { return ccaller(); }\n",
    );
    write(
        dir.path(),
        "A.java",
        "class A {\n  private static int jhelper() { return 1; }\n  static int jcaller() { return jhelper(); }\n  public static void main(String[] a) { jcaller(); }\n}\n",
    );
    let found: Vec<_> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "DEAD001")
        .collect();
    for name in ["chelper", "jhelper"] {
        assert!(
            found.iter().all(|f| !f.message.contains(name)),
            "{name}: {found:?}"
        );
    }
}

/// A host with fixed subject counts.
struct Fixed;

impl grimble_arch::host::ArchHost for Fixed {
    fn arch_subjects_of(&self, id: &str) -> usize {
        id.len()
    }
}

#[test]
fn host_binds_and_converts() {
    // frob:tests crates/gob-rules/src/rule_set.rs::rule_crate
    // frob:tests crates/grimble-arch/src/host.rs::ArchHost.arch_subjects_of
    // frob:tests crates/grimble-verdict/src/lib.rs::Verdict.into_finding
    assert_eq!(grimble_arch::rules::bind::<Fixed>().len(), 17);
    assert_eq!(
        grimble_arch::host::ArchHost::arch_subjects_of(&Fixed, "DEAD001"),
        7
    );
    let dir = tempfile::tempdir().expect("tempdir");
    cyclic(dir.path());
    let mut files = FileInterner::new();
    let converted: Vec<_> = run(dir.path(), 0)
        .into_iter()
        .filter_map(|f| f.into_finding(&mut files))
        .collect();
    assert!(converted.iter().any(|f| f.rule.as_str() == "CYCLE001"));
}

/// A repository with no source units marks all five rules not applicable instead of vacuous.
#[test]
fn empty_repository_makes_the_rules_not_applicable() {
    let dir = tempfile::tempdir().expect("tempdir");
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let code = Code::build(dir.path(), &walked.files);
    let graph = grimble_bind::edges::build_graph(dir.path(), &code);
    let crates = BTreeMap::new();
    let read = |_: &str| None;
    let edges = grimble_arch::CrateEdges::new();
    let report = analyze(&ArchInput {
        graph: &graph,
        crates: &crates,
        crate_edges: &edges,
        large_lines: 100,
        dup_min_tokens: 50,
        dup_min_occurrences: 3,
        read: &read,
        dup_index: None,
        changed: &BTreeSet::new(),
        dup_scan: false,
        dup_owners: &[],
        dup_min_fn_tokens: 30,
        is_engine_entry: &|_| false,
    });
    let ids: Vec<_> = report.not_applicable.keys().copied().collect();
    assert_eq!(
        ids,
        [
            "CYCLE001", "DEAD001", "DUP001", "DUP002", "DUP003", "DUP004", "DUP005", "DUP006",
            "LARGE001", "STAB001", "VIS001"
        ]
    );
}

/// A repository with only TypeScript units makes `VIS001` (Rust-only) not applicable, and nothing else.
// frob:tests crates/grimble-arch/src/lib.rs::analyze
#[test]
fn a_repository_without_rust_makes_vis001_not_applicable_beside_the_rules_with_nothing_to_judge() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "src/a.ts",
        "import { b } from \"./b\";\nexport function a(): number { return b(); }\n",
    );
    write(
        dir.path(),
        "src/b.ts",
        "export function b(): number { return 1; }\n",
    );
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let code = Code::build(dir.path(), &walked.files);
    let graph = grimble_bind::edges::build_graph(dir.path(), &code);
    let crates = BTreeMap::new();
    let root = dir.path().to_path_buf();
    let read = move |p: &str| std::fs::read_to_string(root.join(p)).ok();
    let edges = grimble_arch::CrateEdges::new();
    let report = analyze(&ArchInput {
        graph: &graph,
        crates: &crates,
        crate_edges: &edges,
        large_lines: 100,
        dup_min_tokens: 50,
        dup_min_occurrences: 3,
        read: &read,
        dup_index: None,
        changed: &BTreeSet::new(),
        dup_scan: false,
        dup_owners: &[],
        dup_min_fn_tokens: 30,
        is_engine_entry: &|_| false,
    });
    let ids: Vec<_> = report.not_applicable.keys().copied().collect();
    assert_eq!(
        ids,
        ["DEAD001", "DUP004", "DUP005", "DUP006", "STAB001", "VIS001"]
    );
}

/// A Rust repository with no `pub` free function left to judge makes `VIS001` not applicable.
// frob:tests crates/grimble-arch/src/lib.rs::analyze
#[test]
fn a_rust_repository_without_pub_free_functions_makes_vis001_not_applicable() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "Cargo.toml",
        "[package]\nname = \"solo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        dir.path(),
        "src/lib.rs",
        "fn helper() {}\n\nfn other() {\n    helper();\n}\n",
    );
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let code = Code::build(dir.path(), &walked.files);
    let graph = grimble_bind::edges::build_graph(dir.path(), &code);
    let mut deps = CrateDeps::new(dir.path());
    let crates: BTreeMap<String, String> = walked
        .files
        .iter()
        .filter_map(|f| deps.crate_of(&f.path).map(|c| (f.path.clone(), c)))
        .collect();
    let read = |_: &str| None;
    let edges =
        grimble_arch::manifest_edges(dir.path(), &mut deps, &crates.values().cloned().collect());
    let report = analyze(&ArchInput {
        graph: &graph,
        crates: &crates,
        crate_edges: &edges,
        large_lines: 0,
        dup_min_tokens: 50,
        dup_min_occurrences: 3,
        read: &read,
        dup_index: None,
        changed: &BTreeSet::new(),
        dup_scan: false,
        dup_owners: &[],
        dup_min_fn_tokens: 30,
        is_engine_entry: &|_| false,
    });
    assert!(report.not_applicable.contains_key("VIS001"));
}

/// The findings of `rule` over the repository at `root`.
fn of_rule(root: &Path, rule: &str) -> Vec<Verdict> {
    run(root, 0)
        .into_iter()
        .filter(|f| f.rule == rule)
        .collect()
}

/// A package `a` whose `helper` sits in a private module, used only inside `a`.
fn narrow(root: &Path) {
    krate(root, "a", None);
    write(
        root,
        "a/src/lib.rs",
        "mod inner {\n    pub fn helper() {}\n}\n\npub fn api() {\n    inner::helper();\n}\n",
    );
}

#[test]
fn vis_fires_when_only_its_own_package_uses_the_item() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let dir = tempfile::tempdir().expect("tempdir");
    narrow(dir.path());
    let found = of_rule(dir.path(), "VIS001");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Error);
}

#[test]
fn vis_is_unresolved_on_an_unknown_edge_from_outside() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let dir = tempfile::tempdir().expect("tempdir");
    narrow(dir.path());
    krate(dir.path(), "b", None);
    write(
        dir.path(),
        "b/src/lib.rs",
        "pub fn q(x: u8) {\n    x.helper();\n}\n",
    );
    let found = of_rule(dir.path(), "VIS001");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Unresolved);
    assert_eq!(found[0].reason, Some(UnresolvedReason::EdgeUnknown));
}

#[test]
fn vis_is_clean_for_an_item_re_exported_from_the_crate_root() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let dir = tempfile::tempdir().expect("tempdir");
    krate(dir.path(), "a", None);
    write(
        dir.path(),
        "a/src/lib.rs",
        "mod inner {\n    pub fn helper() {}\n}\n\npub use crate::inner::helper;\n",
    );
    assert!(of_rule(dir.path(), "VIS001").is_empty());
}

/// Six lines of arithmetic, valid as TypeScript and Python, with `n` to tell copies apart in name only.
fn block(n: usize) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for i in 1..=6 {
        writeln!(
            out,
            "x{n}{i} = alpha{n} + beta{n} * gamma{n} - delta{n} + {i};"
        )
        .ok();
    }
    out
}

/// The same six lines for every copy, so the copies are exact.
fn exact_block() -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for i in 1..=6 {
        writeln!(out, "x{i} = alpha + beta * gamma - delta + {i};").ok();
    }
    out
}

/// The `DUP001` findings over the repository at `root`.
fn dup_findings(root: &Path) -> Vec<Verdict> {
    of_rule(root, "DUP001")
}

/// Three copies of a block of about 60 tokens across a TypeScript and a Python file give one finding listing every site.
// frob:tests crates/grimble-arch/src/dup.rs::check
// frob:tests crates/grimble-arch/src/lib.rs::analyze
#[test]
fn three_copies_across_two_languages_make_one_dup_finding() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "src/a.ts",
        &format!("export function a() {{}}\n{}", exact_block()),
    );
    write(
        dir.path(),
        "src/b.ts",
        &format!("export function b() {{}}\n{}", exact_block()),
    );
    write(
        dir.path(),
        "tools/c.py",
        &format!("def c():\n    pass\n{}", exact_block()),
    );
    let found = dup_findings(dir.path());
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Error);
    for site in ["src/a.ts:2", "src/b.ts:2", "tools/c.py:3"] {
        assert!(found[0].message.contains(site), "{site} missing: {found:?}");
    }
    assert!(found[0].message.starts_with("3 copies"), "{found:?}");
}

/// Two copies are below the default of three occurrences and give no finding.
// frob:tests crates/grimble-arch/src/dup.rs::check
// frob:tests crates/grimble-arch/src/lib.rs::analyze
#[test]
fn two_copies_make_no_dup_finding() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "src/a.ts",
        &format!("export function a() {{}}\n{}", exact_block()),
    );
    write(
        dir.path(),
        "src/b.ts",
        &format!("export function b() {{}}\n{}", exact_block()),
    );
    assert!(dup_findings(dir.path()).is_empty());
}

/// Copies that only rename identifiers are found once, at the renamed rung, as DUP002 and not DUP001.
// frob:tests crates/grimble-arch/src/dup.rs::check
#[test]
fn renamed_copies_are_reported_at_r2() {
    let dir = tempfile::tempdir().expect("tempdir");
    for (i, n) in [1, 2, 3].into_iter().enumerate() {
        write(dir.path(), &format!("src/f{i}.ts"), &block(n));
    }
    let found = of_rule(dir.path(), "DUP002");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].anchor.starts_with("R2:"), "{found:?}");
    assert_eq!(found[0].severity, Severity::Error);
    assert!(
        dup_findings(dir.path()).is_empty(),
        "renamed copies are not DUP001"
    );
}

/// Test files, comments and import lines do not count toward a clone.
// frob:tests crates/grimble-arch/src/dup.rs::check
#[test]
fn tests_are_not_lexed() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "src/a.ts", &exact_block());
    write(dir.path(), "src/b.ts", &exact_block());
    write(dir.path(), "tests/c.test.ts", &exact_block());
    assert!(dup_findings(dir.path()).is_empty());
}

/// How many `DUP001` findings the walk at `root` yields for a token and occurrence threshold.
fn dup001_count(root: &Path, tokens: usize, occ: usize) -> usize {
    run_dup(root, 400, tokens, occ, &BTreeSet::new(), false)
        .iter()
        .filter(|f| f.rule == "DUP001")
        .count()
}

/// The `DUP001` thresholds come from the input: two copies fire at 2 occurrences, and 0 tokens or a huge window turns the rule off.
// frob:tests crates/grimble-arch/src/dup.rs::check
// frob:tests crates/grimble-arch/src/lib.rs::analyze
#[test]
fn dup_thresholds_come_from_the_input() {
    let dir = tempfile::tempdir().expect("tempdir");
    for name in ["a", "b"] {
        write(
            dir.path(),
            &format!("src/{name}.ts"),
            &format!("export function f() {{}}\n{}", exact_block()),
        );
    }
    assert_eq!(dup001_count(dir.path(), 50, 3), 0);
    let two = run_dup(dir.path(), 400, 50, 2, &BTreeSet::new(), false);
    assert_eq!(two.len(), 1, "{two:?}");
    assert_eq!(dup001_count(dir.path(), 0, 2), 0);
    assert_eq!(dup001_count(dir.path(), 50, 1), 0);
    assert_eq!(dup001_count(dir.path(), usize::MAX, 2), 0);
    assert_eq!(dup001_count(dir.path(), 50, usize::MAX), 0);
}

/// The body shared by the `DUP004` acceptance tests, with its statements in the given order.
fn shaped(name: &str, order: [usize; 4]) -> String {
    let stmts = [
        "let v1 = a + b * c - a;",
        "let v2 = v1 * b + c - a;",
        "let v3 = v2 * v1 + b - c;",
        "let v4 = v3 + v2 * v1 - a + b;",
    ];
    let body: Vec<_> = order.iter().map(|&i| format!("    {}", stmts[i])).collect();
    format!(
        "pub fn {name}(a: i64, b: i64, c: i64) -> i64 {{\n{}\n    v4 * 2\n}}\n",
        body.join("\n")
    )
}

/// The `DUP004` findings of a repo with `a.rs` and `b.rs`, given which files count as changed.
fn dup004(changed: &[&str]) -> Vec<Verdict> {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "src/a.rs", &shaped("first", [0, 1, 2, 3]));
    write(dir.path(), "src/b.rs", &shaped("second", [3, 2, 1, 0]));
    let changed: BTreeSet<String> = changed.iter().map(|c| (*c).to_owned()).collect();
    run_dup(dir.path(), 400, 20, 3, &changed, false)
        .into_iter()
        .filter(|f| f.rule == "DUP004")
        .collect()
}

#[test]
fn dup004_finds_a_reordered_copy_in_a_changed_file() {
    // frob:tests crates/grimble-arch/src/rules/dup004.rs::Dup004
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let found = dup004(&["src/b.rs"]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].file, "src/b.rs");
}

#[test]
fn dup004_is_silent_when_no_member_changed() {
    // frob:tests crates/grimble-arch/src/rules/dup004.rs::Dup004
    assert!(dup004(&["src/other.rs"]).is_empty());
    assert!(dup004(&[]).is_empty());
}

/// The `DUP005` findings of a repo with a reordered pair, with the scan on or off and nothing changed.
fn dup005(scan: bool) -> Vec<Verdict> {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "src/a.rs", &shaped("first", [0, 1, 2, 3]));
    write(dir.path(), "src/b.rs", &shaped("second", [3, 2, 1, 0]));
    run_dup(dir.path(), 400, 20, 3, &BTreeSet::new(), scan)
        .into_iter()
        .filter(|f| f.rule == "DUP005")
        .collect()
}

#[test]
fn dup005_scans_the_whole_repo_without_a_changed_set() {
    // frob:tests crates/grimble-arch/src/rules/dup005.rs::Dup005
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let found = dup005(true);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].file, "src/a.rs");
}

#[test]
fn dup005_is_off_unless_the_scan_is_requested() {
    // frob:tests crates/grimble-arch/src/rules/dup005.rs::Dup005
    assert!(dup005(false).is_empty());
}

#[test]
fn dup005_anchor_is_stable_so_a_baseline_keeps_matching() {
    // frob:tests crates/grimble-arch/src/rules/dup005.rs::Dup005
    let first = dup005(true);
    let second = dup005(true);
    assert_eq!(first[0].anchor, second[0].anchor);
    assert!(first[0].anchor.starts_with("S:"));
}

/// The `DEAD001` verdict messages over `root` when `is_entry` names the engine entry points.
fn dead_messages(root: &Path, is_entry: &dyn Fn(&str) -> bool) -> Vec<String> {
    let walked = gob_walk::walk(root, &gob_walk::WalkConfig::default()).expect("walk");
    let code = Code::build(root, &walked.files);
    let graph = grimble_bind::edges::build_graph(root, &code);
    let crates = BTreeMap::new();
    let read = |_: &str| None;
    let edges = grimble_arch::CrateEdges::new();
    let report = analyze(&ArchInput {
        graph: &graph,
        crates: &crates,
        crate_edges: &edges,
        large_lines: 0,
        dup_min_tokens: 0,
        dup_min_occurrences: 0,
        read: &read,
        dup_index: None,
        changed: &BTreeSet::new(),
        dup_scan: false,
        dup_owners: &[],
        dup_min_fn_tokens: 30,
        is_engine_entry: is_entry,
    });
    report
        .findings
        .into_iter()
        .filter(|f| f.rule == "DEAD001")
        .map(|f| f.message)
        .collect()
}

/// A C# message the engine calls (`Update`) is a live root, while an unreferenced helper still fires.
// frob:ticket 01M5F8MNMXE10ZQFN7BRA0V3XC
// frob:tests crates/grimble-arch/src/rules/dead001.rs::Dead001
#[test]
fn dead001_treats_engine_entry_points_as_live_roots() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "Assets/Player.cs",
        "class Player\n{\n    void Update() { }\n    void Helper() { }\n}\n",
    );
    let without = dead_messages(dir.path(), &|_| false);
    assert!(
        without.iter().any(|m| m.contains("`Update`")),
        "{without:?}"
    );
    let with = dead_messages(dir.path(), &|n| n == "Update");
    assert!(!with.iter().any(|m| m.contains("`Update`")), "{with:?}");
    assert!(with.iter().any(|m| m.contains("`Helper`")), "{with:?}");
}

/// The clone index directory is absent outside a git checkout.
// frob:tests crates/grimble-arch/src/lib.rs::dup_index_dir
#[test]
fn dup_index_dir_is_none_outside_git() {
    let tmp = tempfile::tempdir().expect("tmp");
    assert!(grimble_arch::dup_index_dir(tmp.path()).is_none());
}

/// LARGE001 on a file the walk lists but cannot read is Unresolved, not a silent skip.
#[test]
fn large_on_an_unreadable_file_is_unresolved() {
    // frob:tests crates/grimble-arch/src/large.rs::check
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    krate(root, "a", None);
    let walked = gob_walk::walk(root, &gob_walk::WalkConfig::default()).expect("walk");
    let code = Code::build(root, &walked.files);
    let graph = grimble_bind::edges::build_graph(root, &code);
    let crates: BTreeMap<String, String> = BTreeMap::new();
    let read = |_: &str| None;
    let edges = grimble_arch::CrateEdges::new();
    let found = analyze(&ArchInput {
        graph: &graph,
        crates: &crates,
        crate_edges: &edges,
        large_lines: 3,
        dup_min_tokens: 50,
        dup_min_occurrences: 3,
        read: &read,
        dup_index: None,
        changed: &BTreeSet::new(),
        dup_scan: false,
        dup_owners: &[],
        dup_min_fn_tokens: 30,
        is_engine_entry: &|_| false,
    })
    .findings;
    assert!(
        found
            .iter()
            .any(|f| f.rule == "LARGE001" && f.severity == Severity::Unresolved),
        "{found:?}"
    );
}

/// The `VIS001` or `DEAD001` messages naming `name` over `root`.
fn naming(root: &Path, rule: &str, name: &str) -> Vec<Verdict> {
    let needle = format!("`{name}`");
    of_rule(root, rule)
        .into_iter()
        .filter(|f| f.message.contains(&needle))
        .collect()
}

#[test]
fn vis_counts_a_cfg_gated_pair_once_when_another_package_uses_it() {
    // frob:tests crates/grimble-arch/src/vis.rs::judge
    let dir = tempfile::tempdir().expect("tempdir");
    krate(dir.path(), "a", None);
    write(
        dir.path(),
        "a/src/lib.rs",
        "mod inner {\n    #[cfg(unix)]\n    pub fn gated() {}\n    #[cfg(not(unix))]\n    pub fn gated() {}\n}\n\npub use crate::inner::gated as _reexport_marker;\n",
    );
    krate(dir.path(), "b", Some("a"));
    write(
        dir.path(),
        "b/src/lib.rs",
        "pub fn g() {\n    a::gated();\n}\n",
    );
    assert!(naming(dir.path(), "VIS001", "gated").is_empty());
}

#[test]
fn dead_flags_mutual_recursion_and_functions_only_dead_code_calls() {
    // frob:tests crates/grimble-arch/src/dead.rs::settled_reach
    let dir = tempfile::tempdir().expect("tempdir");
    krate(dir.path(), "a", None);
    write(
        dir.path(),
        "a/src/lib.rs",
        "pub fn api() {\n    used();\n}\n\nfn used() {\n    deeper();\n}\n\nfn deeper() {}\n\nfn ping() {\n    pong();\n}\n\nfn pong() {\n    ping();\n}\n\nfn top() {\n    leaf();\n}\n\nfn leaf() {}\n",
    );
    for dead in ["ping", "pong", "top", "leaf"] {
        assert_eq!(naming(dir.path(), "DEAD001", dead).len(), 1, "{dead}");
    }
    for live in ["used", "deeper"] {
        assert!(naming(dir.path(), "DEAD001", live).is_empty(), "{live}");
    }
}

// frob:ticket 01M999P2C6XKRKR6R1B3JFP6JX
#[test]
fn dead_counts_a_function_named_twice_by_one_unit_as_one_target() {
    // frob:tests crates/grimble-arch/src/dead.rs::value_fanout
    let dir = tempfile::tempdir().expect("tempdir");
    krate(dir.path(), "a", None);
    write(
        dir.path(),
        "a/src/lib.rs",
        "fn double(x: u32) -> u32 {\n    x * 2\n}\n\npub fn run(v: Vec<u32>) -> (Vec<u32>, Vec<u32>) {\n    (v.clone().into_iter().map(double).collect(), v.into_iter().map(double).collect())\n}\n",
    );
    assert!(naming(dir.path(), "DEAD001", "double").is_empty());
}

// frob:ticket 01M9BQE8A59S0RQPDC2P3KPVNZ
#[test]
fn dead_keeps_same_named_functions_of_different_modules_apart_by_their_written_path() {
    // frob:tests crates/grimble-arch/src/dead.rs::value_key
    let dir = tempfile::tempdir().expect("tempdir");
    krate(dir.path(), "a", None);
    write(
        dir.path(),
        "a/src/lib.rs",
        "mod x {\n    pub(crate) fn stem(s: &str) -> usize {\n        s.len()\n    }\n}\n\nmod y {\n    pub(crate) fn stem(s: &str) -> usize {\n        s.len() + 1\n    }\n}\n\npub fn run(v: Vec<&str>) -> (Vec<usize>, Vec<usize>) {\n    (v.iter().copied().map(x::stem).collect(), v.into_iter().map(y::stem).collect())\n}\n",
    );
    assert!(naming(dir.path(), "DEAD001", "stem").is_empty());
}

// frob:ticket 01M999P2C6XKRKR6R1B3JFP6JX
#[test]
fn dead_counts_cfg_gated_variants_of_one_function_as_one_target() {
    // frob:tests crates/grimble-arch/src/dead.rs::name_only_fanout
    let dir = tempfile::tempdir().expect("tempdir");
    krate(dir.path(), "a", None);
    write(
        dir.path(),
        "a/src/lib.rs",
        "mod imp {\n    #[cfg(feature = \"x\")]\n    pub(super) fn run() {}\n\n    #[cfg(not(feature = \"x\"))]\n    pub(super) fn run() {}\n}\n\npub fn go() {\n    imp::run();\n}\n",
    );
    assert!(naming(dir.path(), "DEAD001", "run").is_empty());
}

// frob:ticket 01M999P2STBADNNYD4C886CGF4
#[test]
fn dead_follows_a_super_path_call_to_the_parent_module() {
    // frob:tests crates/gob-symbols/src/graph.rs::resolve_relative
    let dir = tempfile::tempdir().expect("tempdir");
    krate(dir.path(), "a", None);
    write(
        dir.path(),
        "a/src/lib.rs",
        "pub mod m;\n\npub fn api() {\n    m::inner::go();\n}\n",
    );
    write(
        dir.path(),
        "a/src/m/mod.rs",
        "pub mod inner;\n\nfn helper() {}\n\nfn other() {}\n",
    );
    write(
        dir.path(),
        "a/src/m/inner.rs",
        "pub fn go() {\n    super::helper();\n}\n",
    );
    assert!(naming(dir.path(), "DEAD001", "helper").is_empty());
    assert_eq!(naming(dir.path(), "DEAD001", "other").len(), 1);
}

// frob:ticket 01M999P2STBADNNYD4C886CGF4
#[test]
fn dead_prefers_the_type_declared_in_the_callers_own_file() {
    // frob:tests crates/gob-symbols/src/graph.rs::prefer_own_file_type
    let dir = tempfile::tempdir().expect("tempdir");
    krate(dir.path(), "a", None);
    write(
        dir.path(),
        "a/src/lib.rs",
        "mod one;\nmod two;\n\npub fn api() {\n    one::go();\n    two::go();\n}\n",
    );
    for module in ["one", "two"] {
        write(
            dir.path(),
            &format!("a/src/{module}.rs"),
            "struct Lines(u32);\n\nimpl Lines {\n    fn of(n: u32) -> Self {\n        Self(n)\n    }\n\n    fn first(&self) -> u32 {\n        self.0\n    }\n}\n\npub fn go() -> u32 {\n    let l = Lines::of(1);\n    l.first()\n}\n",
        );
    }
    let of = naming(dir.path(), "DEAD001", "of");
    assert!(of.is_empty(), "{of:?}");
    assert!(naming(dir.path(), "DEAD001", "first").is_empty());
}

#[test]
fn large_ignores_tests_and_does_not_count_a_trailing_newline() {
    // frob:tests crates/grimble-arch/src/large.rs::check
    let dir = tempfile::tempdir().expect("tempdir");
    krate(dir.path(), "a", None);
    write(
        dir.path(),
        "a/src/lib.rs",
        "pub fn three() {\n    one();\n}\n\n#[test]\nfn long_test() {\n    one();\n    one();\n    one();\n}\n\nfn one() {}\n",
    );
    let found = run(dir.path(), 3);
    assert!(!found.iter().any(|f| f.rule == "LARGE001"), "{found:?}");
    let found = run(dir.path(), 2);
    assert!(
        found
            .iter()
            .any(|f| f.rule == "LARGE001" && f.message.contains("`three`"))
    );
    assert!(
        !found
            .iter()
            .any(|f| f.rule == "LARGE001" && f.message.contains("long_test"))
    );
}

#[test]
fn a_single_file_with_no_edges_still_runs_the_other_rules() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    krate(root, "a", None);
    write(root, "a/src/lib.rs", "pub fn api() {}\n\nfn unused() {}\n");
    let walked = gob_walk::walk(root, &gob_walk::WalkConfig::default()).expect("walk");
    let code = Code::build(root, &walked.files);
    let graph = grimble_bind::edges::build_graph(root, &code);
    let crates: BTreeMap<String, String> = BTreeMap::new();
    let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
    let edges = grimble_arch::CrateEdges::new();
    let report = analyze(&ArchInput {
        graph: &graph,
        crates: &crates,
        crate_edges: &edges,
        large_lines: 400,
        dup_min_tokens: 50,
        dup_min_occurrences: 3,
        read: &read,
        dup_index: None,
        changed: &BTreeSet::new(),
        dup_scan: false,
        dup_owners: &[],
        dup_min_fn_tokens: 30,
        is_engine_entry: &|_| false,
    });
    for id in ["LARGE001", "DEAD001", "DUP001"] {
        assert!(!report.not_applicable.contains_key(id), "{id}");
    }
    assert!(report.findings.iter().any(|f| f.rule == "DEAD001"));
}

/// The DEAD001 findings over a one-file crate holding `text`.
fn dead_findings(text: &str) -> Vec<Verdict> {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "src/lib.rs", text);
    run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "DEAD001")
        .collect()
}

// frob:ticket 01M97NZ7496QYB09CGB678VVS5
#[test]
fn dead001_same_named_types_in_sibling_modules_keep_self_calls_must() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let found = dead_findings(
        "pub mod a {\n    pub struct Cx;\n    impl Cx {\n        pub fn run(&self) {\n            self.emit();\n        }\n        fn emit(&self) {}\n    }\n}\n\npub mod b {\n    pub struct Cx;\n    impl Cx {\n        pub fn run(&self) {\n            self.emit();\n        }\n        fn emit(&self) {}\n    }\n}\n",
    );
    assert!(found.is_empty(), "{found:?}");
}

// frob:ticket 01M97NZ8B1ZDR4F02PBCAAYP81
#[test]
fn dead001_struct_level_attribute_names_a_function() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let found = dead_findings(
        "#[error(\"x{}\", other_text(1))]\npub struct S;\n\nfn other_text(n: u32) -> u32 {\n    n\n}\n",
    );
    assert!(found.is_empty(), "{found:?}");
}

// frob:ticket 01M97NZ8B1ZDR4F02PBCAAYP81
#[test]
fn dead001_variant_attribute_names_a_function_once() {
    // frob:tests crates/grimble-arch/src/lib.rs::analyze
    let found = dead_findings(
        "pub enum E {\n    #[error(\"x{}\", other_text(1))]\n    A,\n}\n\nfn other_text(n: u32) -> u32 {\n    n\n}\n",
    );
    assert!(found.is_empty(), "{found:?}");
}

/// The `DUP006` findings of an `own` owner crate and an `app` crate holding `app_body`, with `owners` listed.
fn dup006(app_body: &str, owners: &[String]) -> Vec<Verdict> {
    let dir = tempfile::tempdir().expect("tempdir");
    owner_crate(dir.path());
    write(dir.path(), "app/src/lib.rs", app_body);
    run_owned(dir.path(), 400, 50, 3, &BTreeSet::new(), false, owners)
        .into_iter()
        .filter(|f| f.rule == "DUP006")
        .collect()
}

/// A renamed copy of the owner crate's `clamp_sum`.
const COPY: &str = "pub fn mid(x: i64, y: i64) -> i64 {\n    let m = x.min(y);\n    let n = x.max(y);\n    let k = m + (n - m) / 2;\n    k.clamp(m, n)\n}\n";

#[test]
fn dup006_reports_a_renamed_copy_of_an_owner_function() {
    // frob:tests crates/grimble-arch/src/rules/dup006.rs::Dup006
    // frob:tests crates/grimble-arch/src/lib.rs::check_dup_owner
    let found = dup006(COPY, &["own".to_owned()]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].file, "app/src/lib.rs");
    assert!(found[0].anchor.starts_with("O:"));
}

#[test]
fn dup006_is_off_without_owners() {
    // frob:tests crates/grimble-arch/src/rules/dup006.rs::Dup006
    assert!(dup006(COPY, &[]).is_empty());
}

/// The DUP006 findings over `root` for `owners` at a `dup_min_fn_tokens` of `floor`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn dup006_count(root: &Path, owners: &[String], floor: usize) -> usize {
    run_floor(root, 400, 50, 3, &BTreeSet::new(), false, owners, floor)
        .iter()
        .filter(|f| f.rule == "DUP006")
        .count()
}

#[test]
fn dup006_skips_a_function_under_dup_min_fn_tokens() {
    // frob:tests crates/grimble-arch/src/lib.rs::check_dup_owner
    // frob:ticket 01M9XZ9KFZN6DHA4H7VSCJZ26M
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    let owners = ["own".to_owned()];
    let dir = tempfile::tempdir().expect("tempdir");
    owner_crate(dir.path());
    write(dir.path(), "app/src/lib.rs", COPY);
    assert_eq!(dup006_count(dir.path(), &owners, 30), 1);
    assert_eq!(dup006_count(dir.path(), &owners, 10_000), 0);
    assert_eq!(dup006_count(dir.path(), &owners, 0), 0);
}

/// `STAB001` reports the unstable edge of a manifest graph, naming both crates and the delta.
// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
// frob:tests crates/grimble-arch/src/lib.rs::check_stab
// frob:tests crates/grimble-arch/src/stab.rs::manifest_edges
#[test]
fn stab001_reports_the_unstable_edge_from_manifests() {
    let dir = tempfile::tempdir().expect("tempdir");
    unstable_core(dir.path());
    crate_with(dir.path(), "app", &["core"]);
    let found: Vec<_> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "STAB001")
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].file, "app/Cargo.toml");
    assert!(found[0].message.contains("delta") || found[0].message.contains("allowed"));
    assert!(found[0].message.contains("core"), "{}", found[0].message);
}

/// A dev-dependency edge never counts toward stability.
// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
// frob:tests crates/grimble-arch/src/stab.rs::manifest_edges
#[test]
fn stab001_ignores_dev_dependencies() {
    let dir = tempfile::tempdir().expect("tempdir");
    unstable_core(dir.path());
    write(
        dir.path(),
        "app/Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dev-dependencies]\ncore = { path = \"../core\" }\n",
    );
    write(dir.path(), "app/src/lib.rs", "pub fn f() {}\n");
    let found: Vec<_> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "STAB001")
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

// frob:ticket 01M97NZ8B1ZDR4F02PBCAAYP81
#[test]
fn dead001_counts_a_bare_decorator_as_reached() {
    // frob:tests crates/grimble-arch/src/dead.rs::check
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "src/m.py",
        "def _deco(f):\n    return f\n\n@_deco\ndef run():\n    pass\n\nclass A:\n    @_deco\n    def go(self):\n        pass\n\ndef _unused(f):\n    return f\n\ndef main():\n    run()\n    A().go()\n",
    );
    let found: Vec<String> = run(dir.path(), 0)
        .into_iter()
        .filter(|f| f.rule == "DEAD001")
        .map(|f| f.message)
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("_unused"), "{found:?}");
}
