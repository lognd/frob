//! Signature facts across owners (language-v2.md L14): FLOW010 `flow-mediator-leak` and the
//! signature reasons of FLOW011 (`returns-data`, `contract-wrong-side`).

// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Bind a repository made of `files`; the model is `design/m.grmb`.
fn bind(files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    let mut model = ModelFiles::new();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        if std::path::Path::new(rel)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("grmb"))
        {
            model = model.with_file(rel, text.as_bytes().to_vec());
        }
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn of<'b>(b: &'b Binding, rule: &str) -> Vec<&'b grimble_bind::BindFinding> {
    b.findings.iter().filter(|f| f.rule == rule).collect()
}

fn fired<'b>(b: &'b Binding, rule: &str) -> Vec<&'b grimble_bind::BindFinding> {
    of(b, rule)
        .into_iter()
        .filter(|f| f.reason.is_none())
        .collect()
}

fn unresolved<'b>(b: &'b Binding, rule: &str) -> Vec<&'b grimble_bind::BindFinding> {
    of(b, rule)
        .into_iter()
        .filter(|f| f.reason.is_some())
        .collect()
}

// ---- FLOW010 ----

/// The model of `web depends on db only via api` with `api`'s surface in `facade`.
fn leak_model(facade: &str, surface: bool) -> String {
    let surface = if surface {
        format!("surface \"{facade}::*\"; ")
    } else {
        String::new()
    };
    format!(
        "grimble = \"2\";\nmodule m;\nnode web : trusted {{ kind component; owns \"web/**\"; }}\nnode api : trusted {{ kind component; owns \"api/**\"; {surface}}}\nnode db : trusted {{ kind component; owns \"db/**\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\nflow w : web calls api {{ sends Public; }}\nclaim c {{ web depends on db only via api; }}\n"
    )
}

const PY_ROW: &str = "class AccountRow:\n    id: int\n";
const RS_ROW: &str = "pub struct AccountRow {\n    pub id: u32,\n}\n";

/// A Python repository whose `api/facade.py` is `facade`.
fn py_repo(facade: &str, surface: bool) -> Binding {
    let model = leak_model("api/facade.py", surface);
    bind(&[
        ("design/m.grmb", &model),
        ("web/__init__.py", ""),
        ("web/page.py", "def show():\n    return 1\n"),
        ("db/__init__.py", ""),
        ("db/models.py", PY_ROW),
        ("api/__init__.py", ""),
        ("api/facade.py", facade),
    ])
}

