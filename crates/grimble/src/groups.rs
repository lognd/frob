//! The one-liners and `--help` breadcrumbs of grimble's verb groups (`baseline`, `rule`, ...).
//!
//! A group is a path word that only holds deeper verbs, so it has no `#[command]` of its own; the
//! breadcrumb test (`Cli::crumb_problems`) fails when a group lacks a row here or a row is stale.
// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D

use gob_cli::GroupDoc;

/// Every verb group grimble registers.
pub const GROUPS: &[GroupDoc] = &[
    GroupDoc::new(
        "baseline",
        "Use when a rule's standing findings are debt to pay down later: `baseline adopt` records them, `baseline prune` drops fixed ones, `baseline list [RULE]` prints each row with the finding it names.",
        "check",
        "loop",
        "baseline prune",
    ),
    // frob:ticket 01MAFZ4E1R8GHF1WN3K9WVJV9T
    GroupDoc::new(
        "config",
        "Use when you need to know which packs and rules a file gets, or how policy changed: `config show --for FILE` names the packs in effect, `config diff --base REF` lists policy changes and weakenings.",
        "check",
        "first",
        "config show --for src/main.rs",
    ),
    // frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
    GroupDoc::new(
        "docs",
        "Use when a design page needs its slice table: `docs plan NAME` prints design/plan/NAME.grmb as a markdown table of each deliverable and its derived state.",
        "status --view plan",
        "vmodel",
        "docs plan language-v2",
    ),
    GroupDoc::new(
        "exceptions",
        "Use when you need to see what the model accepts or defers: `exceptions list` counts what each exception suppresses.",
        "check",
        "debt",
        "exceptions list",
    ),
    GroupDoc::new(
        "graph",
        "Use when tools or diagrams need the model graph: `graph show` exports items, bindings and obligations, or mermaid diagrams with `--mermaid`.",
        "graph show",
        "flows",
        "graph show --mermaid",
    ),
    GroupDoc::new(
        "rule",
        "Use when writing or debugging a `.grl` rule: test, check, format, scaffold or trace it.",
        "rule test",
        "menu",
        "rule test",
    ),
    // frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
    GroupDoc::new(
        "rule word",
        "Use when a .grl rule needs a catalog word (a kind, verb or flag): `rule word list` prints every word, `rule word show WORD` prints one with its fields (the old `rule words` spelling is now these two verbs).",
        "rule word show <word>",
        "menu",
        "rule word list",
    ),
    GroupDoc::new(
        "scenario",
        "Use when a planning scenario needs reading: `scenario show` renders it as prose, `scenario trace` follows it to its steps.",
        "scenario trace <scenario>",
        "usecases",
        "scenario trace <scenario>",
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
