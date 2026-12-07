//! The offline page of a pack rule: its slug and `explain` text, read from the embedded GRL source.

// frob:ticket 01M97F90HN7C3Q5ASMZ3J46NWC

/// The slug and the `explain` text of pack rule `id` (upper-case) among the embedded `rules`
/// (pack-relative file, GRL source), or `None` when no file is named `ID.grl` or it has no
/// `explain` block.
#[must_use]
pub fn rule_page(rules: &[(&str, &str)], id: &str) -> Option<(String, String)> {
    let (_, text) = rules.iter().find(|(file, _)| {
        file.rsplit('/').next().and_then(|n| n.strip_suffix(".grl")) == Some(id)
    })?;
    let head = text.lines().next()?;
    let slug = head.split('"').nth(1)?.to_owned();
    let body = text.split("explain \"\"\"").nth(1)?;
    let body = body.split("\"\"\"").next()?;
    let page = body
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned();
    Some((slug, page))
}

#[cfg(test)]
mod tests {
    use super::rule_page;

    const RULES: [(&str, &str); 1] = [(
        "rules/sub/X101.grl",
        "rule X101 \"some-slug\" {\n  severity error\n  explain \"\"\"\n    Why.\n    ## Remedy\n    Fix it.\n  \"\"\"\n}\n",
    )];

    // frob:tests crates/gob-packs/src/page.rs::rule_page
    #[test]
    fn the_page_is_the_dedented_explain_block_and_an_unknown_id_is_none() {
        let (slug, page) = rule_page(&RULES, "X101").expect("page");
        assert_eq!(slug, "some-slug");
        assert_eq!(page, "Why.\n## Remedy\nFix it.");
        assert!(rule_page(&RULES, "X102").is_none());
    }
}
