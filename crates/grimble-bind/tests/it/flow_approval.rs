//! Class `flow` approval (language-v2 L9, l9-l12.md section 5 fixtures 1 to 6 and 8): a new or
//! widened flow is judged as absent until a live `review` approval; narrowing needs none; the
//! fingerprint is order-free; a repository whose base does not resolve fails closed; grant-high
//! grants and accepts are `dual`, which one reviewer agent does not meet.

// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B

use std::path::Path;
use std::process::Command;

use grimble_bind::flow_approval::{self, Judge, Kind};
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const API: &str = "def route():\n    return helper()\n\n\ndef helper():\n    return 1\n";
const OTHER: &str = "def internal():\n    return 1\n";
const WEB_ROUTE: &str = "from api.routes import route\n\n\ndef run():\n    return route()\n";
const WEB_INTERNAL: &str =
    "from api.other import internal\n\n\ndef run():\n    return internal()\n";
const DOC: &str = r#"{"packet":"p","restated":"r","decision":"approved","answers":[]}"#;

fn model_text(flows: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode web : trusted {{ kind component; owns \"web/**\"; }}\nnode api : trusted {{ kind component; owns \"api/**\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\n{flows}"
    )
}

fn flow(verb: &str, only: &str, labels: &str) -> String {
    format!("flow f : web {verb} api {{ only {only}; {labels} }}\n")
}

fn load(text: &str) -> grimble_bind::model::Model {
    grimble_bind::model::load(
        &ModelFiles::new().with_file("design/m.grmb", text.as_bytes().to_vec()),
    )
}

fn pending(base: &str, now: &str) -> Vec<flow_approval::Pending> {
    flow_approval::pending(&load(now), Some(&load(base)), &[], &Judge::default())
}

const ROUTES: &str = "\"api/routes.py::*\"";
const BOTH: &str = "\"api/routes.py::*\", \"api/other.py::*\"";
const PUB: &str = "sends Public; returns Public;";

// frob:tests crates/grimble-bind/src/flow_approval.rs::pending
#[test]
fn narrowing_removing_and_relabelling_down_need_no_approval() {
    let base = model_text(&flow("calls", BOTH, "sends Pii; returns Public;"));
    assert!(pending(&base, &base).is_empty());
    let narrowed = model_text(&flow("calls", ROUTES, "sends Pii; returns Public;"));
    assert!(pending(&base, &narrowed).is_empty(), "narrowed `only`");
    assert!(pending(&base, &model_text("")).is_empty(), "removed flow");
    let fewer = model_text(&flow("calls", BOTH, "returns Public;"));
    assert!(pending(&base, &fewer).is_empty(), "removed label");
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::pending
#[test]
fn a_new_flow_a_changed_verb_and_a_widened_seam_need_approval() {
    let base = model_text(&flow("calls", ROUTES, PUB));
    let added = pending(&model_text(""), &base);
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].kind, Kind::Added);
    assert_eq!(added[0].subject, "flow:web:calls:api");
    let verb = pending(&base, &model_text(&flow("reads", ROUTES, PUB)));
    assert_eq!(verb.len(), 1, "a changed verb is a new subject");
    assert_eq!(verb[0].subject, "flow:web:reads:api");
    assert_eq!(verb[0].kind, Kind::Added);
    let wide = pending(&base, &model_text(&flow("calls", BOTH, PUB)));
    assert_eq!(wide.len(), 1);
    assert_eq!(wide[0].kind, Kind::Widened);
    let label = pending(
        &base,
        &model_text(&flow("calls", ROUTES, "sends Pii; returns Public;")),
    );
    assert_eq!(label.len(), 1, "a new label widens");
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::Facets.widens
#[test]
fn a_narrower_glob_is_still_a_textual_widening() {
    let base = model_text(&flow("calls", "\"api/*\"", PUB));
    let now = model_text(&flow("calls", "\"api/routes/*\"", PUB));
    assert_eq!(pending(&base, &now).len(), 1, "no glob subsumption (D3)");
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::Facets.fingerprint
#[test]
fn the_fingerprint_does_not_change_under_operand_reorder() {
    let a = model_text(&flow("calls", BOTH, PUB));
    let b = model_text(&flow(
        "calls",
        "\"api/other.py::*\", \"api/routes.py::*\"",
        PUB,
    ));
    let fa = flow_approval::facets(&load(&a));
    let fb = flow_approval::facets(&load(&b));
    assert_eq!(
        fa["flow:web:calls:api"].fingerprint(),
        fb["flow:web:calls:api"].fingerprint()
    );
    assert!(pending(&a, &b).is_empty());
    assert_eq!(
        fa["flow:web:calls:api"].fingerprint(),
        "verb=calls;surface=\"api/other.py::*\"|\"api/routes.py::*\";labels=Public"
    );
}

fn row(subject: &str, fingerprint: &str, by: &str, authors: &[&str]) -> gob_lock::ApprovalEntry {
    gob_lock::ApprovalEntry {
        subject: subject.to_owned(),
        class: "flow".to_owned(),
        fingerprint: fingerprint.to_owned(),
        claim: String::new(),
        reviewed: Some(flow_approval::subject_digest(subject, fingerprint)),
        decision: gob_lock::ApprovalVerdict::Approved,
        tier: gob_lock::Tier::Review,
        authors: authors.iter().map(|s| (*s).to_owned()).collect(),
        approved_by: by.to_owned(),
        model: None,
        session: None,
        assurance: gob_lock::Assurance::Process,
        verdict: Some(gob_review::verdict_digest(DOC)),
        attempts: 1,
        at: "2026-12-18T00:00:00Z".to_owned(),
        sig: None,
        self_override: None,
        adoption: None,
    }
}

fn store_verdict(root: &Path) {
    let p = root.join(gob_review::verdict_path(&gob_review::verdict_digest(DOC)));
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, DOC).unwrap();
}

/// The subject and fingerprint the `row_live` tests judge.
const LIVE_SUBJECT: &str = "flow:web:calls:api";
const LIVE_FINGERPRINT: &str = "verb=calls;surface=;labels=";

/// Whether `entry` is live for [`LIVE_SUBJECT`] at `fingerprint`, judged over a fresh root holding
/// the stored verdict, with attester `me@x` and reviewer `rev` listed.
fn live_at(entry: &gob_lock::ApprovalEntry, fingerprint: &str) -> bool {
    let dir = tempfile::tempdir().unwrap();
    store_verdict(dir.path());
    let j = Judge {
        attesters: vec!["me@x".to_owned()],
        reviewers: vec!["rev".to_owned()],
        require_verdict: true,
        root: dir.path().to_path_buf(),
    };
    flow_approval::row_live(entry, LIVE_SUBJECT, fingerprint, &j)
}

/// [`live_at`] at [`LIVE_FINGERPRINT`] for a row approved by `by` with `authors`.
fn live(by: &str, authors: &[&str]) -> bool {
    live_at(
        &row(LIVE_SUBJECT, LIVE_FINGERPRINT, by, authors),
        LIVE_FINGERPRINT,
    )
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::row_live
#[test]
fn a_listed_reviewer_row_is_live() {
    assert!(live("agent:rev", &[]));
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::row_live
#[test]
fn a_listed_attester_row_is_live() {
    assert!(live("human:me@x", &[]));
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::row_live
#[test]
fn a_reviewer_who_authored_the_subject_is_not_live() {
    assert!(!live("agent:rev", &["rev"]), "author");
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::row_live
#[test]
fn an_attester_who_authored_the_subject_is_not_live() {
    assert!(!live("human:me@x", &["me@x"]), "author");
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::row_live
#[test]
fn an_unlisted_reviewer_row_is_not_live() {
    assert!(!live("agent:other", &[]), "unlisted");
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::row_live
#[test]
fn a_row_for_another_fingerprint_is_stale() {
    let entry = row(LIVE_SUBJECT, LIVE_FINGERPRINT, "agent:rev", &[]);
    assert!(!live_at(&entry, "verb=reads;surface=;labels="), "stale");
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::row_live
#[test]
fn a_row_without_a_stored_verdict_is_not_live() {
    let mut digest_only = row(LIVE_SUBJECT, LIVE_FINGERPRINT, "agent:rev", &[]);
    digest_only.verdict = None;
    assert!(
        !live_at(&digest_only, LIVE_FINGERPRINT),
        "no stored verdict"
    );
}

// ---- end to end over a git repository ----

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()
        .expect("git")
        .success();
    assert!(ok, "git {args:?}");
}

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// A repository on branch `branch` whose committed model has `flows` and `web` calling `web_src`.
fn repo(branch: &str, flows: &str, web_src: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q", "-b", branch]);
    git(d, &["config", "user.email", "author@x"]);
    git(d, &["config", "user.name", "author"]);
    write(d, "frob.toml", "[evidence]\nreviewer_agents = [\"rev\"]\n");
    write(d, "design/m.grmb", &model_text(flows));
    for (rel, text) in [
        ("api/__init__.py", ""),
        ("api/routes.py", API),
        ("api/other.py", OTHER),
        ("web/__init__.py", ""),
        ("web/run.py", web_src),
    ] {
        write(d, rel, text);
    }
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "base"]);
    dir
}

fn bind(root: &Path) -> Binding {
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

fn of<'b>(b: &'b Binding, rule: &str) -> Vec<&'b grimble_bind::BindFinding> {
    b.findings.iter().filter(|f| f.rule == rule).collect()
}

/// Approve `p` as `by` in grimble.lock, the way `grimble approve flows` writes the row.
fn approve(root: &Path, p: &flow_approval::Pending, by: &str, authors: &[&str]) {
    store_verdict(root);
    let path = root.join("grimble.lock");
    let mut lock = gob_lock::LockFile::load(&path).unwrap_or_default();
    lock.approvals
        .push(row(&p.subject, &p.fingerprint, by, authors));
    std::fs::write(&path, lock.to_toml().unwrap()).unwrap();
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::gate
#[test]
fn a_new_flow_is_absent_until_a_reviewer_approves_it() {
    let dir = repo("main", "", WEB_ROUTE);
    let d = dir.path();
    write(d, "design/m.grmb", &model_text(&flow("calls", ROUTES, PUB)));
    let b = bind(d);
    let f = of(&b, "SYS013");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("unapproved"), "{}", f[0].message);
    assert!(
        f[0].message.contains("class flow, tier review"),
        "{}",
        f[0].message
    );
    assert_eq!(b.flows.len(), 1);
    approve(d, &b.flows[0], "agent:rev", &[]);
    let b = bind(d);
    assert!(b.flows.is_empty());
    assert!(of(&b, "SYS013").is_empty(), "{:?}", of(&b, "SYS013"));
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::apply
#[test]
fn a_widened_only_keeps_its_base_seam_until_approved_and_an_author_cannot_approve() {
    let dir = repo("main", &flow("calls", ROUTES, PUB), WEB_ROUTE);
    let d = dir.path();
    write(d, "web/run.py", WEB_INTERNAL);
    write(d, "design/m.grmb", &model_text(&flow("calls", BOTH, PUB)));
    let b = bind(d);
    let f = of(&b, "SYS014");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("unapproved"), "{}", f[0].message);
    assert_eq!(b.flows[0].kind, Kind::Widened);
    let pending = b.flows[0].clone();
    approve(d, &pending, "agent:rev", &["rev"]);
    assert_eq!(
        of(&bind(d), "SYS014").len(),
        1,
        "an author's approval is inert"
    );
    approve(d, &pending, "agent:rev", &[]);
    let b = bind(d);
    assert!(of(&b, "SYS014").is_empty(), "{:?}", of(&b, "SYS014"));
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::base_model
#[test]
fn a_repository_whose_base_does_not_resolve_fails_closed() {
    let dir = repo("trunk", &flow("calls", ROUTES, PUB), WEB_ROUTE);
    let b = bind(dir.path());
    assert_eq!(b.flows.len(), 1, "every flow is new without a base");
    assert!(
        of(&b, "SYS013")
            .iter()
            .any(|f| f.message.contains("unapproved"))
    );
}

// frob:tests crates/grimble-bind/src/flow_approval.rs::base_model
#[test]
fn without_a_repository_the_gate_is_off() {
    let dir = tempfile::tempdir().unwrap();
    let files = ModelFiles::new();
    assert!(matches!(
        flow_approval::base_model(dir.path(), &files),
        flow_approval::Base::NoRepo
    ));
}

// ---- fixture 8: grant-high is dual ----

fn grant_pending(body: &str, trust: &str, agent: bool) -> Vec<grimble_bind::grant_ack::Pending> {
    use grimble_bind::grant_ack::{Approval, Ledger, pending};
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "src/lib.rs", "pub fn f() {}\n");
    let text =
        format!("grimble = \"2\";\nmodule m;\nnode a : {trust} {{ owns \"src/**\";\n{body} }}\n");
    let model = load(&text);
    let walk = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let g = &model.entities["node/a"];
    let rows: Vec<Approval> = g
        .grants
        .iter()
        .map(|g| {
            (
                String::new(),
                g.written.clone(),
                g.args.clone(),
                g.at_text.clone(),
            )
        })
        .chain(g.cap_exceptions.iter().map(|x| {
            (
                x.rule.clone(),
                x.atom.clone(),
                Vec::new(),
                x.at_text.clone(),
            )
        }))
        .map(|(rule, atom, args, at)| Approval {
            node: "node/a".to_owned(),
            atom,
            args,
            rule,
            until: String::new(),
            profiles: Vec::new(),
            selectors: at.into_iter().collect(),
            attester: if agent {
                String::new()
            } else {
                "me@x".to_owned()
            },
            reviewer: if agent {
                "agent:rev".to_owned()
            } else {
                String::new()
            },
            reason: "r".to_owned(),
            at: "t".to_owned(),
            reviewed: "s".to_owned(),
            verdict: String::new(),
            model: String::new(),
        })
        .collect();
    let ledger = Ledger {
        approvals: rows,
        attesters: vec!["me@x".to_owned()],
        reviewer_agents: vec!["rev".to_owned()],
        require_verdict: false,
        root: dir.path().to_path_buf(),
        ..Ledger::default()
    };
    pending(&model, &walk, &ledger)
}

/// An accept of `process.spawn`, a grant-high atom on any node.
const ACCEPT_SPAWN: &str = "accept CAP001 for process.spawn at \"src/lib.rs\" owner=lognd ticket=\"01MA5VEXCR9BQPCNGZMXKKZE1B\" because=\"fixed argv\";";

/// An accept of `fs.read`, grant-high only on a trusted node.
const ACCEPT_READ: &str = "accept CAP001 for fs.read at \"src/lib.rs\" owner=lognd ticket=\"01MA5VEXCR9BQPCNGZMXKKZE1B\" because=\"reads\";";

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn an_accept_of_a_grant_high_atom_is_dual_and_one_reviewer_does_not_meet_it() {
    let p = grant_pending(ACCEPT_SPAWN, "authenticated", true);
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].high(), "{p:?}");
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn one_reviewer_does_not_meet_a_grant_or_an_accept_of_code_eval() {
    for body in [
        "may code.eval at \"src/lib.rs\" because=\"runs a formula\";",
        "accept CAP001 for code.eval at \"src/lib.rs\" owner=lognd until=2999-01-01 because=\"runs a formula\";",
    ] {
        let p = grant_pending(body, "authenticated", true);
        assert_eq!(p.len(), 1, "{body}: {p:?}");
        assert!(p[0].high(), "{body}: {p:?}");
    }
}

/// A pack of the repository can declare each of these names, and a grant covers every atom below its
/// name, so each one covers `code.eval`, `process.spawn` or an open host under another spelling.
// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn another_spelling_of_a_grant_high_atom_is_still_dual() {
    let spellings = [
        "own::code.eval",
        "code",
        "own::code",
        "own::process.spawn",
        "own::process",
        "own::net",
    ];
    let low: Vec<&str> = spellings
        .into_iter()
        .filter(|atom| {
            let body = format!("may {atom} at \"src/lib.rs\" because=\"x\";");
            let p = grant_pending(&body, "authenticated", true);
            p.len() != 1 || !p[0].high()
        })
        .collect();
    assert!(low.is_empty(), "one reviewer is enough for {low:?}");
}

/// The list compares names, so a name the registry does not know would silently guard nothing.
// frob:tests crates/gob-lock/src/approval.rs::grant_class
#[test]
fn every_grant_high_atom_is_a_canonical_name_of_the_registry() {
    for atom in gob_lock::GRANT_HIGH_ATOMS {
        assert_eq!(gob_ir::registry::canonical(atom), Some(atom), "{atom}");
    }
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn a_person_meets_dual_for_a_grant_high_accept() {
    assert!(
        grant_pending(ACCEPT_SPAWN, "authenticated", false).is_empty(),
        "a person meets dual"
    );
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn one_reviewer_meets_a_plain_accept_on_an_authenticated_node() {
    assert!(
        grant_pending(ACCEPT_READ, "authenticated", true).is_empty(),
        "review"
    );
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn any_accept_on_a_trusted_node_is_dual() {
    assert_eq!(
        grant_pending(ACCEPT_READ, "trusted", true).len(),
        1,
        "any atom on a trusted node"
    );
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn narrowing_an_open_host_to_a_named_host_needs_no_approval() {
    use grimble_bind::grant_ack::{Approval, Ledger, pending};
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "src/lib.rs", "pub fn f() {}\n");
    let text = "grimble = \"2\";\nmodule m;\nnode a : authenticated { owns \"src/**\";\nmay net.connect(\"api.example.com\") at \"src/lib.rs\" because=\"calls the api\"; }\n";
    let model = load(text);
    let walk = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let ledger = Ledger {
        approvals: vec![Approval {
            node: "node/a".to_owned(),
            atom: "net.connect".to_owned(),
            args: vec!["*".to_owned()],
            rule: String::new(),
            until: String::new(),
            profiles: Vec::new(),
            selectors: vec!["\"src/lib.rs\"".to_owned()],
            attester: "me@x".to_owned(),
            reviewer: String::new(),
            reason: "r".to_owned(),
            at: "t".to_owned(),
            reviewed: String::new(),
            verdict: String::new(),
            model: String::new(),
        }],
        attesters: vec!["me@x".to_owned()],
        root: dir.path().to_path_buf(),
        ..Ledger::default()
    };
    let p = pending(&model, &walk, &ledger);
    assert!(p.is_empty(), "{p:?}");
}
