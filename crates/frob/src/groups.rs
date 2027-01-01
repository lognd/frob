//! The one-liners and `--help` breadcrumbs of frob's verb groups (`ticket`, `ticket triage`, ...).
//!
//! A group is a path word that only holds deeper verbs, so it has no `#[command]` of its own; the
//! breadcrumb test (`Cli::crumb_problems`) fails when a group lacks a row here or a row is stale.
// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
// frob:ticket 01MA5Z1600T0ZBZGRNV9S5901M

use gob_cli::GroupDoc;

/// Every verb group frob registers.
pub const GROUPS: &[GroupDoc] = &[
    GroupDoc::new(
        "agent",
        "Use when a coding agent works in this repository: `agent install` registers its hooks, `agent brief` prints the leased ticket.",
        "agent install",
        "agents",
        "agent brief",
    ),
    GroupDoc::new(
        "refactor",
        "Use when you move or rename a file or symbol: `refactor list` lists every pin that would break and how to fix each (it writes nothing), `refactor move FROM TO` and `refactor rename SYMREF NEW` print the plan and `--apply` rewrites the text pins.",
        "refactor list",
        "menu",
        "refactor list crates/frob/src/lib.rs",
    ),
    // frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
    GroupDoc::new(
        "board",
        "Use when you want the scrumban view of the ledger: `board show` prints the columns with WIP limits, the expedite lane and card ages.",
        "ticket list --doable",
        "tickets",
        "board show --brief",
    ),
    // frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
    GroupDoc::new(
        "rule word",
        "Use when a rule needs a catalog word (a kind, verb or flag): `rule word list` prints every word, `rule word show WORD` prints one with its fields (the old `rule words` spelling is now these two verbs).",
        "rule word show <word>",
        "menu",
        "rule word list",
    ),
    GroupDoc::new(
        "pack",
        "Use when a rule pack or tool stage needs a person's review: `pack trust` reviews untrusted packs at a terminal.",
        "check",
        "menu",
        "pack trust",
    ),
    GroupDoc::new(
        "baseline",
        "Use when a rule's standing findings are debt to pay down later: `baseline adopt` records them, `baseline prune` drops fixed ones, `baseline list [RULE]` prints each row with the finding it names.",
        "check",
        "ratchet",
        "baseline prune",
    ),
    GroupDoc::new(
        "claim",
        "Use when a ticket's holder is idle or away: heartbeat, hold, evict or restore a claim.",
        "claim notices",
        "tickets",
        "claim notices",
    ),
    GroupDoc::new(
        "config",
        "Use when you need to see or fill in frob.toml: `config show` prints every knob with where it came from.",
        "config show",
        "first",
        "config show --effective",
    ),
    GroupDoc::new(
        "coord",
        "Use when several worktrees run checks at the same time: `coord status` lists the live full checks.",
        "status",
        "menu",
        "coord status",
    ),
    GroupDoc::new(
        "cycle",
        "Use when work is planned in time boxes: create, fill, show and close cycles.",
        "cycle plan",
        "tickets",
        "cycle show",
    ),
    GroupDoc::new(
        "doc",
        "Use after moving or renaming docs: `doc remap` rewrites links to the anchors in docs/MOVED.toml.",
        "check",
        "menu",
        "doc remap --dry-run",
    ),
    GroupDoc::new(
        "graph",
        "Use when a finding about a symbol needs explaining: `graph why` shows its bindings, `graph list` its dependents.",
        "ack",
        "menu",
        "graph why <symref>",
    ),
    GroupDoc::new(
        "lease",
        "Use when a leased ticket's scope or holder must change: widen, release, rekind or list leases.",
        "lease list",
        "tickets",
        "lease list",
    ),
    GroupDoc::new(
        "ledger",
        "Used by git when it merges ticket files, not by hand: the ledger merge driver `frob init` installs.",
        "ticket doctor",
        "tickets",
        "ledger merge %O %A %B %P",
    ),
    GroupDoc::new(
        "milestone",
        "Use when tickets roll up into a release goal: create milestones, add epics, record exit criteria and evidence.",
        "release status",
        "tickets",
        "milestone list",
    ),
    GroupDoc::new(
        "milestone criterion",
        "Use when a milestone's exit criteria change: add or remove one.",
        "milestone show <version>",
        "tickets",
        "milestone criterion add <version> \"<criterion>\"",
    ),
    GroupDoc::new(
        "milestone evidence",
        "Use when an exit criterion is met: attach evidence to the milestone, then list it.",
        "release status",
        "tickets",
        "milestone evidence list <version>",
    ),
    GroupDoc::new(
        "mirror",
        "Use when tickets are mirrored to an issue tracker: render, list, alias or recreate mirrored issues.",
        "mirror list",
        "tickets",
        "mirror show <ticket>",
    ),
    GroupDoc::new(
        "release",
        "Use before cutting a version: `release status` says what blocks it, `release cut` makes it.",
        "release status",
        "release",
        "release status",
    ),
    GroupDoc::new(
        "rule",
        "Use when writing or debugging a `.grl` rule: test, check, format, scaffold or trace it.",
        "rule test",
        "first",
        "rule test",
    ),
    GroupDoc::new(
        "ticket",
        "Use when you need work to do or are recording it: `ticket list --doable` lists what can start, `ticket new` makes one.",
        "ticket list --doable",
        "tickets",
        "ticket list --doable",
    ),
    GroupDoc::new(
        "ticket branch",
        "Use once, when the ticket ledger branch does not exist yet: `ticket branch init` creates it.",
        "ticket doctor",
        "tickets",
        "ticket branch init",
    ),
    GroupDoc::new(
        "ticket evidence",
        "Use before landing or closing a ticket: attach the test or review evidence its acceptance needs.",
        "land <ticket>",
        "tickets",
        "ticket evidence list <ticket>",
    ),
    // frob:ticket 01MB8SXVKNGK5VAP9081VF5S9W
    GroupDoc::new(
        "ticket usage",
        "Use after a working session on a ticket: `ticket usage add` records the tokens it spent (the old `ticket usage TICKET` spelling is now `ticket usage add TICKET`).",
        "status --view stats --section cost",
        "tickets",
        "ticket usage add <ticket> --input 1200 --output 300",
    ),
    GroupDoc::new(
        "ticket proposals",
        "Use when an issue tracker proposed ticket changes: list, accept or decline them.",
        "ticket proposals list",
        "tickets",
        "ticket proposals list",
    ),
    GroupDoc::new(
        "ticket triage",
        "Use when the inbox (`ticket list --category triage`) has new tickets: accept, decline, snooze or mark duplicates.",
        "ticket list --doable",
        "tickets",
        "ticket triage accept <ticket>",
    ),
    // frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
    GroupDoc::new(
        "symbol",
        "Use when you are about to write a helper: `symbol list WORDS` searches the workspace's public fns and the `[[owner]]` rows for something that already does the job.",
        "check",
        "menu",
        "symbol list parse config file",
    ),
    // frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
    GroupDoc::new(
        "self",
        "Use when the installed frob itself needs care: `self update` installs a newer release and offers grimble and crunk.",
        "doctor",
        "menu",
        "self update --check",
    ),
    // frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
    GroupDoc::new(
        "remote",
        "Use when the ledger and base need to agree with the remote: `remote refresh` probes it, syncs the ledger and fast-forwards the base, `remote status` prints the cached freshness line.",
        "remote status",
        "menu",
        "remote refresh",
    ),
    // frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
    GroupDoc::new(
        "profile",
        "Use when the hints are too many or too few: `profile show` prints the reader profile, `profile set experienced` drops the newcomer hints.",
        "next",
        "first",
        "profile show",
    ),
    // frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
    GroupDoc::new(
        "teach",
        "Use when a rule's full explanation should appear again: `teach reset` forgets what this repository was taught, one rule or all.",
        "check",
        "first",
        "teach reset",
    ),
    // frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
    GroupDoc::new(
        "test",
        "Use when you need evidence for a ticket: `test run --base BASE` runs only the tests the diff reaches and records the result on the ticket; `test record --junit PATH` and `test show` write and print the run summary of a commit; `test prove TICKET --test ID` proves a bug's regression test fails on the before tree (the fix reverted) and passes at the tip.",
        "land <ticket>",
        "tickets",
        "test run --base main",
    ),
    GroupDoc::new(
        "train",
        "Use when lands are queued with `land --train`: show, run, drain or drop the merge train.",
        "train status",
        "menu",
        "train status",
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
