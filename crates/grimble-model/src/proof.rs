//! The proof certificate of a class B claim (code-proofs.md section 3, slice 1).
//!
//! A claim about code is `proven` only by a [`Certificate`] whose every premise P1-P10 holds. The
//! only way to a [`Proven`] is [`Certificate::proven`]; its field is private and `Holds` cannot be
//! built outside this crate, so no call site can assert a proof. Until a slice computes a premise
//! it is `Unresolved(no-fact-kind)`, so today nothing is proven (unknown fails closed).

// frob:ticket 01M9XYEYP83B1VPDP08MBPNXQC

use std::fmt::Write as _;

/// One of the ten premises of a certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PremiseId {
    /// P1: every file with a unit in scope parsed, no hole.
    Parsed,
    /// P2: every unit in scope is owned, walked and not skipped.
    Owned,
    /// P3: every call and function-value reference resolves.
    CallClosed,
    /// P4: every implicit call is resolved the same way.
    ImplicitCallClosed,
    /// P5: every external callee has an effect row.
    EffectKnown,
    /// P6: no dynamic dispatch, eval, reflection, ffi or unsafe.
    NotDynamic,
    /// P7: every named atom has a detector and the needed fact kinds exist.
    DetectorComplete,
    /// P8: every argument slot the claim reads is decided.
    ArgumentsDecided,
    /// P9: no write to state that outlives the call.
    StateClosed,
    /// P10: keys and values of a keyed write are deterministic.
    Deterministic,
}

impl PremiseId {
    /// Every premise, in P-number order.
    pub const ALL: [PremiseId; 10] = [
        Self::Parsed,
        Self::Owned,
        Self::CallClosed,
        Self::ImplicitCallClosed,
        Self::EffectKnown,
        Self::NotDynamic,
        Self::DetectorComplete,
        Self::ArgumentsDecided,
        Self::StateClosed,
        Self::Deterministic,
    ];

    /// The `P1`..`P10` label.
    pub fn label(self) -> String {
        let n = Self::ALL
            .iter()
            .position(|p| *p == self)
            .map_or(0, |i| i + 1);
        format!("P{n}")
    }

    /// The premise name printed by `explain proof`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Parsed => "parsed",
            Self::Owned => "owned",
            Self::CallClosed => "call-closed",
            Self::ImplicitCallClosed => "implicit-call-closed",
            Self::EffectKnown => "effect-known",
            Self::NotDynamic => "not dynamic",
            Self::DetectorComplete => "detector-complete",
            Self::ArgumentsDecided => "arguments decided",
            Self::StateClosed => "state-closed",
            Self::Deterministic => "deterministic",
        }
    }
}

/// Why a premise is not established.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    /// The reason keyword (`no-fact-kind`, `open-edge`, ...).
    pub kind: &'static str,
    /// Where it was found, when a site exists.
    pub site: Option<String>,
}

/// The state of one premise: it holds or it is unresolved. There is no third, no "assumed true".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Premise {
    /// Holds, or the non-empty list of reasons; the first is the primary one.
    state: Result<(), Vec<Reason>>,
}

impl Premise {
    /// An established premise. Crate-private: only an analysis that computed it may say so.
    pub(crate) fn holds() -> Self {
        Self { state: Ok(()) }
    }

    /// An unresolved premise.
    pub fn unresolved(kind: &'static str, site: Option<String>) -> Self {
        Self {
            state: Err(vec![Reason { kind, site }]),
        }
    }

    /// An unresolved premise carrying every reason, in order, duplicates removed. An empty list
    /// would read as holding, so it falls back to `no-fact-kind`.
    // frob:ticket 01M9Z2KWK2VX1S5T1RR8WHXWGG
    pub fn unresolved_all(reasons: Vec<Reason>) -> Self {
        let mut out: Vec<Reason> = Vec::with_capacity(reasons.len());
        for r in reasons {
            if !out.contains(&r) {
                out.push(r);
            }
        }
        if out.is_empty() {
            return Self::unresolved("no-fact-kind", None);
        }
        Self { state: Err(out) }
    }

    /// The primary (first) reason, when unresolved.
    // frob:ticket 01M9Z2KWK2VX1S5T1RR8WHXWGG
    pub fn reason(&self) -> Option<&Reason> {
        self.state.as_ref().err().and_then(|v| v.first())
    }

    /// Every reason, in order; empty when the premise holds.
    // frob:ticket 01M9Z2KWK2VX1S5T1RR8WHXWGG
    pub fn reasons(&self) -> &[Reason] {
        self.state.as_ref().err().map_or(&[], Vec::as_slice)
    }

    /// True when the premise holds.
    pub fn is_holding(&self) -> bool {
        self.state.is_ok()
    }
}

/// The evidence that a claim holds on code; only [`Certificate::proven`] makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proven {
    claim: String,
}

impl Proven {
    /// The claim this proof is for.
    pub fn claim(&self) -> &str {
        &self.claim
    }
}

/// A claim, its subject and the verdict on each premise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    claim: String,
    subject: String,
    premises: Vec<(PremiseId, Premise)>,
}

