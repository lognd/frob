//! The `effects(unit)` capability: ambient effects a Rust unit's calls perform.

// frob:ticket 01M3Z7151078ZAM6AM1GFWC6QP

use std::collections::{BTreeSet, HashMap};

use gob_ir::Answer;

use super::unit::Unit;
use super::{Options, Verdict};

/// A registry atom (`clock`, `fs.read`, ...): the canonical name `gob_ir::registry` knows it by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Atom(&'static str);

impl Atom {
    /// The registry atom a `frob:effects` word names (an alias resolves), or `None`.
    pub fn from_word(word: &str) -> Option<Self> {
        let atom = gob_ir::registry::canonical(word).map(Self);
        tracing::trace!(word, found = atom.is_some(), "effects word looked up");
        atom
    }

    /// The canonical registry name of the atom.
    pub fn word(self) -> &'static str {
        self.0
    }

    /// Whether a ceiling allows this atom: it names the atom or an atom it nests under.
    pub fn within(self, ceiling: &Ceiling) -> bool {
        ceiling
            .iter()
            .any(|c| c.0 == self.0 || self.0.strip_prefix(c.0).is_some_and(|r| r.starts_with('.')))
    }
}

/// The default callee vocabulary: every Rust ambient-source name of the registry with its atom.
pub fn registry_vocabulary() -> Vec<(String, Atom)> {
    let mut out = Vec::new();
    for class in gob_ir::registry::AMBIENT_CLASSES {
        for (atom, name) in gob_ir::registry::callee_names("rust", class) {
            if name.starts_with('.') || name.contains('.') || name.ends_with('*') {
                continue; // receiver-typed or wildcard forms are the binder's, not a path match
            }
            out.push((name.to_owned(), Atom(atom)));
        }
    }
    tracing::debug!(
        entries = out.len(),
        "neat vocabulary derived from the registry"
    );
    out
}

/// The atoms a claim allows.
pub type Ceiling = BTreeSet<Atom>;

/// A set of atoms; `open` marks a set that unresolved callees may extend.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EffectSet {
    /// The atoms.
    pub atoms: BTreeSet<Atom>,
    /// True when the set is an upper bound with unknown additions.
    pub open: bool,
}

/// The units of a file by name; the first of a repeated name wins, as a linear lookup would.
pub type UnitIndex<'a, 't> = HashMap<&'a str, &'a Unit<'t>>;

/// What one unit's own body contributes: its atoms, whether a callee was unknown, and the local
/// functions it calls.
struct Summary<'a, 't> {
    atoms: BTreeSet<Atom>,
    open: bool,
    locals: Vec<&'a Unit<'t>>,
}

/// Per-file memo of unit bodies already read and of effect closures already finished, so each
/// claimed unit does not re-read every callee body.
#[derive(Default)]
pub struct EffectsCache<'a, 't> {
    summaries: HashMap<String, Summary<'a, 't>>,
    closures: HashMap<String, EffectSet>,
}

/// The effects of `unit`: Exact when every callee resolved, else Bounds with an open `hi`.
///
/// The callee graph is closed with an iterative Tarjan pass that memoizes the closure of every
/// function it reaches, so a long chain of local calls neither overflows the stack nor is walked
/// again from each of its links. `cache` carries the unit summaries and finished closures across
/// the calls of one file.
pub fn effects<'a, 't>(
    unit: &'a Unit<'t>,
    all: &UnitIndex<'a, 't>,
    src: &str,
    options: &Options,
    cache: &mut EffectsCache<'a, 't>,
) -> Answer<EffectSet> {
    let canonical = all
        .get(unit.name.as_str())
        .is_some_and(|c| std::ptr::eq(*c, unit));
    let set = if canonical {
        close(unit, all, src, options, cache)
    } else {
        // a repeated name: the cache holds the first unit of that name, not this one
        let own = summarize(unit, all, src, options);
        let mut set = EffectSet {
            atoms: own.atoms.clone(),
            open: own.open,
        };
        for local in own.locals.iter().filter(|l| l.name != unit.name) {
            let done = close(local, all, src, options, cache);
            set.atoms.extend(done.atoms.iter().copied());
            set.open |= done.open;
        }
        set
    };
    answer_of(set)
}

