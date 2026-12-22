//! An `accept` parks an Unresolved finding only as a vouch (EXC016): a vouchable rule (SYS013), a
//! fitting `reason=` and an `at=` site. Every other form leaves the unknown standing.

// frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G

use std::path::Path;

use grimble_check::{CheckOptions, run, sibling_document};

const FIXTURE: &str = "../gob-symbols/tests/corpus/web/repo";

const NODES: &str = "grimble = \"2\";\nmodule web;\n\nnode ui : trusted {\n  kind component;\n  owns \"src/components/**\";\n  ACCEPTS\n}\nnode api : trusted {\n  kind component;\n  owns \"src/api/**\";\n}\nflow uses : ui writes api { sends Public; }\n";

/// An App whose `handlers[name]()` call cannot be placed between owners.
const APP: &str = "import { Button } from \"./Button\";\nconst handlers: Record<string, () => void> = {};\nexport function App(name: string) {\n  handlers[name]();\n  return <Button label=\"x\" />;\n}\n";

const EXIT: &str =
    "owner=lognd until=2027-01-31 ticket=\"01MAF60DWFK002AVR9411QE91E\" because=\"x\"";

// frob:ticket 01MAFTQS7YYWNVBWGPFHAM5YEM
/// `(parked SYS013 count, standing Unresolved SYS013 count, MDL013 messages)` for a `ui` node carrying `accepts`.
fn run_with(accepts: &str) -> (usize, usize, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    gob_fs::copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE),
        dir.path(),
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(
        dir.path().join("grimble.toml"),
        "[grimble]\nmodels = [\"design/web.grmb\"]\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("design/web.grmb"),
        NODES.replace("ACCEPTS", accepts),
    )
    .unwrap();
    std::fs::write(dir.path().join("src/components/App.tsx"), APP).unwrap();
    // the ticket every fixture accept names is open in the fixture's ledger, or the accept would lapse
    let ticket_dir = dir
        .path()
        .join("tickets")
        .join("01MAF60DWFK002AVR9411QE91E");
    std::fs::create_dir_all(&ticket_dir).unwrap();
    std::fs::write(
        ticket_dir.join("ticket.md"),
        "+++\nid = \"01MAF60DWFK002AVR9411QE91E\"\ncategory = \"todo\"\n+++\n",
    )
    .unwrap();
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    let of = |key: &str, rule: &str| -> Vec<serde_json::Value> {
        doc[key]
            .as_array()
            .unwrap()
            .iter()
            .filter(|f| f["rule"] == rule)
            .cloned()
            .collect()
    };
    // a suppressed row wraps the parked finding; the `api` node's own SYS013 (a test import) is not under test
    let on_ui =
        |f: &serde_json::Value| f["message"].as_str().is_some_and(|m| m.contains("node/ui"));
    let parked = doc["suppressed"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["finding"]["rule"] == "SYS013" && on_ui(&s["finding"]))
        .count();
    let standing = of("findings", "SYS013")
        .iter()
        .filter(|f| f["severity"] == "unresolved" && on_ui(f))
        .count();
    let mdl = of("findings", "MDL013")
        .iter()
        .map(|f| f["message"].as_str().unwrap().to_owned())
        .collect();
    (parked, standing, mdl)
}

fn sys013(extra: &str) -> String {
    format!("accept SYS013 {extra} {EXIT};")
}

// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn the_fixture_leaves_an_unresolved_sys013_with_no_accept() {
    let (parked, standing, _) = run_with("");
    assert_eq!((parked, standing), (0, 1));
}

// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn an_accept_with_a_known_reason_and_a_site_parks_the_unresolved_finding() {
    let (parked, standing, mdl) = run_with(&sys013(
        "at \"src/components/**\" reason=\"unresolved-edge\"",
    ));
    assert_eq!((parked, standing), (1, 0), "{mdl:?}");
    assert!(mdl.is_empty(), "{mdl:?}");
}

// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn an_accept_never_parks_unresolved_unless_vouched() {
    for (what, accept) in [
        ("bare", sys013("")),
        ("site only", sys013("at \"src/components/**\"")),
        (
            "unknown reason",
            sys013("at \"src/components/**\" reason=\"because\""),
        ),
        (
            "reason without a site",
            sys013("reason=\"unresolved-edge\""),
        ),
        (
            "reason that does not fit the rule",
            sys013("at \"src/components/**\" reason=\"no-detector\""),
        ),
    ] {
        let (parked, standing, _) = run_with(&accept);
        assert_eq!((parked, standing), (0, 1), "{what}");
    }
}

// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn a_tie_between_a_vouch_and_a_bare_accept_stays_standing_in_either_order() {
    let vouch = sys013("at \"src/components/**\" reason=\"unresolved-edge\"");
    let bare = sys013("");
    for accepts in [format!("{vouch}\n{bare}"), format!("{bare}\n{vouch}")] {
        let (parked, standing, _) = run_with(&accepts);
        assert_eq!((parked, standing), (0, 1), "{accepts}");
    }
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_vouch_on_a_rule_that_is_not_an_unmodelled_edge_is_refused() {
    let (_, _, mdl) = run_with(&format!(
        "accept SYS001 at \"src/**\" {EXIT} reason=\"unresolved-edge\";"
    ));
    assert!(
        mdl.iter().any(|m| m.contains("cannot carry `reason=`")),
        "{mdl:?}"
    );
}
