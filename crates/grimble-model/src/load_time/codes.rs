//! The DECL and EVAL codes (comptime.md 6.1) and nothing else: no rule struct exists until a check raises one.

// frob:ticket 01MBAGMJFXEEH3M4B271Y49SF0

/// Every code of the two families with its slug, in code order.
pub const CODES: &[(&str, &str)] = &[
    ("DECL001", "name-unknown"),
    ("DECL002", "attr-undeclared"),
    ("DECL003", "attr-type"),
    ("DECL004", "attr-constraint"),
    ("DECL005", "fn-arity"),
    ("DECL006", "expr-type"),
    ("DECL007", "cycle"),
    ("DECL008", "not-hermetic"),
    ("DECL009", "bound-unsatisfied"),
    ("DECL010", "member-missing"),
    ("DECL011", "name-ambiguous"),
    ("DECL012", "name-shadows"),
    ("DECL013", "attr-outside-interface"),
    ("DECL014", "attr-declared-twice"),
    ("DECL015", "variable-unbound"),
    ("DECL016", "super-unlisted"),
    ("DECL017", "optional-unguarded"),
    ("DECL018", "implements-twice"),
    ("DECL019", "implements-foreign"),
    ("DECL020", "computed-permission"),
    ("EVAL001", "budget"),
    ("EVAL002", "arithmetic"),
    ("EVAL003", "fail"),
];

/// Codes of other families that render in this format because a load-time check raises them
/// (comptime.md 6.1 reuses `UNIT002` and `MDL006`). They are not in [`CODES`] and have no slug here.
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
const REUSED: &[&str] = &[
    "MDL006", "UNIT002", "UNIT003", "UNIT006", "UNIT010", "UNIT011", "UNIT012", "UNIT014",
    "UNIT016",
];

/// A code the registry does not list, with the listed code nearest to it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{given}` is not a DECL or EVAL code; the nearest is `{closest}` (all codes: comptime.md 6.1)"
)]
pub struct UnknownCode {
    /// What was asked for.
    pub given: String,
    /// The nearest listed code.
    pub closest: &'static str,
}

/// The slug of `code`, or `None` when it is not listed.
#[must_use]
pub fn slug_of(code: &str) -> Option<&'static str> {
    CODES.iter().find(|(c, _)| *c == code).map(|(_, s)| *s)
}

/// The listed spelling of `code`, or [`UnknownCode`].
pub(super) fn find(code: &str) -> Result<&'static str, UnknownCode> {
    CODES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(c, _)| *c)
        .or_else(|| REUSED.iter().find(|c| **c == code).copied())
        .ok_or_else(|| UnknownCode {
            given: code.to_owned(),
            closest: nearest(code),
        })
}

/// The listed code with the fewest edits from `code`; the first on a tie.
fn nearest(code: &str) -> &'static str {
    CODES
        .iter()
        .map(|(c, _)| *c)
        .min_by_key(|c| edits(c, code))
        .unwrap_or("DECL001")
}

/// The edit distance between two short strings.
fn edits(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != *cb)).min(cur + 1).min(row[j] + 1);
            prev = cur;
        }
    }
    row[b.len()]
}
