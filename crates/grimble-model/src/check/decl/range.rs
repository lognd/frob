//! The shape of a declared quantity range (types-quartzite.md slice QZ4): a bare number at an end is UNIT003,
//! a half-open `LO..HI` is UNIT014, and two ends that differ only in the case of their prefix are UNIT012.
//! The dimension of each end is UNIT002 and lives beside the declaration (`declare_bounds`).

// frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X

use crate::ast::{AttrRange, RangeEnd};
use crate::load_time::Label;
use crate::units::Rational;

use super::Checker;

/// `n` written with `unit` glued on: `5s`, or `5[req/s]` for a compound.
// frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X
fn glued(n: &str, unit: &str) -> String {
    if crate::unit_expr::is_compound(unit) {
        format!("{n}[{}]", crate::unit_expr::unbracket(unit))
    } else {
        format!("{n}{unit}")
    }
}

/// A rational as a short decimal (at most 12 places, trailing zeros dropped), computed exactly.
// frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X
fn decimal(r: Rational) -> String {
    let (num, den) = (r.num(), r.den());
    let sign = if num < 0 { "-" } else { "" };
    let (mut rem, mut out) = (num.abs() % den, (num.abs() / den).to_string());
    if rem != 0 {
        out.push('.');
        for _ in 0..12 {
            if rem == 0 {
                break;
            }
            rem *= 10;
            out.push_str(&(rem / den).to_string());
            rem %= den;
        }
    }
    format!("{sign}{out}")
}

impl Checker<'_> {
    /// UNIT003, UNIT014 and UNIT012 over the range of a quantity-typed declaration `key: [u]`.
    // frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X
    pub(super) fn range_shape(&mut self, file: usize, key: &str, u: &str, range: &AttrRange) {
        for end in [&range.lo, &range.hi].into_iter().flatten() {
            if end.unit.is_empty() {
                self.bare_bound(file, key, u, end);
            }
        }
        if let (Some(lo), Some(hi)) = (&range.lo, &range.hi) {
            if !range.closed {
                self.half_open(file, key, lo, hi);
            }
            self.prefix_case(file, key, u, (lo, hi), range.closed);
        }
    }

    /// UNIT003: a bound with no unit.
    // frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X
    fn bare_bound(&mut self, file: usize, key: &str, u: &str, end: &RangeEnd) {
        let table = self.table.clone();
        let says = format!(
            "the bound `{}` of attr `{key}` is a bare number, but its declared type is [{}]",
            end.text,
            crate::unit_expr::unbracket(u)
        );
        let dim = table
            .resolve(u)
            .map_or_else(|_| u.to_owned(), |r| table.describe(&r.dim));
        let e = self
            .load_error("UNIT003", file, end.span, &says)
            .map(|e| self.quote(e, file, end.span))
            .map(|e| {
                e.with(
                    Label::Wants,
                    &format!("a quantity of {dim}, with its unit glued on"),
                )
                .with(
                    Label::Got,
                    &format!("`{}`, a number with no unit", end.text),
                )
                .with(
                    Label::Fix,
                    &format!(
                        "write `{}`",
                        glued(&end.text, crate::unit_expr::unbracket(u))
                    ),
                )
            });
        self.raise_load(e, file, end.span, &format!("declare/{key}"));
    }

    /// UNIT014: `LO..HI` on a quantity.
    // frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X
    fn half_open(&mut self, file: usize, key: &str, lo: &RangeEnd, hi: &RangeEnd) {
        let span = lo.span.to(hi.span);
        let shown = format!("{}..{}", lo.written(), hi.written());
        let says = format!(
            "the range `{shown}` of attr `{key}` is half-open, and a quantity has no next value to stop before"
        );
        let e = self
            .load_error("UNIT014", file, span, &says)
            .map(|e| self.quote(e, file, span))
            .map(|e| {
                e.with(
                    Label::Wants,
                    "`..=` for a quantity (`LO..=HI`); `..` is for whole numbers",
                )
                .with(
                    Label::Got,
                    &format!("`{shown}`, which leaves {} out", hi.written()),
                )
                .with(
                    Label::Why,
                    "a half-open range needs the value just below its end, and only an int has one; between 499ms and 500ms lie infinitely many quantities",
                )
                .with(
                    Label::Fix,
                    &format!("write `{}..={}`", lo.written(), hi.written()),
                )
            });
        self.raise_load(e, file, span, &format!("declare/{key}"));
    }

    /// UNIT012: the two ends name units that differ only in the case of a prefix.
    // frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X
    fn prefix_case(
        &mut self,
        file: usize,
        key: &str,
        u: &str,
        (lo, hi): (&RangeEnd, &RangeEnd),
        closed: bool,
    ) {
        if lo.unit == hi.unit || !lo.unit.eq_ignore_ascii_case(&hi.unit) {
            return;
        }
        let table = self.table.clone();
        let (Ok(a), Ok(b), Ok(base)) = (
            table.resolve(&lo.unit),
            table.resolve(&hi.unit),
            table.resolve(u),
        ) else {
            return; // UNIT001 names the unit that does not exist
        };
        let (Some(fa), Some(fb)) = (
            a.scale.checked_div(base.scale),
            b.scale.checked_div(base.scale),
        ) else {
            return;
        };
        let span = lo.span.to(hi.span);
        let dots = if closed { "..=" } else { ".." };
        let base_unit = crate::unit_expr::unbracket(u);
        let value = |end: &RangeEnd, f: Rational| {
            let n = Rational::parse(&end.text)
                .and_then(|n| n.checked_mul(f))
                .map_or_else(|| end.text.clone(), decimal);
            glued(&n, base_unit)
        };
        let (va, vb) = (value(lo, fa), value(hi, fb));
        let says = format!(
            "the units of the two ends of `{}{dots}{}` differ only in the case of the prefix: {} is {va}, {} is {vb}",
            lo.written(),
            hi.written(),
            lo.written(),
            hi.written()
        );
        let e = self
            .load_error("UNIT012", file, span, &says)
            .map(|e| self.quote(e, file, span))
            .map(|e| {
                e.with(
                    Label::Got,
                    &format!("{} = {va} and {} = {vb}", lo.written(), hi.written()),
                )
                .with(
                    Label::Why,
                    "prefixes are case-sensitive (m is milli, M is mega); two units in one range that differ only by that case are refused, because only you know which you meant",
                )
                .with(
                    Label::Fix,
                    &format!(
                        "if you meant both in {}: `{}{dots}{}`",
                        lo.unit,
                        lo.written(),
                        glued(&hi.text, &lo.unit)
                    ),
                )
                .with(
                    Label::Or,
                    &format!(
                        "if you meant both in {}: `{}{dots}{}`",
                        hi.unit,
                        glued(&lo.text, &hi.unit),
                        hi.written()
                    ),
                )
                .with(
                    Label::Or,
                    &format!(
                        "if you meant exactly what is written, state it in one unit: `{va}{dots}{vb}`"
                    ),
                )
            });
        self.raise_load(e, file, span, &format!("declare/{key}"));
    }
}
