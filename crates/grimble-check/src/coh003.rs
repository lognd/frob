//! COH003 "mixed abstraction levels" (`docs/design/grimble/rule-families.md` section 2.2): a unit whose callees span layers further
//! apart than `max_level_spread` mixes domain-level calls with lower-layer primitives (string
//! slicing, index access, raw IO) in one body. The single level of abstraction principle.
//!
//! Every call in the unit (nested functions and lambdas are other units) is placed on a layer:
//! a callee named in [`Coh003Options::layers`] (filled from the grimble model or module depth)
//! sits on that layer; built-in operators (index/slice expressions) and std string/slice methods
//! ([`Coh003Options::primitive_calls`]) are layer-neutral, as are trivial calls (logging): they do not count. P+: the rule fires
//! only when two placed callees are provably further apart than the spread. A repo-defined callee on no layer
//! leaves the verdict Unresolved with those callees named, never a silent pass.

// frob:ticket 01M4CXSSGYVE2QQ7ACW7T5Y51S
// frob:ticket 01M5M34XTDZEZ08TAA78872RRP
// frob:ticket 01M9WV73N1PRGMC7VDTQHWEDJ0

use std::collections::{BTreeMap, BTreeSet};

use gob_ir::DefUseSyntax;
use gob_ir::{NodeId, Operator, Term, Universal};
use gob_symbols::syntax_for;
use tracing::{debug, trace};

use crate::coh001::{CohOptions, statements};
use crate::coh002::{callee_of, callee_path, is_call, is_nested_unit};

/// The name an index or slice expression (`s[1:3]`, `xs[i + 1]`) carries in a verdict.
pub const INDEX_CALLEE: &str = "[]";

/// The default `max_level_spread`: callees one layer apart are still one level of abstraction.
pub const DEFAULT_MAX_LEVEL_SPREAD: u32 = 1;

/// Knobs of COH003 (`max_level_spread` from the `[coh]` table; layers from the model or module depth).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coh003Options {
    /// The largest layer distance that is still one level of abstraction.
    pub max_level_spread: u32,
    /// Callee name (last path segment) to layer, from the grimble model or module depth.
    pub layers: BTreeMap<String, u32>,
    /// The bottom of the depth scale: the layer helpers at the deepest directory sit on.
    pub primitive_layer: u32,
    /// Built-in callee names (std string/slice methods, raw IO) that are layer-neutral unless a model layer names them.
    pub primitive_calls: Vec<String>,
    /// Callee names that are trivial (logging, metrics, asserts); never placed on a layer.
    pub trivial: Vec<String>,
    /// Every function name a walked file defines; `None` means unknown, so every unplaced callee counts.
    /// When set, a callee outside it is external (a library call) and is neither placed nor Unresolved.
    pub defined: Option<BTreeSet<String>>,
    /// Per-scope (crate) layers of names defined in more than one scope: a unit resolves such a name
    /// inside its own scope first, so a same-named private helper elsewhere cannot place it.
    /// `None` for a name means the scope's own definitions disagree (unplaced).
    pub scoped: BTreeMap<String, BTreeMap<String, Option<u32>>>,
}

impl Default for Coh003Options {
    fn default() -> Self {
        Self {
            max_level_spread: DEFAULT_MAX_LEVEL_SPREAD,
            layers: BTreeMap::new(),
            primitive_layer: 0,
            primitive_calls: [
                "substring",
                "substr",
                "slice",
                "split_at",
                "split",
                "splitn",
                "rsplit",
                "strip",
                "lstrip",
                "rstrip",
                "trim",
                "find",
                "rfind",
                "charAt",
                "charCodeAt",
                "indexOf",
                "lastIndexOf",
                "from_utf8",
                "read",
                "read_to_string",
                "readline",
                "readlines",
                "recv",
            ]
            .map(str::to_owned)
            .to_vec(),
            trivial: CohOptions::default().trivial,
            defined: None,
            scoped: BTreeMap::new(),
        }
    }
}

/// One call (or index expression) placed on a layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayeredCall {
    /// The call or index node.
    pub node: NodeId,
    /// The callee's last path segment, or [`INDEX_CALLEE`].
    pub callee: String,
    /// The layer the callee sits on.
    pub layer: u32,
}

/// Why a verdict is Unresolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coh003Unresolved {
    /// The placed callees do not exceed the spread, but callees on no layer might.
    UnknownCallees {
        /// The sorted callee names with no layer.
        callees: Vec<String>,
    },
}

/// COH003's judgement of one unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coh003 {
    /// Placed callees span more than `max_level_spread` layers.
    Fire {
        /// Highest layer minus lowest layer among the placed callees.
        spread: u32,
        /// The calls on the highest layer, in source order.
        high: Vec<LayeredCall>,
        /// The calls on the lowest layer, in source order.
        low: Vec<LayeredCall>,
    },
    /// Every call is placed and within the spread, or no call is left to judge.
    Clean,
    /// Neither proven nor excluded.
    Unresolved(Coh003Unresolved),
}

/// Receivers whose methods are the unit's own type: a call on them resolves by name inside the repo.
const OWN_RECEIVERS: [&str; 4] = ["self", "Self", "this", "cls"];

