//! Decide `bound METRIC TARGET <= Q` from declared quantities (language-v2.md 3.1, units design).
//!
//! A flow target is decided on the one quantity the flow declares (`age|rate|size Q;` or
//! `attr METRIC = Q;`). A scenario target is decided on the sum of the `attr METRIC = Q;` of the
//! steps along its worst path, for the metrics that add up along a path (`latency`). Every
//! quantity is resolved to exact base units; a sum or comparison across dimensions, or that does
//! not fit exact arithmetic, is Unresolved, never guessed. A declared lower bound already over
//! the limit is Refuted even when other steps declare nothing.

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A

use std::cmp::Ordering;

use crate::ast::{ClauseKind, Quantity, RefPath, Value};
use crate::claim::Verdict;
use crate::plan_check::{PathNode, ScenarioPaths};
use crate::text::quantity_text;
use crate::units::{Exact, Metric, Rational, UnitTable};

/// The metrics whose quantities add up along a scenario path.
const ADDITIVE: [&str; 1] = ["latency"];

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// The `attr` key a step or flow declares `metric` under: `latency` is a reserved word, so it is `delay`.
fn declared_key(metric: &Metric) -> &str {
    if metric.name == "latency" {
        "delay"
    } else {
        &metric.name
    }
}

/// What a sum over a path tree found.
struct Sum {
    /// The sum of every declared quantity on the worst path, in base units.
    total: Exact,
    /// The steps on a path that declare no quantity, or other reasons a path is not covered.
    gaps: Vec<String>,
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// One declared quantity or the `Unresolved` reason it cannot be used.
fn to_exact(q: &Quantity, table: &UnitTable) -> Result<Exact, String> {
    q.to_base(table)
        .map_err(|e| format!("`{}`: {e}", quantity_text(q)))
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
fn zero(metric: &Metric) -> Exact {
    Exact {
        value: Rational::ZERO,
        dim: metric.dim.clone(),
    }
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// The smallest number of fraction digits (at most 9) that writes `num/den` exactly, with the
/// scaled integer, else None.
fn exact_digits(num: i128, den: i128) -> Option<(u32, i128)> {
    (0..=9u32).find_map(|digits| {
        let pow = 10i128.checked_pow(digits)?;
        let scaled = num.checked_mul(pow)?;
        (scaled % den == 0).then_some((digits, scaled / den))
    })
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Write the scaled integer `value` with `digits` fraction digits.
fn decimal_text(value: i128, digits: u32) -> String {
    if digits == 0 {
        return value.to_string();
    }
    let padded = format!("{:0>width$}", value.abs(), width = digits as usize + 1);
    let (whole, frac) = padded.split_at(padded.len() - digits as usize);
    let sign = if value < 0 { "-" } else { "" };
    format!("{sign}{whole}.{frac}")
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// `v` expressed in `unit` (its base value when the unit does not resolve).
fn in_unit(v: &Exact, unit: &str, table: &UnitTable) -> Rational {
    table
        .resolve(unit)
        .ok()
        .and_then(|r| v.value.checked_div(r.scale))
        .unwrap_or(v.value)
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Render `v` base units of `metric` as a decimal in the metric's example unit, else `n/d`.
fn show(v: &Exact, metric: &Metric, table: &UnitTable) -> String {
    let unit = metric.example.as_str();
    let scaled = in_unit(v, unit, table);
    match exact_digits(scaled.num(), scaled.den()) {
        Some((digits, value)) => crate::unit_expr::glue(&decimal_text(value, digits), unit),
        None => format!("{}/{} {unit}", scaled.num(), scaled.den()),
    }
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// The first declared `key` quantity of a step.
fn step_value(declared: &[(String, Quantity)], key: &str) -> Option<Quantity> {
    declared
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, q)| q.clone())
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
fn add(sum: &mut Sum, x: &Exact) -> Result<(), String> {
    sum.total = sum
        .total
        .checked_add(x)
        .ok_or_else(|| "a sum of declared quantities does not fit exact arithmetic".to_owned())?;
    Ok(())
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Sum a step: its declared quantity, or a gap naming it.
fn sum_step(
    (what, name): (&str, &str),
    declared: &[(String, Quantity)],
    (metric, table): (&Metric, &UnitTable),
) -> Result<Sum, String> {
    let mut sum = Sum {
        total: zero(metric),
        gaps: Vec::new(),
    };
    match step_value(declared, declared_key(metric)) {
        Some(q) => add(&mut sum, &to_exact(&q, table)?)?,
        None => sum.gaps.push(format!(
            "{what} `{name}` declares no `attr {} = ...;`",
            declared_key(metric)
        )),
    }
    Ok(sum)
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Sum a sequence: totals add, gaps join.
fn sum_seq(items: &[PathNode], cx: &Walk<'_>) -> Result<Sum, String> {
    let mut sum = Sum {
        total: zero(cx.metric),
        gaps: Vec::new(),
    };
    for n in items {
        let s = walk(n, cx)?;
        add(&mut sum, &s.total)?;
        sum.gaps.extend(s.gaps);
    }
    Ok(sum)
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Sum alternatives: the worst total counts, gaps from every alternative join.
fn sum_alt(items: &[PathNode], cx: &Walk<'_>) -> Result<Sum, String> {
    let mut best = Sum {
        total: zero(cx.metric),
        gaps: Vec::new(),
    };
    for n in items {
        let s = walk(n, cx)?;
        if s.total.compare(&best.total) == Some(Ordering::Greater) {
            best.total = s.total;
        }
        best.gaps.extend(s.gaps);
    }
    Ok(best)
}

/// The fixed inputs of one walk.
struct Walk<'a> {
    metric: &'a Metric,
    table: &'a UnitTable,
    paths: &'a ScenarioPaths,
    stack: std::cell::RefCell<Vec<String>>,
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
fn walk(n: &PathNode, cx: &Walk<'_>) -> Result<Sum, String> {
    match n {
        PathNode::Step { name, declared } => {
            sum_step(("step", name), declared, (cx.metric, cx.table))
        }
        PathNode::Hop { name, declared } => {
            sum_step(("flow", name), declared, (cx.metric, cx.table))
        }
        PathNode::Seq(items) => sum_seq(items, cx),
        PathNode::Alt(items) => sum_alt(items, cx),
        PathNode::Gap(why) => Ok(Sum {
            total: zero(cx.metric),
            gaps: vec![why.clone()],
        }),
        PathNode::Include(key) => walk_include(key, cx),
    }
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
fn walk_include(key: &str, cx: &Walk<'_>) -> Result<Sum, String> {
    if cx.stack.borrow().iter().any(|k| k == key) {
        return Err(format!("`include {key}` closes a cycle"));
    }
    let Some(node) = cx.paths.get(key) else {
        return Err(format!("`include {key}` resolves to no scenario"));
    };
    cx.stack.borrow_mut().push(key.to_owned());
    let r = walk(node, cx);
    cx.stack.borrow_mut().pop();
    r
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// The quantity a flow declares for `metric`: its `age|rate|size Q;` clause or `attr METRIC = Q;`.
pub fn flow_declared(entity: &crate::ast::Entity, metric: &Metric) -> Option<Quantity> {
    let metric = declared_key(metric);
    entity.clauses.iter().find_map(|c| match &c.kind {
        ClauseKind::Quantity(k, q) if k.keyword() == metric => Some(q.clone()),
        ClauseKind::Attr {
            key,
            value: Some(v),
        } if key.text == metric => match &v.value {
            Value::Quantity(q) => Some(q.clone()),
            _ => None,
        },
        _ => None,
    })
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
fn unresolved(text: String) -> Verdict {
    Verdict::Unresolved(text)
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// The limit of a claim in base units, if it has the metric's dimension.
fn limit_of(
    limit: &Quantity,
    metric: &Metric,
    subject: &str,
    table: &UnitTable,
) -> Result<Exact, Verdict> {
    let ex = to_exact(limit, table)
        .map_err(|e| unresolved(format!("`bound {} {subject}`: limit {e}", metric.name)))?;
    if metric.accepts.contains(&ex.dim) {
        return Ok(ex);
    }
    Err(unresolved(format!(
        "`bound {} {subject}`: the limit `{}` is not a {} (UNIT002), so it cannot be compared",
        metric.name,
        quantity_text(limit),
        metric.noun
    )))
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Compare a total with the limit and word the verdict; `gaps` are what the total does not cover.
fn judge(
    (metric, subject, limit): (&Metric, &str, &Quantity),
    lim: &Exact,
    (total, gaps): (&Exact, &[String]),
    table: &UnitTable,
) -> Verdict {
    let head = format!(
        "`bound {} {subject} <= {}`",
        metric.name,
        quantity_text(limit)
    );
    match total.compare(lim) {
        None => unresolved(format!(
            "{head}: the declared quantities have another dimension than the limit"
        )),
        Some(Ordering::Greater) => Verdict::Refuted(format!(
            "{head} is refuted: the declared {} is already {}{}",
            metric.name,
            show(total, metric, table),
            if gaps.is_empty() {
                ""
            } else {
                " (a lower bound; more is undeclared)"
            }
        )),
        Some(_) if gaps.is_empty() => Verdict::Satisfied,
        Some(_) => unresolved(format!(
            "{head}: undeclared, so no verdict. Declared so far {}; {}",
            show(total, metric, table),
            gaps.join("; ")
        )),
    }
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Decide a flow target from the one quantity it declares (`None`: it declares none).
pub fn flow_bound(
    (metric, subject, limit): (&Metric, &str, &Quantity),
    declared: Option<&Quantity>,
    table: &UnitTable,
) -> Verdict {
    let lim = match limit_of(limit, metric, subject, table) {
        Ok(l) => l,
        Err(v) => return v,
    };
    let Some(q) = declared else {
        return unresolved(format!(
            "`bound {m} {subject}`: `{subject}` declares no {m}, so the bound is undecided. Declare it on the flow: `attr {k} = {eg};`",
            m = metric.name,
            k = declared_key(metric),
            eg = crate::unit_expr::glue("5", &metric.example),
        ));
    };
    match to_exact(q, table) {
        Ok(x) => judge((metric, subject, limit), &lim, (&x, &[]), table),
        Err(e) => unresolved(format!("`bound {} {subject}`: {e}", metric.name)),
    }
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Decide a scenario target, or `None` when `target` names no scenario.
pub fn scenario_bound(
    (metric, target, limit): (&Metric, &RefPath, &Quantity),
    ctx: &[String],
    (paths, table): (&ScenarioPaths, &UnitTable),
) -> Option<Verdict> {
    let (key, node) = paths.lookup(ctx, target)?;
    Some(path_bound(
        (metric, &target.written(), limit),
        (key, node),
        (paths, table),
    ))
}

// frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
/// Decide a bound on the scenario `key` whose path tree is `node`, naming it `subject`.
pub fn path_bound(
    (metric, subject, limit): (&Metric, &str, &Quantity),
    (key, node): (&String, &PathNode),
    (paths, table): (&ScenarioPaths, &UnitTable),
) -> Verdict {
    if !ADDITIVE.contains(&metric.name.as_str()) {
        return unresolved(format!(
            "`bound {} {subject}`: `{}` is not summed along a scenario path, so a scenario bound on it is undecided",
            metric.name, metric.name
        ));
    }
    let lim = match limit_of(limit, metric, subject, table) {
        Ok(l) => l,
        Err(v) => return v,
    };
    let cx = Walk {
        metric,
        table,
        paths,
        stack: std::cell::RefCell::new(vec![key.clone()]),
    };
    match walk(node, &cx) {
        Ok(s) => judge((metric, subject, limit), &lim, (&s.total, &s.gaps), table),
        Err(e) => unresolved(format!("`bound {} {subject}`: {e}", metric.name)),
    }
}
