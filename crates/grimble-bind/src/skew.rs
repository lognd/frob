//! FLOW015 `flow-skew-unsafe` (design-guarantees.md 8.1, language-v2.md slice L17).
//!
//! A wire flow's contract names a `shape "path::Type"` and a `versioning(compat=..., current=...)`.
//! `grimble ack contract/NAME` pins the shape's members and `current` in `grimble.lock`
//! (`[[contract_pin]]`). FLOW015 diffs the live shape against the pin member by member:
//!
//! - a required member added breaks `backward` (a new reader cannot read old data);
//! - a required member removed or renamed breaks `forward` (an old reader cannot read new data);
//! - an optional member to required breaks `backward`, required to optional breaks `forward`;
//! - an optional or defaulted member added or removed is clean;
//! - any shape change with `current` unmoved is `unversioned`.
//!
//! A change the table does not hold (a member's type text changed) is Unresolved `diff-unknown`; a
//! shape in a language the symbol index does not read is Unresolved `fidelity`; a contract with no
//! pin is Unresolved `no-pin` until it is acked. An unknown is never a pass. A `compat` of `none`
//! or none at all is FLOW014's finding, not this rule's.

// frob:ticket 01MACSR191X642EF234Y9MBBMW

use std::collections::BTreeMap;

use gob_lock::{ContractPin, LockFile, PinMember};
use gob_rules::Severity;
use gob_symbols::{SigLang, file_signatures};

use crate::eval::{Cx, Output};
use crate::model::Entity;
use crate::relation::ClauseResult;
use crate::types::{Reason, Role};
use crate::wire::wire_flows;

/// What reading a shape's members gave.
#[derive(Debug, PartialEq, Eq)]
pub enum Members {
    /// The named members, sorted by name.
    Found(Vec<PinMember>),
    /// The language is not Rust or Python.
    Language,
    /// The file does not parse, or does not declare exactly one such type.
    Missing,
    /// The type has no named members (an enum, a tuple struct).
    NoMembers,
}

