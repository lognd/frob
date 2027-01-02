//! An `accept RULE on C[X, Y]` silences the finding of that one member of a `where` claim and no other.

// frob:ticket 01MB9N5HT87Y0KBT2XFQ21BWS3

use grimble_check::{CheckOptions, run, sibling_document};

const MODEL: &str = "grimble = \"2\";\nmodule m;\nnode b : trusted {\n  kind component;\n  clearance Secret;\n  attr layer = 1;\n  owns \"src/b/**\";\n}\nnode c : trusted {\n  kind component;\n  clearance Secret;\n  attr layer = 1;\n  owns \"src/c/**\";\n}\nflow f0 : b writes c { sends Public; }\nflow f1 : c writes b { sends Public; }\nclaim fence {\n  never A depends on B where attr layer of A <= attr layer of B;\n}\n";

/// `(standing, suppressed)` CLAIM001 messages of the model followed by `accepts`.
fn claim001(accepts: &str) -> (Vec<String>, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::create_dir_all(dir.path().join("src/b")).unwrap();
    std::fs::create_dir_all(dir.path().join("src/c")).unwrap();
    std::fs::write(
        dir.path().join("grimble.toml"),
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("design/m.grmb"),
        format!("{MODEL}{accepts}"),
    )
    .unwrap();
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    let msgs = |rows: Vec<&serde_json::Value>| -> Vec<String> {
        rows.into_iter()
            .filter(|f| f["rule"] == "CLAIM001")
            .map(|f| f["message"].as_str().unwrap().to_owned())
            .collect()
    };
    let standing = msgs(doc["findings"].as_array().unwrap().iter().collect());
    let suppressed = msgs(
        doc["suppressed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| &s["finding"])
            .collect(),
    );
    (standing, suppressed)
}

const ACC: &str = "owner=\"me\" until=2027-06-01 because=\"legacy\"";

// frob:tests crates/grimble-check/src/model_view.rs::exception_row
#[test]
fn without_an_accept_both_members_report() {
    let (standing, suppressed) = claim001("");
    assert_eq!(standing.len(), 2, "both members report: {standing:?}");
    assert!(suppressed.is_empty());
}

// frob:tests crates/grimble-check/src/model_view.rs::exception_row
#[test]
fn a_member_accept_silences_only_its_own_finding() {
    let (standing, suppressed) = claim001(&format!("accept CLAIM001 on fence[b, c] {ACC};\n"));
    assert_eq!(suppressed.len(), 1, "{suppressed:?} / {standing:?}");
    assert_eq!(standing.len(), 1, "the other member still reports");
    assert!(suppressed[0].contains('b') && standing[0] != suppressed[0]);
}

// frob:tests crates/grimble-check/src/model_view.rs::exception_row
#[test]
fn a_member_accept_naming_no_member_silences_nothing() {
    let (standing, suppressed) = claim001(&format!("accept CLAIM001 on fence[b, nope] {ACC};\n"));
    assert_eq!(standing.len(), 2, "{standing:?}");
    assert!(suppressed.is_empty());
}
