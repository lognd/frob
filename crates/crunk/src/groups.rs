//! The one-liners and `--help` breadcrumbs of crunk's verb groups (`export`, `gallery`, ...).
//!
//! A group is a path word that only holds deeper verbs, so it has no `#[command]` of its own; the
//! breadcrumb test (`Cli::crumb_problems`) fails when a group lacks a row here or a row is stale.
// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D

use gob_cli::GroupDoc;

/// Every verb group crunk registers.
pub const GROUPS: &[GroupDoc] = &[
    GroupDoc::new(
        "agent",
        "Use when an agent needs the project's design rules as text: `agent brief` prints the project guidelines or the built-in default.",
        "design show",
        "menu",
        "agent brief",
    ),
    GroupDoc::new(
        "baseline",
        "Use when a rule's standing findings are debt to pay down later: `baseline adopt` records them, `baseline prune` drops fixed ones, `baseline list [RULE]` prints each row with the finding it names.",
        "check",
        "menu",
        "baseline prune",
    ),
    GroupDoc::new(
        "cache",
        "Use when the check cache looks stale or large: `cache ls` sizes it, `cache prune` deletes dead rows.",
        "cache ls",
        "menu",
        "cache ls",
    ),
    GroupDoc::new(
        "design",
        "Use when you need to read, search, scaffold or change design files: `design show` outlines the system (`--sheet` prints the token sheet), `design list KIND` answers questions (find, components, dupes, unused, uses, colors, violations, stylesheets, reviews), `design new` scaffolds a file, `design edit` applies an id-addressed JSON Patch.",
        "check",
        "edit",
        "design edit design/screens/home.screen.toml --patch patch.json --dry-run",
    ),
    GroupDoc::new(
        "export",
        "Use when another tool needs the tokens: export them as CSS, Tailwind, USS, C#, Figma variables or DTCG.",
        "check",
        "menu",
        "export css --out tokens.css",
    ),
    GroupDoc::new(
        "gallery",
        "Use when screens need a visual review: enumerate the cells, render them, triage the contact sheet, check the manifest.",
        "gallery enumerate",
        "menu",
        "gallery enumerate",
    ),
    GroupDoc::new(
        "handoff",
        "Use when a screen is done and goes to the builders: `handoff ready` records its hash and locks it, `handoff stamp` refreshes the content hashes.",
        "status <id>",
        "menu",
        "handoff ready <id> --dry-run",
    ),
    GroupDoc::new(
        "import",
        "Use when tokens arrive as a DTCG file from another tool: `import dtcg` validates and stores it.",
        "export dtcg",
        "menu",
        "import dtcg tokens.json --dry-run",
    ),
    GroupDoc::new(
        "rule",
        "Use when you need to see which rules `[packs]` switches on: `rule list` names them.",
        "explain <rule>",
        "menu",
        "rule list",
    ),
];

#[cfg(test)]
mod tests {
    // frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
    /// Every `next` and `example` names a real verb and flags, every topic a built tutorial page,
    /// and every group has a when-line: the breadcrumbs cannot rot.
    #[test]
    fn every_verb_and_group_has_true_breadcrumbs() {
        let problems = crate::cli().crumb_problems(crate::tutorial_cmd::TOPICS);
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    // frob:ticket 01MA5Z0YRDJNAP2G1JB2SMRCV7
    /// Following `Next:` and usage `next_command` from every page reaches `next`, save the gaps the
    /// shared allowlist names; a fixed gap must leave the allowlist.
    #[test]
    fn the_breadcrumb_walk_matches_the_shrinking_allowlist() {
        let problems = crate::cli().walk_problems(gob_cli::WALK_ALLOWLIST);
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }
}