/// The answer a closed effect set gives: Exact when no callee was unknown, else Bounds.
fn answer_of(set: EffectSet) -> Answer<EffectSet> {
    if set.open {
        Answer::Bounds {
            lo: EffectSet {
                atoms: set.atoms.clone(),
                open: false,
            },
            hi: set,
        }
    } else {
        Answer::Exact(set)
    }
}

/// One function on the Tarjan walk and the next of its local callees to visit.
struct Frame {
    name: String,
    next: usize,
}

/// Tarjan bookkeeping of one closure pass.
#[derive(Default)]
struct Walk {
    index: HashMap<String, usize>,
    low: HashMap<String, usize>,
    on_stack: BTreeSet<String>,
    stack: Vec<String>,
    frames: Vec<Frame>,
}

impl Walk {
    fn enter(&mut self, name: &str) {
        let at = self.index.len();
        self.index.insert(name.to_owned(), at);
        self.low.insert(name.to_owned(), at);
        self.on_stack.insert(name.to_owned());
        self.stack.push(name.to_owned());
        self.frames.push(Frame {
            name: name.to_owned(),
            next: 0,
        });
    }

    fn lower(&mut self, name: &str, to: usize) {
        if let Some(low) = self.low.get_mut(name) {
            *low = (*low).min(to);
        }
    }
}

/// The closed effect set of `root`, memoizing the closure of every function reached from it.
fn close<'a, 't>(
    root: &'a Unit<'t>,
    all: &UnitIndex<'a, 't>,
    src: &str,
    options: &Options,
    cache: &mut EffectsCache<'a, 't>,
) -> EffectSet {
    if !cache.closures.contains_key(&root.name) {
        let mut walk = Walk::default();
        visit(root, all, src, options, cache, &mut walk);
        while let Some(frame) = walk.frames.last() {
            let name = frame.name.clone();
            let child = cache
                .summaries
                .get(&name)
                .and_then(|s| s.locals.get(frame.next))
                .copied();
            if let Some(frame) = walk.frames.last_mut() {
                frame.next += 1;
            }
            match child {
                Some(c) => step(c, &name, all, src, options, cache, &mut walk),
                None => finish(&name, cache, &mut walk),
            }
        }
    }
    cache.closures.get(&root.name).cloned().unwrap_or_default()
}

/// Enter `u`: read its body once and push it on the walk.
fn visit<'a, 't>(
    u: &'a Unit<'t>,
    all: &UnitIndex<'a, 't>,
    src: &str,
    options: &Options,
    cache: &mut EffectsCache<'a, 't>,
    walk: &mut Walk,
) {
    cache
        .summaries
        .entry(u.name.clone())
        .or_insert_with(|| summarize(u, all, src, options));
    walk.enter(&u.name);
}

/// Follow the call from `from` to `c`: descend into a new function, or lower `from`'s lowlink.
fn step<'a, 't>(
    c: &'a Unit<'t>,
    from: &str,
    all: &UnitIndex<'a, 't>,
    src: &str,
    options: &Options,
    cache: &mut EffectsCache<'a, 't>,
    walk: &mut Walk,
) {
    if cache.closures.contains_key(&c.name) {
        return;
    }
    match walk.index.get(&c.name).copied() {
        None => visit(c, all, src, options, cache, walk),
        Some(at) if walk.on_stack.contains(&c.name) => walk.lower(from, at),
        Some(_) => {}
    }
}

/// Leave `name`: when it roots a strongly connected component, close the whole component.
fn finish(name: &str, cache: &mut EffectsCache<'_, '_>, walk: &mut Walk) {
    walk.frames.pop();
    let low = walk.low.get(name).copied().unwrap_or_default();
    if walk.index.get(name).copied() == Some(low) {
        let at = walk.stack.iter().rposition(|n| n == name).unwrap_or(0);
        let members = walk.stack.split_off(at);
        for m in &members {
            walk.on_stack.remove(m);
        }
        close_component(&members, cache);
    }
    if let Some(parent) = walk.frames.last().map(|f| f.name.clone()) {
        walk.lower(&parent, low);
    }
}

