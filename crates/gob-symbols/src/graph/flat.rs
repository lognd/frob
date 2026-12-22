//! C, C++ and Java call resolution for the symbol graph.
//!
//! Neither language has Rust's crate and module paths, so these calls never go through the
//! Rust resolver. A bare call `f()` names the function or method called `f` in the caller's own
//! file (one is Must, several overloads are May); failing that it names every such definition of
//! the repository by name alone (extern linkage, an inherited method). A member or qualified call
//! cannot be typed without a checker, so it names every definition of that name (May,
//! `NameOnly`). A name nothing defines (`printf`, `System.out.println`) is an external Unbound gap.
//!
//! PowerShell shares this resolution with one difference: command names are case-insensitive, so
//! its index is keyed by the lowercased name and a call is looked up the same way.

// frob:ticket 01M7BSMQWJ77EENS87BQBQWFB4

use std::collections::HashMap;

use petgraph::graph::NodeIndex;

use super::{GapReason, Outcome, SymbolGraph};
use crate::model::{CallSite, FileSymbols, Receiver, SymbolKind};
use crate::qualifier::CallQualifier;
use gob_ir::Status;

/// True when `path` is a C or C++ source or header.
pub(super) fn is_c_family(path: &str) -> bool {
    crate::c::is_c_path(path) || crate::c::is_cpp_path(path)
}

/// True when `path` is a Java source file.
pub(super) fn is_java(path: &str) -> bool {
    crate::java::is_java_path(path)
}

// frob:ticket 01MA0EJXY1PNPS1CQKY3WQPBAN
/// True when `path` is a PowerShell script or module.
pub(super) fn is_powershell(path: &str) -> bool {
    crate::powershell::is_powershell_path(path)
}

/// Lookup tables over the functions and methods of one language's files.
#[derive(Debug, Default)]
pub(super) struct FlatIndex {
    /// Names are matched ignoring case (PowerShell); keys are stored lowercased.
    fold: bool,
    /// (file path, name) to the definitions so named in that file.
    in_file: HashMap<(String, String), Vec<NodeIndex>>,
    /// Name to every definition so named, in any file.
    by_name: HashMap<String, Vec<NodeIndex>>,
    /// (type, member name) to the member definitions `Type.name` (C and C++ only).
    by_type: HashMap<(String, String), Vec<NodeIndex>>,
    /// The last name segment of every type-like unit (class, struct, union, enum) defined in the files.
    types: std::collections::HashSet<String>,
}

impl FlatIndex {
    /// Indexes the functions and methods of every file in `files` whose path satisfies `keep`.
    pub(super) fn build(
        g: &SymbolGraph,
        files: &[FileSymbols],
        keep: fn(&str) -> bool,
        fold: bool,
    ) -> Self {
        let mut ix = Self {
            fold,
            ..Self::default()
        };
        for f in files.iter().filter(|f| keep(&f.path)) {
            for s in &f.symbols {
                if !matches!(s.kind, SymbolKind::Function | SymbolKind::Method) {
                    // frob:ticket 01MAF11NH81ZR09V1632CR30H9
                    if let Some(n) = s.symref.name().filter(|_| !s.symref.segments().is_empty()) {
                        ix.types
                            .insert(n.rsplit('.').next().unwrap_or(n).to_owned());
                    }
                    continue;
                }
                let (Some(&node), Some(name)) = (g.index.get(&s.symref), s.symref.name()) else {
                    continue;
                };
                // A method is named `Type.name` or `Type::name`: its callable name is the last part.
                let simple = ix.key(name.rsplit(['.', ':']).next().unwrap_or(name));
                ix.in_file
                    .entry((f.path.clone(), simple.clone()))
                    .or_default()
                    .push(node);
                // frob:ticket 01MAF11NH81ZR09V1632CR30H9
                if let Some(class) = crate::c_recv::class_of(&s.symref.segments().join(".")) {
                    ix.by_type
                        .entry((class, simple.clone()))
                        .or_default()
                        .push(node);
                }
                ix.by_name.entry(simple).or_default().push(node);
            }
        }
        tracing::debug!(
            in_file = ix.in_file.len(),
            names = ix.by_name.len(),
            "flat index built"
        );
        ix
    }

