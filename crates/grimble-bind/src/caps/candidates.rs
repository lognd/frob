//! Candidate sets of `unbounded-effect/bounded-candidates` sites (docs/design/grimble/unknown-callee.md
//! sections 0 and 5.1): an unresolved call whose receiver method or known prefix bounds it names
//! the vocabulary callees it may be and the union of their atoms, so a grant or an accept can name
//! the set instead of a bare unresolved edge.
//!
//! Fails closed: a site whose set cannot be bounded (no vocabulary callee matches, more than
//! [`MAX_CANDIDATES`] do, the union does not contain the use's own atom, a carried use, or the
//! `unbounded-effect/opaque-value` stand-in) gets no set and is reported exactly as before. The set
//! is a report, never a verdict: every atom of it stays an uncertain use, judged as before.

// frob:ticket 01MA0FFPJREKS9053KN2Q3690V

use std::collections::{BTreeMap, BTreeSet};

use super::{UNBOUNDED_OPAQUE, Use, computed_reaches, is_typed_name, lang_of, vocabularies};
use crate::eval::Cx;

/// The most callees one set may hold and still be named; a larger set is not bounded.
pub(super) const MAX_CANDIDATES: usize = 16;

/// The callee text of a method call whose receiver type did not resolve.
const RECEIVER: &str = "<unresolved receiver>.";

/// One language's callee vocabularies, as `vocabularies` returns them.
type Vocab<'a> = Vec<(&'a str, BTreeSet<&'a str>)>;

/// The callees an unresolved call may be and the union of their atoms.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct CandidateSet {
    /// Every vocabulary callee the call may be (`ureq::Agent.get`).
    pub(super) callees: BTreeSet<String>,
    /// The atoms those callees use.
    pub(super) atoms: BTreeSet<String>,
}

/// True when the vocabulary name `name` is a candidate of the call spelled `callee`: a typed
/// method of the same name for an unresolved receiver, else a name the known prefix reaches.
// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
fn is_candidate(lang: &str, callee: &str, name: &str) -> bool {
    callee.strip_prefix(RECEIVER).map_or_else(
        || computed_reaches(lang, name, callee),
        |method| is_typed_method(name, method),
    )
}

/// True when `name` is a typed vocabulary method (`ureq::Agent.get`) called `method`.
// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
fn is_typed_method(name: &str, method: &str) -> bool {
    is_typed_name(name) && name.rsplit_once('.').is_some_and(|(_, m)| m == method)
}

/// The candidate set of the call spelled `callee` in `lang`, `None` when nothing bounds it: an
/// empty callee, a carried use (`a -> b`), no matching vocabulary name, or more than
/// [`MAX_CANDIDATES`].
// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
pub(super) fn of_callee(
    lang: &str,
    vocab: &[(&str, BTreeSet<&str>)],
    callee: &str,
) -> Option<CandidateSet> {
    if callee.is_empty() || callee.contains(" -> ") {
        return None;
    }
    let mut set = CandidateSet::default();
    for (atom, names) in vocab {
        for name in names.iter().filter(|n| is_candidate(lang, callee, n)) {
            set.callees.insert((*name).to_owned());
            set.atoms.insert((*atom).to_owned());
        }
    }
    (!set.callees.is_empty() && set.callees.len() <= MAX_CANDIDATES).then_some(set)
}

/// The candidate set of one undecidable use, `None` when it is not bounded or does not explain the
/// use (its own atom is outside the union, so the set is not the reason it was reported).
// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
fn of_use<'a>(
    cx: &Cx<'a>,
    vocabs: &mut BTreeMap<String, Vocab<'a>>,
    u: &Use,
) -> Option<CandidateSet> {
    if u.certain || u.atom == UNBOUNDED_OPAQUE {
        return None;
    }
    let lang = lang_of(cx.code.file(&u.file)?).to_owned();
    let vocab = vocabs
        .entry(lang.clone())
        .or_insert_with(|| vocabularies(&lang, cx.packs));
    of_callee(&lang, vocab, &u.callee).filter(|s| s.atoms.contains(&u.atom))
}

/// The grant of `atom` scoped `at` the unit of `u`, with no argument: a use whose callee is not
/// known has no argument an argument-scoped grant could check.
// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
fn grant_at(u: &Use, atom: &str) -> String {
    let at = if u.qual.is_empty() {
        u.file.clone()
    } else {
        format!("{}::{}", u.file, u.qual.join("."))
    };
    format!("may {atom} at {at:?} because=\"TODO: state why\";")
}

