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
    "double",
    "endorse",
    "evidence",
    "exempt",
    "extend",
    "flow",
    "for",
    "include",
    "kind",
    "latency",
    "link",
    "may",
    "module",
    "node",
    "never",
    "of",
    "offers",
    "on",
    "owns",
    "pack",
    "part",
    "policy",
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
    "use",
    "version",
    "versioning",
    "via",
];

// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
/// Words the parser matches by spelling at one fixed position (`ceiling`, the `uses` of `never N uses`,
/// `outside`, the `lang` and `stands_for` clauses, the `to` and `key` clauses of a `link`). They stay
/// plain identifiers elsewhere, so they are not in [`KEYWORDS`]; the vocabulary registry lists them
/// from here.
pub const CONTEXTUAL_WORDS: &[&str] = &[
    "ceiling",
    "declare",
    "fn",
    "implements",
    "interface",
    "key",
    "lang",
    "optional",
    "outside",
    "stands_for",
    "to",
    "uses",
    "where",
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
    Some(format!(
        "`{verb}` is not a flow verb; {fix} (language-v2.md 3.7)"
    ))
}

// frob:ticket 01MA0FR9DTDBQ4PN7T8NW3GA4X
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
// frob:ticket 01MAEZ6AQG13BEXVSP0YMH3XW7
/// The MDL000 text for a renamed word written in its old spelling (also the MDL013 text for the
/// renamed capability stand-in `unknown-callee` in an `accept ... atom=`), ending in the
/// `grimble explain WORD` page of the word (the capability stand-in has none).
pub fn renamed_message(word: &str) -> Option<String> {
    let text = renamed_text(word)?;
    if word == gob_rules::unbounded::RENAMED_FROM {
        return Some(text);
    }
    Some(format!("{text}; see `grimble explain {word}`"))
}

// frob:ticket 01MA0FR9DTDBQ4PN7T8NW3GA4X
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
// frob:ticket 01MAJ03CS6HNK6JBC1NFRGBDSB
/// The text of [`renamed_message`] without its `explain` pointer.
// frob:ticket 01MAN76VDAR02EM75NCR67PVHD
pub fn renamed_text(word: &str) -> Option<String> {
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
        // language-v2.md 3.7 (slice L3): the remaining respellings.
        "forbid" | "forbids" => Some(format!(
            "`{word}` was removed; write `never uses ATOM [except via SELECTOR];` (language-v2.md 3.7)"
        )),
        "provides" => Some(
            "`provides` was renamed to `offers`; write `offers ATOM via SELECTOR;` (language-v2.md 3.7)"
                .to_owned(),
        ),
        "realizes" => Some(
            "`realizes` was renamed to `satisfies`; write `scenario NAME satisfies GOAL` (language-v2.md 3.7)"
                .to_owned(),
        ),
        "exports" | "exposes" | "public" => Some(format!(
            "`{word}` is not a clause; write `surface SELECTOR;` for what the node shows the world (language-v2.md 3.7)"
        )),
        "works" | "tolerates" | "degrades" | "optional" => Some(format!(
            "`{word}` is not a clause; write `GOAL survives NODE;` (language-v2.md 3.7)"
        )),
        "deletes" | "forgets" | "purges" => Some(format!(
            "`{word}` is not a clause; write `erases LABEL everywhere within QUANTITY;` on a scenario (language-v2.md 3.7)"
        )),
        "retention" => Some(
            "`retention` is not a clause; write `offers retention = QUANTITY;` (language-v2.md 3.7)"
                .to_owned(),
        ),
        "deploys" | "deployed" | "colocated" | "same" => Some(format!(
            "`{word}` is not a clause; write `ships with NODE;` (language-v2.md 3.7)"
        )),
        "waive" => Some(
            "`waive` is not a clause; write `exempt ATOM at SELECTOR because=\"WHY\";` (language-v2.md 3.7)"
                .to_owned(),
        ),
        "must" => Some(
            "`must not use` is not a clause; write `never uses ATOM;` (language-v2.md 3.7)".to_owned(),
        ),
        // reserved-words.md RW1 to RW3 and the 2026-12 language rulings (ticket 01MAJ03CS6HNK6JBC1NFRGBDSB):
        // a word is kept only if a rule reads it.
        "growth" | "fanout" | "condition" => Some(format!(
            "`{word}` was removed; no rule read it. State the outcome paths with `=>`, `-!>` or `on_fault`, and let the receiver count come from `link`s (reserved-words.md RW1)"
        )),
        "utilization" => Some(
            "`bound utilization` was removed; it stayed Unresolved by design. Use `bound units_used N;` or `bound fan_out` (reserved-words.md RW2)"
                .to_owned(),
        ),
        "refines" | "allocates" | "blocked_by" => Some(format!(
            "`{word}` was removed; nest the item with `satisfies`, allocate with `owns`, and record blocking with the ticket `blocked-by` link (reserved-words.md RW3)"
        )),
        "transport" => Some(
            "`transport` was removed; no rule read it. Delete it; the mechanism belongs on the `link` (ticket 01MAJ03CS6HNK6JBC1NFRGBDSB)"
                .to_owned(),
        ),
        "always" => Some(
            "`always S uses A` was removed; write the negative form `never S uses A;` (distributed-stacks.md 3.1)"
                .to_owned(),
        ),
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
            "`excuses` was removed; write `exempt ATOM at SELECTOR because=\"WHY\"`, or a `may` grant"
                .to_owned(),
        ),
        // unknown-callee.md 2 and 5: the capability stand-in names why the effect is unbounded.
        // frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
        gob_rules::unbounded::RENAMED_FROM => Some(gob_rules::unbounded::renamed_atom_message()),
        _ => removed_form_text(word).or_else(|| {
            renamed_word(word)
                .map(|new| format!("`{word}` was renamed to `{new}`; write `{new}`"))
        }),
    }
}

