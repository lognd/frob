//! The inputs of WORK001 and WORK002 (work-truth.md 3.3): what each `delivers` probe found, and
//! what the page of a plan file claims in its `Implementation:` header.

// frob:ticket 01MA57MR6CG7JMT33JF374814W

use grimble_model::ModelFiles;
use grimble_model::work_plan::{PLAN_DIR, work_items};

/// The page directory whose `X.md` pairs with plan file `design/plan/X.grmb`.
const PAGE_DIR: &str = "docs/design/";

/// `planned` or `implemented` for the `Implementation:` field of a one-line blockquote header,
/// `None` when the header is absent or starts with any other word.
pub fn implementation_claim(text: &str) -> Option<&'static str> {
    let line = text
        .lines()
        .take(8)
        .find(|l| l.contains("**Implementation:**"))?;
    let rest = line.split("**Implementation:**").nth(1)?.trim_start();
    let word: String = rest
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect::<String>()
        .to_ascii_lowercase();
    match word.as_str() {
        "planned" => Some("planned"),
        "implemented" | "built" => Some("implemented"),
        _ => None,
    }
}

/// What the product can answer about `delivers KIND NAME` without the CLI tree: rules,
/// keywords and productions. Verbs and config keys stay unanswered here (`None`).
fn answer(kind: &str, name: &str) -> Option<bool> {
    match kind {
        "rule" => Some(crate::knows_rule(name)),
        "keyword" => Some(grimble_model::keywords::is_keyword(name)),
        "production" => grimble_model::work_plan::production_built(name),
        _ => None,
    }
}

/// Fill the plan probes and page claims of `model` from its plan files and the pages among `paths`.
pub fn fill(
    model: &mut ModelFiles,
    paths: &[String],
    read: &mut dyn FnMut(&str) -> std::io::Result<Vec<u8>>,
) {
    let items = work_items(model, PLAN_DIR);
    if items.is_empty() {
        return;
    }
    for (kind, name) in items.iter().flat_map(|i| i.delivers.iter()) {
        if let Some(found) = answer(kind, name) {
            model.plan_probes.insert(format!("{kind} {name}"), found);
        }
    }
    for page in paths.iter().filter(|p| p.starts_with(PAGE_DIR)) {
        let Some(stem) = std::path::Path::new(page)
            .file_stem()
            .and_then(|s| s.to_str())
        else {
            continue;
        };
        let plan = format!("{PLAN_DIR}{stem}.grmb");
        if !std::path::Path::new(page)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            || !model.files.contains_key(&plan)
        {
            continue;
        }
        let Ok(bytes) = read(page) else { continue };
        if let Some(claim) = implementation_claim(&String::from_utf8_lossy(&bytes)) {
            model.plan_claims.insert(plan, claim.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble-check/src/plan_header.rs::implementation_claim
    // frob:ticket 01MA57MR6CG7JMT33JF374814W
    #[test]
    fn the_first_word_of_the_header_is_the_claim() {
        let h = |w: &str| format!("# T\n\n> **Status:** draft | **Implementation:** {w}\n");
        assert_eq!(implementation_claim(&h("planned")), Some("planned"));
        assert_eq!(implementation_claim(&h("Planned; later")), Some("planned"));
        assert_eq!(implementation_claim(&h("implemented")), Some("implemented"));
        assert_eq!(implementation_claim(&h("built (x)")), Some("implemented"));
        assert_eq!(implementation_claim(&h("partial")), None);
        assert_eq!(implementation_claim(&h("L1 built")), None);
        assert_eq!(implementation_claim("# T\n\nno header\n"), None);
    }
}
