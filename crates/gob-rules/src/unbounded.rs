//! The `unbounded-effect` capability concept (unknown-callee.md sections 2 and 5): a call whose
//! effect the analysis cannot bound to named atoms, written `unbounded-effect/<cause>`.
//!
//! The cause says why the effect is unbounded. Three causes may be vouched for one site by an
//! `accept ... reason=CODE at=...`; `arbitrary-execution` (an evaluator or a dynamic code body)
//! never may: no `accept` parks it, only a reviewed grant of its atom.

// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M

/// The concept's name; an atom spelling is `unbounded-effect/<cause>`.
pub const UNBOUNDED_EFFECT: &str = "unbounded-effect";

/// The pre-v1 spelling the concept replaced; it is refused with [`renamed_atom_message`].
pub const RENAMED_FROM: &str = "unknown-callee";

/// The atom whose uses run code the analysis cannot see: always `arbitrary-execution`.
pub const EVAL_ATOM: &str = "code.eval";

/// Why an effect is unbounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cause {
    /// The callee is one of a known set (an untyped receiver's typed methods, a name-only or `May`
    /// edge, code owned only at `May`): the effect is the union of the candidates'.
    BoundedCandidates,
    /// The callee or argument is a value the analysis cannot read (a computed name, an unfolded
    /// argument): nothing bounds it short of the program ceiling.
    OpaqueValue,
    /// A dependency, package or macro with no vetted effect row.
    UnvouchedDependency,
    /// Code built at run time (`eval`, `exec`, `iex`, a shell body from a value): never acceptable.
    ArbitraryExecution,
    /// A closure or fn item passed to a callback parameter whose declared bound (`callback f bound
    /// ...`) its body exceeds: a plain fact about visible code, never acceptable.
    // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
    CallbackBound,
}

impl Cause {
    /// Every cause, in the order the specifiers are documented.
    pub const ALL: [Cause; 5] = [
        Cause::BoundedCandidates,
        Cause::OpaqueValue,
        Cause::UnvouchedDependency,
        Cause::ArbitraryExecution,
        Cause::CallbackBound,
    ];

    /// The specifier text (`bounded-candidates`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Cause::BoundedCandidates => "bounded-candidates",
            Cause::OpaqueValue => "opaque-value",
            Cause::UnvouchedDependency => "unvouched-dependency",
            Cause::ArbitraryExecution => "arbitrary-execution",
            Cause::CallbackBound => "callback-bound",
        }
    }

    /// The full atom spelling (`unbounded-effect/opaque-value`).
    #[must_use]
    pub fn atom(self) -> String {
        format!("{UNBOUNDED_EFFECT}/{}", self.code())
    }

    /// The cause a specifier names, `None` for any other text.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Cause> {
        Cause::ALL.into_iter().find(|c| c.code() == code)
    }

    /// Whether an `accept` may vouch for a site of this cause; `arbitrary-execution` never.
    #[must_use]
    pub const fn acceptable(self) -> bool {
        !matches!(self, Cause::ArbitraryExecution | Cause::CallbackBound)
    }

    /// The cause of an undecidable use reported with the `reason=` code `reason`, `None` for a
    /// reason that is not about an effect (`no-detector`, `unseen-remainder`).
    #[must_use]
    pub fn of_reason(reason: &str) -> Option<Cause> {
        match reason {
            "unresolved-edge" | "may-only-owner" => Some(Cause::BoundedCandidates),
            "unresolved-argument" => Some(Cause::OpaqueValue),
            "unknown-dep" => Some(Cause::UnvouchedDependency),
            _ => None,
        }
    }

    /// The cause of a use of `atom` reported with `reason` (`None` for a decided use): an
    /// evaluator is always `arbitrary-execution`, an `unbounded-effect/<cause>` atom its own cause,
    /// any other undecidable use the cause of its reason.
    #[must_use]
    pub fn of_use(atom: &str, reason: Option<&str>) -> Option<Cause> {
        if atom == EVAL_ATOM {
            return Some(Cause::ArbitraryExecution);
        }
        if let Some(Ok(c)) = parse_atom(atom) {
            return Some(c);
        }
        reason.and_then(Cause::of_reason)
    }
}