impl Certificate {
    /// The certificate for `claim` on `subject` with every premise the code cannot yet compute
    /// `Unresolved(no-fact-kind)`. Slice 1 computes none, so this is the only constructor.
    pub fn assess(claim: &str, subject: &str) -> Self {
        let premises = PremiseId::ALL
            .iter()
            .map(|p| (*p, Premise::unresolved("no-fact-kind", None)))
            .collect();
        tracing::debug!(
            claim,
            subject,
            "certificate assessed with no computed premise"
        );
        Self {
            claim: claim.to_string(),
            subject: subject.to_string(),
            premises,
        }
    }

    /// A certificate whose premises were computed by an analysis in this crate.
    pub(crate) fn from_premises(
        claim: &str,
        subject: &str,
        premises: Vec<(PremiseId, Premise)>,
    ) -> Self {
        Self {
            claim: claim.to_string(),
            subject: subject.to_string(),
            premises,
        }
    }
    /// The premises with their verdicts, in P-number order.
    pub fn premises(&self) -> &[(PremiseId, Premise)] {
        &self.premises
    }

    /// The proof, only when every premise holds (and all ten are present).
    pub fn proven(&self) -> Option<Proven> {
        let complete = PremiseId::ALL
            .iter()
            .all(|id| self.premises.iter().any(|(p, _)| p == id));
        (complete && self.premises.iter().all(|(_, p)| p.is_holding())).then(|| Proven {
            claim: self.claim.clone(),
        })
    }

    /// The first unresolved premise, which a verdict of "undecided" names.
    pub fn first_unresolved(&self) -> Option<(PremiseId, &Reason)> {
        self.premises
            .iter()
            .find_map(|(id, p)| p.reason().map(|r| (*id, r)))
    }

    /// The note for a refuter that found nothing: `no use observed (not proven: P1, P2)`, naming
    /// every unresolved premise. With every premise holding it says `proven`.
    pub fn observation_note(&self, what: &str) -> String {
        let open: Vec<String> = self
            .premises
            .iter()
            .filter(|(_, p)| !p.is_holding())
            .map(|(id, _)| id.label())
            .collect();
        if open.is_empty() && self.proven().is_some() {
            format!("no {what} observed (proven)")
        } else {
            format!("no {what} observed (not proven: {})", open.join(", "))
        }
    }

    /// The `explain proof` text: one line per premise.
    pub fn explain(&self) -> String {
        let mut out = format!("{} on {}\n", self.claim, self.subject);
        for (id, p) in &self.premises {
            let _ = match p.reason() {
                None => writeln!(out, "  {} {}: holds", id.label(), id.name()),
                Some(r) => writeln!(
                    out,
                    "  {} {}: unresolved ({}{})",
                    id.label(),
                    id.name(),
                    r.kind,
                    r.site
                        .as_deref()
                        .map(|s| format!(", {s}"))
                        .unwrap_or_default()
                ),
            };
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn all_holding() -> Certificate {
        Certificate {
            claim: "never".into(),
            subject: "n".into(),
            premises: PremiseId::ALL
                .iter()
                .map(|p| (*p, Premise::holds()))
                .collect(),
        }
    }

    #[test]
    fn nothing_is_proven_today() {
        let c = Certificate::assess("idempotent", "step");
        assert!(c.proven().is_none());
        assert_eq!(
            c.first_unresolved().map(|(i, _)| i),
            Some(PremiseId::Parsed)
        );
        assert!(
            c.explain()
                .contains("P10 deterministic: unresolved (no-fact-kind)")
        );
    }

    #[test]
    fn observation_note_names_every_open_premise() {
        let c = Certificate::assess("never", "n");
        let note = c.observation_note("use");
        assert!(note.starts_with("no use observed (not proven: P1, P2,"));
        assert!(note.ends_with("P10)"));
        assert_eq!(
            all_holding().observation_note("use"),
            "no use observed (proven)"
        );
    }

    // frob:ticket 01M9ZZQXEV20H6T10AA9TEHWKR
    // frob:tests crates/grimble-model/src/proof.rs::Proven.claim
    #[test]
    fn all_premises_holding_proves() {
        assert!(all_holding().proven().is_some());
        assert_eq!(all_holding().proven().unwrap().claim(), "never");
    }

    #[test]
    fn a_missing_premise_is_not_a_proof() {
        let mut c = all_holding();
        c.premises.pop();
        assert!(c.proven().is_none());
    }

    proptest! {
        /// EF 8.3 invariant 4: turning any premise Unresolved never yields `proven`.
        #[test]
        fn any_unresolved_premise_voids_the_proof(i in 0usize..10, site in "[a-z]{0,6}") {
            let mut c = all_holding();
            c.premises[i].1 = Premise::unresolved("open-edge", Some(site));
            prop_assert!(c.proven().is_none());
            prop_assert_eq!(c.first_unresolved().map(|(id, _)| id), Some(PremiseId::ALL[i]));
        }
    }
}
