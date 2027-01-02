//! The facts DUP007 judges, read from the symbol graph, the head text and the base text (the decision is in
//! [`crate::clone_alone`]).
//!
//! A unit is fingerprinted at the head with the `DUP004` statement-shape hash. An unchanged unit has the same shape at
//! the base. For a unit in a changed file the base text is searched for the function of the same name (and the same
//! position among functions of that name), its base shape is taken from there, and it counts as changed when its body
//! tokens differ. A function with no counterpart at the base is new and belongs to no base class. Rust only: the
//! counterpart is found by the `fn` keyword.

// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK

use std::collections::{BTreeMap, BTreeSet};

use gob_symbols::SymbolGraph;

use crate::clone_alone::{CloneAloneFacts, CloneUnit};
use crate::dup_lex::{Kind, Tok, tokens};
use crate::dup_struct::{MIN_STATEMENTS, Unit, fingerprint_min, units};

/// One function found in the base text.
struct BaseFn {
    /// Token index of the `fn` keyword.
    at: usize,
    /// Token index one past the closing `}`.
    end: usize,
    /// The token texts from the first `{` on.
    body: Vec<String>,
}

/// The simple name of a unit (`a.rs::Type::f` is `f`).
fn simple_name(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}

/// Index of the token after the `}` that closes the first `{` at or after `from`, `None` for a function with no body.
fn body_end(toks: &[Tok<'_>], from: usize) -> Option<(usize, usize)> {
    let open = (from..toks.len()).find(|&i| matches!(toks[i].text, "{" | ";"))?;
    if toks[open].text == ";" {
        return None;
    }
    let mut depth = 0_i32;
    for (i, t) in toks.iter().enumerate().skip(open) {
        match t.text {
            "{" => depth += 1,
            "}" => {
                depth -= 1;
                if depth == 0 {
                    return Some((open, i + 1));
                }
            }
            _ => {}
        }
    }
    None
}

/// The functions of `toks` by simple name, in source order.
fn base_fns(toks: &[Tok<'_>]) -> BTreeMap<String, Vec<BaseFn>> {
    let mut out: BTreeMap<String, Vec<BaseFn>> = BTreeMap::new();
    for (i, t) in toks.iter().enumerate() {
        if t.kind != Kind::Keyword || t.text != "fn" {
            continue;
        }
        let Some(name) = toks.get(i + 1).filter(|n| n.kind == Kind::Ident) else {
            continue;
        };
        let Some((open, end)) = body_end(toks, i) else {
            continue;
        };
        out.entry(name.text.to_owned()).or_default().push(BaseFn {
            at: i,
            end,
            body: toks[open..end].iter().map(|t| t.text.to_owned()).collect(),
        });
    }
    out
}

/// The shape of base function `f`, with `lead` tokens (visibility, qualifiers) before its `fn` keyword included as
/// they are in the head unit's span.
fn base_shape(toks: &[Tok<'_>], f: &BaseFn, lead: usize) -> Option<u128> {
    let slice = toks.get(f.at.saturating_sub(lead)..f.end)?;
    fingerprint_min(slice, false, MIN_STATEMENTS).map(|(shape, _)| shape)
}

/// The tokens of the head unit `u` before its `fn` keyword, and the texts of its body.
fn head_shape(text: &str, u: &Unit) -> Option<(usize, Vec<String>)> {
    let toks = tokens(text, false);
    let lo = toks.partition_point(|t| t.start < u.range.0);
    let hi = toks.partition_point(|t| t.end <= u.range.1);
    let slice = toks.get(lo..hi)?;
    let at = slice
        .iter()
        .position(|t| t.kind == Kind::Keyword && t.text == "fn")?;
    let (open, end) = body_end(slice, at)?;
    Some((
        at,
        slice[open..end].iter().map(|t| t.text.to_owned()).collect(),
    ))
}

/// The DUP007 facts of the walk.
///
/// `min_tokens` is the `DUP004` token floor (0 turns the rule off, an empty fact set). `changed` is the set of files
/// that differ from the base; `read_base` reads a file at the base (`None` when it did not exist there).
pub fn clone_alone_facts(
    graph: &SymbolGraph,
    read: &dyn Fn(&str) -> Option<String>,
    read_base: &dyn Fn(&str) -> Option<String>,
    min_tokens: usize,
    changed: &BTreeSet<String>,
) -> CloneAloneFacts {
    if min_tokens == 0 || changed.is_empty() {
        return CloneAloneFacts::default();
    }
    let (heads, _) = units(graph, read, min_tokens, MIN_STATEMENTS);
    let mut per_file: BTreeMap<&str, Vec<&Unit>> = BTreeMap::new();
    for u in &heads {
        per_file.entry(u.path.as_str()).or_default().push(u);
    }
    let mut out = Vec::new();
    for (path, file_units) in per_file {
        if !changed.contains(path) {
            out.extend(file_units.into_iter().map(|u| unit_of(u, u.shape, false)));
            continue;
        }
        let (Some(head_text), Some(base_text)) = (read(path), read_base(path)) else {
            continue;
        };
        let base_toks = tokens(&base_text, false);
        let base = base_fns(&base_toks);
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        let mut ordered = file_units.clone();
        ordered.sort_by_key(|u| u.range);
        for u in ordered {
            let name = simple_name(&u.name);
            let nth = seen.entry(name).or_default();
            let at = *nth;
            *nth += 1;
            let Some((lead, body)) = head_shape(&head_text, u) else {
                continue;
            };
            let Some(old) = base.get(name).and_then(|v| v.get(at)) else {
                continue;
            };
            let Some(shape) = base_shape(&base_toks, old, lead) else {
                continue;
            };
            out.push(unit_of(u, shape, old.body != body));
        }
    }
    CloneAloneFacts { units: out }
}

/// A fact row for head unit `u`.
fn unit_of(u: &Unit, base_shape: u128, changed: bool) -> CloneUnit {
    CloneUnit {
        name: u.name.clone(),
        file: u.path.clone(),
        range: u.range,
        base_shape,
        changed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "pub fn f(a: i64) -> i64 {\n    let b = a + 1;\n    let c = b * 2;\n    let d = c - a;\n    d + b\n}\n";

    // frob:tests crates/grimble-arch/src/clone_alone_facts.rs::base_fns
    #[test]
    fn a_base_function_has_a_shape_and_a_body() {
        let toks = tokens(OLD, false);
        let fns = base_fns(&toks);
        let f = &fns["f"][0];
        assert!(base_shape(&toks, f, 1).is_some());
        assert_eq!(f.body.first().map(String::as_str), Some("{"));
        assert_eq!(f.body.last().map(String::as_str), Some("}"));
    }

    // frob:tests crates/grimble-arch/src/clone_alone_facts.rs::base_fns
    #[test]
    fn the_shape_ignores_names_and_a_changed_body_differs() {
        let renamed = OLD.replace('a', "x").replace("fn f", "fn g");
        let (o, r) = (tokens(OLD, false), tokens(&renamed, false));
        let (fo, fr) = (base_fns(&o), base_fns(&r));
        assert_eq!(
            base_shape(&o, &fo["f"][0], 1),
            base_shape(&r, &fr["g"][0], 1)
        );
        let edited = OLD.replace("b * 2", "b * 3");
        let e = tokens(&edited, false);
        assert_ne!(fo["f"][0].body, base_fns(&e)["f"][0].body);
    }

    // frob:tests crates/grimble-arch/src/clone_alone_facts.rs::body_end
    #[test]
    fn a_declaration_without_a_body_has_no_end() {
        let toks = tokens("fn f(a: i64) -> i64;", false);
        assert!(body_end(&toks, 0).is_none());
    }

    // frob:tests crates/grimble-arch/src/clone_alone_facts.rs::clone_alone_facts
    #[test]
    fn a_zero_floor_or_no_changed_file_gives_no_facts() {
        let graph = SymbolGraph::default();
        let none = |_: &str| None;
        let changed: BTreeSet<String> = ["a.rs".to_owned()].into();
        let off = clone_alone_facts(&graph, &none, &none, 0, &changed);
        assert!(off.units.is_empty());
        let unchanged = clone_alone_facts(&graph, &none, &none, 25, &BTreeSet::new());
        assert!(unchanged.units.is_empty());
    }
}
