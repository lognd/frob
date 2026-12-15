//! The one rule for an `accept` over an Unresolved finding (EXC016), shared by grimble and frob.
//!
//! Unknown fails closed: a bare `accept` parks nothing. It parks an Unresolved finding only when it
//! names the kind of unknown (`reason=CODE`) and a site (`at=`, or a symbol binding in code).

/// The reason codes `reason=` may name: the kinds of undecidable use an `accept` can vouch for.
// frob:ticket 01M9X0DXEKKWG38QJS3PHSRJW8
pub const UNKNOWN_REASONS: [&str; 6] = [
    "unresolved-edge",
    "unresolved-argument",
    "may-only-owner",
    "no-detector",
    "unknown-dep",
    "unseen-remainder",
];

/// Whether `code` is one of [`UNKNOWN_REASONS`].
#[must_use]
pub fn is_unknown_reason(code: &str) -> bool {
    UNKNOWN_REASONS.contains(&code)
}

/// What an `accept` may do to an Unresolved finding it covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vouch {
    /// It parks the finding: a known `reason=` and a site.
    Parks,
    /// No `reason=` was written.
    NoReason,
    /// The `reason=` is not one of [`UNKNOWN_REASONS`].
    BadReason,
    /// A `reason=` without a site (`at=`, or a symbol binding): it would cover every use.
    NoSite,
}

impl Vouch {
    /// The verdict for an accept with `reason` and with (`at_site`) or without a site.
    #[must_use]
    pub fn of(reason: Option<&str>, at_site: bool) -> Vouch {
        match reason {
            None => Vouch::NoReason,
            Some(r) if !is_unknown_reason(r) => Vouch::BadReason,
            Some(_) if !at_site => Vouch::NoSite,
            Some(_) => Vouch::Parks,
        }
    }

    /// The EXC016 message for `accept RULE` covering `hit` Unresolved findings; `None` when it parks them.
    #[must_use]
    pub fn refusal(self, rule: &str, hit: usize) -> Option<String> {
        let why = match self {
            Vouch::Parks => return None,
            Vouch::NoReason => "it has no `reason=`".to_owned(),
            Vouch::BadReason => {
                format!("its `reason=` is not one of {}", UNKNOWN_REASONS.join(", "))
            }
            Vouch::NoSite => {
                "it has no site (`at=`, or a symbol binding), so it would cover every use"
                    .to_owned()
            }
        };
        Some(format!(
            "`accept {rule}` covers {hit} Unresolved finding(s) and parks none, because {why}; they stand. An accept parks an unknown only with `reason=CODE` and a site"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_reason_with_a_site_parks() {
        assert_eq!(Vouch::of(Some("no-detector"), true), Vouch::Parks);
        assert_eq!(Vouch::Parks.refusal("COV001", 2), None);
    }

    #[test]
    fn a_missing_unknown_or_siteless_reason_parks_nothing() {
        assert_eq!(Vouch::of(None, true), Vouch::NoReason);
        assert_eq!(Vouch::of(Some("because"), true), Vouch::BadReason);
        assert_eq!(Vouch::of(Some("no-detector"), false), Vouch::NoSite);
    }

    #[test]
    fn the_refusal_names_the_rule_the_count_and_the_two_requirements() {
        let m = Vouch::NoReason.refusal("COV001", 3).unwrap();
        assert!(m.contains("`accept COV001`") && m.contains("3 Unresolved"));
        assert!(m.contains("reason=CODE") && m.contains("site"));
        assert!(
            Vouch::BadReason
                .refusal("X", 1)
                .unwrap()
                .contains("unresolved-edge")
        );
    }

    #[test]
    fn every_listed_reason_is_recognised() {
        assert!(UNKNOWN_REASONS.iter().all(|r| is_unknown_reason(r)));
        assert!(!is_unknown_reason(""));
    }
}
