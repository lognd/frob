//! The `fn` items of a model (comptime.md 2.4, slice CT6): the table of declared functions, shared by the static
//! checks and the evaluator.

// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC

use std::collections::BTreeMap;

use crate::ast::{FailDecl, FnDecl, Item};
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

// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
/// Every `fail` rule of `items`, descending into systems, as `(file, system names, rule)`.
pub(crate) fn collect_fails<'a>(
    items: &'a [Item],
    file: usize,
    ctx: &mut Vec<String>,
    out: &mut Vec<(usize, Vec<String>, &'a FailDecl)>,
) {
    for it in items {
        match it {
            Item::Fail(f) => out.push((file, ctx.clone(), f)),
            Item::Plan(p) => {
                if let PlanItem::System(s) = &**p {
                    ctx.push(s.name.text.clone());
                    collect_fails(&s.items, file, ctx, out);
                    ctx.pop();
                }
            }
            _ => {}
        }
    }
}

// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
/// The anchor of a `fail` rule: `fail/` and a digest of its message, so it survives edits elsewhere in the file.
pub(crate) fn fail_anchor(f: &FailDecl) -> String {
    let digest = f
        .message_written()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("fail/{:08x}", digest & 0xffff_ffff)
}
