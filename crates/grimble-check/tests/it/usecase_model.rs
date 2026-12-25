#![allow(
    clippy::disallowed_methods,
    reason = "a test reads the repository's own design files, not a walked snapshot"
)]
//! The repository's own use-case model (`design/usecases/*.grmb`) stays loaded, whole and evidenced.

use std::path::{Path, PathBuf};

/// The products the use-case model must cover.
const PRODUCTS: [&str; 3] = ["frob", "grimble", "crunk"];

// frob:ticket 01M977NCS5ZR4BNRAE29S94FV5
/// One use-case file's text, from the repository root (two levels above this crate).
fn usecase_file(product: &str) -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../design/usecases")
        .join(format!("{product}.grmb"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

// frob:ticket 01M977NCS5ZR4BNRAE29S94FV5
/// The first word after `keyword ` on every line that starts with it.
fn names_after(text: &str, keyword: &str) -> Vec<String> {
    let prefix = format!("{keyword} ");
    text.lines()
        .filter_map(|l| l.strip_prefix(prefix.as_str()))
        .filter_map(|l| l.split(|c: char| !(c.is_alphanumeric() || c == '_')).next())
        .map(str::to_owned)
        .collect()
}

// frob:ticket 01M977NCS5ZR4BNRAE29S94FV5
/// The text of each `scenario` block, up to the closing brace at column 0.
fn scenario_blocks(text: &str) -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("scenario ") {
            let name = rest.split_whitespace().next().unwrap_or_default();
            current = Some((name.to_owned(), String::new()));
        } else if line == "}" {
            blocks.extend(current.take());
        } else if let Some((_, body)) = current.as_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    blocks
}

// frob:ticket 01M977NCS5ZR4BNRAE29S94FV5
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn the_model_loads_every_use_case_file() {
    let model = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/model.grmb"),
    )
    .expect("design/model.grmb");
    assert!(
        model.contains("use \"usecases/*.grmb\";"),
        "design/model.grmb does not load the use-case files"
    );
    for product in PRODUCTS {
        let text = usecase_file(product);
        assert!(
            text.contains("part of frob_repo;"),
            "{product}.grmb is not part of frob_repo"
        );
        assert!(
            text.contains(&format!("system {product}_product {{")),
            "{product}.grmb declares no system"
        );
    }
}

// frob:ticket 01M977NCS5ZR4BNRAE29S94FV5
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn every_actor_is_used_by_a_goal() {
    for product in PRODUCTS {
        let text = usecase_file(product);
        let actors = names_after(&text, "actor");
        assert!(!actors.is_empty(), "{product}.grmb declares no actor");
        for actor in actors {
            let goals = format!("goal {actor} {{");
            let refined = format!("goal {actor}.");
            assert!(
                text.contains(&goals) || text.contains(&refined),
                "{product}.grmb: actor {actor} has no goal"
            );
        }
    }
}

// frob:ticket 01M977NCS5ZR4BNRAE29S94FV5
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn every_scenario_has_evidence() {
    for product in PRODUCTS {
        let blocks = scenario_blocks(&usecase_file(product));
        assert!(blocks.len() >= 3, "{product}.grmb has too few scenarios");
        for (name, body) in blocks {
            assert!(
                body.contains("verified_by \""),
                "{product}.grmb: scenario {name} has no verified_by"
            );
        }
    }
}

// frob:ticket 01M977NCS5ZR4BNRAE29S94FV5
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn every_evidence_selector_names_an_existing_test_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for product in PRODUCTS {
        for line in usecase_file(product).lines() {
            let Some(rest) = line.trim().strip_prefix("verified_by \"") else {
                continue;
            };
            let file = rest.split("::").next().unwrap_or_default();
            assert!(
                root.join(file).is_file(),
                "{product}.grmb: evidence file {file} does not exist"
            );
        }
    }
}
