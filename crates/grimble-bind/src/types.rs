//! The vocabulary of the binding relation: roles, statuses, sources, rows and findings
//! (binding.md 1.2, 1.3 and 2).

// frob:ticket 01M3Z71450ZE377RBK3EG1XSWC

use gob_rules::{Finding, RequiredReason, RuleId, Severity, UnresolvedReason};
use gob_text::{FileInterner, Span, TextRange, TextSize};
use serde_json::{Value, json};

/// How an item binds to code (binding.md 1.2).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Role {
    /// A node owns identities (a function: each identity has at most one owner).
    Owns,
    /// The one identity a contract is the shape of.
    Shape,
    /// The one unit or document anchor a vmodel refers to.
    Ref,
    /// The units that evidence a claim.
    Evidence,
    /// The code an impl or page is realized by (grmb-spec 11.7).
    Realization,
    /// The tests or checks that verify a planning item (grmb-spec 13.2).
    VerifiedBy,
}

impl Role {
    /// The role as the sibling document spells it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owns => "owns",
            Self::Shape => "shape",
            Self::Ref => "ref",
            Self::Evidence => "evidence",
            Self::Realization => "realization",
            Self::VerifiedBy => "verified_by",
        }
    }

    /// The role a `role=` directive attribute spells.
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "owns" => Self::Owns,
            "shape" => Self::Shape,
            "ref" => Self::Ref,
            "evidence" => Self::Evidence,
            "realization" => Self::Realization,
            "verified_by" => Self::VerifiedBy,
            _ => return None,
        })
    }
}

/// The one status vocabulary of the design set, ordered `Unknown < May < Must`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Status {
    /// Nothing is claimed (the hidden remainder).
    Unknown,
    /// Possibly bound.
    May,
    /// Bound on Must facts only.
    Must,
}

impl Status {
    /// The status as the sibling document spells it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::May => "may",
            Self::Must => "must",
        }
    }
}

/// The ranked source of a fact (binding.md 2); a lower rank is stronger.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Source {
    /// An explicit `grimble:binds` directive.
    Directive = 1,
    /// A model selector clause.
    Selector = 2,
    /// Pack inference (a stub until packs load).
    Inference = 3,
    /// Nothing: the residual of an unseen remainder.
    Residual = 4,
}

impl Source {
    /// The numeric rank, 1 to 4.
    pub const fn rank(self) -> u8 {
        self as u8
    }
}

/// One row of B with its provenance (binding.md 1.3).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Row {
    /// Anchor of the item (`node/cli`).
    pub entity: String,
    /// The role.
    pub role: Role,
    /// Symref of the bound identity; `None` for the hidden remainder (rank 4).
    pub identity: Option<String>,
    /// The unit kind of the identity (`function`, `module`, ...), when known.
    pub unit_kind: Option<String>,
    /// The status of the row.
    pub status: Status,
    /// The rank that produced it.
    pub source: Source,
    /// The clause anchor (`node/cli/owns[0]`) or the directive site (`path@offset`).
    pub anchor: Option<String>,
    /// The residual reason of a rank 4 row.
    pub reason: Option<String>,
    /// The specificity vector of a rank 2 `owns` row (grmb-spec 6.5).
    pub specificity: Option<[i32; 6]>,
    /// True when a stronger fact decided the owner differently; the row stays as provenance.
    pub overridden: bool,
    /// The realization clause kind (`ui`, `handler`, ...) of a `realization` row, else `None`.
    pub realization_kind: Option<String>,
}

impl Row {
    // frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
    /// The row as an item of the sibling document's `bindings` array.
    pub fn to_json(&self) -> Value {
        let mut row = json!({
            "item": self.entity,
            "role": self.role.as_str(),
            "identity": self.identity,
            "status": self.status.as_str(),
            "rank": self.source.rank(),
            "anchor": self.anchor,
            "reason": self.reason,
        });
        if let Some(kind) = &self.realization_kind {
            row["realization_kind"] = json!(kind);
        }
        row
    }
}