/// The callee of `call` when it can be placed by name: a free call, or a method on the unit's own type.
///
/// A method on any other receiver (`xs.map(..)`, `path.join(..)`) resolves by the receiver's type,
/// which a name match cannot know, so it stays layer-neutral instead of borrowing a same-named repo function.
fn placeable_callee(term: &Term, call: NodeId) -> Option<String> {
    let name = callee_of(term, call)?;
    let is_method = matches!(term.node(call).op(), Operator::Universal(Universal::Apply { kind }) if kind == "method");
    if is_method {
        let path = callee_path(term, call);
        if path.len() < 2 || !OWN_RECEIVERS.contains(&path[0].as_str()) {
            trace!(%name, "coh003 foreign-receiver method is layer-neutral");
            return None;
        }
    }
    Some(name)
}

/// Collect the unit's calls and index expressions, skipping nested units.
fn calls_and_indexes(term: &Term, n: NodeId, indexes: &[&str], out: &mut Vec<(NodeId, String)>) {
    for &c in term.node(n).children() {
        if is_nested_unit(term, c) {
            continue;
        }
        if is_call(term, c) {
            if let Some(name) = placeable_callee(term, c) {
                out.push((c, name));
            }
        } else if matches!(term.node(c).op(), Operator::Adapter(a) if indexes.contains(&a.name.as_str()))
        {
            out.push((c, INDEX_CALLEE.to_owned()));
        }
        calls_and_indexes(term, c, indexes, out);
    }
}

/// Every distinct call and index expression of `unit`, in a stable order.
fn collect_calls(term: &Term, unit: NodeId, syntax: &DefUseSyntax) -> Vec<(NodeId, String)> {
    let mut found = Vec::new();
    for stmt in statements(term, unit) {
        if is_nested_unit(term, stmt) {
            continue;
        }
        if matches!(term.node(stmt).op(), Operator::Adapter(a) if syntax.indexes.contains(&a.name.as_str()))
        {
            found.push((stmt, INDEX_CALLEE.to_owned()));
        } else if is_call(term, stmt)
            && let Some(name) = placeable_callee(term, stmt)
        {
            found.push((stmt, name));
        }
        calls_and_indexes(term, stmt, syntax.indexes, &mut found);
    }
    found.sort();
    found.dedup();
    found
}

/// Splits `found` into calls placed on a layer and callees no layer knows.
// frob:ticket 01M9WV73N1PRGMC7VDTQHWEDJ0
fn place_calls(
    found: Vec<(NodeId, String)>,
    opts: &Coh003Options,
    scope: Option<&str>,
) -> (Vec<LayeredCall>, BTreeSet<String>) {
    let mut placed = Vec::new();
    let mut unknown = BTreeSet::new();
    for (node, callee) in found {
        if opts.trivial.contains(&callee) {
            continue;
        }
        if callee == INDEX_CALLEE {
            trace!(%callee, "coh003 index operator is layer-neutral");
            continue;
        }
        let local = scope
            .and_then(|s| opts.scoped.get(s))
            .and_then(|m| m.get(&callee));
        let layer = if let Some(&l) = local {
            l
        } else if let Some(&l) = opts.layers.get(&callee) {
            Some(l)
        } else if opts.primitive_calls.contains(&callee) {
            trace!(%callee, "coh003 built-in is layer-neutral");
            continue;
        } else {
            None
        };
        trace!(?node, %callee, ?layer, "coh003 callee");
        match layer {
            Some(layer) => placed.push(LayeredCall {
                node,
                callee,
                layer,
            }),
            None if opts.defined.as_ref().is_some_and(|d| !d.contains(&callee)) => {
                trace!(%callee, "coh003 external callee excluded");
            }
            None => {
                unknown.insert(callee);
            }
        }
    }
    (placed, unknown)
}

/// Judge `unit` of `term` (language tag `lang`); a language without syntax tables is Clean.
pub fn coh003(term: &Term, lang: &str, unit: NodeId, opts: &Coh003Options) -> Coh003 {
    coh003_in_scope(term, lang, unit, opts, None)
}

/// [`coh003`] for a unit living in `scope` (its crate): names defined in several scopes resolve in `scope` first.
// frob:ticket 01M9WV73N1PRGMC7VDTQHWEDJ0
pub fn coh003_in_scope(
    term: &Term,
    lang: &str,
    unit: NodeId,
    opts: &Coh003Options,
    scope: Option<&str>,
) -> Coh003 {
    let Some(syntax) = syntax_for(lang) else {
        return Coh003::Clean;
    };
    let found = collect_calls(term, unit, syntax);
    let (placed, unknown) = place_calls(found, opts, scope);
    let top = placed.iter().map(|c| c.layer).max();
    let bottom = placed.iter().map(|c| c.layer).min();
    debug!(unit = ?unit, placed = placed.len(), unknown = unknown.len(), ?top, ?bottom, "coh003 judged");
    if let (Some(top), Some(bottom)) = (top, bottom)
        && top - bottom > opts.max_level_spread
    {
        return Coh003::Fire {
            spread: top - bottom,
            high: placed.iter().filter(|c| c.layer == top).cloned().collect(),
            low: placed
                .iter()
                .filter(|c| c.layer == bottom)
                .cloned()
                .collect(),
        };
    }
    if unknown.is_empty() {
        Coh003::Clean
    } else {
        Coh003::Unresolved(Coh003Unresolved::UnknownCallees {
            callees: unknown.into_iter().collect(),
        })
    }
}
