//! The unit judgement of one written quantity against a metric slot (UNIT001-UNIT004).
//!
//! Both the item checker (`check.rs`: `age`, `bound`, `attr`) and the planning pass
//! (`plan_check.rs`: `within`, `retry within`) judge a quantity the same way, so the judgement is
//! a pure function of the quantity and the slot; each caller raises the finding in its own way.

// frob:ticket 01MA3A28P460EHFAKXK4X6FNTQ

use crate::ast::Quantity;
use crate::span::Span;
use crate::text::quantity_text;
use crate::units::{Dimension, Metric, UnitError, UnitTable, builtin};

/// One unit finding about a quantity: the rule, where, and the message.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct QuantityIssue {
    /// `UNIT001`, `UNIT002`, `UNIT003`, `UNIT004` or `UNIT010`.
    pub rule: &'static str,
    /// The span of the quantity.
    pub span: Span,
    /// The message, with the fix.
    pub message: String,
}

/// The rule of a unit that did not resolve: `UNIT015` for a log unit, else `UNIT001`.
// frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF
#[must_use]
pub fn unknown_rule(err: &UnitError) -> &'static str {
    if matches!(err, UnitError::LogUnit(_)) {
        "UNIT015"
    } else {
        "UNIT001"
    }
}

/// UNIT015 message: `q` is written in a log unit, which is refused by name.
// frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF
fn log_message(q: &Quantity) -> String {
    let written = quantity_text(q);
    format!(
        "`{written}` is a log unit, and log units are not built\n  wants: a linear quantity or a plain ratio\n  got: `{written}`, a level on a log scale\n  why: a log unit is a view of a linear quantity, so adding two levels or mixing one with a ratio needs rules grimble does not have yet, and reading `{}` as a plain number would be wrong\n  fix: write the linear value the level stands for, a power ratio as a plain number (`2` for about 3dB) or a power as a quantity (`1mW` for 0dBm)\n  see: `frob explain UNIT015`",
        q.unit
    )
}

/// UNIT001 message: `sym` is not in the closed unit table (or, for a log unit, the UNIT015 message).
// frob:ticket 01MA302EQBJCY8G5PFD76E91MQ
#[must_use]
pub fn unknown_message(q: &Quantity, err: &UnitError) -> String {
    if matches!(err, UnitError::LogUnit(_)) {
        return log_message(q);
    }
    let sym = match err {
        UnitError::Unknown(s) => s.as_str(),
        _ => q.unit.as_str(),
    };
    let near = builtin().nearest(sym, 3).join(", ");
    format!("`{sym}` is not a unit in the closed table. Nearest: {near}")
}

/// UNIT004 message when `q` does not fit exact arithmetic, else `None`.
// frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
#[must_use]
pub fn overflow_message(q: &Quantity, table: &UnitTable) -> Option<String> {
    let Err(UnitError::Overflow(_)) = q.to_base(table) else {
        return None;
    };
    Some(format!(
        "`{}` does not fit exact arithmetic (limit about 10^38 in base units), so it is Unknown and any claim on it stays unresolved. Write a smaller number or a larger unit, such as `1TiB` for `1024GiB`",
        quantity_text(q)
    ))
}

/// Judges `q` written at `what` against `metric`: the one finding it earns, if any.
// frob:ticket 01MA3A28P460EHFAKXK4X6FNTQ
#[must_use]
pub fn quantity_issue(
    q: &Quantity,
    metric: &Metric,
    what: &str,
    table: &UnitTable,
) -> Option<QuantityIssue> {
    let issue = |rule: &'static str, message: String| QuantityIssue {
        rule,
        span: q.span,
        message,
    };
    let overflow = || overflow_message(q, table).map(|m| issue("UNIT004", m));
    let base = metric.example.as_str();
    if q.unit.is_empty() {
        if metric.accepts.iter().any(Dimension::is_dimensionless) {
            return overflow();
        }
        let msg = format!(
            "{what} needs a quantity, found bare `{n}`. Write {}",
            crate::unit_expr::glue(&q.number, base),
            n = q.number
        );
        return Some(issue("UNIT003", msg));
    }
    let r = match table.resolve(&q.unit) {
        Err(e) => return Some(issue(unknown_rule(&e), unknown_message(q, &e))),
        Ok(r) => r,
    };
    if metric.accepts.contains(&r.dim) {
        return overflow();
    }
    if let Some(diff) = metric
        .accepts
        .iter()
        .find_map(|a| table.count_difference(a, &r.dim))
    {
        return Some(issue(
            "UNIT010",
            count_mismatch_message(q, metric, (what, &diff), &r.dim, table),
        ));
    }
    Some(issue(
        "UNIT002",
        dimension_mismatch_message(q, metric, what, &r.dim, table),
    ))
}

