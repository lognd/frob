//! Contract skew (language-v2.md slice L17): FLOW015 flow-skew-unsafe against the pin that
//! `grimble ack contract/NAME` records in `grimble.lock`.

// frob:ticket 01MACSR191X642EF234Y9MBBMW

use std::path::Path;

use grimble_bind::ack::{AckRequest, plan_ack};
use grimble_bind::{BindFinding, BindInput, Binding};
use grimble_model::ModelFiles;

struct Repo {
    dir: tempfile::TempDir,
}

impl Repo {
    fn new(shape_file: &str, shape_src: &str, current: &str, compat: &str) -> Self {
        let r = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        r.write(shape_file, shape_src);
        r.write("a/other.rs", "pub fn a() {}\n");
        r.model(shape_file, current, compat);
        r
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn model(&self, shape_file: &str, current: &str, compat: &str) {
        self.write(
            "design/m.grmb",
            &format!(
                "grimble = \"2\";\nmodule m;\nnode a : trusted {{ kind component; owns \"a/**\"; }}\nnode db : trusted {{ kind store; }}\nnode d : trusted {{ owns \"design/**\"; }}\nflow f : a writes db {{ sends Row contract c; }}\ncontract c {{ shape \"{shape_file}::Row\"; versioning(scheme=semver, current=\"{current}\", compat={compat}); }}\n"
            ),
        );
    }

    fn bind(&self) -> Binding {
        let root: &Path = self.dir.path();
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

    fn ack(&self) {
        let plan = plan_ack(
            &self.bind(),
            self.dir.path(),
            &AckRequest {
                targets: vec!["contract/c".to_owned()],
                all: false,
                reason: Some("pin the shape".to_owned()),
                renames: Vec::new(),
                actor: "Me <me@example.com>".to_owned(),
                at: "2026-10-02T00:00:00Z".to_owned(),
            },
        )
        .unwrap();
        plan.plan
            .lock
            .save(&self.dir.path().join("grimble.lock"))
            .unwrap();
    }
}

fn skew(b: &Binding) -> Vec<&BindFinding> {
    b.findings.iter().filter(|f| f.rule == "FLOW015").collect()
}

const BASE: &str = "pub struct Row { pub id: u64, pub name: String }\n";

// frob:tests crates/grimble-bind/src/skew.rs::evaluate
#[test]
fn a_contract_with_no_pin_is_unresolved_until_acked() {
    let r = Repo::new("a/lib.rs", BASE, "1.0.0", "backward");
    let b = r.bind();
    let f = skew(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("no-pin"), "{}", f[0].message);
    assert!(f[0].message.contains("grimble ack contract/c"));
    r.ack();
    assert!(skew(&r.bind()).is_empty());
}

// frob:tests crates/grimble-bind/src/skew.rs::judge
#[test]
fn a_required_member_added_breaks_backward() {
    let r = Repo::new("a/lib.rs", BASE, "1.0.0", "backward");
    r.ack();
    r.write(
        "a/lib.rs",
        "pub struct Row { pub id: u64, pub name: String, pub age: u8 }\n",
    );
    let b = r.bind();
    let f = skew(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message.contains("unsafe under compat=backward"),
        "{}",
        f[0].message
    );
    assert!(f[0].message.contains("required member `age`"));
}

// frob:tests crates/grimble-bind/src/skew.rs::judge
#[test]
fn a_required_member_added_is_fine_under_forward() {
    let r = Repo::new("a/lib.rs", BASE, "1.0.0", "forward");
    r.ack();
    r.write(
        "a/lib.rs",
        "pub struct Row { pub id: u64, pub name: String, pub age: u8 }\n",
    );
    let b = r.bind();
    let f = skew(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("unversioned"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/skew.rs::judge
#[test]
fn a_removed_member_breaks_forward_and_full() {
    for compat in ["forward", "full"] {
        let r = Repo::new("a/lib.rs", BASE, "1.0.0", compat);
        r.ack();
        r.write("a/lib.rs", "pub struct Row { pub id: u64 }\n");
        let b = r.bind();
        let f = skew(&b);
        assert_eq!(f.len(), 1, "{compat}: {f:?}");
        assert!(
            f[0].message
                .contains(&format!("unsafe under compat={compat}"))
        );
    }
}

// frob:tests crates/grimble-bind/src/skew.rs::judge
#[test]
fn a_defaulted_member_is_clean_when_current_moves_and_unversioned_when_not() {
    let r = Repo::new("a/lib.rs", BASE, "1.0.0", "backward");
    r.ack();
    r.write(
        "a/lib.rs",
        "pub struct Row { pub id: u64, pub name: String, pub age: Option<u8> }\n",
    );
    let b = r.bind();
    let f = skew(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("unversioned"), "{}", f[0].message);
    r.model("a/lib.rs", "1.1.0", "backward");
    assert!(skew(&r.bind()).is_empty());
}

// frob:tests crates/grimble-bind/src/skew.rs::judge
#[test]
fn a_changed_member_type_is_unresolved_diff_unknown() {
    let r = Repo::new("a/lib.rs", BASE, "1.0.0", "backward");
    r.ack();
    r.write(
        "a/lib.rs",
        "pub struct Row { pub id: u32, pub name: String }\n",
    );
    let b = r.bind();
    let f = skew(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("diff-unknown"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/skew.rs::live_members
#[test]
fn a_shape_in_a_language_the_index_does_not_read_is_unresolved_fidelity() {
    let r = Repo::new(
        "a/row.ts",
        "export interface Row { id: number }\n",
        "1.0.0",
        "backward",
    );
    let b = r.bind();
    let f = skew(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("fidelity"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/skew.rs::evaluate
#[test]
fn compat_none_is_flow014s_business() {
    let r = Repo::new("a/lib.rs", BASE, "1.0.0", "none");
    assert!(skew(&r.bind()).is_empty());
}

// frob:tests crates/grimble-bind/src/skew.rs::classify
#[test]
fn a_field_made_optional_breaks_forward_but_not_backward() {
    let r = Repo::new("a/lib.rs", BASE, "1.0.0", "forward");
    r.ack();
    r.write(
        "a/lib.rs",
        "pub struct Row { pub id: u64, pub name: Option<String> }\n",
    );
    let f = skew(&r.bind()).into_iter().cloned().collect::<Vec<_>>();
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message.contains("unsafe under compat=forward"),
        "{}",
        f[0].message
    );
    assert!(f[0].message.contains("became optional"));
    assert!(!f[0].message.contains("diff-unknown"));
}

// The honest twin: the same edit is only `unversioned` under backward, and a wrapped retype stays
// Unresolved rather than being guessed.
// frob:tests crates/grimble-bind/src/skew.rs::classify
#[test]
fn the_same_edit_is_not_unsafe_under_backward_and_a_wrapped_retype_stays_unknown() {
    let r = Repo::new("a/lib.rs", BASE, "1.0.0", "backward");
    r.ack();
    r.write(
        "a/lib.rs",
        "pub struct Row { pub id: u64, pub name: Option<String> }\n",
    );
    let b = r.bind();
    let f = skew(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("unversioned"), "{}", f[0].message);
    r.write(
        "a/lib.rs",
        "pub struct Row { pub id: u64, pub name: Option<u8> }\n",
    );
    let b = r.bind();
    let f = skew(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("diff-unknown"), "{}", f[0].message);
}