/// Why a finding is Unresolved (binding.md 2.4): the `sys-unresolved/<reason>` family.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reason {
    /// A matched artifact holds opaque, hole, phase or an unreadable file.
    UnseenRemainder,
    /// The owner or row is May only.
    MayOnlyOwner,
    /// The language is F0 or F1 for a facet the rule needs.
    Fidelity,
    /// A requested inference rule could not run.
    InferenceUnavailable,
    /// Zero subjects over a scope that was not wholly not-applicable.
    Vacuous,
    /// `grimble.lock` exists but cannot be read or parsed.
    LockUnreadable,
    /// An import or call edge is May or has no known target, so no owner pair can be claimed.
    UnresolvedEdge,
    /// A call argument cannot be resolved statically, so an argument-scoped grant cannot be checked.
    UnresolvedArgument,
    /// No enabled detector covers the language (or the pack atom in it), so its uses are unknown.
    // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
    NoDetector,
    /// An allow row, a config file or a principal the infrastructure reader cannot decide (language-v2 L19).
    // frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
    ConfigOpaque,
    /// A dependency, package or macro the analysis does not know, so what it does is unknown.
    // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
    UnknownDep,
    /// A patch or mock whose target is computed or cannot be resolved may replace the unit a test is cited for.
    // frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
    PatchOpaque,
}

impl Reason {
    /// The reason code (`unseen-remainder`).
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnseenRemainder => "unseen-remainder",
            Self::MayOnlyOwner => "may-only-owner",
            Self::Fidelity => "fidelity",
            Self::InferenceUnavailable => "inference-unavailable",
            Self::Vacuous => "vacuous",
            Self::LockUnreadable => "lock-unreadable",
            Self::UnresolvedEdge => "unresolved-edge",
            Self::UnresolvedArgument => "unresolved-argument",
            Self::NoDetector => "no-detector",
            Self::ConfigOpaque => "config-opaque",
            Self::UnknownDep => "unknown-dep",
            Self::PatchOpaque => "patch-opaque",
        }
    }
}

impl Reason {
    /// The reason a code names, or `None` for a code no variant owns.
    pub fn from_code(code: &str) -> Option<Self> {
        [
            Self::UnseenRemainder,
            Self::MayOnlyOwner,
            Self::Fidelity,
            Self::InferenceUnavailable,
            Self::Vacuous,
            Self::LockUnreadable,
            Self::UnresolvedEdge,
            Self::UnresolvedArgument,
            Self::NoDetector,
            Self::ConfigOpaque,
            Self::UnknownDep,
            Self::PatchOpaque,
        ]
        .into_iter()
        .find(|r| r.code() == code)
    }

    /// The binding reason a typed reason came from; the inverse of [`Reason::typed`] over what binding emits.
    pub fn from_typed(reason: &UnresolvedReason) -> Option<Self> {
        Some(match reason {
            UnresolvedReason::Opaque(code) if code == "unseen-remainder" => Self::UnseenRemainder,
            UnresolvedReason::EdgeMay => Self::MayOnlyOwner,
            UnresolvedReason::Fidelity => Self::Fidelity,
            UnresolvedReason::Partial => Self::InferenceUnavailable,
            UnresolvedReason::Vacuous => Self::Vacuous,
            UnresolvedReason::ParseFailed => Self::LockUnreadable,
            UnresolvedReason::EdgeUnknown => Self::UnresolvedEdge,
            UnresolvedReason::Opaque(code) if code == "unresolved-argument" => {
                Self::UnresolvedArgument
            }
            UnresolvedReason::Opaque(code) if code == "no-detector" => Self::NoDetector,
            UnresolvedReason::Opaque(code) if code == "unknown-dep" => Self::UnknownDep,
            UnresolvedReason::Opaque(code) if code == "patch-opaque" => Self::PatchOpaque,
            _ => return None,
        })
    }

    /// The typed reason [`gob_rules::Finding::reason`] carries for this binding reason.
    pub fn typed(self) -> UnresolvedReason {
        match self {
            Self::UnseenRemainder
            | Self::UnresolvedArgument
            | Self::NoDetector
            | Self::UnknownDep
            | Self::PatchOpaque
            | Self::ConfigOpaque => UnresolvedReason::Opaque(self.code().to_owned()),
            Self::MayOnlyOwner => UnresolvedReason::EdgeMay,
            Self::Fidelity => UnresolvedReason::Fidelity,
            Self::InferenceUnavailable => UnresolvedReason::Partial,
            Self::Vacuous => UnresolvedReason::Vacuous,
            Self::LockUnreadable => UnresolvedReason::ParseFailed,
            Self::UnresolvedEdge => UnresolvedReason::EdgeUnknown,
        }
    }
}

