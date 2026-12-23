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

// ---- FLOW011 over TypeScript ----

/// A TypeScript repository where `a/run.ts` calls `b/svc.ts::put`, written as `put`.
// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
fn ts_verb_repo(flow: &str, put: &str) -> Binding {
    let model = verb_model(flow).replace("b/types.py::Doc", "b/types.ts::Doc");
    bind(&[
        ("design/m.grmb", &model),
        (
            "a/run.ts",
            "import { put } from \"../b/svc\";\n\nexport function run(): void {\n  put(1);\n}\n",
        ),
        ("b/types.ts", "export interface Doc {\n  id: number;\n}\n"),
        ("b/svc.ts", put),
    ])
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::returns_data
#[test]
fn a_writes_flow_whose_typescript_callee_returns_a_value_fires() {
    let b = ts_verb_repo(
        "flow f : a writes b { sends Public; }",
        "export function put(x: number): number { return x; }\n",
    );
    let hits = fired(&b, "FLOW011");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("returns-data"));
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::returns_data
#[test]
fn a_writes_flow_whose_typescript_callee_returns_void_is_clean() {
    let b = ts_verb_repo(
        "flow f : a writes b { sends Public; }",
        "export function put(x: number): void { }\n",
    );
    assert!(of(&b, "FLOW011").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::returns_data
#[test]
fn a_writes_flow_whose_typescript_callee_returns_promise_void_is_clean() {
    let b = ts_verb_repo(
        "flow f : a writes b { sends Public; }",
        "export async function put(x: number): Promise<void> { }\n",
    );
    assert!(of(&b, "FLOW011").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::returns_data
#[test]
fn a_writes_flow_whose_typescript_return_is_unannotated_is_unresolved() {
    let b = ts_verb_repo(
        "flow f : a writes b { sends Public; }",
        "export function put(x: number) { return x; }\n",
    );
    assert!(fired(&b, "FLOW011").is_empty(), "{:?}", b.findings);
    assert_eq!(unresolved(&b, "FLOW011").len(), 1, "{:?}", b.findings);
}

// ---- FLOW017 over TypeScript ----

/// A TypeScript repository where `a/run.ts` calls `b/svc.ts::put` and `t/fake.ts` is the double.
// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
fn ts_double_repo(flow: &str, put: &str, fake: &str) -> Binding {
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ kind component; owns \"a/**\"; }}\nnode b : trusted {{ kind component; owns \"b/**\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\n{flow}\ncontract doc {{ shape \"b/types.ts::Doc\"; }}\ndouble fake_b {{ unit \"t/fake.ts::put\"; stands_for f; }}\n"
    );
    bind(&[
        ("design/m.grmb", &model),
        (
            "a/run.ts",
            "import { put } from \"../b/svc\";\n\nexport function run(): void {\n  put(1);\n}\n",
        ),
        (
            "b/types.ts",
            "export interface Doc {\n  state: string;\n  n?: number;\n}\n",
        ),
        ("b/svc.ts", put),
        ("t/fake.ts", fake),
    ])
}

const TS_PUT: &str = "export function put(x: number): number { return x; }\n";

// frob:tests crates/grimble-bind/src/flow_double.rs::compare
#[test]
fn a_typescript_fake_with_a_different_return_type_fires_signature() {
    let b = ts_double_repo(
        "flow f : a calls b { sends Public; }",
        TS_PUT,
        "export function put(x: number): string { return \"\"; }\n",
    );
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.starts_with("signature"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::compare
#[test]
fn a_typescript_fake_that_matches_the_callee_is_clean() {
    let b = ts_double_repo(
        "flow f : a calls b { sends Public; }",
        TS_PUT,
        "export function put(x: number): number { return 0; }\n",
    );
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::compare
#[test]
fn a_typescript_fake_typed_any_is_unresolved_never_clean() {
    let b = ts_double_repo(
        "flow f : a calls b { sends Public; }",
        TS_PUT,
        "export function put(x: any): number { return 0; }\n",
    );
    assert!(fired(&b, "FLOW017").is_empty(), "{:?}", b.findings);
    assert_eq!(unresolved(&b, "FLOW017").len(), 1, "{:?}", b.findings);
}

/// A `returns` flow whose fake declares its own `Doc` with `members`.
// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
fn ts_shape_repo(members: &str) -> Binding {
    let fake = format!(
        "export interface Doc {{\n{members}\n}}\nexport function put(x: number): Doc {{ throw 1; }}\n"
    );
    ts_double_repo(
        "flow f : a calls b { returns Data contract doc; }",
        "import { Doc } from \"./types\";\nexport function put(x: number): Doc { throw 1; }\n",
        &fake,
    )
}

// frob:tests crates/grimble-bind/src/flow_double.rs::shape
#[test]
fn a_typescript_fake_type_with_an_extra_member_fires_shape() {
    let b = ts_shape_repo("  state: string;\n  status: string;");
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.starts_with("shape"), "{}", hits[0].message);
    assert!(hits[0].message.contains("status"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::shape
#[test]
fn a_typescript_fake_type_missing_a_required_member_fires_shape() {
    let b = ts_shape_repo("  n?: number;");
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("state"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::shape
#[test]
fn a_typescript_fake_type_with_the_contract_members_is_clean() {
    let b = ts_shape_repo("  state: string;\n  n?: number;");
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}

// ---- FLOW017 errors over TypeScript ----

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn a_typescript_fake_throwing_an_error_the_real_never_throws_fires_error_invented() {
    let b = ts_double_repo(
        "flow f : a calls b { sends Public; }",
        "export function put(x: number): number { if (x) { throw new Gone('a'); } return x; }\n",
        "export function put(x: number): number { throw new Gone('a'); throw new Boom('b'); }\n",
    );
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.starts_with("error-invented"));
    assert!(hits[0].message.contains("Boom"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn a_typescript_fake_omitting_a_real_error_fires_error_missing() {
    let b = ts_double_repo(
        "flow f : a calls b { sends Public; }",
        "export function put(x: number): number { if (x) { throw new Gone('a'); } throw new Full('b'); }\n",
        "export function put(x: number): number { throw new Gone('a'); }\n",
    );
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.starts_with("error-missing"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn a_typescript_real_that_calls_out_is_silent_for_error_invented() {
    let b = ts_double_repo(
        "flow f : a calls b { sends Public; }",
        "export function put(x: number): number { return other(x); }\n",
        "export function put(x: number): number { throw new Boom('b'); }\n",
    );
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn typescript_builtin_errors_and_happy_path_fakes_are_clean() {
    let real = "export function put(x: number): number { if (x) { throw new Gone('a'); } throw new TypeError('v'); }\n";
    for fake in [
        "export function put(x: number): number { throw new Gone('a'); }\n",
        "export function put(x: number): number { return x; }\n",
    ] {
        let b = ts_double_repo("flow f : a calls b { sends Public; }", real, fake);
        assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
    }
}

// ---- FLOW011 (c) async-returns-nothing ----

// frob:tests crates/grimble-bind/src/flow_sig.rs::async_returns_nothing
#[test]
fn a_reads_flow_whose_python_callee_is_async_and_returns_nothing_fires() {
    let b = verb_repo(
        "flow f : a reads b { sends Public; }",
        "async def put(x: int) -> None:\n    return None\n",
    );
    let hits = fired(&b, "FLOW011");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("async-returns-nothing"));
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::async_returns_nothing
#[test]
fn a_reads_flow_whose_python_callee_is_async_and_returns_data_is_clean() {
    let b = verb_repo(
        "flow f : a reads b { sends Public; }",
        "async def put(x: int) -> int:\n    return x\n",
    );
    assert!(of(&b, "FLOW011").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::async_returns_nothing
#[test]
fn a_reads_flow_whose_python_callee_is_sync_and_returns_nothing_is_clean() {
    let b = verb_repo(
        "flow f : a reads b { sends Public; }",
        "def put(x: int) -> None:\n    return None\n",
    );
    assert!(of(&b, "FLOW011").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::async_returns_nothing
#[test]
fn a_reads_flow_whose_python_async_callee_is_unannotated_is_unresolved() {
    let b = verb_repo(
        "flow f : a reads b { sends Public; }",
        "async def put(x: int):\n    return None\n",
    );
    assert!(fired(&b, "FLOW011").is_empty(), "{:?}", b.findings);
    assert_eq!(unresolved(&b, "FLOW011").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::async_returns_nothing
#[test]
fn a_calls_flow_with_an_async_unit_callee_is_clean() {
    let b = verb_repo(
        "flow f : a calls b { sends Public; }",
        "async def put(x: int) -> None:\n    return None\n",
    );
    assert!(of(&b, "FLOW011").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::async_returns_nothing
#[test]
fn a_reads_flow_whose_typescript_callee_is_async_and_returns_nothing_fires() {
    let b = ts_verb_repo(
        "flow f : a reads b { sends Public; }",
        "export async function put(x: number): Promise<void> { }\n",
    );
    let hits = fired(&b, "FLOW011");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("async-returns-nothing"));
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::async_returns_nothing
#[test]
fn a_reads_flow_whose_typescript_callee_is_async_and_returns_data_is_clean() {
    let b = ts_verb_repo(
        "flow f : a reads b { sends Public; }",
        "export async function put(x: number): Promise<number> { return x; }\n",
    );
    assert!(of(&b, "FLOW011").is_empty(), "{:?}", b.findings);
}

/// A Rust repository where `a/run.rs` calls `b/svc.rs::put`, written as `put`.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn rs_verb_repo(flow: &str, put: &str) -> Binding {
    let model = verb_model(flow).replace("b/types.py::Doc", "b/types.rs::Doc");
    bind(&[
        ("design/m.grmb", &model),
        (
            "a/run.rs",
            "use crate::b::svc::put;\n\npub fn run() {\n    put(1);\n}\n",
        ),
        ("b/types.rs", "pub struct Doc {\n    pub id: u32,\n}\n"),
        ("b/svc.rs", put),
    ])
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::async_returns_nothing
#[test]
fn a_reads_flow_whose_rust_callee_is_async_and_returns_nothing_fires() {
    let b = rs_verb_repo(
        "flow f : a reads b { sends Public; }",
        "pub async fn put(x: u32) {}\n",
    );
    let hits = fired(&b, "FLOW011");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("async-returns-nothing"));
}

// frob:tests crates/grimble-bind/src/flow_sig.rs::async_returns_nothing
#[test]
fn a_reads_flow_whose_rust_callee_is_async_and_returns_data_is_clean() {
    let b = rs_verb_repo(
        "flow f : a reads b { sends Public; }",
        "pub async fn put(x: u32) -> u32 {\n    x\n}\n",
    );
    assert!(of(&b, "FLOW011").is_empty(), "{:?}", b.findings);
}
