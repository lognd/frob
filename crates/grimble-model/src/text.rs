//! Canonical spellings shared by the formatter, the U adapter and the rules (grmb-spec 9.3).

// frob:ticket 01M3Z713VGKF4Z0JJ3263XJMC3

use std::fmt::Write as _;

use gob_walk::Selector;
use gob_walk::selector::{Expr, Node};

use crate::ast::{
    Atom, ClaimWhat, Clause, ClauseKind, Evidence, Exception, KeyVal, Quantity, RefPath, Sel,
    StandsFor, Value,
};

/// A string literal with minimal escapes.
pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => {
                write!(out, "\\u{{{:x}}}", u32::from(c)).ok();
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The glued literal (`30s`, `100[req/s]`); a missing unit prints the bare number.
// frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
pub fn quantity_text(q: &Quantity) -> String {
    if q.unit.is_empty() {
        q.number.clone()
    } else {
        crate::unit_expr::glue(&q.number, &q.unit)
    }
}

/// The canonical spelling of a value.
pub fn value_text(v: &Value) -> String {
    match v {
        Value::Str(s) => quote(s),
        Value::Number(n) | Value::Date(n) | Value::Ident(n) => n.clone(),
        Value::Quantity(q) => quantity_text(q),
        Value::List(items) => {
            let parts: Vec<String> = items.iter().map(value_text).collect();
            format!("[{}]", parts.join(", "))
        }
    }
}

/// The U literal kind of a scalar value.
pub fn value_kind(v: &Value) -> &'static str {
    match v {
        Value::Str(_) => "string",
        Value::Number(_) => "number",
        Value::Quantity(_) => "quantity",
        Value::Date(_) => "date",
        Value::Ident(_) => "ident",
        Value::List(_) => "list",
    }
}

fn flatten(node: &Node, and: bool, out: &mut Vec<Node>) {
    match (&node.expr, and) {
        (Expr::And(ops), true) | (Expr::Or(ops), false) => {
            for o in ops {
                flatten(o, and, out);
            }
        }
        _ => out.push(canon_node(node)),
    }
}

fn node_text(n: &Node) -> String {
    Selector::new(n.clone()).to_string()
}

/// Flattens nested `&` and `|` and sorts operands by printed form (grmb-spec 9.3 item 3).
pub fn canon_node(node: &Node) -> Node {
    let expr = match &node.expr {
        Expr::And(_) | Expr::Or(_) => {
            let and = matches!(node.expr, Expr::And(_));
            let mut ops = Vec::new();
            flatten(node, and, &mut ops);
            ops.sort_by_key(node_text);
            if and { Expr::And(ops) } else { Expr::Or(ops) }
        }
        Expr::Not(inner) => Expr::Not(Box::new(canon_node(inner))),
        Expr::Kind(ks) => {
            let mut ks = ks.clone();
            ks.sort();
            ks.dedup();
            Expr::Kind(ks)
        }
        other => other.clone(),
    };
    Node {
        expr,
        span: node.span,
    }
}

/// The canonical selector text; unparsable text is kept as written.
pub fn selector_text(sel: &Sel) -> String {
    match &sel.parsed {
        Ok(s) => node_text(&canon_node(s.root())),
        Err(_) => sel.text.trim().to_owned(),
    }
}

/// An atom as written.
pub fn atom_text(a: &Atom) -> String {
    a.written()
}

