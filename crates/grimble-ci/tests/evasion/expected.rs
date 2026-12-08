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
pub const EXPECTED_EVASIONS: &[Expected] = &[];
