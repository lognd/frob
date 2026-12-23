//! FLOW017 `flow-double-drift` (language-v2.md L18, design-guarantees.md 10).
//!
//! A `double` stands in for a flow's far end. Reason `signature`: a public unit of the double
//! whose name matches a crossing callee of the flow but whose parameter or return types differ.
//! Reason `type-unresolved` (a required Unresolved, never clean): the double's `unit` selects no
//! readable file, or a compared signature names a type that cannot be read.
//!
//! Reason `shape`: the double's unit takes (`sends`) or returns (`returns`) a type that the double's
//! own file declares under the contract shape's name, and its members differ from the contract's
//! (a member the contract lacks, a required member missing). A shape that cannot be read is a
//! required Unresolved.
//!
//! Reason `no-counterpart` (a required Unresolved): the double's units are readable but none has the
//! name of a crossing callee, so nothing was compared.
//!
//! Reasons `error-invented` and `error-missing` (Python `raise`, TypeScript `throw new X` and Rust `Err(Kind)` or `Err(E::Kind(..))`; the signature facts carry the errors
//! a body raises directly and whether that set is closed). A set that is not known gives no
//! finding. Built-in exceptions are ignored on both sides because any operation may raise them.
//! `error-invented`: the fake raises a named error and the real callee's body is closed (no
//! `try` or `?`, no bare or computed `raise`, no macro, no call but a raised constructor) and never raises it.
//! `error-missing`: the fake declares errors (it raises at least one) and its body is closed, and
//! the real callee directly raises an error the fake does not. A fake that raises nothing is a
//! happy-path fake and is not read. The VMOD item that cites a variant is read by `double_outage` (VMOD021 `no-outage-case`).

// frob:ticket 01MACVB571YM1F9SA4MYJS39PD

use gob_rules::Severity;
use gob_symbols::{FnSignature, SigLang, SigType, Symref};
use grimble_model::ast::EntityKind;

use crate::crossing::CrossingTable;
use crate::eval::{Cx, Output};
use crate::model::{Entity, Model};
use crate::sig_index::SigIndex;
use crate::types::{Reason, Role};

/// The doubles that stand for a flow.
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
fn flow_doubles(model: &Model) -> impl Iterator<Item = &Entity> {
    model.entities.values().filter(|e| {
        e.kind == EntityKind::Double && e.double.as_ref().is_some_and(|d| d.flow.is_some())
    })
}

/// Why FLOW017 has no subject, or `None` when a `double` stands for a flow.
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
pub fn flow017_inapplicable(model: &Model) -> Option<&'static str> {
    flow_doubles(model)
        .next()
        .is_none()
        .then_some("no `double` stands for a flow")
}

/// Evaluate FLOW017.
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
pub(crate) fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    let doubles: Vec<&Entity> = flow_doubles(cx.model).collect();
    if doubles.is_empty() {
        return;
    }
    let idx = SigIndex::build(cx);
    let table = cx.crossing_table();
    for d in doubles {
        check_double(cx, &idx, table, d, out);
    }
}

/// The distinct crossing callees of a flow's ends; an import names no signature (a TypeScript
/// import edge ends at the file, not a unit).
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
pub(crate) fn flow_callees(table: &CrossingTable, flow: &Entity) -> Vec<Symref> {
    let Some((Some(a), Some(b))) = &flow.ends else {
        return Vec::new();
    };
    let set: std::collections::BTreeSet<String> = table
        .edges
        .iter()
        .filter(|e| e.from_owner == *a && e.to_owner == *b && !e.import)
        .map(|e| e.to.to_string())
        .collect();
    set.iter().filter_map(|s| s.parse().ok()).collect()
}

/// The public units the double's `unit` selectors cover, and why some cannot be read.
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
fn double_units(
    cx: &Cx<'_>,
    idx: &SigIndex,
    d: &Entity,
) -> (Vec<(String, FnSignature)>, Vec<String>) {
    let facts = d.double.as_ref();
    let sels = facts.map(|f| f.units.as_slice()).unwrap_or_default();
    let (mut units, mut problems) = (Vec::new(), Vec::new());
    for sel in sels {
        let paths: Vec<String> = gob_walk::select_files(sel, &cx.code.walk)
            .into_iter()
            .map(|m| m.path)
            .collect();
        if paths.is_empty() {
            problems.push("its `unit` selects no file".to_owned());
        }
        for path in paths {
            let Some(file) = SigLang::of_path(&path).and_then(|_| idx.file(&path)) else {
                problems.push(format!("`{path}` is not a readable language"));
                continue;
            };
            units.extend(
                file.fns
                    .iter()
                    .filter(|f| {
                        f.public && gob_walk::selects_unit_or_enclosing(sel, &path, &f.qual)
                    })
                    .map(|f| (path.clone(), f.clone())),
            );
        }
    }
    if sels.is_empty() {
        problems.push("it declares no `unit`".to_owned());
    }
    (units, problems)
}

