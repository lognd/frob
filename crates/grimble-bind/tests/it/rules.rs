//! The SYS rule pages of `src/rules/*.md` as an mdtest corpus. A `grmb` example is the model
//! of a small fixed repository; a `rust` example edits an end of an acked flow, so the drift
//! rules (SYS007 and SYS008) compare it with the lock the ack wrote.

// frob:ticket 01M48R04HAG82FJV1T77Z6YH8P

use std::path::Path;

use gob_lock::LockFile;
use gob_rules::Finding;
use gob_text::FileInterner;
use grimble_bind::ack::{AckRequest, plan_ack};
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// The model the drift examples start from: one flow between two owned crates.
const DRIFT_MODEL: &str = r#"grimble = "2";
module m;

node p : trusted { owns "p/**"; }
node c : trusted { owns "c/**"; }
node d : trusted { owns "design/**"; }

flow f : p writes c {
  sends Public;
}
"#;

/// A body big enough to be a stable binding unit.
const BIG: &str = "{ let mut total = x; for i in 0..x { total = total + i * 2; } if total > 10 { total - 1 } else { total + 1 } }";

/// A Python file that opens a file, spawns a process and listens on a socket.
const PY: &str = "import socket\nimport subprocess\n\ndef go():\n    with open(\"/etc/hosts\") as f:\n        f.read()\n    subprocess.run([\"ls\"])\n    s = socket.socket()\n    s.listen()\n";

/// A ledger approving `fs.read` of node `a` on `src/lib.rs` only.
const GRANT_LEDGER: &str = r#"[[grant]]
node = "node/a"
atom = "fs.read"
args = []
selectors = ['"src/lib.rs"']
attester = "me@example.com"
reason = "initial"
at = "2026-10-02T00:00:00Z"
"#;

/// The files every `grmb` example finds beside its model.
fn fixed_files(web: bool) -> Vec<(&'static str, String)> {
    let mut files = vec![
        ("src/lib.rs", "pub fn run() {}\n".to_owned()),
        ("src/loose.rs", "pub fn loose() {}\n".to_owned()),
        ("a/lib.rs", "pub fn send() {}\n".to_owned()),
        ("b/lib.rs", "pub fn recv() {}\n".to_owned()),
        (
            "tests/t.rs",
            "#[test]\nfn it_works() {\n    assert!(true);\n}\n\n#[test]\nfn asserts_nothing() {}\n"
                .to_owned(),
        ),
        ("docs/spec.md", "# spec\n".to_owned()),
    ];
    if web {
        files.push((
            "src/api/svc.ts",
            "export function svc() { return 1; }\n".to_owned(),
        ));
        files.push((
            "src/ui/app.ts",
            "import { svc } from \"../api/svc\";\nexport function app() { return svc(); }\n"
                .to_owned(),
        ));
    }
    files
}

/// Write `text` at `rel` under `root`.
fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().expect("a file has a parent")).expect("mkdir");
    std::fs::write(p, text).expect("write");
}

/// Bind the repository at `root`.
fn bind(root: &Path, modeled: &[String]) -> Binding {
    bind_with(root, modeled, false)
}

