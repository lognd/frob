//! The class-to-channels table and the per-actor `channel` override: PLAN007 and PLAN074.

// frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind(src: &str) -> Binding {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("app.py"), "def run(n):\n    return n\n").expect("write");
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new().with_file("model.grmb", src.as_bytes().to_vec());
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

fn count(b: &Binding, id: &str) -> usize {
    b.findings.iter().filter(|f| f.rule == id).count()
}

/// A model with one human actor (`head` is its body) and one impl realized by `kind`.
fn model(head: &str, kind: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\nsystem s {{\n  actor u : human {{ {head} }}\n  step u.go;\n  impl u.go {{\n    {kind} \"app.py::run\";\n  }}\n}}\n"
    )
}

// frob:tests crates/grimble-bind/src/plan.rs::affordance_ob
#[test]
fn the_default_table_is_the_old_hard_coded_rule() {
    let bad = bind(&model("", "handler"));
    assert_eq!(count(&bad, "PLAN007"), 1, "{:?}", bad.findings);
    assert_eq!(count(&bad, "PLAN074"), 0);
    for kind in ["ui", "cli", "api"] {
        let ok = bind(&model("", kind));
        assert_eq!(count(&ok, "PLAN007"), 0, "{kind}");
        assert_eq!(count(&ok, "PLAN074"), 0, "{kind}");
    }
}

// frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
// frob:tests crates/grimble-bind/src/plan/v3.rs::channel_ob
#[test]
fn a_wider_channel_clause_admits_the_channel() {
    let widened = bind(&model("channel handler;", "handler"));
    assert_eq!(count(&widened, "PLAN007"), 0, "{:?}", widened.findings);
    assert_eq!(count(&widened, "PLAN074"), 0);
}

// frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
// frob:tests crates/grimble-bind/src/plan/v3.rs::channel_ob
#[test]
fn a_narrower_channel_clause_flags_the_dropped_channel() {
    let narrowed = bind(&model("channel cli;", "api"));
    assert_eq!(count(&narrowed, "PLAN074"), 1, "{:?}", narrowed.findings);
    assert_eq!(count(&narrowed, "PLAN007"), 0);
}

// frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
// frob:tests crates/grimble-bind/src/plan/v3.rs::channel_ob
#[test]
fn a_clause_listing_the_channel_is_clean() {
    let inside = bind(&model("channel cli, api;", "api"));
    assert_eq!(count(&inside, "PLAN074"), 0);
}

// frob:tests crates/grimble-model/src/channels.rs::ChannelTable.load
#[test]
fn a_pack_fragment_extends_a_row_and_adds_one() {
    let core = include_str!("../../../grimble-model/data/channels.toml");
    let t = grimble_model::channels::ChannelTable::load(
        core,
        &["[[class]]\nname = \"human\"\nchannels = [\"voice\"]\n\n[[class]]\nname = \"robot\"\nchannels = [\"driver\"]\n"],
    )
    .expect("loads");
    assert_eq!(
        t.channels("human").expect("row"),
        ["ui", "cli", "api", "voice"]
    );
    assert_eq!(t.channels("robot").expect("row"), ["driver"]);
}
