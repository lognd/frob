//! Audit 16 F6-F9: the shortest spelling is not the broadest grant, a misspelt ceiling level is an
//! error, and a host wildcard needs two literal labels.

// frob:ticket 01M8MZA9XARRYWDV01KSC6Q3A3

use grimble_model::{ModelFiles, check_model};

fn findings(rule: &str, top: &str, body: &str) -> Vec<String> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\n{top}\nnode a : trusted {{\n  clearance Secret;\n  owns \"src/**\";\n  {body}\n}}\n"
    );
    let model = ModelFiles::new()
        .with_file("design/model.grmb", text.as_bytes())
        .with_root("design/model.grmb");
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == rule)
        .map(|f| f.message)
        .collect()
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_grouping_atom_grant_is_an_error() {
    let why = "because=\"x\"";
    let net = findings("MDL008", "", &format!("may net at \"src/**\" {why};"));
    assert_eq!(net.len(), 1, "{net:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_hostless_network_grant_is_an_error() {
    let why = "because=\"x\"";
    let bare = findings(
        "MDL008",
        "",
        &format!("may net.connect at \"src/**\" {why};"),
    );
    assert_eq!(bare.len(), 1, "{bare:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_named_host_network_grant_is_accepted() {
    let why = "because=\"x\"";
    let named = format!("may net.connect(\"api.example.com\") at \"src/**\" {why};");
    assert!(findings("MDL008", "", &named).is_empty());
}

// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn the_open_host_is_undated_and_a_dated_one_is_an_accept() {
    let open = |rule: &str, tail: &str| {
        findings(
            rule,
            "",
            &format!("may net.connect(\"*\") at \"src/**\" because=\"x\"{tail};"),
        )
    };
    assert!(open("MDL008", "").is_empty());
    assert!(open("MDL013", "").is_empty());
    let dated = open("MDL013", " until=2099-01-01");
    assert_eq!(dated.len(), 1, "{dated:?}");
    assert!(
        dated[0].contains("accept CAP001 for net.connect at \"src/**\" until=2099-01-01"),
        "{dated:?}"
    );
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_misspelt_ceiling_level_is_an_error() {
    let bad = findings(
        "MDL009",
        "ceiling frobnitz { never uses process.spawn; }",
        "",
    );
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(
        findings(
            "MDL009",
            "ceiling foreign { never uses process.spawn; }",
            ""
        )
        .is_empty()
    );
}

// frob:tests crates/grimble-model/src/args.rs::validate
#[test]
fn host_wildcards_need_two_literal_labels() {
    let host = |h: &str| {
        findings(
            "MDL008",
            "",
            &format!("may net.connect(\"{h}\") at \"src/**\" because=\"x\";"),
        )
    };
    assert_eq!(host("*.com").len(), 1);
    assert_eq!(host("*.github.io").len(), 1);
    assert!(host("*.example.com").is_empty());
}