/// FLOW017 for one double.
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
fn check_double(cx: &Cx<'_>, idx: &SigIndex, table: &CrossingTable, d: &Entity, out: &mut Output) {
    let Some(flow) = d
        .double
        .as_ref()
        .and_then(|f| f.flow.as_deref())
        .and_then(|a| cx.model.entities.get(a))
    else {
        return;
    };
    out.count("FLOW017", 1);
    let site = Some((d.file.as_str(), (d.span.start, d.span.end)));
    let (units, problems) = double_units(cx, idx, d);
    let units_problem = !problems.is_empty();
    for why in problems {
        out.unresolved_required(
            "FLOW017",
            Reason::UnresolvedArgument,
            &format!(
                "`{}`: type-unresolved, {why}, so drift from the real callee is not ruled out",
                d.anchor
            ),
            &format!("{}|type-unresolved|{why}", d.anchor),
            site,
        );
    }
    let mut compared = false;
    for to in flow_callees(table, flow) {
        let Some(real) = idx.fn_of(&to) else { continue };
        let Some((path, fake)) = units.iter().find(|u| u.1.qual.last() == real.qual.last()) else {
            continue;
        };
        compared = true;
        compare(d, &to, real, fake, out);
        shape(cx, idx, d, flow, (path, fake), out);
        errors(d, &to, real, fake, out);
    }
    if !compared && !units_problem {
        no_counterpart(d, site, out);
    }
}

/// Reason `no-counterpart`: the double's readable units pair with no crossing callee of the flow
/// (a dynamic fake such as a `MagicMock` factory, a renamed method, a flow with no resolved
/// crossing), so nothing was compared and a clean result would be a silent pass. Required Unresolved.
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
fn no_counterpart(d: &Entity, site: Option<(&str, (usize, usize))>, out: &mut Output) {
    out.unresolved_required(
        "FLOW017",
        Reason::UnresolvedArgument,
        &format!(
            "`{}`: no-counterpart, no public unit of the double has the name of a crossing callee of the flow, so its drift from the real end is not ruled out",
            d.anchor
        ),
        &format!("{}|no-counterpart", d.anchor),
        site,
    );
}

/// Exceptions any operation may raise, so naming one says nothing about the unit's contract.
const BUILTIN_ERRORS: &[&str] = &[
    "Exception",
    "Error",
    "RangeError",
    "SyntaxError",
    "ReferenceError",
    "EvalError",
    "URIError",
    "BaseException",
    "ArithmeticError",
    "AssertionError",
    "AttributeError",
    "ImportError",
    "IndexError",
    "KeyError",
    "LookupError",
    "NameError",
    "NotImplementedError",
    "OSError",
    "IOError",
    "OverflowError",
    "RuntimeError",
    "StopIteration",
    "TimeoutError",
    "TypeError",
    "UnicodeError",
    "ValueError",
    "ZeroDivisionError",
    "PermissionError",
    "FileNotFoundError",
    "ConnectionError",
    "MemoryError",
    "RecursionError",
];

/// The named, non built-in errors of a list.
// frob:ticket 01MADJJ4ZGCEYC1AKH1Y2VMK8F
fn custom_errors(l: &[String]) -> Vec<&str> {
    l.iter()
        .map(String::as_str)
        .filter(|e| !BUILTIN_ERRORS.contains(e))
        .collect()
}

/// Reasons `error-invented` and `error-missing`: the errors a fake raises against the real callee's.
// frob:ticket 01MADJJ4ZGCEYC1AKH1Y2VMK8F
fn errors(d: &Entity, to: &Symref, real: &FnSignature, fake: &FnSignature, out: &mut Output) {
    let site = Some((d.file.as_str(), (d.span.start, d.span.end)));
    let name = fake.qual.join("::");
    let (rs, fs) = (custom_errors(&real.raises), custom_errors(&fake.raises));
    if real.raises_closed {
        let invented: Vec<&str> = fs.iter().copied().filter(|e| !rs.contains(e)).collect();
        if !invented.is_empty() {
            out.fire(
                "FLOW017",
                Severity::Error,
                format!("error-invented: the double `{}` raises [{}] in `{name}`, which its real callee `{to}` never raises. Raise only the errors the real unit can raise", d.anchor, invented.join(", ")),
                &format!("{}|error-invented|{name}", d.anchor),
                site,
            );
        }
    }
    if !fs.is_empty() && fake.raises_closed {
        let missing: Vec<&str> = rs.iter().copied().filter(|e| !fs.contains(e)).collect();
        if !missing.is_empty() {
            out.fire(
                "FLOW017",
                Severity::Error,
                format!("error-missing: the double `{}` declares errors in `{name}` but not [{}], which its real callee `{to}` raises. Let the fake raise every error the real unit can", d.anchor, missing.join(", ")),
                &format!("{}|error-missing|{name}", d.anchor),
                site,
            );
        }
    }
}

