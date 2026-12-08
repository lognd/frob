//! Expansion-site attribution of `macro_rules!` bodies.
//!
//! A macro's body is spelled once, where it is declared, but its calls happen wherever the macro is
//! invoked: `fold_tree(..)` in the body of `tree_adapter!` calls the `fold_tree` of each module that
//! invokes it. The graph therefore resolves each body call once per invocation, as a call written at
//! the invocation, and not at all from the declaration (whose scope sees none of those functions).

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET

use std::borrow::Cow;
use std::collections::HashMap;

use petgraph::graph::NodeIndex;

use super::SymbolGraph;
use crate::model::{CallSite, FileSymbols, LocalBinding, MacroUse, SymbolKind};
use crate::symref::Symref;

/// Every macro invocation of the repository, by macro name.
#[derive(Debug, Default)]
pub(super) struct MacroUses {
    by_name: HashMap<String, Vec<MacroUse>>,
}

impl MacroUses {
    /// The invocations recorded in `files`.
    pub(super) fn build(files: &[FileSymbols]) -> Self {
        let mut by_name: HashMap<String, Vec<MacroUse>> = HashMap::new();
        for u in files.iter().flat_map(|f| f.macro_uses.iter()) {
            by_name.entry(u.name.clone()).or_default().push(u.clone());
        }
        Self { by_name }
    }

    /// The invocations of the macro called `name`.
    fn of(&self, name: &str) -> &[MacroUse] {
        self.by_name.get(name).map_or(&[], Vec::as_slice)
    }
}

/// `call` (spelled in a macro body) as it is made from the invocation `at`.
///
/// A name the body never binds is as certain once expanded as any call; the others stay capped at May.
fn expanded(call: &CallSite, at: &MacroUse) -> CallSite {
    CallSite {
        caller: at.caller.clone(),
        in_macro: call.in_macro && !call.body_exact,
        line: at.line,
        start: at.start,
        end: at.end,
        ..call.clone()
    }
}

/// The path `arg` spells as `(qualifier path, name)`, when it is a plain `a::b::c` of identifiers.
fn plain_path(arg: &str) -> Option<(Vec<String>, String)> {
    let mut segs: Vec<String> = arg.split("::").map(str::to_owned).collect();
    let plain = |s: &String| {
        !s.is_empty()
            && s.chars().all(|c| c.is_alphanumeric() || c == '_')
            && !s.starts_with(|c: char| c.is_ascii_digit())
    };
    segs.iter().all(plain).then_some(())?;
    let name = segs.pop()?;
    Some((segs, name))
}

/// The call a body's `$N(..)` is at the invocation `at`: the plain path that invocation passes as argument `N`.
fn param_call(call: &CallSite, at: &MacroUse) -> Option<CallSite> {
    let index: usize = call.callee.strip_prefix('$')?.parse().ok()?;
    let (qual_path, name) = plain_path(at.args.get(index)?)?;
    let site = CallSite {
        callee: name.clone(),
        qualifier: qual_path.last().cloned(),
        text: format!("{name}(..)"),
        qual_path,
        in_macro: false,
        local: LocalBinding::None,
        ..call.clone()
    };
    Some(expanded(&site, at))
}

impl SymbolGraph {
    /// The name of the `macro_rules!` unit `caller` names, if it is one.
    fn macro_name_of<'c>(&self, caller: &'c Symref) -> Option<&'c str> {
        let n: NodeIndex = *self.index.get(caller)?;
        (self.graph[n].kind == SymbolKind::Macro)
            .then(|| caller.name())
            .flatten()
    }

    /// The calls to resolve for `call`: itself, or, for a call in the body of an invoked macro,
    /// one copy per invocation (the declaration alone sees none of what the body calls).
    pub(super) fn expansions<'f>(
        &self,
        uses: &MacroUses,
        call: &'f CallSite,
    ) -> Vec<Cow<'f, CallSite>> {
        let name = self.macro_name_of(&call.caller);
        let at = name.map_or(&[][..], |n| uses.of(n));
        if name.is_some() && call.callee.starts_with('$') {
            return at
                .iter()
                .filter_map(|u| param_call(call, u))
                .map(Cow::Owned)
                .collect();
        }
        if at.is_empty() {
            return vec![Cow::Borrowed(call)];
        }
        at.iter().map(|u| Cow::Owned(expanded(call, u))).collect()
    }
}