/// The MDL000 text of an item form removed because no model used it (N07).
// frob:ticket 01MAN76VDAR02EM75NCR67PVHD
// frob:ticket 01MB96J9FHX1171H98636V9TEN
fn removed_form_text(word: &str) -> Option<String> {
    match word {
        "namespace" => Some(
            "`namespace` was removed; a model file is one module, so write the item with its full name and split by `module` or `system NAME { ... }`"
                .to_owned(),
        ),
        "when" => Some(
            "`when` was removed; write the sentence as a `///` line above the boundary".to_owned(),
        ),
        _ => None,
    }
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// The one canonical spelling every `where` near miss points at (claim-compaction.md 4.1).
const WHERE_FORM: &str = "never A depends on B where attr K of A <= attr K of B;";

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// The MDL000 text of a clause that begins with a word of an older layering spelling, or `None` (claim-compaction.md 4.7).
/// The parser knows these words only to print this fix line.
pub fn where_near_miss(word: &str) -> Option<String> {
    let see = "see `grimble explain where`";
    match word {
        "layered" | "depends" | "strictly" | "no" => Some(format!(
            "a layer fence is one quantified claim; write `{WHERE_FORM}` (use `<` to let same-layer nodes depend on each other); {see}"
        )),
        "layers" | "tiers" => Some(format!(
            "give each node `attr layer = N;` and write the `where` claim `{WHERE_FORM}`; {see}"
        )),
        "forall" | "every" => Some(format!(
            "a `where` claim quantifies over the nodes that carry the attr: `never A depends on B where ...`; {see}"
        )),
        _ => None,
    }
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// The MDL000 text of a word that follows a `where` claim's comparison where `;` belongs (claim-compaction.md 4.7).
pub fn where_exception_message(word: &str) -> Option<String> {
    matches!(word, "except" | "ignore" | "skip" | "allow").then(|| {
        "a `where` claim has no exceptions: change the node's attr, or write `accept CLAIM001 on C[X, Y] owner= until= because=` for one member; see `grimble explain where`".to_owned()
    })
}

/// The MDL000 text for a `bound` metric that was renamed (language-v2.md 3.7).
// frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
pub fn bound_metric_message(metric: &str) -> Option<String> {
    match metric {
        "width" | "touches" | "targets" => Some(format!(
            "`bound {metric}` was renamed; write `bound units_used N;` or `bound fan_out` (language-v2.md 3.7)"
        )),
        _ => None,
    }
}

/// The MDL000 text of a production that parses but no rule reads yet (language-v2.md 8, L3).
// frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
pub fn not_built_message(what: &str, slice: &str) -> String {
    let who = if slice == "DS" {
        "no slice builds it yet (distributed-stacks.md, language-v2.md 9)".to_owned()
    } else {
        format!("slice {slice} reads it")
    };
    format!("{what} is not built: {who}. Delete it until that lands (language-v2.md 8) [not-built]")
}

// frob:ticket 01MA5DR08428SVB225X3K8SCFH
/// The count metrics of a `bound` claim: measured on the declared flow graph and the crossing, not on a quantity (language-v2.md 3.2, slice L11).
pub const COUNT_BOUND_METRICS: [&str; 4] = ["fan_out", "fan_in", "units_used", "writers"];
