//! The keyword table (grmb-spec 2.6): the single source for the parser and the editor grammar.

// frob:ticket 01M3Z713VGKF4Z0JJ3263XJMC3

/// Reserved words, in every position.
pub const KEYWORDS: &[&str] = &[
    "accept",
    "age",
    "alias",
    "artifact",
    "as",
    "assumed",
    "at",
    "attr",
    "bound",
    "boundary",
    "claim",
    "clearance",
    "contract",
    "declassify",
    "decides",
    "decision",
    "digest",
    "endorse",
    "evidence",
    "exempt",
    "extend",
    "flow",
    "for",
    "include",
    "kind",
    "latency",
    "may",
    "module",
    "namespace",
    "node",
    "never",
    "of",
    "on",
    "owns",
    "pack",
    "part",
    "policy",
    "provides",
    "rate",
    "ref",
    "renamed_from",
    "satisfies",
    "shape",
    "size",
    "supersedes",
    "surface",
    "template",
    "tests",
    "transport",
    "use",
    "version",
    "versioning",
    "via",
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
    "critical",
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

/// The MDL000 text for an arrow in a flow head or between nodes (language-v2.md 3.1, 3.7).
// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
pub fn flow_arrow_message() -> String {
    "an arrow is not a flow head; write `flow NAME : A calls B`, `A reads B` or `A writes B` (the subject depends on the object; language-v2.md 3.1)"
        .to_owned()
}

/// The MDL000 text for a near-miss flow verb (language-v2.md 3.7).
// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
pub fn flow_verb_message(verb: &str) -> Option<String> {
    let fix = match verb {
        "depends" | "uses" | "imports" | "above" | "below" => {
            "choose `calls`, `reads` or `writes`: `flow NAME : A calls B`"
        }
        "subscribes" | "pulls" | "reads" => "write `A reads B`",
        "publishes" | "pushes" | "writes" => "write `A writes B`",
        _ => return None,
    };
    Some(format!("`{verb}` is not a flow verb; {fix} (language-v2.md 3.7)"))
}

// frob:ticket 01MA0FR9DTDBQ4PN7T8NW3GA4X
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
/// The MDL000 text for a renamed word written in its old spelling (also the MDL013 text for the
/// renamed capability stand-in `unknown-callee` in an `accept ... atom=`).
pub fn renamed_message(word: &str) -> Option<String> {
    match word {
        // language-v2.md 3.7: the flow words and the arrow claims.
        "label" => Some(
            "`label` was removed; write `sends LABEL;` for the data the subject sends and `returns LABEL;` for the data it gets back (language-v2.md 3.1)"
                .to_owned(),
        ),
        "producer" | "consumer" | "receives" => Some(format!(
            "`{word}` was removed; the ends of a flow are derived from the code. Delete it, and write `sends`/`returns` for the data (language-v2.md 3.1)"
        )),
        "noflow" => Some(
            "`noflow` was removed; write `never A flows to B;` (language-v2.md 3.7)".to_owned(),
        ),
        "reach" => Some("`reach` was removed; write `A flows to B;` (language-v2.md 3.7)".to_owned()),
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
        // evidence-strength.md 3: one item head per kind, the level in the header.
        "vmodel" => Some(
            "`vmodel` was replaced; write `artifact NAME : LEVEL { ... }` for a spec, design or requirement item, or `decision NAME { decides REF; ... }` for a choice (evidence-strength.md 3)"
                .to_owned(),
        ),
        "level" => Some(
            "`level` was removed as a clause; the level is in the head: `artifact NAME : LEVEL { ... }` (evidence-strength.md 3)"
                .to_owned(),
        ),
        "runnable" | "verifies" => Some(format!(
            "`{word}` was removed with the `kind test` item; write `verified_by \"path::test\";` on the `artifact` it checked (evidence-strength.md 3)"
        )),
        "manual" => Some(
            "the bare `manual because=` clause was removed with the `kind test` item; there is nothing to replace it with. Write `verified_by \"path::test\";` for a real test, or describe the item in a `///` comment (evidence-strength.md 8)"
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
        // unknown-callee.md 2 and 5: the capability stand-in names why the effect is unbounded.
        // frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
        gob_rules::unbounded::RENAMED_FROM => Some(gob_rules::unbounded::renamed_atom_message()),
        _ => renamed_word(word)
            .map(|new| format!("`{word}` was renamed to `{new}`; write `{new}`")),
    }
}