/// Record one closure for every member of a component: their own atoms plus each outside callee's.
fn close_component(members: &[String], cache: &mut EffectsCache<'_, '_>) {
    let inside: BTreeSet<&String> = members.iter().collect();
    let mut set = EffectSet::default();
    for m in members {
        let Some(summary) = cache.summaries.get(m) else {
            continue;
        };
        set.atoms.extend(summary.atoms.iter().copied());
        set.open |= summary.open;
        for local in summary.locals.iter().filter(|l| !inside.contains(&l.name)) {
            if let Some(done) = cache.closures.get(&local.name) {
                set.atoms.extend(done.atoms.iter().copied());
                set.open |= done.open;
            }
        }
    }
    for m in members {
        cache.closures.insert(m.clone(), set.clone());
    }
}

/// The atoms, openness and local callees of the body of `u` alone.
fn summarize<'a, 't>(
    u: &Unit<'t>,
    all: &UnitIndex<'a, 't>,
    src: &str,
    options: &Options,
) -> Summary<'a, 't> {
    let mut out = Summary {
        atoms: BTreeSet::new(),
        open: false,
        locals: Vec::new(),
    };
    let Some(body) = u.node.child_by_field_name("body") else {
        return out;
    };
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        if n.kind() == "call_expression"
            && let Some(f) = n.child_by_field_name("function")
        {
            match resolve(&src[f.byte_range()], f.kind(), all, options) {
                Resolved::Atom(a) => {
                    out.atoms.insert(a);
                }
                Resolved::Local(local) => out.locals.push(local),
                Resolved::Skip => {}
                Resolved::Open => out.open = true,
            }
        }
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
    out
}

/// What a call resolves to.
enum Resolved<'a, 't> {
    /// A vocabulary atom.
    Atom(Atom),
    /// A function of the same file to walk next.
    Local(&'a Unit<'t>),
    /// A constructor: no effect.
    Skip,
    /// Unknown callee: the answer is only an upper bound.
    Open,
}

fn resolve<'a, 't>(
    callee: &str,
    kind: &str,
    all: &UnitIndex<'a, 't>,
    options: &Options,
) -> Resolved<'a, 't> {
    let path: String = callee.split_whitespace().collect();
    if let Some((_, atom)) = options
        .vocabulary
        .iter()
        .find(|(key, _)| matches(key, &path))
    {
        return Resolved::Atom(*atom);
    }
    let last = path.rsplit("::").next().unwrap_or(&path);
    if last.chars().next().is_some_and(char::is_uppercase) {
        return Resolved::Skip; // a tuple struct or variant constructor
    }
    if kind == "identifier"
        && let Some(local) = all.get(path.as_str())
    {
        return Resolved::Local(local);
    }
    Resolved::Open
}

/// The ambient calls the unit's own body makes (not its callees'), as call node and atom.
pub fn direct_hits<'t>(
    unit: &Unit<'t>,
    src: &str,
    options: &Options,
) -> Vec<(tree_sitter::Node<'t>, Atom)> {
    let Some(body) = unit.node.child_by_field_name("body") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        if n.kind() == "call_expression"
            && let Some(f) = n.child_by_field_name("function")
        {
            let path: String = src[f.byte_range()].split_whitespace().collect();
            if let Some((_, atom)) = options.vocabulary.iter().find(|(k, _)| matches(k, &path)) {
                out.push((n, *atom));
            }
        }
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
    out.sort_by_key(|(n, _)| n.start_byte());
    out
}

/// True when a call `path` names the vocabulary `key`: the registry rule (equal or behind extra
/// leading segments), or a configured longer `key` that ends in the call's own path.
fn matches(key: &str, path: &str) -> bool {
    path.contains("::")
        && (gob_ir::registry::callee_matches(key, path) || key.ends_with(&format!("::{path}")))
}

/// The verdict of an effects answer against a ceiling.
pub fn verdict(answer: &Answer<EffectSet>, ceiling: &Ceiling) -> Verdict {
    match (answer.lo(), answer.hi()) {
        (Some(lo), Some(hi)) => {
            if !lo.atoms.iter().all(|a| a.within(ceiling)) {
                Verdict::Contradicted
            } else if !hi.open && hi.atoms.iter().all(|a| a.within(ceiling)) {
                Verdict::Verified
            } else {
                Verdict::Unverified
            }
        }
        _ => Verdict::Unverified,
    }
}

/// The certain atoms of an answer, for messages.
pub fn describe(answer: &Answer<EffectSet>) -> String {
    answer
        .lo()
        .map(|s| {
            s.atoms
                .iter()
                .map(|a| a.word())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}
