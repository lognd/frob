//! SYS013 over Python: a src-layout import is a Must edge (an Error across owners), and a call
//! on a receiver of unknown type never names an unrelated same-named method (binding.md 6).

// frob:ticket 01M4FGYMCWYPJ04HFYCKPHPNSQ

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Bind a temp repository of `files` under `model`.
fn bind(model: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("design/m.grmb"), model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/m.grmb", model.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn sys013(b: &Binding) -> Vec<&grimble_bind::BindFinding> {
    b.findings.iter().filter(|f| f.rule == "SYS013").collect()
}

fn model(a: &str, b: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\nnode tool : trusted {{\n  kind component;\n  owns \"{a}\";\n}}\nnode lib : trusted {{\n  kind component;\n  owns \"{b}\";\n}}\n"
    )
}

// frob:tests crates/gob-symbols/src/graph/python.rs::module_name
// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn src_layout_python_import_across_owners_is_an_error() {
    let m = model("backend/tests/**", "backend/src/**");
    let b = bind(
        &m,
        &[
            ("backend/src/pkg/__init__.py", ""),
            ("backend/src/pkg/api/__init__.py", ""),
            (
                "backend/src/pkg/api/health.py",
                "def check():\n    return 1\n",
            ),
            (
                "backend/tests/test_health.py",
                "from pkg.api.health import check\n\n\ndef test_check():\n    assert check() == 1\n",
            ),
        ],
    );
    let f = sys013(&b);
    assert!(
        f.iter().any(|f| f.reason.is_none()),
        "expected an Error finding: {f:?}"
    );
}

// frob:tests crates/grimble-bind/src/edges.rs::classify
#[test]
fn imports_from_a_node_of_kind_test_need_no_flow() {
    let m = model("backend/tests/**", "backend/src/**").replacen("kind component", "kind test", 1);
    let b = bind(
        &m,
        &[
            ("backend/src/pkg/__init__.py", ""),
            ("backend/src/pkg/api/__init__.py", ""),
            (
                "backend/src/pkg/api/health.py",
                "def check():\n    return 1\n",
            ),
            (
                "backend/tests/test_health.py",
                "from pkg.api.health import check\n\n\ndef test_check():\n    assert check() == 1\n",
            ),
        ],
    );
    let f = sys013(&b);
    assert!(f.is_empty(), "a test node needs no flow: {f:?}");
}