/// The members of type `ty` in `source`, read as the language of `path`.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
#[must_use]
pub fn members_of(path: &str, source: &str, ty: &str) -> Members {
    // TypeScript shapes are not diffed (~6ZD3259): a reader of them stays on `fidelity`.
    let Some(lang @ (SigLang::Rust | SigLang::Python)) = SigLang::of_path(path) else {
        return Members::Language;
    };
    let Some(sigs) = file_signatures(lang, source) else {
        return Members::Missing;
    };
    let mut hits = sigs.types.iter().filter(|t| t.name == ty);
    let (Some(t), None) = (hits.next(), hits.next()) else {
        return Members::Missing;
    };
    let Some(ms) = &t.members else {
        return Members::NoMembers;
    };
    let mut out: Vec<PinMember> = ms
        .iter()
        .map(|m| PinMember {
            name: m.name.clone(),
            ty: m.ty.clone(),
            required: m.required,
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Members::Found(out)
}

/// The pin of `contract` (its anchor, `contract/NAME`) as it stands now.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
#[must_use]
pub fn pin_of(contract: &str, current: Option<&str>, members: Vec<PinMember>) -> ContractPin {
    ContractPin {
        contract: contract.to_owned(),
        current: current.map(str::to_owned),
        member: members,
    }
}

/// What changed between a pin and the shape now.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Diff {
    /// Changes a new reader of old data cannot survive.
    pub backward: Vec<String>,
    /// Changes an old reader of new data cannot survive.
    pub forward: Vec<String>,
    /// Changes that are safe for every reader.
    pub safe: Vec<String>,
    /// Changes the table does not classify.
    pub unknown: Vec<String>,
}

impl Diff {
    /// True when the shape did not change at all.
    #[must_use]
    pub fn is_same(&self) -> bool {
        self.backward.is_empty()
            && self.forward.is_empty()
            && self.safe.is_empty()
            && self.unknown.is_empty()
    }
}

/// The type with one outer `Option<..>` or `Optional[..]` removed, whitespace already gone.
fn unwrap_optional(ty: &str) -> &str {
    ty.strip_prefix("Option<")
        .and_then(|t| t.strip_suffix('>'))
        .or_else(|| {
            ty.strip_prefix("Optional[")
                .and_then(|t| t.strip_suffix(']'))
        })
        .unwrap_or(ty)
}

/// True when the only change to the member is gaining or losing an optional wrapper and the
/// `required` flag flipped with it. Anything else about the type stays unknown.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
fn wrapper_flip(o: &PinMember, m: &PinMember) -> bool {
    o.required != m.required && unwrap_optional(&o.ty) == unwrap_optional(&m.ty)
}

/// Classify the member-level change from `pin` to `now`.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
#[must_use]
pub fn classify(pin: &[PinMember], now: &[PinMember]) -> Diff {
    let old: BTreeMap<&str, &PinMember> = pin.iter().map(|m| (m.name.as_str(), m)).collect();
    let new: BTreeMap<&str, &PinMember> = now.iter().map(|m| (m.name.as_str(), m)).collect();
    let mut d = Diff::default();
    for (n, m) in &new {
        let Some(o) = old.get(n) else {
            let list = if m.required {
                &mut d.backward
            } else {
                &mut d.safe
            };
            list.push(format!(
                "added {} member `{n}`",
                if m.required { "required" } else { "optional" }
            ));
            continue;
        };
        if o.ty != m.ty && wrapper_flip(o, m) {
            if !o.required && m.required {
                d.backward.push(format!("`{n}` became required"));
            } else {
                d.forward.push(format!("`{n}` became optional"));
            }
        } else if o.ty != m.ty {
            d.unknown
                .push(format!("`{n}` changed type `{}` to `{}`", o.ty, m.ty));
        } else if !o.required && m.required {
            d.backward.push(format!("`{n}` became required"));
        } else if o.required && !m.required {
            d.forward.push(format!("`{n}` became optional"));
        }
    }
    for (n, o) in &old {
        if new.contains_key(n) {
            continue;
        }
        let list = if o.required {
            &mut d.forward
        } else {
            &mut d.safe
        };
        list.push(format!(
            "removed {} member `{n}`",
            if o.required { "required" } else { "optional" }
        ));
    }
    d
}

/// The verdict on one contract.
enum Verdict {
    Clean,
    Fire(String),
    Unresolved(Reason, String),
}

/// Judge the live `members` of a contract against its `pin` under `compat`.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
fn judge(pin: &ContractPin, members: &[PinMember], current: Option<&str>, compat: &str) -> Verdict {
    let d = classify(&pin.member, members);
    if d.is_same() {
        return Verdict::Clean;
    }
    let mut broken: Vec<&String> = Vec::new();
    if matches!(compat, "backward" | "full") {
        broken.extend(&d.backward);
    }
    if matches!(compat, "forward" | "full") {
        broken.extend(&d.forward);
    }
    if !broken.is_empty() {
        let list: Vec<&str> = broken.iter().map(|s| s.as_str()).collect();
        return Verdict::Fire(format!(
            "unsafe under compat={compat}: {}. Make the change optional or defaulted, or cut a new contract",
            list.join("; ")
        ));
    }
    if !d.unknown.is_empty() {
        return Verdict::Unresolved(
            Reason::UnseenRemainder,
            format!(
                "diff-unknown: {} (the classifier does not read type changes)",
                d.unknown.join("; ")
            ),
        );
    }
    if current == pin.current.as_deref() {
        return Verdict::Fire(format!(
            "unversioned: the shape changed ({}) and `current` did not. Move `current` in the contract's `versioning`",
            d.safe.join("; ")
        ));
    }
    Verdict::Clean
}

/// The clause result of a contract's single `shape` clause, with its text.
fn shape_result<'a>(cx: &'a Cx<'_>, contract: &Entity) -> Option<&'a ClauseResult> {
    let mut it = contract.clauses_of(Role::Shape);
    let (Some(c), None) = (it.next(), it.next()) else {
        return None;
    };
    cx.rel.clauses.iter().find(|r| r.clause.anchor == c.anchor)
}

/// The live members of a contract's shape: `Err((reason, why))` when they cannot be read.
fn live_members(cx: &Cx<'_>, contract: &Entity) -> Result<Vec<PinMember>, (Reason, String)> {
    let unseen = |why: &str| (Reason::UnseenRemainder, why.to_owned());
    let Some(r) = shape_result(cx, contract) else {
        return Err(unseen("the contract writes no single `shape` clause"));
    };
    let text = r
        .clause
        .selector_text
        .as_deref()
        .unwrap_or("")
        .trim_matches('"');
    let Some((_, ty)) = text.rsplit_once("::") else {
        return Err(unseen("the shape names no type"));
    };
    let [path] = r.paths.as_slice() else {
        return Err(unseen("the shape does not name exactly one file"));
    };
    let Some(src) = cx.code.file(path).and_then(crate::code::CodeFile::source) else {
        return Err(unseen("the shape's file cannot be read"));
    };
    match members_of(path, &src, ty) {
        Members::Found(m) => Ok(m),
        Members::Language => Err((
            Reason::Fidelity,
            format!(
                "fidelity: `{path}` is in a language whose members the symbol index does not read"
            ),
        )),
        Members::Missing => Err(unseen("the shape's file does not declare the type once")),
        Members::NoMembers => Err(unseen(
            "diff-unknown: the shape type has no named members (an enum or tuple shape)",
        )),
    }
}

/// Why FLOW015 has no subject, or `None` when a wire flow names a contract with a `compat`.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
// frob:ticket 01MAP70PQPAE142317S0H7YXF5
pub fn flow015_inapplicable(model: &crate::model::Model) -> Option<&'static str> {
    let has = wire_flows(model).any(|(f, _, _)| {
        f.directions
            .iter()
            .filter_map(|d| d.contract_anchor.as_ref())
            .filter_map(|c| model.entities.get(c))
            .any(|c| matches!(c.compat.as_deref(), Some(k) if k != "none"))
    });
    if has {
        return None;
    }
    Some(if model.unapproved.is_empty() {
        "no wire flow names a contract with a compat"
    } else {
        "no approved wire flow names a contract with a compat: a new or widened flow with no live `flow` approval is judged absent (run `grimble approve flows --review --reason \"...\"`)"
    })
}

