//! The `fn` items of a model (comptime.md 2.4, slice CT6): the table of declared functions, shared by the static
//! checks and the evaluator.

// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC

use std::collections::BTreeMap;

use crate::ast::{FnDecl, Item};
use crate::model::LoadedRoot;
use crate::plan::PlanItem;

/// Every `fn` of `items`, descending into systems, as `(file, fn)`.
// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
pub(crate) fn collect<'a>(items: &'a [Item], file: usize, out: &mut Vec<(usize, &'a FnDecl)>) {
    for it in items {
        match it {
            Item::Fn(f) => out.push((file, f)),
            Item::Plan(p) => {
                if let PlanItem::System(s) = &**p {
                    collect(&s.items, file, out);
                }
            }
            _ => {}
        }
    }
}

/// The functions of the model by name; the first declaration of a name (files in path order) wins.
// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
pub(crate) fn fn_table(root: &LoadedRoot) -> BTreeMap<String, &FnDecl> {
    let mut found = Vec::new();
    for (fi, f) in root.files.iter().enumerate() {
        collect(&f.parsed.items, fi, &mut found);
    }
    let mut out = BTreeMap::new();
    for (_, f) in found {
        out.entry(f.name.text.clone()).or_insert(f);
    }
    out
}