    /// The index key of a callable name.
    fn key(&self, name: &str) -> String {
        if self.fold {
            name.to_lowercase()
        } else {
            name.to_owned()
        }
    }
}

impl SymbolGraph {
    /// Resolves a C, C++ or Java call by file (bare) or by name alone (member or qualified).
    pub(super) fn resolve_flat(ix: &FlatIndex, call: &CallSite) -> Outcome {
        if call.callee.is_empty() {
            return Outcome::Gap(GapReason::Dynamic);
        }
        let callee = ix.key(&call.callee);
        let by_name = || match ix.by_name.get(&callee) {
            Some(nodes) if !nodes.is_empty() => Outcome::NameOnly(nodes.clone()),
            _ => Outcome::Gap(GapReason::Unbound),
        };
        if call.method || !call.qual_path.is_empty() {
            if call.method && is_c_family(call.caller.path()) {
                return Self::resolve_typed(ix, call, &callee, by_name);
            }
            return by_name();
        }
        let key = (call.caller.path().to_owned(), callee.clone());
        match ix.in_file.get(&key).map(Vec::as_slice) {
            Some([one]) => Outcome::Hit(vec![*one], Status::Must),
            Some(many) if !many.is_empty() => Outcome::Hit(many.to_vec(), Status::May),
            _ => by_name(),
        }
    }

    /// `x.f()` of a C++ caller whose receiver is typed (see [`crate::c_recv`]).
    ///
    /// A repository class that defines `f` is the target (Must when it is the only definition of that
    /// method name in the repository, else May: a derived class may override it). A repository class that
    /// does not define `f` (inherited, declared elsewhere) and an untyped receiver fall back to the
    /// name-only candidates. A type the repository does not define (`std::string`, a library class) is
    /// not a repository method: an external gap, never a name match on an unrelated class.
    // frob:ticket 01MAF11NH81ZR09V1632CR30H9
    fn resolve_typed(
        ix: &FlatIndex,
        call: &CallSite,
        callee: &str,
        by_name: impl Fn() -> Outcome,
    ) -> Outcome {
        let Some(Receiver::Typed(ty)) = &call.receiver else {
            return by_name();
        };
        let (head, std_qualified) = Self::cpp_type_head(ty);
        if let Some(own) = ix
            .by_type
            .get(&(head.to_owned(), callee.to_owned()))
            .filter(|n| !n.is_empty() && !std_qualified)
        {
            let all = ix.by_name.get(callee).map_or(0, Vec::len);
            let status = if own.len() == 1 && all == 1 {
                Status::Must
            } else {
                Status::May
            };
            return Outcome::Hit(own.clone(), status);
        }
        if ix.types.contains(head) && !std_qualified {
            return by_name();
        }
        Outcome::Gap(GapReason::Unbound)
    }

    /// The last `::` segment of a spelled type, and whether it is written `std::`-qualified.
    fn cpp_type_head(ty: &str) -> (&str, bool) {
        (
            ty.rsplit("::").next().unwrap_or(ty),
            ty.starts_with("std::") || ty.starts_with("::std::"),
        )
    }

    /// What an unresolved C++ member call says about its receiver: the declared type when it is typed.
    // frob:ticket 01MAF11NH81ZR09V1632CR30H9
    pub(super) fn cpp_qualifier(call: &CallSite) -> Option<CallQualifier> {
        if !call.method || !is_c_family(call.caller.path()) {
            return None;
        }
        match &call.receiver {
            Some(Receiver::Typed(t)) => Some(CallQualifier::Typed(t.clone())),
            _ => None,
        }
    }
}
