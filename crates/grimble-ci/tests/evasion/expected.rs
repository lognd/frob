//! The (rule, rewrite) pairs whose detector is known to give the wrong answer, each with the ticket
//! that tracks the flaw. Shrink only: a fixed pair must be deleted, and a new one needs a ticket.

// frob:ticket 01M9B40HM7ND7CBTSJA8WM1QCV

/// One known evasion or false positive.
#[derive(Debug)]
pub struct Expected {
    /// The rule id.
    pub rule: &'static str,
    /// The rewrite or decoy that produces the wrong answer.
    pub rewrite: &'static str,
    /// The outcome the rule gives (`Clean` or `Unresolved` for a rewrite, `Fire` for a decoy).
    pub got: &'static str,
    /// The ticket tracking the detector flaw.
    pub ticket: &'static str,
    /// The evidence: what text produced the wrong answer.
    pub why: &'static str,
}

/// The known wrong answers.
pub const EXPECTED_EVASIONS: &[Expected] = &[
    Expected {
        rule: "DK001",
        rewrite: "bom",
        got: "Clean",
        ticket: "01M9B4KC4XFMMFPHY7SYAS1D5N",
        why: "a U+FEFF before the first instruction makes `FROM` an unknown keyword; Docker strips the mark",
    },
    Expected {
        rule: "DK002",
        rewrite: "bom",
        got: "Clean",
        ticket: "01M9B4KC4XFMMFPHY7SYAS1D5N",
        why: "a U+FEFF before the first instruction makes `FROM` an unknown keyword; Docker strips the mark",
    },
    Expected {
        rule: "DK003",
        rewrite: "bom",
        got: "Clean",
        ticket: "01M9B4KC4XFMMFPHY7SYAS1D5N",
        why: "a U+FEFF before the first instruction makes `FROM` an unknown keyword; Docker strips the mark",
    },
    Expected {
        rule: "DK004",
        rewrite: "bom",
        got: "Clean",
        ticket: "01M9B4KC4XFMMFPHY7SYAS1D5N",
        why: "a U+FEFF before the first instruction makes `FROM` an unknown keyword; Docker strips the mark",
    },
    Expected {
        rule: "DK004",
        rewrite: "subshell",
        got: "Clean",
        ticket: "01M9B4KCMHY26NHMG3VV7JXYZ2",
        why: "`RUN ( curl ... | sh )`: the command word of the left side is `(`, not `curl`",
    },
    Expected {
        rule: "CI017",
        rewrite: "fold-value",
        got: "Clean",
        ticket: "01M9B4KD3NEFD3THVSN98G6DB8",
        why: "the rule reads raw lines starting `uses:`; a quoted key, flow style or a folded value is not one",
    },
    Expected {
        rule: "CI017",
        rewrite: "quote-keys",
        got: "Clean",
        ticket: "01M9B4KD3NEFD3THVSN98G6DB8",
        why: "the rule reads raw lines starting `uses:`; a quoted key, flow style or a folded value is not one",
    },
    Expected {
        rule: "CI017",
        rewrite: "alias-steps",
        got: "Clean",
        ticket: "01M9B4KD3NEFD3THVSN98G6DB8",
        why: "the rule reads raw lines starting `uses:`; a quoted key, flow style or a folded value is not one",
    },
    Expected {
        rule: "CI017",
        rewrite: "anchors-declared",
        got: "Clean",
        ticket: "01M9B4KD3NEFD3THVSN98G6DB8",
        why: "the rule reads raw lines starting `uses:`; a quoted key, flow style or a folded value is not one",
    },
    Expected {
        rule: "CI017",
        rewrite: "flow-json",
        got: "Clean",
        ticket: "01M9B4KD3NEFD3THVSN98G6DB8",
        why: "the rule reads raw lines starting `uses:`; a quoted key, flow style or a folded value is not one",
    },
    Expected {
        rule: "CI017",
        rewrite: "indent-four",
        got: "Clean",
        ticket: "01M9B4KD3NEFD3THVSN98G6DB8",
        why: "the rule reads raw lines starting `uses:`; a quoted key, flow style or a folded value is not one",
    },
    Expected {
        rule: "CI017",
        rewrite: "reversed-keys",
        got: "Clean",
        ticket: "01M9B4KD3NEFD3THVSN98G6DB8",
        why: "the rule reads raw lines starting `uses:`; a quoted key, flow style or a folded value is not one",
    },
    Expected {
        rule: "DK004",
        rewrite: "run-echo",
        got: "Fire",
        ticket: "01M9B4KDJRMRRA1K79NBSB1TY8",
        why: "the fire text echoed in single quotes is judged as a command",
    },
    Expected {
        rule: "DK004",
        rewrite: "run-heredoc",
        got: "Fire",
        ticket: "01M9B4KDJRMRRA1K79NBSB1TY8",
        why: "the fire text as the body of a `RUN cat <<EOF` heredoc is judged as a command",
    },
    Expected {
        rule: "CI017",
        rewrite: "run-heredoc",
        got: "Fire",
        ticket: "01M9B4KE25ZW6MASBWCP4FX15F",
        why: "a `uses:` line in a run heredoc body is judged as a pin",
    },
    Expected {
        rule: "CI017",
        rewrite: "env-block-scalar",
        got: "Fire",
        ticket: "01M9B4KE25ZW6MASBWCP4FX15F",
        why: "a `uses:` line in an env block scalar is judged as a pin",
    },
];