/// A Rust repository whose `api/facade.rs` is `facade`.
fn rs_repo(facade: &str) -> Binding {
    let model = leak_model("api/facade.rs", true);
    bind(&[
        ("design/m.grmb", &model),
        ("web/page.rs", "pub fn show() {}\n"),
        ("db/models.rs", RS_ROW),
        ("api/facade.rs", facade),
    ])
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::mediator_leaks
#[test]
fn python_mediator_returning_the_object_type_fires() {
    let b = py_repo("def get_account(i: int) -> AccountRow:\n    pass\n", true);
    let hits = fired(&b, "FLOW010");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(
        hits[0].message.contains("returns `AccountRow`"),
        "{}",
        hits[0].message
    );
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::mediator_leaks
#[test]
fn python_mediator_taking_the_object_type_fires() {
    let b = py_repo("def save(r: AccountRow) -> None:\n    pass\n", true);
    let hits = fired(&b, "FLOW010");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("takes `AccountRow`"));
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::mediator_leaks
#[test]
fn python_mediator_returning_its_own_dto_is_clean() {
    let b = py_repo(
        "class AccountDto:\n    id: int\n\n\ndef get_account(i: int) -> AccountDto:\n    pass\n",
        true,
    );
    assert!(of(&b, "FLOW010").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::field_seen
#[test]
fn a_public_field_of_the_mediators_type_naming_the_object_type_fires() {
    let b = py_repo(
        "class Out:\n    row: AccountRow\n\n\ndef get_account() -> Out:\n    pass\n",
        true,
    );
    let hits = fired(&b, "FLOW010");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("public field"));
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::mediator_leaks
#[test]
fn rust_mediator_returning_the_object_type_fires() {
    let b = rs_repo("pub fn get_account() -> AccountRow {\n    todo!()\n}\n");
    let hits = fired(&b, "FLOW010");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::mediator_leaks
#[test]
fn rust_mediator_returning_its_own_dto_is_clean() {
    let b = rs_repo(
        "pub struct AccountDto {\n    pub id: u32,\n}\n\npub fn get_account() -> AccountDto {\n    todo!()\n}\n",
    );
    assert!(of(&b, "FLOW010").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/sig_index.rs::resolve
#[test]
fn a_type_no_file_declares_is_unresolved_not_clean() {
    let b = py_repo("def get_account() -> Mystery:\n    pass\n", true);
    assert!(fired(&b, "FLOW010").is_empty(), "{:?}", b.findings);
    assert_eq!(unresolved(&b, "FLOW010").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/sig_index.rs::resolve
#[test]
fn an_any_parameter_is_unresolved_not_clean() {
    let b = py_repo("def put(x: Any) -> None:\n    pass\n", true);
    assert_eq!(unresolved(&b, "FLOW010").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/sig_index.rs::resolve
#[test]
fn a_missing_python_annotation_is_unresolved_not_clean() {
    let b = py_repo("def get_account():\n    pass\n", true);
    assert_eq!(unresolved(&b, "FLOW010").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::surface_units
#[test]
fn a_mediator_with_no_surface_is_unresolved_not_clean() {
    let b = py_repo("def get_account() -> None:\n    pass\n", false);
    assert!(fired(&b, "FLOW010").is_empty(), "{:?}", b.findings);
    assert_eq!(unresolved(&b, "FLOW010").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::surface_units
#[test]
fn a_private_unit_of_the_surface_is_not_read() {
    let b = py_repo("def _get() -> AccountRow:\n    pass\n", true);
    assert!(of(&b, "FLOW010").is_empty(), "{:?}", b.findings);
}

// ---- FLOW011 ----

/// A model where `a` calls into `b` with the given flow line and contract.
fn verb_model(flow: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ kind component; owns \"a/**\"; }}\nnode b : trusted {{ kind component; owns \"b/**\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\n{flow}\ncontract doc {{ shape \"b/types.py::Doc\"; }}\n"
    )
}

/// A repository where `a/run.py` calls `b/svc.py::put`, written as `put`.
fn verb_repo(flow: &str, put: &str) -> Binding {
    let model = verb_model(flow);
    bind(&[
        ("design/m.grmb", &model),
        ("a/__init__.py", ""),
        (
            "a/run.py",
            "from b.svc import put\n\n\ndef run():\n    return put(1)\n",
        ),
        ("b/__init__.py", ""),
        ("b/types.py", "class Doc:\n    id: int\n"),
        ("b/svc.py", put),
    ])
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::returns_data
#[test]
fn a_writes_flow_whose_callee_returns_a_value_fires() {
    let b = verb_repo(
        "flow f : a writes b { sends Public; }",
        "def put(x: int) -> int:\n    return x\n",
    );
    let hits = fired(&b, "FLOW011");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("returns-data"));
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::returns_data
#[test]
fn a_writes_flow_whose_callee_returns_nothing_is_clean() {
    let b = verb_repo(
        "flow f : a writes b { sends Public; }",
        "def put(x: int) -> None:\n    return None\n",
    );
    assert!(of(&b, "FLOW011").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::returns_data
#[test]
fn a_writes_flow_whose_callee_return_is_unannotated_is_unresolved() {
    let b = verb_repo(
        "flow f : a writes b { sends Public; }",
        "def put(x: int):\n    return x\n",
    );
    assert!(fired(&b, "FLOW011").is_empty(), "{:?}", b.findings);
    assert_eq!(unresolved(&b, "FLOW011").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::wrong_side
#[test]
fn a_sends_contract_only_returned_by_the_callee_fires() {
    let b = verb_repo(
        "flow f : a calls b { sends Data contract doc; }",
        "from b.types import Doc\n\n\ndef put(x: int) -> Doc:\n    return Doc()\n",
    );
    let hits = fired(&b, "FLOW011");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("contract-wrong-side"));
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::wrong_side
#[test]
fn a_sends_contract_taken_by_the_callee_is_clean() {
    let b = verb_repo(
        "flow f : a calls b { sends Data contract doc; }",
        "from b.types import Doc\n\n\ndef put(x: Doc) -> None:\n    return None\n",
    );
    assert!(of(&b, "FLOW011").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::wrong_side
#[test]
fn a_returns_contract_only_taken_by_the_callee_fires() {
    let b = verb_repo(
        "flow f : a calls b { returns Data contract doc; }",
        "from b.types import Doc\n\n\ndef put(x: Doc) -> None:\n    return None\n",
    );
    assert_eq!(fired(&b, "FLOW011").len(), 1, "{:?}", b.findings);
}

// ---- TypeScript (ticket 01MADM91Q2GGCYEGQEXXFBFSVG) ----

/// A TypeScript repository whose `api/facade.ts` is `facade`.
// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
fn ts_repo(facade: &str) -> Binding {
    let model = leak_model("api/facade.ts", true);
    bind(&[
        ("design/m.grmb", &model),
        (
            "web/page.ts",
            "export function show(): number { return 1; }\n",
        ),
        (
            "db/models.ts",
            "export interface AccountRow {\n  id: number;\n}\n",
        ),
        ("api/facade.ts", facade),
    ])
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::mediator_leaks
#[test]
fn typescript_mediator_returning_the_object_type_fires() {
    let b =
        ts_repo("export async function getAccount(i: number): Promise<AccountRow> { throw 1; }\n");
    let hits = fired(&b, "FLOW010");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(
        hits[0].message.contains("returns `AccountRow`"),
        "{}",
        hits[0].message
    );
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::mediator_leaks
#[test]
fn typescript_mediator_returning_its_own_dto_is_clean() {
    let b = ts_repo(
        "export interface AccountDto { id: number }\nexport function getAccount(i: number): AccountDto { throw 1; }\n",
    );
    assert!(of(&b, "FLOW010").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::mediator_leaks
#[test]
fn a_typescript_parameter_typed_any_is_unresolved_not_clean() {
    let b = ts_repo("export function save(r: any): void {}\n");
    assert!(fired(&b, "FLOW010").is_empty(), "{:?}", b.findings);
    assert_eq!(unresolved(&b, "FLOW010").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::mediator_leaks
#[test]
fn an_unexported_typescript_unit_of_the_surface_is_not_read() {
    let b = ts_repo("function getAccount(): AccountRow { throw 1; }\n");
    assert!(of(&b, "FLOW010").is_empty(), "{:?}", b.findings);
}