fn key_vals_text(kvs: &[KeyVal]) -> String {
    kvs.iter()
        .map(|kv| format!("{}={}", kv.key.written(), value_text(&kv.value.value)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The canonical level name (aliases replaced, grmb-spec 4.5).
pub fn canonical_level(level: &str) -> &str {
    match level {
        "acceptance" => "customer_test",
        "unit" => "component_unit_test",
        other => other,
    }
}

/// The canonical text of an exception without the trailing `;`.
pub fn exception_text(e: &Exception) -> String {
    let mut out = format!("{} {}", e.kind.keyword(), e.rule.text);
    if let Some(on) = e.on_written() {
        write!(out, " on {on}").ok();
    }
    let scope = |k: &str| e.attrs.iter().find(|kv| kv.key.text == k);
    if let Some(kv) = scope("part") {
        write!(out, " for {}", value_text(&kv.value.value)).ok();
    } else if let Some(kv) = scope("atom") {
        match &kv.value.value {
            Value::Str(a) if is_bare_atom(a) => write!(out, " for {a}").ok(),
            other => write!(out, " for {}", value_text(other)).ok(),
        };
    }
    if let Some(kv) = scope("at") {
        write!(out, " at {}", value_text(&kv.value.value)).ok();
    }
    let rest: Vec<KeyVal> = e
        .attrs
        .iter()
        .filter(|kv| !matches!(kv.key.text.as_str(), "atom" | "at" | "part"))
        .cloned()
        .collect();
    if !rest.is_empty() {
        write!(out, " {}", key_vals_text(&rest)).ok();
    }
    out
}

/// True when an `accept ... for` atom prints without quotes: a written atom or the `*` wildcard.
fn is_bare_atom(a: &str) -> bool {
    a == "*"
        || (!a.is_empty()
            && a.split('.').all(|seg| {
                seg.chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                    && seg.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            }))
}

/// The clause keyword used for anchors and ordering.
// frob:ticket 01M9XFK6WXJPFRWZAFFQFSQZ9J
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
pub fn clause_key(k: &ClauseKind) -> &'static str {
    match k {
        ClauseKind::Alias(_) => "alias",
        ClauseKind::RenamedFrom(_) => "renamed_from",
        ClauseKind::Attr { .. } => "attr",
        ClauseKind::Implements(_) => "implements",
        ClauseKind::Exception(e) => e.kind.keyword(),
        ClauseKind::Kind(_) => "kind",
        ClauseKind::Clearance(_) => "clearance",
        ClauseKind::Owns(_) => "owns",
        ClauseKind::Surface(_) => "surface",
        ClauseKind::Config(_) => "config",
        ClauseKind::Unit(_) => "unit",
        ClauseKind::LinkFrom(_) => "from",
        ClauseKind::LinkTo(_) => "to",
        ClauseKind::LinkKey(_) | ClauseKind::NodeKey(_) => "key",
        ClauseKind::StandsFor(_) => "stands_for",
        ClauseKind::ShipsWith(_) => "ships",
        ClauseKind::Only(..) => "only",
        ClauseKind::May(_) => "may",
        ClauseKind::Callback(_) => "callback",
        ClauseKind::Forbid(_) => "forbid",
        ClauseKind::Use(_) => "use",
        ClauseKind::Provides(_) => "provides",
        ClauseKind::Excuse(_) => "exempt",
        ClauseKind::Sends(_) => "sends",
        ClauseKind::Returns(_) => "returns",
        ClauseKind::Quantity(k, _) => k.keyword(),
        ClauseKind::Retention { backup: false, .. } => "retention",
        ClauseKind::Retention { backup: true, .. } => "retention(backup)",
        ClauseKind::Shape(_) => "shape",
        ClauseKind::Versioning(_) => "versioning",
        ClauseKind::What(ClaimWhat::Noflow(..)) => "noflow",
        ClauseKind::What(ClaimWhat::Reach(..)) => "reach",
        // frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
        ClauseKind::What(
            ClaimWhat::Depends(..)
            | ClaimWhat::DependsVia(..)
            | ClaimWhat::Where { .. }
            | ClaimWhat::Family {
                end: crate::ast::FamilyEnd::Depends(_),
                ..
            },
        ) => "depends",
        ClauseKind::What(ClaimWhat::Survives { .. }) => "survives",
        ClauseKind::What(ClaimWhat::Family { .. } | ClaimWhat::Never { .. }) => "never",
        ClauseKind::What(ClaimWhat::Assumed { .. }) => "assumed statement",
        ClauseKind::What(ClaimWhat::Bound { .. }) => "bound",
        ClauseKind::Assumed(_) => "assumed",
        ClauseKind::Evidence(_) => "evidence",
        ClauseKind::Ref(_) => "ref",
        ClauseKind::Link(l) => l.kind.keyword(),
        ClauseKind::Version(_) => "version",
        ClauseKind::Digest(_) => "digest",
        ClauseKind::Critical => "critical",
        ClauseKind::Unbuilt(u) => u.word,
        ClauseKind::Hole(_) => "hole",
    }
}

/// The clause keyword as the author wrote it (`verified_by` rather than the internal `evidence`).
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
pub fn clause_written_key(k: &ClauseKind) -> &'static str {
    match k {
        ClauseKind::Evidence(Evidence::VerifiedBy(_) | Evidence::Outage(_)) => "verified_by",
        ClauseKind::Forbid(_) => "never uses",
        ClauseKind::Provides(_) => "offers",
        ClauseKind::Retention { backup: false, .. } => "offers retention",
        ClauseKind::Retention { backup: true, .. } => "offers retention(backup)",
        ClauseKind::ShipsWith(_) => "ships with",
        other => clause_key(other),
    }
}

/// The canonical order rank of a clause (grmb-spec 9.3 item 3, extended to every clause).
// frob:ticket 01M9XFK6WXJPFRWZAFFQFSQZ9J
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
pub fn clause_rank(k: &ClauseKind) -> u8 {
    match k {
        ClauseKind::Kind(_) => 0,
        ClauseKind::Clearance(_) | ClauseKind::Implements(_) => 1,
        ClauseKind::Owns(_) => 2,
        ClauseKind::May(_)
        | ClauseKind::Callback(_)
        | ClauseKind::Forbid(_)
        | ClauseKind::Provides(_)
        | ClauseKind::Use(_) => 3,
        ClauseKind::Excuse(_)
        | ClauseKind::Unit(_)
        | ClauseKind::LinkFrom(_)
        | ClauseKind::LinkTo(_) => 4,
        ClauseKind::Surface(_)
        | ClauseKind::Config(_)
        | ClauseKind::Only(..)
        | ClauseKind::ShipsWith(_)
        | ClauseKind::StandsFor(_)
        | ClauseKind::LinkKey(_)
        | ClauseKind::NodeKey(_) => 5,
        ClauseKind::Sends(_) => 6,
        ClauseKind::Returns(_) => 7,
        ClauseKind::Quantity(..) | ClauseKind::Retention { .. } => 10,
        ClauseKind::Shape(_) => 15,
        ClauseKind::Versioning(_) => 16,
        ClauseKind::What(_) => 17,
        ClauseKind::Assumed(_) => 19,
        ClauseKind::Evidence(Evidence::Tests(_) | Evidence::Ref(_)) => 20,
        ClauseKind::Ref(_) => 22,
        ClauseKind::Evidence(Evidence::VerifiedBy(_) | Evidence::Outage(_)) => 23,
        ClauseKind::Version(_) => 24,
        ClauseKind::Digest(_) => 25,
        ClauseKind::Critical => 21,
        ClauseKind::Link(_) => 26,
        ClauseKind::Attr { .. } => 27,
        ClauseKind::Exception(_) => 28,
        ClauseKind::Alias(_) => 29,
        ClauseKind::RenamedFrom(_) => 30,
        ClauseKind::Unbuilt(_) => 18,
        ClauseKind::Hole(_) => 31,
    }
}

/// The canonical text of a `provides ATOM[(ARGS)] via SEL [attrs]` clause body.
/// The canonical text of a `forbid` clause body.
// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
fn flow_label_text(key: &str, l: &crate::ast::FlowLabel) -> String {
    match &l.contract {
        Some(c) => format!("{key} {} contract {}", l.label.written(), c.written()),
        None => format!("{key} {}", l.label.written()),
    }
}

fn forbid_text(f: &crate::ast::Forbid) -> String {
    use crate::ast::ForbidExcept;
    let mut out = format!("never uses {}", f.atom.written());
    match &f.except {
        Some(ForbidExcept::Via(s)) => {
            write!(out, " except via {}", selector_text(s)).ok();
        }
        Some(ForbidExcept::Atom { atom, args }) => {
            write!(out, " except {}", atom.written()).ok();
            if !args.is_empty() {
                let args: Vec<String> = args
                    .iter()
                    .map(|a| match &a.name {
                        Some(n) => crate::lex::slot_text(&n.text, &quote(&a.value.value)),
                        None => quote(&a.value.value),
                    })
                    .collect();
                write!(out, "({})", args.join(", ")).ok();
            }
        }
        None => {}
    }
    if let Some(at) = &f.at {
        write!(out, " at {}", selector_text(at)).ok();
    }
    let attrs = key_vals_text(&f.attrs);
    if !attrs.is_empty() {
        write!(out, " {attrs}").ok();
    }
    out
}

/// The parenthesised grant arguments as written: named slots `NAME="v"` when the grant wrote
/// them, else the positional strings; empty when there are none.
// frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
fn grant_args_text(
    args: &[crate::ast::Spanned<String>],
    slots: &[crate::ast::GrantSlot],
) -> String {
    use crate::args::SlotArg;
    let parts: Vec<String> = if slots.is_empty() {
        args.iter().map(|a| quote(&a.value)).collect()
    } else {
        slots
            .iter()
            .map(|s| {
                let v = match &s.value {
                    SlotArg::Str(t) => quote(t),
                    SlotArg::Port(p) => p.to_string(),
                };
                crate::lex::slot_text(&s.name.written(), &v)
            })
            .collect()
    };
    if parts.is_empty() {
        String::new()
    } else {
        format!("({})", parts.join(", "))
    }
}

/// One `(slot=V, ...)` part of an `only` clause as written.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
pub fn slot_group_text(group: &[crate::ast::GrantSlot]) -> String {
    grant_args_text(&[], group)
}

fn provides_text(p: &crate::ast::Provides) -> String {
    let mut out = format!("offers {}", p.atom.written());
    out.push_str(&grant_args_text(&p.args, &p.slots));
    write!(out, " via {}", selector_text(&p.via)).ok();
    let attrs = key_vals_text(&p.attrs);
    if !attrs.is_empty() {
        write!(out, " {attrs}").ok();
    }
    out
}

/// The `: I` a bound claim variable is written with, or nothing for the unbound form.
fn bound_text(iface: Option<&crate::ast::Ident>) -> String {
    iface.map_or_else(String::new, |i| format!(": {}", i.text))
}

/// The canonical one-line text of a clause body (no `;`, no wrapping).
// frob:ticket 01M9XFK6WXJPFRWZAFFQFSQZ9J
#[allow(clippy::too_many_lines)] // one arm per clause kind; splitting hurts readability
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
pub fn clause_text(k: &ClauseKind) -> String {
    match k {
        ClauseKind::Alias(i) => format!("alias {}", i.written()),
        ClauseKind::RenamedFrom(i) => format!("renamed_from {}", i.written()),
        ClauseKind::Attr { key, value } => match value {
            Some(v) => format!("attr {} = {}", key.written(), value_text(&v.value)),
            None => format!("attr {}", key.written()),
        },
        ClauseKind::Exception(e) => exception_text(e),
        ClauseKind::Kind(i) => format!("kind {}", i.written()),
        ClauseKind::Implements(i) => format!("implements {}", i.written()),
        ClauseKind::Clearance(i) => format!("clearance {}", i.written()),
        ClauseKind::Owns(s) => format!("owns {}", selector_text(s)),
        ClauseKind::Surface(s) => format!("surface {}", selector_text(s)),
        ClauseKind::Config(s) => format!("config {}", selector_text(s)),
        ClauseKind::Unit(s) => format!("unit {}", selector_text(s)),
        ClauseKind::LinkFrom(s) => format!("from {}", selector_text(s)),
        ClauseKind::LinkTo(s) => format!("to {}", selector_text(s)),
        ClauseKind::LinkKey(k) | ClauseKind::NodeKey(k) => format!("key {}", quote(&k.value)),
        ClauseKind::StandsFor(StandsFor::Unit(s)) => format!("stands_for {}", selector_text(s)),
        ClauseKind::StandsFor(StandsFor::Flow(r)) => format!("stands_for {}", r.written()),
        ClauseKind::Only(v, groups) => format!(
            "only {}",
            v.iter()
                .map(selector_text)
                .chain(groups.iter().map(|g| slot_group_text(g)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        ClauseKind::May(m) => {
            let mut out = format!("may {}", m.atom.written());
            out.push_str(&grant_args_text(&m.args, &m.slots));
            if let Some(at) = &m.at {
                write!(out, " at {}", selector_text(at)).ok();
            }
            let attrs = key_vals_text(&m.attrs);
            if !attrs.is_empty() {
                write!(out, " {attrs}").ok();
            }
            out
        }
        ClauseKind::Callback(cb) => {
            let atoms = if cb.atoms.is_empty() {
                "none".to_owned()
            } else {
                cb.atoms
                    .iter()
                    .map(atom_text)
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let mut out = format!(
                "callback {} bound {atoms} at {}",
                cb.param.written(),
                selector_text(&cb.at)
            );
            let attrs = key_vals_text(&cb.attrs);
            if !attrs.is_empty() {
                write!(out, " {attrs}").ok();
            }
            out
        }
        ClauseKind::Forbid(f) => forbid_text(f),
        ClauseKind::Use(i) => format!("use {}", i.written()),
        ClauseKind::ShipsWith(v) => format!(
            "ships with {}",
            v.iter()
                .map(RefPath::written)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        ClauseKind::Provides(p) => provides_text(p),
        ClauseKind::Excuse(e) => {
            let mut out = format!("exempt {}", e.atom.written());
            if let Some(sel) = &e.selector {
                write!(out, " at {}", selector_text(sel)).ok();
            }
            let attrs = key_vals_text(&e.attrs);
            if !attrs.is_empty() {
                write!(out, " {attrs}").ok();
            }
            out
        }
        ClauseKind::Sends(l) => flow_label_text("sends", l),
        ClauseKind::Returns(l) => flow_label_text("returns", l),
        ClauseKind::Quantity(key, q) => format!("{} {}", key.keyword(), quantity_text(q)),
        ClauseKind::Retention { backup, quantity } => format!(
            "offers retention{} = {}",
            if *backup { "(backup)" } else { "" },
            quantity_text(quantity)
        ),
        ClauseKind::Shape(s) => format!("shape {}", selector_text(s)),
        ClauseKind::Versioning(v) => {
            let kvs: Vec<String> = v
                .attrs
                .iter()
                .map(|kv| format!("{}={}", kv.key.written(), value_text(&kv.value.value)))
                .collect();
            format!("versioning({})", kvs.join(", "))
        }
        ClauseKind::Unbuilt(u) => u.text.clone(),
        ClauseKind::What(ClaimWhat::Noflow(a, b)) => {
            format!("never {} flows to {}", a.written(), b.written())
        }
        ClauseKind::What(ClaimWhat::Reach(a, b)) => {
            format!("{} flows to {}", a.written(), b.written())
        }
        ClauseKind::What(ClaimWhat::Depends(a, b)) => {
            format!("never {} depends on {}", a.written(), b.written())
        }
        // frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
        ClauseKind::What(ClaimWhat::Where {
            depends,
            subject,
            object,
            key,
            cmp,
            lhs,
            rhs,
            subject_iface,
            object_iface,
            expr,
        }) => {
            let head = format!(
                "never {}{} {} {}{}",
                subject.text,
                bound_text(subject_iface.as_ref()),
                if *depends { "depends on" } else { "flows to" },
                object.text,
                bound_text(object_iface.as_ref()),
            );
            match expr {
                Some(e) => format!("{head} where {}", e.written()),
                None => format!(
                    "{head} where attr {} of {} {} attr {} of {}",
                    key.text,
                    lhs.text,
                    cmp.text(),
                    key.text,
                    rhs.text
                ),
            }
        }
        // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
        ClauseKind::What(ClaimWhat::Family {
            var,
            iface,
            end,
            expr,
        }) => {
            let end = match end {
                crate::ast::FamilyEnd::Uses(a) => format!("uses {}", atom_text(a)),
                crate::ast::FamilyEnd::Depends(r) => format!("depends on {}", r.written()),
            };
            let cond = expr
                .as_ref()
                .map_or_else(String::new, |e| format!(" where {}", e.written()));
            format!("never {}: {} {end}{cond}", var.text, iface.text)
        }
        ClauseKind::What(ClaimWhat::DependsVia(a, b, via)) => format!(
            "{} depends on {} only via {}",
            a.written(),
            b.written(),
            via.iter()
                .map(crate::ast::RefPath::written)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        ClauseKind::What(ClaimWhat::Survives {
            subject,
            all_but,
            units,
        }) => format!(
            "{} survives {}{}",
            subject.written(),
            if *all_but { "all but " } else { "" },
            units
                .iter()
                .map(crate::ast::RefPath::written)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        ClauseKind::What(ClaimWhat::Never {
            subject,
            atom,
            args,
            slots,
            except_via,
        }) => {
            let args = grant_args_text(args, slots);
            let via = except_via
                .as_ref()
                .map_or_else(String::new, |s| format!(" except via {}", selector_text(s)));
            format!(
                "never {} uses {}{args}{via}",
                subject.written(),
                atom_text(atom)
            )
        }
        ClauseKind::What(ClaimWhat::Assumed {
            name,
            statement,
            on,
            attrs,
        }) => {
            let on = on
                .as_ref()
                .map_or_else(String::new, |n| format!(" on {}", n.written()));
            let name = name
                .as_ref()
                .map_or_else(String::new, |n| format!("{} ", n.written()));
            format!(
                "assumed {name}{}{on} {}",
                quote(&statement.value),
                key_vals_text(attrs)
            )
        }
        ClauseKind::What(ClaimWhat::Bound {
            metric,
            target,
            limit,
        }) => format!(
            "bound {} {} <= {}",
            metric.written(),
            target.written(),
            quantity_text(limit)
        ),
        ClauseKind::Assumed(kvs) => format!("assumed {}", key_vals_text(kvs)),
        ClauseKind::Evidence(Evidence::Tests(s)) => format!("evidence tests {}", selector_text(s)),
        ClauseKind::Evidence(Evidence::VerifiedBy(s)) => {
            format!("verified_by {}", selector_text(s))
        }
        ClauseKind::Evidence(Evidence::Outage(s)) => {
            format!("verified_by {} for outage", selector_text(s))
        }
        ClauseKind::Evidence(Evidence::Ref(s)) => format!("evidence ref {}", quote(&s.value)),
        ClauseKind::Ref(s) => format!("ref {}", quote(&s.value)),
        ClauseKind::Link(l) => match &l.because {
            Some(b) => format!(
                "{} {} because={}",
                l.kind.keyword(),
                l.target.written(),
                quote(&b.value)
            ),
            None => format!("{} {}", l.kind.keyword(), l.target.written()),
        },
        ClauseKind::Version(s) => format!("version {}", quote(&s.value)),
        ClauseKind::Digest(s) => format!("digest {}", quote(&s.value)),
        ClauseKind::Critical => "critical".to_owned(),
        ClauseKind::Hole(m) => format!("/* hole: {m} */"),
    }
}

/// Sorting key of a clause: rank, link kind / attr key, then canonical text.
pub fn clause_sort_key(c: &Clause) -> (u8, String) {
    (clause_rank(&c.kind), clause_text(&c.kind))
}
