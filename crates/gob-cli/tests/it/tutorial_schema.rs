//! Lock f of docs/design/shared/tutorial.md section 4a: the `tutorial --json` schema is snapshotted.
//! A change to the output shape fails here until the snapshot is regenerated and reviewed
//! (`UPDATE_SNAPSHOT=1 cargo test -p gob-cli tutorial_schema`).

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use std::path::Path;

use gob_cli::TutorialData;

// frob:tests crates/gob-cli/src/tutorial.rs::TutorialData
#[test]
fn the_tutorial_json_schema_matches_its_snapshot() {
    let schema = schemars::schema_for!(TutorialData);
    let mut actual = serde_json::to_string_pretty(&schema).expect("json");
    actual.push('\n');
    // Compared as values: another crate in the build may turn on `preserve_order`, which only
    // reorders keys.
    let same = |a: &str, b: &str| {
        serde_json::from_str::<serde_json::Value>(a).ok()
            == serde_json::from_str::<serde_json::Value>(b).ok()
    };
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots/tutorial.schema.json");
    if std::env::var_os("UPDATE_SNAPSHOT").is_some() {
        std::fs::write(&path, &actual).expect("write snapshot");
    }
    let want = std::fs::read_to_string(&path).expect("snapshot");
    assert!(
        same(&actual, &want),
        "the tutorial --json schema changed: review it, then UPDATE_SNAPSHOT=1\n{actual}"
    );
}