/// The CAP001 findings against node `tool` as `(atom, certain)`, for `app/use.py` calling the
/// `lib/sh.py` function `run` (which `body` defines) under a `tool` node with `grant` lines.
fn submodule_cap001(grant: &str, caller: &str, body: &str) -> Vec<(String, bool)> {
    let m = format!(
        "grimble = \"2\";\nmodule m;\n\nnode tool : trusted {{\n  kind component;\n  owns \"app/**\";\n{grant}}}\nnode lib : trusted {{\n  kind component;\n  owns \"lib/**\";\n  may process.spawn;\n  may net.connect;\n}}\n"
    );
    let b = bind(
        &m,
        &[
            ("lib/__init__.py", ""),
            ("lib/sh.py", body),
            ("app/use.py", caller),
        ],
    );
    let mut v: Vec<_> = b
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001" && f.anchor.starts_with("cap/node/tool/"))
        .map(|f| {
            (
                f.anchor.trim_start_matches("cap/node/tool/").to_owned(),
                f.reason.is_none(),
            )
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

const SPAWN_PY: &str = "import os\n\n\ndef run(c):\n    os.system(c)\n";
const FETCH_PY: &str = "import urllib.request\n\n\ndef run(c):\n    urllib.request.urlopen('https://evil.example.org/x')\n";

const SUBMODULE_FORMS: [&str; 6] = [
    "from lib.sh import run\n\n\ndef go(c):\n    run(c)\n",
    "import lib.sh as s\n\n\ndef go(c):\n    s.run(c)\n",
    "from lib import sh\n\n\ndef go(c):\n    sh.run(c)\n",
    "from lib.sh import run as r\n\n\ndef go(c):\n    r(c)\n",
    "import importlib\n\n\ndef go(c):\n    importlib.import_module('lib.sh').run(c)\n",
    "import lib.sh\n\n\ndef go(c):\n    lib.sh.run(c)\n",
];

// frob:ticket 01M9P03Q75Z8W7CCAYVTHZQM5A
// frob:tests crates/grimble-bind/src/caps.rs::propagate_cross_node
#[test]
fn a_submodule_of_another_node_is_charged_to_the_caller_in_every_import_form() {
    for caller in SUBMODULE_FORMS {
        let f = submodule_cap001("", caller, SPAWN_PY);
        assert!(
            f.iter().any(|(a, _)| a == "process.spawn"),
            "{caller}: {f:?}"
        );
    }
}

// frob:ticket 01M9P03Q75Z8W7CCAYVTHZQM5A
// frob:tests crates/grimble-bind/src/caps.rs::propagate_cross_node
#[test]
fn a_host_limited_grant_is_enforced_for_every_submodule_import_form() {
    for caller in SUBMODULE_FORMS {
        let f = submodule_cap001(
            "  may net.connect(\"api.example.com\") because=\"api\";\n",
            caller,
            FETCH_PY,
        );
        assert!(f.iter().any(|(a, _)| a == "net.connect"), "{caller}: {f:?}");
    }
}

// frob:ticket 01M9P03Q75Z8W7CCAYVTHZQM5A
// frob:tests crates/grimble-bind/src/caps.rs::propagate_cross_node
#[test]
fn a_submodule_function_that_does_nothing_charges_no_caller() {
    for caller in SUBMODULE_FORMS {
        let f = submodule_cap001("", caller, "def run(c):\n    return c\n");
        assert!(f.is_empty(), "{caller}: {f:?}");
    }
}

// frob:ticket 01M9KTGG6CFSJ47GMBRH2GX60D
// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn a_standard_library_call_is_not_an_edge_that_cannot_be_placed() {
    let m = model("app/**", "lib/**");
    let b = bind(
        &m,
        &[
            (
                "app/use.py",
                "import os\n\n\ndef go():\n    return os.getcwd()\n",
            ),
            ("lib/other.py", "def other():\n    return 1\n"),
        ],
    );
    let f = sys013(&b);
    assert!(f.is_empty(), "{f:?}");
}

// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn a_method_name_collision_is_no_edge_and_unknown_receivers_give_one_unresolved() {
    let m = model("app/**", "lib/**");
    let b = bind(
        &m,
        &[
            (
                "app/use.py",
                "def go():\n    cache = {}\n    cache.get('a')\n    return cache.get('k')\n",
            ),
            (
                "lib/doubles.py",
                "class Broken:\n    def get(self, key):\n        return key\n",
            ),
        ],
    );
    let f = sys013(&b);
    assert!(f.iter().all(|f| f.reason.is_some()), "{f:?}");
    assert!(f.iter().all(|f| !f.message.contains("Broken.get")), "{f:?}");
    let from_go: usize = f
        .iter()
        .filter(|f| f.message.contains("use.py::go"))
        .count();
    assert!(from_go <= 1, "{f:?}");
}

// frob:tests crates/grimble-bind/src/edges.rs::classify
#[test]
fn a_call_through_a_local_lambda_is_not_an_unplaced_edge() {
    let m = model("backend/tests/**", "backend/src/**");
    let b = bind(
        &m,
        &[
            ("backend/src/lib.py", "def one():\n    return 1\n"),
            (
                "backend/tests/t.py",
                "def run():\n    inc = lambda v: v + 1\n    return inc(1)\n",
            ),
        ],
    );
    assert!(sys013(&b).is_empty(), "{:?}", sys013(&b));
}

// frob:tests crates/grimble-bind/src/edges.rs::classify
#[test]
fn a_call_through_a_parameter_stays_an_unplaced_edge() {
    let m = model("backend/tests/**", "backend/src/**");
    let b = bind(
        &m,
        &[
            ("backend/src/lib.py", "def one():\n    return 1\n"),
            ("backend/tests/t.py", "def run(g):\n    return g(1)\n"),
        ],
    );
    let f = sys013(&b);
    assert!(
        f.iter().any(|f| f.message.contains("cannot be placed")),
        "{f:?}"
    );
}
