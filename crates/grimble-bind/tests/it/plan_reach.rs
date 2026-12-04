//! PLAN008 page reachability follows `from` edges from an entry page through any chain depth.

// frob:ticket 01M8ZFF9VXE8M6QKHGNN3Y1PDP

use grimble_bind::model;
use grimble_bind::owner::Owners;
use grimble_bind::plan::findings;
use grimble_bind::relation::Relation;
use grimble_model::ModelFiles;

/// A model with a `n`-page chain from an entry page and a two-page `from` cycle no entry reaches.
fn chain_src(n: usize) -> String {
    let mut parts = vec![
        "grimble = \"2\";\nmodule m;\n\nsystem s { title \"S\"; }\n".to_owned(),
        "page p0 { entry; ui = \"src/lib.rs::run\"; }\n".to_owned(),
    ];
    for i in 1..n {
        let prev = i - 1;
        parts.push(format!(
            "page p{i} {{ from p{prev}; ui = \"src/lib.rs::run\"; }}\n"
        ));
    }
    parts.push("page ca { from cb; ui = \"src/lib.rs::run\"; }\n".to_owned());
    parts.push("page cb { from ca; ui = \"src/lib.rs::run\"; }\n".to_owned());
    parts.concat()
}

fn unreachable_pages(n: usize) -> Vec<String> {
    let files = ModelFiles::new().with_file("model.grmb", chain_src(n).into_bytes());
    let model = model::load(&files);
    let mut hits: Vec<String> = findings(&model, &Relation::default(), &Owners::default())
        .findings
        .into_iter()
        .filter(|f| f.rule == "PLAN008")
        .map(|f| f.message)
        .collect();
    hits.sort();
    hits
}

#[test]
// frob:tests crates/grimble-bind/src/plan.rs::findings
fn a_long_from_chain_is_reachable_and_an_unfed_cycle_is_not() {
    let hits = unreachable_pages(300);
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!(hits[0].contains("ca"), "{hits:?}");
    assert!(hits[1].contains("cb"), "{hits:?}");
}
