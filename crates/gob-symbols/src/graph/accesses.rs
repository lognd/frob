//! Per-unit member access facts resolved to the type that owns the member (the input of COH005).
//!
//! Three kinds of access are filed for each Rust unit: field reads and writes (`x.f`, `x.f = v`, `x.0`),
//! associated-constant reads (`Type::NAME`) and method-call receivers (`x.m()`). Each names the type its
//! base evidently has, through the same receiver typing as call resolution, and that type's declaration.
//! A base that nothing proves is recorded as [`AccessOwner::Unresolved`], never guessed; a base whose
//! type is proven but not declared in the repository (`Vec`, a dependency) is [`AccessOwner::External`].
//!
//! Extraction stays per file ([`crate::FieldAccess`] in the cached payload); only this pass needs the
//! whole graph, and it reads nothing beyond the files already parsed.

// frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR

use std::collections::HashMap;

use petgraph::graph::NodeIndex;

use super::{Index, SymbolGraph, is_rust};
use crate::model::{FieldAccess, FieldAccessKind, FileSymbols, Receiver, SymbolKind};
use crate::paths::crate_and_module;
use crate::stdtypes;
use crate::symref::Symref;

/// What a unit does to a member.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum UnitAccessKind {
    /// A field (or tuple index) read.
    FieldRead,
    /// A field assigned with `=`.
    FieldWrite,
    /// A field updated with a compound assignment (`+=`).
    FieldReadWrite,
    /// An associated constant read (`Type::NAME`).
    AssocConst,
    /// A method called on a receiver (`x.m()`, `self.m()`).
    MethodReceiver,
}

/// The type an access reaches, when the repository can say.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AccessOwner {
    /// The struct or enum unit that declares the accessed member's type.
    Type(Symref),
    /// The base's type is proven but declared outside the repository (`Vec`, `String`, a dependency).
    External,
    /// The base's type is not proven: a shadowed or untyped local, an unknown call result, a generic,
    /// an alias, a `Deref` type, or a name several types share.
    Unresolved,
}

/// One access of one unit, resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitAccess {
    /// The function or method containing the access.
    pub unit: Symref,
    /// What the unit does.
    pub kind: UnitAccessKind,
    /// The field, tuple index, constant or method name.
    pub member: String,
    /// The type the member belongs to.
    pub owner: AccessOwner,
    /// True when `owner` is the type of the unit's own impl (`self.x`, `Self::NAME`, a method on `self`).
    pub own: bool,
    /// One-based source line.
    pub line: u32,
}

impl UnitAccess {
    /// The file declaring the owner type: the module an access belongs to for a cross-module count.
    pub fn owner_module(&self) -> Option<&str> {
        match &self.owner {
            AccessOwner::Type(t) => Some(t.path()),
            _ => None,
        }
    }
}

/// Struct and enum nodes by (crate directory, simple name).
type TypeDecls = HashMap<(String, String), Vec<NodeIndex>>;

impl SymbolGraph {
    /// Every resolved access, ordered by unit, then source position; deterministic for the same files.
    pub fn unit_accesses(&self) -> &[UnitAccess] {
        &self.accesses
    }

    /// The accesses made by `unit`, in source order.
    pub fn unit_accesses_of(&self, unit: &Symref) -> &[UnitAccess] {
        let lo = self.accesses.partition_point(|a| a.unit < *unit);
        let hi = self.accesses.partition_point(|a| a.unit <= *unit);
        &self.accesses[lo..hi]
    }

    // frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR
    /// Resolves the field accesses and method receivers of every Rust file into [`UnitAccess`] rows.
    pub(super) fn link_accesses(&mut self, files: &[FileSymbols], idx: &Index) {
        if files
            .iter()
            .all(|f| f.accesses.is_empty() && f.calls.is_empty())
        {
            return;
        }
        let decls = self.type_decls();
        let mut rows: Vec<(usize, UnitAccess)> = Vec::new();
        let mut own_of: HashMap<Symref, Option<Symref>> = HashMap::new();
        for f in files.iter().filter(|f| is_rust(&f.path)) {
            for a in &f.accesses {
                if let Some(row) = self.field_row(idx, &decls, &mut own_of, a) {
                    rows.push((a.start, row));
                }
            }
            for c in f.calls.iter().filter(|c| c.method) {
                let Some(recv) = &c.receiver else {
                    continue;
                };
                let owner = self.owner_of_base(idx, &decls, &c.caller, recv);
                let own = self.is_own(idx, &decls, &mut own_of, &c.caller, &owner);
                rows.push((
                    c.start,
                    UnitAccess {
                        unit: c.caller.clone(),
                        kind: UnitAccessKind::MethodReceiver,
                        member: c.callee.clone(),
                        owner,
                        own,
                        line: c.line,
                    },
                ));
            }
        }
        rows.sort_by(|(sa, a), (sb, b)| {
            (&a.unit, a.line, sa, a.kind, &a.member).cmp(&(&b.unit, b.line, sb, b.kind, &b.member))
        });
        self.accesses = rows.into_iter().map(|(_, a)| a).collect();
    }