/// Read an `unbounded-effect` spelling: `None` when `atom` is not one; `Err` with the message for a
/// bare `unbounded-effect`, an unknown cause, or the old `unknown-callee`.
///
/// # Errors
/// The message naming the accepted spellings.
pub fn parse_atom(atom: &str) -> Option<Result<Cause, String>> {
    let atom = atom.trim();
    if atom == RENAMED_FROM {
        return Some(Err(renamed_atom_message()));
    }
    let rest = atom.strip_prefix(UNBOUNDED_EFFECT)?;
    let causes = || {
        Cause::ALL
            .iter()
            .map(|c| format!("`{}`", c.atom()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    Some(match rest.strip_prefix('/') {
        Some(code) => Cause::from_code(code).ok_or_else(|| {
            format!(
                "`{atom}` names no cause of an unbounded effect; write one of {}",
                causes()
            )
        }),
        None if rest.is_empty() => Err(format!(
            "`{UNBOUNDED_EFFECT}` needs its cause: write one of {}",
            causes()
        )),
        None => return None,
    })
}

/// The error text for the old spelling `unknown-callee`.
#[must_use]
pub fn renamed_atom_message() -> String {
    format!(
        "`{RENAMED_FROM}` was renamed to `{UNBOUNDED_EFFECT}/<cause>`; write `{}` for a computed callee, or the cause the finding names ({})",
        Cause::OpaqueValue.atom(),
        Cause::ALL.map(Cause::code).join(", ")
    )
}

/// The text a finding of `cause` adds: the specifier and, for `arbitrary-execution`, that no
/// `accept` parks it.
#[must_use]
pub fn finding_note(cause: Cause) -> String {
    if cause == Cause::CallbackBound {
        format!(
            " ({}: never parked by an `accept`; narrow the callback, or widen the declared `callback` bound in a reviewed change)",
            cause.atom()
        )
    } else if cause.acceptable() {
        format!(" ({})", cause.atom())
    } else {
        format!(
            " ({}: never parked by an `accept`; grant `may {EVAL_ATOM}` at a reviewed site, or rewrite the code to a literal)",
            cause.atom()
        )
    }
}

/// The CAP error for an `accept` that names an `arbitrary-execution` site, `None` for any other atom.
#[must_use]
pub fn refused_accept_message(atom: &str) -> Option<String> {
    if Cause::of_use(atom, None) == Some(Cause::CallbackBound) {
        return Some(format!(
            "`accept` cannot cover `{atom}`: the callback's body is visible and exceeds the bound its parameter declares; narrow the callback or widen the `callback` bound in a reviewed change",
            atom = Cause::CallbackBound.atom()
        ));
    }
    (Cause::of_use(atom, None) == Some(Cause::ArbitraryExecution)).then(|| {
        format!(
            "`accept` cannot cover `{atom}`: it is {}, which is never acceptable (the code it runs is built at run time, so no site vouch bounds it); grant `may {EVAL_ATOM}` at a reviewed site, or rewrite the code to a literal",
            Cause::ArbitraryExecution.atom()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_cause_names_its_specifier() {
        let atoms: Vec<String> = Cause::ALL.into_iter().map(Cause::atom).collect();
        assert_eq!(
            atoms,
            [
                "unbounded-effect/bounded-candidates",
                "unbounded-effect/opaque-value",
                "unbounded-effect/unvouched-dependency",
                "unbounded-effect/arbitrary-execution",
                "unbounded-effect/callback-bound",
            ]
        );
        for c in Cause::ALL {
            assert_eq!(parse_atom(&c.atom()), Some(Ok(c)));
            assert_eq!(Cause::from_code(c.code()), Some(c));
        }
    }

    #[test]
    fn the_three_reason_codes_map_to_causes() {
        assert_eq!(
            Cause::of_reason("unresolved-edge"),
            Some(Cause::BoundedCandidates)
        );
        assert_eq!(
            Cause::of_reason("may-only-owner"),
            Some(Cause::BoundedCandidates)
        );
        assert_eq!(
            Cause::of_reason("unresolved-argument"),
            Some(Cause::OpaqueValue)
        );
        assert_eq!(
            Cause::of_reason("unknown-dep"),
            Some(Cause::UnvouchedDependency)
        );
        assert_eq!(Cause::of_reason("no-detector"), None);
    }

    #[test]
    fn an_evaluator_is_arbitrary_execution_whatever_the_reason() {
        assert_eq!(
            Cause::of_use("code.eval", Some("unresolved-edge")),
            Some(Cause::ArbitraryExecution)
        );
        assert_eq!(
            Cause::of_use("unbounded-effect/opaque-value", Some("unresolved-edge")),
            Some(Cause::OpaqueValue)
        );
        assert_eq!(Cause::of_use("net.connect", None), None);
        assert!(!Cause::ArbitraryExecution.acceptable());
        assert!(Cause::OpaqueValue.acceptable());
    }

    #[test]
    fn the_old_spelling_and_a_bare_or_unknown_cause_are_refused() {
        let old = parse_atom("unknown-callee").unwrap().unwrap_err();
        assert!(
            old.contains("was renamed to `unbounded-effect/<cause>`"),
            "{old}"
        );
        assert!(old.contains("unbounded-effect/opaque-value"), "{old}");
        let bare = parse_atom("unbounded-effect").unwrap().unwrap_err();
        assert!(bare.contains("needs its cause"), "{bare}");
        let bad = parse_atom("unbounded-effect/whatever")
            .unwrap()
            .unwrap_err();
        assert!(bad.contains("names no cause"), "{bad}");
        assert_eq!(parse_atom("net.connect"), None);
        assert_eq!(parse_atom("unbounded-effects"), None);
    }

    #[test]
    fn an_accept_of_arbitrary_execution_is_refused() {
        for atom in ["code.eval", "unbounded-effect/arbitrary-execution"] {
            let m = refused_accept_message(atom).unwrap();
            assert!(m.contains("never acceptable"), "{m}");
        }
        assert_eq!(
            refused_accept_message("unbounded-effect/opaque-value"),
            None
        );
        assert!(finding_note(Cause::ArbitraryExecution).contains("never parked"));
        assert_eq!(
            finding_note(Cause::BoundedCandidates),
            " (unbounded-effect/bounded-candidates)"
        );
    }
}