/// A finding before its span is interned: the rule, a path and a byte range.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BindFinding {
    /// The rule id (`SYS003`).
    pub rule: &'static str,
    /// The severity.
    pub severity: Severity,
    /// Repo-relative file the finding points into.
    pub file: Option<String>,
    /// Byte range in that file.
    pub range: Option<(usize, usize)>,
    /// The message.
    pub message: String,
    /// Why an Unresolved finding could not decide; `None` for a resolved finding.
    pub reason: Option<Reason>,
    /// True when an Unresolved finding gates the run (exit non-zero) rather than only reporting.
    pub required: bool,
    /// The anchor the fingerprint is computed from (an item, clause or path).
    pub anchor: String,
}

impl BindFinding {
    /// An Unresolved finding with its `reason`.
    pub fn unresolved(
        rule: &'static str,
        reason: Reason,
        message: &str,
        anchor: &str,
        site: Option<(&str, (usize, usize))>,
    ) -> Self {
        Self {
            rule,
            severity: Severity::Unresolved,
            file: site.map(|(f, _)| f.to_owned()),
            range: site.map(|(_, r)| r),
            message: message.to_owned(),
            reason: Some(reason),
            required: false,
            anchor: anchor.to_owned(),
        }
    }

    // frob:ticket 01M9R5GR0QDFZ81K5WJ0X6FGN5
    // frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
    /// Intern the span and build the [`Finding`].
    pub fn into_finding(self, files: &mut FileInterner) -> Option<Finding> {
        let id: RuleId = match self.rule.parse() {
            Ok(id) => id,
            Err(err) => {
                tracing::error!(rule = self.rule, %err, "binding finding names an invalid rule id");
                return None;
            }
        };
        let span = match (&self.file, self.range) {
            (Some(file), Some((start, end))) => {
                let size = |n: usize| TextSize::new(u32::try_from(n).unwrap_or(u32::MAX));
                Some(Span::new(
                    files.intern(file),
                    TextRange::new(size(start), size(end.max(start))),
                ))
            }
            _ => None,
        };
        let finding = Finding::new(id, self.severity, span, self.message, &self.anchor);
        // frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
        let finding = match grimble_model::member_parent(&self.anchor) {
            Some(parent) => finding.with_member(
                parent,
                self.anchor.split('|').next().unwrap_or(&self.anchor),
                None,
            ),
            None => finding,
        };
        let finding = match self.reason {
            Some(r) => finding.with_reason(r.typed()),
            None => finding,
        };
        Some(if self.required {
            let error = if self.reason == Some(Reason::UnresolvedArgument) {
                "an argument-restricted grant cannot be checked against a non-literal argument, so it gates the run at any trust level"
            } else {
                "an undecidable capability use fails closed: grant it, or accept it with a `reason=` code"
            };
            finding.with_required(RequiredReason::EvaluationFailed {
                rule: self.rule.to_owned(),
                error: error.to_owned(),
            })
        } else {
            finding
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/types.rs::Status.as_str
    #[test]
    fn each_status_has_its_sibling_document_spelling() {
        assert_eq!(Status::as_str(Status::Unknown), "unknown");
        assert_eq!(Status::as_str(Status::May), "may");
        assert_eq!(Status::as_str(Status::Must), "must");
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/types.rs::Source.rank
    #[test]
    fn sources_rank_from_directive_one_to_residual_four() {
        assert_eq!(Source::rank(Source::Directive), 1);
        assert_eq!(Source::rank(Source::Selector), 2);
        assert_eq!(Source::rank(Source::Inference), 3);
        assert_eq!(Source::rank(Source::Residual), 4);
    }

    // frob:tests crates/grimble-bind/src/types.rs::BindFinding.into_finding
    #[test]
    fn an_unresolved_bind_finding_lifts_its_reason_into_the_typed_field() {
        for (reason, typed) in [
            (Reason::MayOnlyOwner, UnresolvedReason::EdgeMay),
            (Reason::Vacuous, UnresolvedReason::Vacuous),
            (Reason::UnresolvedEdge, UnresolvedReason::EdgeUnknown),
            (Reason::LockUnreadable, UnresolvedReason::ParseFailed),
            (
                Reason::UnseenRemainder,
                UnresolvedReason::Opaque("unseen-remainder".into()),
            ),
        ] {
            let f = BindFinding::unresolved("SYS006", reason, "m", "a", None)
                .into_finding(&mut FileInterner::default())
                .expect("valid rule id");
            assert_eq!(f.reason, Some(typed));
        }
    }

    /// The evaluation error a required unresolved CAP001 finding for `reason` carries.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    fn required_error(reason: Reason) -> String {
        let b = BindFinding {
            required: true,
            ..BindFinding::unresolved("CAP001", reason, "m", "a", None)
        };
        let f = b
            .into_finding(&mut FileInterner::default())
            .expect("valid rule id");
        let Some(RequiredReason::EvaluationFailed { error, .. }) = f.required else {
            panic!("required: {:?}", f.required);
        };
        error
    }

    // frob:ticket 01M9R5GR0QDFZ81K5WJ0X6FGN5
    // frob:ticket 01M9XVVNRP39GDTV31ENX7WKK8
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/types.rs::BindFinding.into_finding
    #[test]
    fn a_required_unresolved_argument_does_not_claim_the_node_is_below_trusted() {
        let error = required_error(Reason::UnresolvedArgument);
        assert!(!error.contains("below `trusted`"), "{error}");
        assert!(error.contains("any trust level"), "{error}");
    }

    // frob:ticket 01M9XVVNRP39GDTV31ENX7WKK8
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/types.rs::BindFinding.into_finding
    #[test]
    fn a_required_unresolved_edge_fails_closed_without_naming_a_trust_level() {
        let error = required_error(Reason::UnresolvedEdge);
        assert!(error.contains("fails closed"), "{error}");
        assert!(!error.contains("any trust level"), "{error}");
    }

    #[test]
    fn a_message_that_looks_like_the_old_prefix_yields_no_reason() {
        let mut b = BindFinding::unresolved("SYS006", Reason::Vacuous, "m", "a", None);
        b.reason = None;
        b.message = "[sys-unresolved/vacuous] m".to_owned();
        let f = b.into_finding(&mut FileInterner::default()).expect("id");
        assert_eq!(f.reason, None);
    }

    #[test]
    fn the_typed_mapping_inverts_for_every_binding_reason() {
        for r in [
            Reason::UnseenRemainder,
            Reason::MayOnlyOwner,
            Reason::Fidelity,
            Reason::InferenceUnavailable,
            Reason::Vacuous,
            Reason::LockUnreadable,
            Reason::UnresolvedEdge,
            Reason::UnresolvedArgument,
        ] {
            assert_eq!(Reason::from_typed(&r.typed()), Some(r));
        }
    }

    #[test]
    fn a_resolved_bind_finding_has_no_reason() {
        let mut b = BindFinding::unresolved("SYS006", Reason::Vacuous, "m", "a", None);
        b.severity = Severity::Error;
        b.reason = None;
        b.message = "plain".to_owned();
        let f = b.into_finding(&mut FileInterner::default()).expect("id");
        assert_eq!(f.reason, None);
    }

    // frob:tests crates/grimble-bind/src/types.rs::Reason.from_code
    #[test]
    fn a_reason_code_round_trips_and_an_unknown_code_names_none() {
        assert_eq!(Reason::from_code("vacuous"), Some(Reason::Vacuous));
        assert_eq!(
            Reason::from_code(Reason::UnresolvedEdge.code()),
            Some(Reason::UnresolvedEdge)
        );
        assert_eq!(Reason::from_code("no-such-reason"), None);
    }

    // frob:tests crates/grimble-bind/src/types.rs::Row.to_json
    #[test]
    fn a_row_serialises_with_its_rank_and_the_realization_kind_only_when_set() {
        let mut row = Row {
            entity: "node/cli".to_owned(),
            role: Role::Owns,
            identity: Some("src/a.rs::f".to_owned()),
            unit_kind: None,
            status: Status::Must,
            source: Source::Selector,
            anchor: Some("node/cli/owns[0]".to_owned()),
            reason: None,
            specificity: None,
            overridden: false,
            realization_kind: None,
        };
        let plain = Row::to_json(&row);
        assert_eq!(plain["item"], "node/cli");
        assert_eq!(plain["rank"], 2);
        assert_eq!(plain["status"], "must");
        assert!(plain.get("realization_kind").is_none());
        row.realization_kind = Some("ui".to_owned());
        assert_eq!(Row::to_json(&row)["realization_kind"], "ui");
    }
}