    /// The struct and enum nodes of the Rust files, by crate and name.
    fn type_decls(&self) -> TypeDecls {
        let mut out: TypeDecls = HashMap::new();
        for n in self.graph.node_indices() {
            let r = &self.graph[n];
            if !matches!(r.kind, SymbolKind::Struct | SymbolKind::Enum) || !is_rust(r.symref.path())
            {
                continue;
            }
            if let Some(name) = r.symref.name() {
                let name = name.split_once('[').map_or(name, |(b, _)| b);
                out.entry((crate_and_module(r.symref.path()).0, name.to_owned()))
                    .or_default()
                    .push(n);
            }
        }
        out
    }

    /// The resolved row of one extracted field access; `None` for a path that is not a data access.
    fn field_row(
        &self,
        idx: &Index,
        decls: &TypeDecls,
        own_of: &mut HashMap<Symref, Option<Symref>>,
        a: &FieldAccess,
    ) -> Option<UnitAccess> {
        let owner = self.owner_of_base(idx, decls, &a.unit, &a.base);
        let kind = match a.kind {
            FieldAccessKind::Read => UnitAccessKind::FieldRead,
            FieldAccessKind::Write => UnitAccessKind::FieldWrite,
            FieldAccessKind::ReadWrite => UnitAccessKind::FieldReadWrite,
            FieldAccessKind::AssocConst => UnitAccessKind::AssocConst,
        };
        // `Enum::NAME` is a variant far more often than a constant: it is not a data access.
        if a.kind == FieldAccessKind::AssocConst
            && let AccessOwner::Type(t) = &owner
            && self.get(t).is_some_and(|r| r.kind == SymbolKind::Enum)
        {
            return None;
        }
        let own = self.is_own(idx, decls, own_of, &a.unit, &owner);
        Some(UnitAccess {
            unit: a.unit.clone(),
            kind,
            member: a.field.clone(),
            owner,
            own,
            line: a.line,
        })
    }

    /// True when `owner` is the type `unit`'s own impl is for.
    fn is_own(
        &self,
        idx: &Index,
        decls: &TypeDecls,
        own_of: &mut HashMap<Symref, Option<Symref>>,
        unit: &Symref,
        owner: &AccessOwner,
    ) -> bool {
        let AccessOwner::Type(t) = owner else {
            return false;
        };
        let mine = own_of.entry(unit.clone()).or_insert_with(|| {
            match self.owner_of_base(idx, decls, unit, &Receiver::SelfValue) {
                AccessOwner::Type(t) => Some(t),
                _ => None,
            }
        });
        mine.as_ref() == Some(t)
    }

    /// The declaring type of the value `base` stands for in `unit`.
    fn owner_of_base(
        &self,
        idx: &Index,
        decls: &TypeDecls,
        unit: &Symref,
        base: &Receiver,
    ) -> AccessOwner {
        let Some(ty) = self.receiver_ty(idx, unit, base) else {
            return AccessOwner::Unresolved;
        };
        if ty.bound.is_some() {
            return AccessOwner::Unresolved;
        }
        let (home, real) = self.type_home(idx, &ty);
        if idx.deref_types.contains(&real) {
            return AccessOwner::Unresolved;
        }
        let Some(cands) = decls.get(&(home, real)) else {
            // Proven only when it is a std type or an explicit import from another crate: an undeclared
            // bare name may be a generic parameter or a macro-made type.
            let outside = idx.is_std_type(&ty)
                || stdtypes::is_std_head(&ty.head)
                || idx.explicit_extern(&ty.file, &ty.head).is_some();
            return if outside {
                AccessOwner::External
            } else {
                AccessOwner::Unresolved
            };
        };
        let pick = |c: &[NodeIndex]| match c {
            [one] => Some(self.graph[*one].symref.clone()),
            _ => None,
        };
        let found = pick(cands).or_else(|| {
            let here: Vec<NodeIndex> = cands
                .iter()
                .copied()
                .filter(|&n| self.graph[n].symref.path() == ty.file)
                .collect();
            pick(&here)
        });
        found.map_or(AccessOwner::Unresolved, AccessOwner::Type)
    }
}