/// Compare one fake unit to the real callee it stands for.
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
fn compare(d: &Entity, to: &Symref, real: &FnSignature, fake: &FnSignature, out: &mut Output) {
    let site = Some((d.file.as_str(), (d.span.start, d.span.end)));
    let name = fake.qual.join("::");
    let anchor = format!("{}|signature|{name}", d.anchor);
    let opaque = |l: &[SigType]| l.iter().any(|t| matches!(t, SigType::Opaque(_)));
    if [&real.params, &real.ret, &fake.params, &fake.ret]
        .into_iter()
        .any(|l| opaque(l))
    {
        out.unresolved_required(
            "FLOW017",
            Reason::UnresolvedArgument,
            &format!("`{}`: a type in `{name}` or its real callee `{to}` does not resolve (type-unresolved), so signature drift is not ruled out", d.anchor),
            &anchor,
            site,
        );
    } else if real.params != fake.params || real.ret != fake.ret {
        out.fire(
            "FLOW017",
            Severity::Error,
            format!("signature: the double `{}` declares `{name}` with different parameter or return types than its real callee `{to}`. Make the fake match the real unit", d.anchor),
            &anchor,
            site,
        );
    }
}

/// The `(path, type)` a contract's `shape "path::Type"` names.
// frob:ticket 01MADAV7QCM2WDWPMCRDJ2Z4KK
fn shape_ref(cx: &Cx<'_>, contract: &str) -> Option<(String, String)> {
    let text = cx
        .model
        .entities
        .get(contract)?
        .clauses_of(Role::Shape)
        .find_map(|c| c.selector_text.as_deref())?;
    let (path, ty) = text.trim_matches('"').split_once("::")?;
    Some((path.to_owned(), ty.rsplit("::").next()?.to_owned()))
}

/// Reason `shape`: a type the fake declares under the contract's name has other members.
// frob:ticket 01MADAV7QCM2WDWPMCRDJ2Z4KK
fn shape(
    cx: &Cx<'_>,
    idx: &SigIndex,
    d: &Entity,
    flow: &Entity,
    (path, fake): (&str, &FnSignature),
    out: &mut Output,
) {
    let site = Some((d.file.as_str(), (d.span.start, d.span.end)));
    for dir in &flow.directions {
        let Some((cpath, ty)) = dir
            .contract_anchor
            .as_deref()
            .and_then(|c| shape_ref(cx, c))
        else {
            continue;
        };
        let at = if dir.word == "sends" {
            &fake.params
        } else {
            &fake.ret
        };
        if !at.contains(&SigType::Named(ty.clone())) {
            continue;
        }
        let local = idx
            .file(path)
            .and_then(|f| f.types.iter().find(|t| t.name == ty));
        let Some(local) = local else { continue };
        if path == cpath {
            continue;
        }
        let anchor = format!("{}|shape|{}|{ty}", d.anchor, dir.word);
        let contract = idx
            .file(&cpath)
            .and_then(|f| f.types.iter().find(|t| t.name == ty));
        let (Some(cm), Some(fm)) = (
            contract.and_then(|t| t.members.as_ref()),
            local.members.as_ref(),
        ) else {
            out.unresolved_required(
                "FLOW017",
                Reason::UnresolvedArgument,
                &format!("`{}`: the members of `{ty}` in the fake or in its contract shape cannot be read (type-unresolved), so shape drift is not ruled out", d.anchor),
                &anchor,
                site,
            );
            continue;
        };
        let invented: Vec<&str> = fm
            .iter()
            .filter(|m| !cm.iter().any(|c| c.name == m.name))
            .map(|m| m.name.as_str())
            .collect();
        let missing: Vec<&str> = cm
            .iter()
            .filter(|c| c.required && !fm.iter().any(|m| m.name == c.name))
            .map(|c| c.name.as_str())
            .collect();
        if invented.is_empty() && missing.is_empty() {
            continue;
        }
        out.fire(
            "FLOW017",
            Severity::Error,
            format!("shape: the double `{}` {} a `{ty}` whose members differ from the contract shape (the contract lacks: [{}]; required but missing: [{}]). Make the fake's `{ty}` match the contract, or use the contract's type", d.anchor, dir.word, invented.join(", "), missing.join(", ")),
            &anchor,
            site,
        );
    }
}