/// [`bind`] with `[grimble] reach = "component"` on or off.
// frob:ticket 01MA229YD4XYRCH68AG3B2K7NV
fn bind_with(root: &Path, modeled: &[String], reach: bool) -> Binding {
    let walked = gob_walk::walk(root, &gob_walk::WalkConfig::default()).expect("walk");
    let mut model = ModelFiles::new().with_component_reach(reach);
    let models = walked
        .files
        .iter()
        .filter(|f| Path::new(&f.path).extension().is_some_and(|e| e == "grmb"));
    for f in models {
        model = model.with_file(&f.path, std::fs::read(root.join(&f.path)).expect("read"));
    }
    grimble_bind::bind(&BindInput {
        root,
        entries: &walked.files,
        model: &model,
        modeled,
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// The findings of `binding` for `rule`, as pipeline findings.
fn findings_of(binding: &Binding, rule: &gob_rules::RuleId) -> Vec<Finding> {
    let mut files = FileInterner::new();
    binding
        .findings
        .iter()
        .filter(|f| f.rule == rule.as_str())
        .cloned()
        .filter_map(|f| f.into_finding(&mut files))
        .collect()
}

/// Ack the two units of the drift repository at `root` so the lock holds the current digests.
fn ack_flow(root: &Path) {
    let plan = plan_ack(
        &bind(root, &[]),
        root,
        &AckRequest {
            targets: vec!["p/lib.rs::emit".to_owned(), "c/lib.rs::take".to_owned()],
            all: false,
            reason: Some("initial".to_owned()),
            renames: Vec::new(),
            actor: "Me <me@example.com>".to_owned(),
            at: "2026-10-02T00:00:00Z".to_owned(),
        },
    )
    .expect("ack plan");
    let lock: &LockFile = &plan.plan.lock;
    lock.save(&root.join("grimble.lock")).expect("save lock");
}

/// CLAIM005 fixture: a secret environment value is printed.
const TAINT_PY: &str = "import os\n\n\ndef redact(v):\n    return \"***\"\n\n\ndef go():\n    tok = os.environ[\"API_TOKEN\"]\n    print(tok)\n";

/// CLAIM005 fixture: the same value routed through the declassify symbol.
const TAINT_OK_PY: &str = "import os\n\n\ndef redact(v):\n    return \"***\"\n\n\ndef go():\n    tok = os.environ[\"API_TOKEN\"]\n    print(redact(tok))\n";

// frob:ticket 01M9A2G5CHK0S29DJPTTF9C9W4
/// CLAIM005 fixture: a `//` inside a string literal before the sink does not hide the leak.
const TAINT_URL_PY: &str = "import os\n\n\ndef redact(v):\n    return \"***\"\n\n\ndef go():\n    tok = os.environ[\"API_TOKEN\"]\n    print(\"http://host/\", tok)\n";

// frob:ticket 01M9A2G5CHK0S29DJPTTF9C9W4
/// CLAIM005 fixture: the secret read, the sink and the tainted name appear only inside a docstring, a comment and a string.
const TAINT_FORGED_PY: &str = "import os\n\n\ndef redact(v):\n    return \"***\"\n\n\ndef go():\n    \"\"\"tok = os.environ[\"API_TOKEN\"]; print(tok)\"\"\"\n    note = \"tok = os.environ['API_TOKEN']\"\n    # print(os.environ[\"API_TOKEN\"])\n    print(\"print(tok)\")\n    return note\n";

// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
/// VMOD021 fixture: a hypothesis property test whose generated value reaches a call, a second kind beside `tests/t.rs`.
const PROP_PY: &str = "from hypothesis import given, strategies as st\n\n\n@given(st.integers())\ndef test_prop(n):\n    r = abs(n)\n    assert r >= 0\n";

// frob:ticket 01MA229YD4XYRCH68AG3B2K7NV
/// VMOD018 fixture: a unit, a test that calls it and a test that does not.
const REACH_PY: &str = "from work import run\n\n\ndef test_run():\n    assert run() == 1\n\n\ndef test_other():\n    assert 1 == 1\n";

/// FLOW010 fixture: `web` reaches `db` only via `api`; `api`'s surface returns `db`'s row type (a leak)
/// or its own DTO (the honest twin).
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn write_sig_repo(root: &Path, leak: bool) {
    write(root, "web/__init__.py", "");
    write(
        root,
        "web/page.py",
        "from api.facade import get_account\n\n\ndef show():\n    return get_account(1)\n",
    );
    write(root, "db/__init__.py", "");
    write(root, "db/models.py", "class AccountRow:\n    id: int\n");
    write(root, "api/__init__.py", "");
    let facade = if leak {
        "from db.models import AccountRow\n\n\ndef get_account(i: int) -> AccountRow:\n    return AccountRow()\n"
    } else {
        "class AccountDto:\n    id: int\n\n\ndef get_account(i: int) -> AccountDto:\n    return AccountDto()\n"
    };
    write(root, "api/facade.py", facade);
}

/// Run one example and keep the findings of the page's rule.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn runner(case: &gob_mdtest::Case) -> Vec<Finding> {
    // frob:tests crates/grimble-bind/src/rules/cap001.rs::Cap001
    // frob:tests crates/grimble-bind/src/rules/claim005.rs::Claim005
    // frob:tests crates/grimble-bind/src/rules/cap002.rs::Cap002
    // frob:tests crates/grimble-bind/src/rules/cap005.rs::Cap005
    // frob:tests crates/grimble-bind/src/rules/sys001.rs::Sys001
    // frob:tests crates/grimble-bind/src/rules/sys002.rs::Sys002
    // frob:tests crates/grimble-bind/src/rules/sys003.rs::Sys003
    // frob:tests crates/grimble-bind/src/rules/sys004.rs::Sys004
    // frob:tests crates/grimble-bind/src/rules/sys005.rs::Sys005
    // frob:tests crates/grimble-bind/src/rules/sys007.rs::Sys007
    // frob:tests crates/grimble-bind/src/rules/sys008.rs::Sys008
    // frob:tests crates/grimble-bind/src/rules/sys010.rs::Sys010
    // frob:tests crates/grimble-bind/src/rules/sys011.rs::Sys011
    // frob:tests crates/grimble-bind/src/rules/sys012.rs::Sys012
    // frob:tests crates/grimble-bind/src/rules/sys013.rs::Sys013
    // frob:tests crates/grimble-bind/src/rules/sys014.rs::Sys014
    // frob:tests crates/grimble-bind/src/rules/vmod018.rs::Vmod018
    // frob:tests crates/grimble-bind/src/rules/plan046.rs::Plan046
    // frob:tests crates/grimble-bind/src/rules/flow010.rs::Flow010
    // frob:tests crates/grimble-bind/src/rules/flow006.rs::Flow006
    // frob:tests crates/grimble-bind/src/rules/flow007.rs::Flow007
    // frob:tests crates/grimble-bind/src/rules/flow018.rs::Flow018
    // frob:tests crates/grimble-bind/src/rules/flow012.rs::Flow012
    // frob:tests crates/grimble-bind/src/rules/vmod021.rs::Vmod021
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    let words = case.config.as_deref().unwrap_or("");
    let has = |w: &str| words.split_whitespace().any(|x| x == w);
    if case.language == "rust" {
        write(root, "design/m.grmb", DRIFT_MODEL);
        write(
            root,
            "p/lib.rs",
            &format!("pub fn emit(x: u32) -> u32 {BIG}\n"),
        );
        write(
            root,
            "c/lib.rs",
            &format!("pub fn take(x: u32) -> u32 {BIG}\n"),
        );
        ack_flow(root);
        write(root, &case.file_name, &case.text);
        return findings_of(&bind(root, &[]), &case.rule);
    }
    for (rel, text) in fixed_files(has("web")) {
        write(root, rel, &text);
    }
    if has("shape") {
        write(
            root,
            "a/types.rs",
            "pub struct Doc {\n    pub id: u32,\n}\n",
        );
    }
    if has("py") {
        write(root, "src/x.py", PY);
    }
    if has("reach") {
        write(root, "work.py", "def run():\n    return 1\n");
        write(root, "tests/test_w.py", REACH_PY);
    }
    if has("prop") {
        write(root, "tests/test_p.py", PROP_PY);
    }
    if has("taint") {
        write(root, "src/x.py", TAINT_PY);
    }
    if has("taintok") {
        write(root, "src/x.py", TAINT_OK_PY);
    }
    if has("tainturl") {
        write(root, "src/x.py", TAINT_URL_PY);
    }
    if has("taintforged") {
        write(root, "src/x.py", TAINT_FORGED_PY);
    }
    if has("surface") || has("surfaceok") {
        write(root, "api/__init__.py", "");
        write(root, "api/ledger.py", "def debit():\n    return 1\n");
        write(root, "api/routes.py", "def route():\n    return 1\n");
        write(root, "jobs/__init__.py", "");
        let call = if has("surface") {
            "from api.ledger import debit\n\n\ndef run():\n    return debit()\n"
        } else {
            "from api.routes import route\n\n\ndef run():\n    return route()\n"
        };
        write(root, "jobs/run.py", call);
    }
    if has("seamab") {
        write(root, "a/__init__.py", "");
        write(
            root,
            "a/run.py",
            "from b.api import route\n\n\ndef run():\n    return route()\n",
        );
        write(root, "b/__init__.py", "");
        write(root, "b/api.py", "def route():\n    return 1\n");
        write(root, "b/inner.py", "def helper():\n    return 1\n");
    }
    if has("sigleak") || has("sigtwin") {
        write_sig_repo(root, has("sigleak"));
    }
    if has("grants") {
        write(
            root,
            "frob.toml",
            "[evidence]\nattesters = [\"me@example.com\"]\n",
        );
        write(root, "grimble.grants.toml", GRANT_LEDGER);
    }
    write(root, &case.file_name, &case.text);
    for extra in &case.files {
        write(root, &extra.file_name, &extra.text);
    }
    let modeled = if has("modeled") {
        vec!["\"src/**\" & lang(rust)".to_owned()]
    } else {
        Vec::new()
    };
    findings_of(&bind_with(root, &modeled, has("reach")), &case.rule)
}

gob_mdtest::mdtest!(dir = "src/rules", runner = runner);