/// Evaluate FLOW015 over every direction of every wire flow; `lock` is the loaded `grimble.lock`.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
pub(crate) fn evaluate(cx: &Cx<'_>, lock: Result<&LockFile, &str>, out: &mut Output) {
    let mut cache: BTreeMap<String, Verdict> = BTreeMap::new();
    for (f, _, _) in wire_flows(cx.model) {
        let site = Some((f.file.as_str(), (f.span.start, f.span.end)));
        for d in &f.directions {
            let Some(anchor) = d.contract_anchor.as_ref() else {
                continue;
            };
            let Some(c) = cx.model.entities.get(anchor) else {
                continue;
            };
            let Some(compat) = c.compat.as_deref().filter(|k| *k != "none") else {
                continue;
            };
            out.count("FLOW015", 1);
            let v = cache
                .entry(anchor.clone())
                .or_insert_with(|| verdict(cx, lock, c, compat));
            let at = format!("{}|wire|{}", f.anchor, d.word);
            let bare = anchor.strip_prefix("contract/").unwrap_or(anchor);
            match v {
                Verdict::Clean => {}
                Verdict::Fire(why) => out.fire(
                    "FLOW015",
                    Severity::Error,
                    format!("contract `{bare}` is {why}. See `grimble explain FLOW015`."),
                    &at,
                    site,
                ),
                Verdict::Unresolved(reason, why) => out.unresolved_required(
                    "FLOW015",
                    *reason,
                    &format!("contract `{bare}` skew cannot be judged, {why}. See `grimble explain FLOW015`."),
                    &at,
                    site,
                ),
            }
        }
    }
}