/// One site's set as text: the callees, their union, and the narrowest grants naming the union.
// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
fn render(u: &Use, set: &CandidateSet) -> String {
    let grants: Vec<String> = set.atoms.iter().map(|a| grant_at(u, a)).collect();
    let join = |s: &BTreeSet<String>| s.iter().cloned().collect::<Vec<_>>().join(", ");
    format!(
        "{} is one of {} candidate callee(s) ({}) whose union is {{{}}}; the grants naming the union: {}",
        u.site(),
        set.callees.len(),
        join(&set.callees),
        join(&set.atoms),
        grants.join(" ")
    )
}

/// The text an `unresolved-edge` finding of `uses` adds: each bounded site's candidate set, its
/// union and the grants naming the union. Empty when no site is bounded, so the finding reads as
/// before.
// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
pub(super) fn note(cx: &Cx<'_>, uses: &[&Use]) -> String {
    let mut vocabs = BTreeMap::new();
    let sites: BTreeSet<String> = uses
        .iter()
        .filter_map(|u| of_use(cx, &mut vocabs, u).map(|s| render(u, &s)))
        .collect();
    tracing::debug!(
        uses = uses.len(),
        bounded = sites.len(),
        "candidate sets of unresolved edges"
    );
    if sites.is_empty() {
        return String::new();
    }
    format!(
        "; candidate sets: {}",
        sites.into_iter().collect::<Vec<_>>().join("; ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vocab() -> Vec<(&'static str, BTreeSet<&'static str>)> {
        vec![
            (
                "net.connect",
                BTreeSet::from(["ureq::Agent.get", "reqwest::Client.get", "ureq::Agent.post"]),
            ),
            (
                "fs.read",
                BTreeSet::from(["std::fs::read", "Path.read_text"]),
            ),
            ("process.spawn", BTreeSet::from(["os.system"])),
        ]
    }

    // frob:tests crates/grimble-bind/src/caps/candidates.rs::of_callee
    #[test]
    fn an_unresolved_receiver_is_bounded_by_the_typed_methods_of_its_name() {
        let set = of_callee("rust", &vocab(), "<unresolved receiver>.get").unwrap();
        assert_eq!(
            set.callees,
            BTreeSet::from([
                "reqwest::Client.get".to_owned(),
                "ureq::Agent.get".to_owned()
            ])
        );
        assert_eq!(set.atoms, BTreeSet::from(["net.connect".to_owned()]));
    }

    // frob:tests crates/grimble-bind/src/caps/candidates.rs::of_callee
    #[test]
    fn a_known_prefix_is_bounded_by_the_names_under_it() {
        let set = of_callee("python", &vocab(), "os").unwrap();
        assert_eq!(set.callees, BTreeSet::from(["os.system".to_owned()]));
        assert_eq!(set.atoms, BTreeSet::from(["process.spawn".to_owned()]));
    }

    // frob:tests crates/grimble-bind/src/caps/candidates.rs::of_callee
    #[test]
    fn nothing_bounds_an_empty_carried_unmatched_or_untyped_callee() {
        let v = vocab();
        assert_eq!(of_callee("python", &v, ""), None);
        assert_eq!(of_callee("python", &v, "run(..) -> a.py:3 os.system"), None);
        assert_eq!(of_callee("python", &v, "json"), None);
        // `Path.read_text` is a method vocabulary entry, not a typed `<type path>.<method>` one
        assert_eq!(
            of_callee("rust", &v, "<unresolved receiver>.read_text"),
            None
        );
    }

    // frob:tests crates/grimble-bind/src/caps/candidates.rs::of_callee
    #[test]
    fn a_set_larger_than_the_bound_is_not_bounded() {
        let names: Vec<String> = (0..=MAX_CANDIDATES)
            .map(|i| format!("t{i}::T.go"))
            .collect();
        let v = vec![("net.connect", names.iter().map(String::as_str).collect())];
        assert_eq!(of_callee("rust", &v, "<unresolved receiver>.go"), None);
        let fits = vec![(
            "net.connect",
            names[..MAX_CANDIDATES].iter().map(String::as_str).collect(),
        )];
        assert_eq!(
            of_callee("rust", &fits, "<unresolved receiver>.go").map(|s| s.callees.len()),
            Some(MAX_CANDIDATES)
        );
    }
}
