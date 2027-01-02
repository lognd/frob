//! Arithmetic in the condition of a `where` claim (types-quartzite.md 4.3, slice QZ7): `+ - * /` over numbers, quantities
//! and dates, exact, with the kind of the result read from the `[[kind_op]]` table. A date is an `instant`: the seconds
//! since 1970-01-01, so `date - date` is a `duration` and `date + duration` is a date again.
//!
//! The static checks (UNIT002, UNIT006 and the others) run before lowering, so an evaluation that reaches an operand
//! pair the table refuses only happens for values the checks could not see; it is an undecided member, never a wrong
//! verdict.

// frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY

use crate::ast::ArithOp;
use crate::units::{Exact, KindError, Rational, builtin};
use crate::where_claim::{Carrier, Measure, report};

const DAY: i128 = 86_400;

/// Days since 1970-01-01 of a civil date (proleptic Gregorian).
fn days_from_civil(y: i128, m: i128, d: i128) -> i128 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The civil date of a day number, written `YYYY-MM-DD`.
fn civil_text(days: i128) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i128::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// True when `text` is spelled `YYYY-MM-DD`: ten bytes, digits around two dashes.
// frob:ticket 01MBBD1N6W1C3VCEKQGBJNP0ZX
fn has_date_shape(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// The seconds since the epoch of a `YYYY-MM-DD` text, or `None` when it is not a date.
// frob:ticket 01MBBD1N6W1C3VCEKQGBJNP0ZX
fn date_seconds(text: &str) -> Option<i128> {
    if !has_date_shape(text) {
        return None;
    }
    let (y, m, d) = (
        text[..4].parse().ok()?,
        text[5..7].parse().ok()?,
        text[8..].parse().ok()?,
    );
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d) * DAY)
}

/// An operand: an exact magnitude and its kind. A date reads as an `instant` in seconds.
fn operand(c: &Carrier) -> Result<(Exact, Option<String>), String> {
    match &c.measure {
        Measure::Exact(e, k) => Ok((e.clone(), k.clone())),
        Measure::Other => {
            let secs = date_seconds(&c.printed).ok_or("not a number, a quantity or a date")?;
            let value = Rational::new(secs, 1).ok_or("a date out of range")?;
            let dim = builtin().resolve("s").map_err(|e| e.to_string())?.dim;
            let kind = builtin().literal_kind("date").map(str::to_owned);
            Ok((Exact { value, dim }, kind))
        }
        Measure::Overflow => Err("a value that does not fit exact arithmetic".to_owned()),
        Measure::Missing => Err("a node that does not set the key".to_owned()),
    }
}

/// The kind of `a op b`: the `[[kind_op]]` table, except that a bare number scales a quantity and keeps its kind.
pub(crate) fn result_kind(
    op: ArithOp,
    (ka, kb): (&Option<String>, &Option<String>),
) -> Result<Option<String>, KindError> {
    let kind = builtin().kind_op(ka.as_deref(), op.symbol(), kb.as_deref())?;
    Ok(match (op, ka, kb) {
        (ArithOp::Mul, k, None) | (ArithOp::Mul | ArithOp::Div, None, k) if kind.is_none() => {
            k.clone()
        }
        (ArithOp::Div, k, None) if kind.is_none() => k.clone(),
        _ => kind,
    })
}

fn value_of(op: ArithOp, a: &Exact, b: &Exact) -> Option<Exact> {
    match op {
        ArithOp::Add => a.checked_add(b),
        ArithOp::Sub => a.checked_sub(b),
        ArithOp::Mul => a.checked_mul(b),
        ArithOp::Div => a.checked_div(b),
    }
}

/// `left op right` as lhs carrier named `written`, or why it cannot be computed.
pub(crate) fn evaluate(
    op: ArithOp,
    (left, right): (&Carrier, &Carrier),
    written: &str,
) -> Result<Carrier, String> {
    let undecided = |got: &str| {
        report(
            &format!("attr-undecided: `{written}` cannot be computed"),
            &format!("`{written}`"),
            (
                "operands the unit table allows, of one dimension in lhs sum",
                got,
                "check the operand types; see `frob explain UNIT006`",
            ),
        )
    };
    let (lhs, ka) = operand(left).map_err(|m| undecided(&format!("`{}` is {m}", left.printed)))?;
    let (rhs, kb) =
        operand(right).map_err(|m| undecided(&format!("`{}` is {m}", right.printed)))?;
    let kind = result_kind(op, (&ka, &kb)).map_err(|m| {
        let why = match m {
            KindError::Absolute(k) => format!("a `{k}` is lhs position, not an amount"),
            KindError::Mismatch(x, y) => format!("a `{x}` and lhs `{y}` do not add"),
        };
        undecided(&format!(
            "`{}` and `{}` do not combine: {why}",
            left.printed, right.printed
        ))
    })?;
    let result = value_of(op, &lhs, &rhs).ok_or_else(|| {
        undecided(&format!(
            "`{}` {} `{}` has unequal dimensions, overflows, or divides by zero",
            left.printed,
            op.symbol(),
            right.printed
        ))
    })?;
    let instant = builtin().literal_kind("date").map(str::to_owned);
    let printed = match (&kind, result.value.den()) {
        (k, 1) if *k == instant && result.value.num() % DAY == 0 => {
            civil_text(result.value.num() / DAY)
        }
        _ => written.to_owned(),
    };
    Ok(Carrier {
        full: written.to_owned(),
        printed,
        number: None,
        measure: Measure::Exact(result, kind),
    })
}

// frob:ticket 01MBBB3WF18BFXKP3RH66E1038
/// `-value` as a carrier named `written`: a number or a quantity keeps its kind, a date has no negative.
pub(crate) fn negate(value: &Carrier, written: &str) -> Result<Carrier, String> {
    let minus_one = Exact {
        value: Rational::new(-1, 1).ok_or("a value that does not fit exact arithmetic")?,
        dim: crate::units::Dimension::zero(builtin().bases().len()),
    };
    let one = Carrier {
        full: "-1".to_owned(),
        printed: "-1".to_owned(),
        number: None,
        measure: Measure::Exact(minus_one, None),
    };
    if date_seconds(&value.printed).is_some() && matches!(value.measure, Measure::Other) {
        return Err(report(
            &format!("attr-undecided: `{written}` cannot be computed"),
            &format!("`{written}`"),
            (
                "a number or a quantity after `-`",
                &format!("`{}` is a date, a point in time", value.printed),
                "take the difference of two dates: `A - B`",
            ),
        ));
    }
    evaluate(ArithOp::Mul, (&one, value), written)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble-model/src/expr_arith.rs::civil_text
    #[test]
    fn civil_dates_round_trip_through_day_numbers() {
        for text in [
            "1970-01-01",
            "2027-01-15",
            "2024-02-29",
            "1999-12-31",
            "2400-03-01",
        ] {
            let secs = date_seconds(text).expect(text);
            assert_eq!(civil_text(secs / DAY), text);
        }
        assert_eq!(date_seconds("1970-01-02"), Some(DAY));
        assert_eq!(date_seconds("not-a-date"), None);
    }
}