/// The verdict on one contract entity.
fn verdict(cx: &Cx<'_>, lock: Result<&LockFile, &str>, c: &Entity, compat: &str) -> Verdict {
    let lock = match lock {
        Ok(l) => l,
        Err(e) => {
            return Verdict::Unresolved(
                Reason::LockUnreadable,
                format!("grimble.lock cannot be read: {e}"),
            );
        }
    };
    let members = match live_members(cx, c) {
        Ok(m) => m,
        Err((r, why)) => return Verdict::Unresolved(r, why),
    };
    let Some(pin) = lock.contract_pins.iter().find(|p| p.contract == c.anchor) else {
        let bare = c.anchor.strip_prefix("contract/").unwrap_or(&c.anchor);
        return Verdict::Unresolved(
            Reason::UnseenRemainder,
            format!(
                "no-pin: nothing records the shape it had. Run `grimble ack contract/{bare} --reason \"...\"`"
            ),
        );
    };
    judge(pin, &members, c.current.as_deref(), compat)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(name: &str, ty: &str, required: bool) -> PinMember {
        PinMember {
            name: name.into(),
            ty: ty.into(),
            required,
        }
    }

    // frob:tests crates/grimble-bind/src/skew.rs::classify
    // frob:ticket 01MACSR191X642EF234Y9MBBMW
    #[test]
    fn a_required_add_breaks_backward_and_an_optional_add_is_safe() {
        let base = [m("a", "u8", true)];
        let d = classify(&base, &[m("a", "u8", true), m("b", "u8", true)]);
        assert_eq!(d.backward.len(), 1);
        let d = classify(&base, &[m("a", "u8", true), m("b", "Option<u8>", false)]);
        assert!(d.backward.is_empty() && d.safe.len() == 1);
    }

    // frob:tests crates/grimble-bind/src/skew.rs::classify
    // frob:ticket 01MACSR191X642EF234Y9MBBMW
    #[test]
    fn a_required_removal_breaks_forward_and_a_retype_is_unknown() {
        let base = [m("a", "u8", true)];
        assert_eq!(classify(&base, &[]).forward.len(), 1);
        assert_eq!(classify(&base, &[m("a", "u16", true)]).unknown.len(), 1);
        assert!(classify(&base, &base).is_same());
    }

    // frob:tests crates/grimble-bind/src/skew.rs::classify
    // frob:ticket 01MACSR191X642EF234Y9MBBMW
    #[test]
    fn an_optional_wrapper_flip_forward_is_read() {
        let d = classify(&[m("a", "u8", true)], &[m("a", "Option<u8>", false)]);
        assert_eq!(d.forward.len(), 1);
        assert!(d.unknown.is_empty());
    }

    // frob:tests crates/grimble-bind/src/skew.rs::classify
    // frob:ticket 01MACSR191X642EF234Y9MBBMW
    #[test]
    fn an_optional_wrapper_flip_backward_is_read() {
        let d = classify(&[m("a", "Optional[int]", false)], &[m("a", "int", true)]);
        assert_eq!(d.backward.len(), 1);
    }

    // frob:tests crates/grimble-bind/src/skew.rs::classify
    // frob:ticket 01MACSR191X642EF234Y9MBBMW
    #[test]
    fn a_wrapped_retype_is_unknown() {
        let d = classify(&[m("a", "u8", true)], &[m("a", "Option<u16>", false)]);
        assert_eq!(d.unknown.len(), 1);
    }

    // frob:tests crates/grimble-bind/src/skew.rs::classify
    // frob:ticket 01MACSR191X642EF234Y9MBBMW
    #[test]
    fn a_wrapper_with_the_same_required_flag_is_unknown() {
        let d = classify(&[m("a", "u8", true)], &[m("a", "Option<u8>", true)]);
        assert_eq!(d.unknown.len(), 1);
    }
}
