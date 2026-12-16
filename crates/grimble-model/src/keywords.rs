//! The keyword table (grmb-spec 2.6): the single source for the parser and the editor grammar.

// frob:ticket 01M3Z713VGKF4Z0JJ3263XJMC3

/// Reserved words, in every position.
pub const KEYWORDS: &[&str] = &[
    "accept",
    "age",
    "alias",
    "as",
    "assumed",
    "at",
    "attr",
    "bound",
    "boundary",
    "claim",
    "clearance",
    "consumer",
    "contract",
    "declassify",
    "decides",
    "digest",
    "endorse",
    "evidence",
    "exempt",
    "extend",
    "flow",
    "for",
    "include",
    "kind",
    "label",
    "latency",
    "level",
    "manual",
    "may",
    "module",
    "namespace",
    "node",
    "never",
    "noflow",
    "of",
    "on",
    "owns",
    "pack",
    "part",
    "policy",
    "producer",
    "provides",
    "rate",
    "reach",
    "ref",
    "renamed_from",
    "runnable",
    "satisfies",
    "shape",
    "size",
    "supersedes",
    "surface",
    "template",
    "tests",
    "transport",
    "use",
    "verifies",
    "version",
    "versioning",
    "via",
    "vmodel",
    "when",
];

/// True when `word` is reserved.
pub fn is_keyword(word: &str) -> bool {
    KEYWORDS.contains(&word)
}

/// Item heads of the planning layer, recognized at item position only (grmb-spec 2.6; `use` is the file include).
pub const PLANNING_ITEM_WORDS: &[&str] = &[
    "system", "actor", "goal", "step", "scenario", "impl", "page", "use",
];

/// Body words of the planning layer, recognized inside planning items only (grmb-spec 2.6).
pub const PLANNING_BODY_WORDS: &[&str] = &[
    "_",
    "atomic",
    "chain",
    "closed",
    "else",
    "end",
    "entry",
    "err",
    "exclusive",
    "fails",
    "from",
    "handle",
    "idempotent",
    "in",
    "max",
    "non_goal",
    "ok",
    "on_fault",
    "one_of",
    "open",
    "page",
    "propagate",
    "realizes",
    "requires",
    "restart",
    "retry",
    "sorry",
    "system",
    "terminate",
    "unknown",
    "verified_by",
    "with",
    "within",
];

/// True when `word` is a contextual planning word (item head or body word); plain identifier elsewhere.
pub fn is_planning_word(word: &str) -> bool {
    PLANNING_ITEM_WORDS.contains(&word) || PLANNING_BODY_WORDS.contains(&word)
}

/// True when `word` is in any class of the 2.6 table; a pack kind equal to one is refused (MDL031).
pub fn is_table_word(word: &str) -> bool {
    is_keyword(word) || is_planning_word(word)
}

/// The new spelling of a word renamed before v1 (`ambient`, `escalate`, `excuse`), so the old one
/// can be refused with a message naming its replacement (keyword-renames.md 2).
pub fn renamed_word(word: &str) -> Option<&'static str> {
    match word {
        "ambient" => Some("on_fault"),
        "escalate" => Some("propagate"),
        "excuse" | "excuses" => Some("exempt"),
        "attests" => Some("assumed"),
        "defer" | "hotfix" => Some("accept"),
        _ => None,
    }
}

/// The MDL000 text for `verified_by manual because=`, removed with the rung ladder.
pub fn removed_manual_message() -> &'static str {
    "`verified_by manual` was removed; there is nothing to replace it with. Write `verified_by \"path::test\"` for a real test, or `accept RULE ticket=\"ULID\" owner=NAME until=DATE because=\"WHY\"` (evidence-strength.md 8)"
}

/// The MDL000 text for a renamed word written in its old spelling.
pub fn renamed_message(word: &str) -> Option<String> {
    match word {
        // debt-forms.md 5: the two ticket words are an `accept` with the owner and date they lacked.
        "defer" | "hotfix" => Some(format!(
            "`{word}` was removed; write `accept RULE ticket=\"ULID\" owner=NAME until=DATE because=\"WHY\"`"
        )),
        // evidence-strength.md 8: the rung ladder is gone; a claim owes evidence only when its own
        // checker cannot decide it.
        "proof" => Some(
            "`proof` was removed; delete it. A claim is decided by its own checker, and `verified_by` or `assumed` supply evidence where the checker cannot (evidence-strength.md 8)"
                .to_owned(),
        ),
        // debt-forms.md 5: the statement and its assumption are one clause.
        "attests" => Some(
            "`attests` was removed; write `assumed \"STATEMENT\" [on NODE] because=\"WHY\" owner=NAME until=DATE;`, folding in the separate `assumed` clause"
                .to_owned(),
        ),
        "excuses" => Some(
            "`excuses` was removed; write `exempt ATOM for SELECTOR because=\"WHY\"`, or a `may` grant"
                .to_owned(),
        ),
        _ => renamed_word(word)
            .map(|new| format!("`{word}` was renamed to `{new}`; write `{new}`")),
    }
}