/// The UNIT010 message: `q` differs from the metric's dimension only in the count bases `diff`. The caller
/// may add an `or:` line before `see:`.
// frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
fn count_mismatch_message(
    q: &Quantity,
    metric: &Metric,
    (what, diff): (&str, &[&str]),
    found: &Dimension,
    table: &UnitTable,
) -> String {
    let base = metric.example.as_str();
    let eg = if base == "1" {
        q.number.clone()
    } else {
        crate::unit_expr::glue(&q.number, base)
    };
    format!(
        "{what} is given `{}`, which counts {} where a {} does not, and nothing converts one into the other\n  wants: a {} quantity ({}), such as `{eg}`\n  got: `{}`, of dimension {}\n  why: {} are count bases, and grimble never assumes one count is another\n  fix: write `{eg}`\n  see: `frob explain UNIT010`",
        quantity_text(q),
        diff.join(", "),
        metric.noun,
        table.class(&metric.dim),
        table.describe(&metric.dim),
        quantity_text(q),
        table.describe(found),
        diff.join(" and "),
    )
}

/// The UNIT002 message: `q` is the wrong dimension for `metric`, with an example that fits.
// frob:ticket 01MA3A28P460EHFAKXK4X6FNTQ
fn dimension_mismatch_message(
    q: &Quantity,
    metric: &Metric,
    what: &str,
    found: &Dimension,
    table: &UnitTable,
) -> String {
    let base = metric.example.as_str();
    let eg = if base == "1" {
        q.number.clone()
    } else {
        crate::unit_expr::glue(&q.number, base)
    };
    format!(
        "{what} needs a {} quantity ({}) but `{}` is {} ({}). Write a {} such as {eg}",
        table.class(&metric.dim),
        table.describe(&metric.dim),
        q.unit,
        table.class(found),
        table.describe(found),
        metric.noun,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(number: &str, unit: &str) -> Quantity {
        Quantity {
            number: number.to_string(),
            unit: unit.to_string(),
            span: Span::new(0, 1),
        }
    }

    fn rule(number: &str, unit: &str) -> Option<&'static str> {
        let m = builtin().metric("latency").unwrap();
        quantity_issue(&q(number, unit), m, "`within`", builtin()).map(|i| i.rule)
    }

    // frob:tests crates/grimble-model/src/quantity_check.rs::quantity_issue
    #[test]
    fn a_duration_is_clean_and_each_failure_has_its_rule() {
        assert_eq!(rule("5", "s"), None);
        assert_eq!(rule("5", "frobs"), Some("UNIT001"));
        assert_eq!(rule("5", "MiB"), Some("UNIT002"));
        assert_eq!(rule("5", ""), Some("UNIT003"));
        assert_eq!(
            rule("999999999999999999999999999999999999999", "Ms"),
            Some("UNIT004")
        );
    }

    // frob:tests crates/grimble-model/src/quantity_check.rs::unknown_message
    #[test]
    fn the_unknown_message_names_the_symbol_and_neighbours() {
        let e = UnitError::Unknown("sek".to_string());
        let m = unknown_message(&q("5", "sek"), &e);
        assert!(m.starts_with("`sek` is not a unit"), "{m}");
        assert!(m.contains("Nearest:"), "{m}");
    }

    // frob:tests crates/grimble-model/src/quantity_check.rs::overflow_message
    #[test]
    fn overflow_is_only_reported_for_a_number_too_big_for_exact_arithmetic() {
        assert!(overflow_message(&q("5", "s"), builtin()).is_none());
        assert!(
            overflow_message(
                &q("999999999999999999999999999999999999999", "Ms"),
                builtin()
            )
            .is_some()
        );
    }
}
