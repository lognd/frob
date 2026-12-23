//! Seam drift (language-v2.md slice L20): FLOW021 `flow-seam-drift` against the signature digests
//! that `grimble ack flow/NAME` records in `grimble.lock` (`[[seam_pin]]`).

// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6

use grimble_bind::ack::{AckRequest, plan_ack};
use grimble_bind::{BindFinding, BindInput, Binding};
use grimble_model::ModelFiles;

const MODEL: &str = "grimble = \"2\";\nmodule m;\nnode a : trusted { kind component; owns \"a/**\"; }\nnode b : trusted { kind component; owns \"b/**\"; }\nnode d : trusted { owns \"design/**\"; }\nflow f : a calls b { sends Public; }\n";
const RUN: &str = "from b.svc import put\n\n\ndef run():\n    return put(1)\n";
const PUT: &str = "def put(x: int) -> int:\n    return x\n";

struct Repo {
    dir: tempfile::TempDir,
}

impl Repo {
    fn new(run: &str, svc: &str) -> Self {
        let r = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        r.write("design/m.grmb", MODEL);
        r.write("a/__init__.py", "");
        r.write("b/__init__.py", "");
        r.write("a/run.py", run);
        r.write("b/svc.py", svc);
        r
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn bind(&self) -> Binding {
        let root = self.dir.path();
        let walked = gob_walk::walk(root, &gob_walk::WalkConfig::default()).unwrap();
        let model = ModelFiles::new().with_file(
            "design/m.grmb",
            std::fs::read(root.join("design/m.grmb")).unwrap(),
        );
        grimble_bind::bind(&BindInput {
            root,
            entries: &walked.files,
            model: &model,
            modeled: &[],
            strict: false,
            rename_min_tokens: 12,
            ledger_dir: "tickets",
        })
    }

    fn ack(&self, target: &str) -> Result<(), String> {
        let plan = plan_ack(
            &self.bind(),
            self.dir.path(),
            &AckRequest {
                targets: vec![target.to_owned()],
                all: false,
                reason: Some("agree the seam".to_owned()),
                renames: Vec::new(),
                actor: "Me <me@example.com>".to_owned(),
                at: "2026-10-02T00:00:00Z".to_owned(),
            },
        )
        .map_err(|e| e.to_string())?;
        plan.plan
            .lock
            .save(&self.dir.path().join("grimble.lock"))
            .unwrap();
        Ok(())
    }
}

fn seam(b: &Binding) -> Vec<&BindFinding> {
    b.findings.iter().filter(|f| f.rule == "FLOW021").collect()
}

fn fired(b: &Binding) -> Vec<&BindFinding> {
    seam(b).into_iter().filter(|f| f.reason.is_none()).collect()
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::evaluate
#[test]
fn an_unpinned_flow_is_not_read() {
    let r = Repo::new(RUN, PUT);
    assert!(seam(&r.bind()).is_empty());
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn an_acked_seam_is_clean() {
    let r = Repo::new(RUN, PUT);
    r.ack("flow/f").unwrap();
    assert!(r.dir.path().join("grimble.lock").is_file());
    let b = r.bind();
    assert!(seam(&b).is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn a_bare_flow_name_acks_the_seam() {
    let r = Repo::new(RUN, PUT);
    r.ack("f").unwrap();
    assert!(seam(&r.bind()).is_empty());
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn a_changed_return_type_fires_and_reack_clears() {
    let r = Repo::new(RUN, PUT);
    r.ack("flow/f").unwrap();
    r.write("b/svc.py", "def put(x: int) -> str:\n    return \"\"\n");
    let b = r.bind();
    let hits = fired(&b);
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(
        hits[0].message.contains("b/svc.py::put"),
        "{}",
        hits[0].message
    );
    assert!(hits[0].message.contains("grimble ack flow/"));
    r.ack("flow/f").unwrap();
    assert!(seam(&r.bind()).is_empty());
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::canonical
#[test]
fn a_unit_turning_async_fires_and_reack_clears() {
    let r = Repo::new(RUN, PUT);
    r.ack("flow/f").unwrap();
    r.write("b/svc.py", "async def put(x: int) -> int:\n    return x\n");
    let b = r.bind();
    assert_eq!(fired(&b).len(), 1, "{:?}", b.findings);
    r.ack("flow/f").unwrap();
    assert!(seam(&r.bind()).is_empty());
    r.write("b/svc.py", PUT);
    assert_eq!(fired(&r.bind()).len(), 1, "async back to sync is drift too");
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::canonical
#[test]
fn an_unchanged_async_unit_is_clean() {
    let r = Repo::new(RUN, "async def put(x: int) -> int:\n    return x\n");
    r.ack("flow/f").unwrap();
    r.write(
        "b/svc.py",
        "async def put(x: int) -> int:\n    return x + 1\n",
    );
    assert!(seam(&r.bind()).is_empty());
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn a_changed_parameter_fires() {
    let r = Repo::new(RUN, PUT);
    r.ack("flow/f").unwrap();
    r.write("b/svc.py", "def put(x: str) -> int:\n    return 1\n");
    assert_eq!(fired(&r.bind()).len(), 1);
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn a_newly_crossed_unit_fires() {
    let r = Repo::new(RUN, PUT);
    r.ack("flow/f").unwrap();
    r.write(
        "b/svc.py",
        &format!("{PUT}\n\ndef get(x: int) -> int:\n    return x\n"),
    );
    r.write(
        "a/run.py",
        "from b.svc import get, put\n\n\ndef run():\n    return put(1) + get(2)\n",
    );
    let b = r.bind();
    let hits = fired(&b);
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("get"), "{}", hits[0].message);
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn a_removed_unit_fires() {
    let r = Repo::new(RUN, PUT);
    r.ack("flow/f").unwrap();
    r.write("a/run.py", "def run():\n    return 1\n");
    let b = r.bind();
    assert!(
        fired(&b).iter().all(|f| f.message.contains("no longer")),
        "{:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn an_unreadable_type_is_unresolved_not_clean() {
    let r = Repo::new(RUN, "def put(x):\n    return x\n");
    r.ack("flow/f").unwrap();
    let b = r.bind();
    let all = seam(&b);
    assert!(
        all.iter().all(|f| f.reason.is_some()),
        "an unread type must not fire or pass: {all:?}"
    );
}

// frob:tests crates/grimble-bind/src/ack.rs::plan_ack
#[test]
fn a_flow_pinned_with_no_crossing_fires_when_one_appears() {
    let r = Repo::new("def run():\n    return 1\n", PUT);
    r.ack("flow/f").unwrap();
    assert!(seam(&r.bind()).is_empty());
    r.write("a/run.py", RUN);
    assert_eq!(fired(&r.bind()).len(), 1);
}

impl Repo {
    // frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
    fn ack_all(&self) -> Result<(), String> {
        let plan = plan_ack(
            &self.bind(),
            self.dir.path(),
            &AckRequest {
                targets: Vec::new(),
                all: true,
                reason: Some("agree every seam".to_owned()),
                renames: Vec::new(),
                actor: "Me <me@example.com>".to_owned(),
                at: "2026-10-02T00:00:00Z".to_owned(),
            },
        )
        .map_err(|e| e.to_string())?;
        plan.plan
            .lock
            .save(&self.dir.path().join("grimble.lock"))
            .unwrap();
        Ok(())
    }
}

// frob:tests crates/grimble-bind/src/ack.rs::plan_ack
// frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
#[test]
fn ack_all_repins_a_drifted_seam() {
    let r = Repo::new(RUN, PUT);
    r.ack("flow/f").unwrap();
    r.write("b/svc.py", "def put(x: int) -> str:\n    return \"\"\n");
    assert_eq!(fired(&r.bind()).len(), 1);
    r.ack_all().unwrap();
    let b = r.bind();
    assert!(seam(&b).is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/ack.rs::plan_ack
// frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
#[test]
fn ack_all_never_creates_a_new_pin() {
    let r = Repo::new(RUN, PUT);
    // no pin recorded: --all has nothing to re-pin and the seam stays unread
    if let Err(e) = r.ack_all() {
        assert!(!e.is_empty(), "an --all refusal names its cause");
    }
    let lock = std::fs::read_to_string(r.dir.path().join("grimble.lock")).unwrap_or_default();
    assert!(!lock.contains("seam_pin"), "{lock}");
    assert!(seam(&r.bind()).is_empty());
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::evaluate
// frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
#[test]
fn a_pin_for_a_removed_flow_is_reported_and_an_ack_drops_it() {
    let r = Repo::new(RUN, PUT);
    r.ack("flow/f").unwrap();
    r.write(
        "design/m.grmb",
        &MODEL.replace("flow f : a calls b { sends Public; }\n", ""),
    );
    let b = r.bind();
    let hits = fired(&b);
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("orphaned"), "{}", hits[0].message);
    r.ack("flow/f").unwrap();
    let b = r.bind();
    assert!(seam(&b).is_empty(), "{:?}", b.findings);
    let lock = std::fs::read_to_string(r.dir.path().join("grimble.lock")).unwrap();
    assert!(!lock.contains("seam_pin"), "{lock}");
}

// frob:tests crates/grimble-bind/src/ack.rs::plan_ack
// frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
#[test]
fn ack_all_drops_an_orphan_pin() {
    let r = Repo::new(RUN, PUT);
    r.ack("flow/f").unwrap();
    r.write(
        "design/m.grmb",
        &MODEL.replace("flow f : a calls b { sends Public; }\n", ""),
    );
    r.ack_all().unwrap();
    assert!(seam(&r.bind()).is_empty());
}

const TS_RUN: &str =
    "import { put } from \"../b/svc\";\n\nexport function run(): void {\n  put(1);\n}\n";
const TS_PUT: &str = "export function put(x: number): number { return x; }\n";

impl Repo {
    /// A TypeScript repository: `a/run.ts` calls `b/svc.ts::put`.
    // frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
    fn ts(svc: &str) -> Self {
        let r = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        r.write("design/m.grmb", MODEL);
        r.write("a/run.ts", TS_RUN);
        r.write("b/svc.ts", svc);
        r
    }
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn a_typescript_acked_seam_is_clean() {
    let r = Repo::ts(TS_PUT);
    r.ack("flow/f").unwrap();
    let b = r.bind();
    assert!(seam(&b).is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn a_typescript_changed_return_type_fires() {
    let r = Repo::ts(TS_PUT);
    r.ack("flow/f").unwrap();
    r.write(
        "b/svc.ts",
        "export function put(x: number): string { return \"\"; }\n",
    );
    let b = r.bind();
    assert_eq!(fired(&b).len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/seam_pin.rs::judge
#[test]
fn a_typescript_unreadable_type_is_unresolved_not_clean() {
    let r = Repo::ts("export function put(x: any): number { return 1; }\n");
    r.ack("flow/f").unwrap();
    let b = r.bind();
    let all = seam(&b);
    assert!(all.iter().all(|f| f.reason.is_some()), "{all:?}");
}
