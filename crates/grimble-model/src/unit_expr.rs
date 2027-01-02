//! Compound unit expressions: `req/s`, `[KiB/(req*s)]`, `[m^2]` (units rank 6).
//!
//! A compound is symbols joined by `*` and `/` (left to right, parentheses group) with an
//! optional integer `^` power on a symbol or group. The bracket form `[...]` wraps the same text;
//! it is how a compound beyond one `/` is written (rule UNIT005).

// frob:ticket 01MA302JQ19H270KM894ZBTHW0

use crate::units::{Dimension, Rational, Resolved, UnitTable};

/// The operator characters that make a unit text a compound.
const OPS: [char; 4] = ['/', '*', '^', '('];

/// The text inside one pair of brackets, or the text itself when it is not bracketed.
// frob:ticket 01MA302JQ19H270KM894ZBTHW0
pub fn unbracket(unit: &str) -> &str {
    unit.strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(unit)
}

/// True when the unit is written bare (not bracketed) and is a compound: it has a `/`, a `*`, a
/// `^` or a group. Every compound is bracketed (types-quartzite Q2, rule UNIT005).
// frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
pub fn is_bare_compound(unit: &str) -> bool {
    !unit.starts_with('[') && unit.contains(OPS)
}

/// The glued literal for `number` and `unit`: `30s`, `99.9%`, `100[req/s]`. A single unit is
/// glued bare (`30[s]` prints `30s`); a compound, bracketed or not as written, prints bracketed.
// frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
pub fn glue(number: &str, unit: &str) -> String {
    let inner = unbracket(unit);
    if inner.contains(OPS) {
        format!("{number}[{inner}]")
    } else {
        format!("{number}{inner}")
    }
}

/// True when the (unbracketed) text has any operator.
// frob:ticket 01MA302JQ19H270KM894ZBTHW0
pub fn is_compound(unit: &str) -> bool {
    unbracket(unit).contains(OPS)
}

/// Resolve a compound expression against the table. `None` on a syntax error, an unknown
/// symbol or overflow.
// frob:ticket 01MA302JQ19H270KM894ZBTHW0
pub fn resolve_compound(table: &UnitTable, unit: &str) -> Option<Resolved> {
    let mut p = Cursor {
        table,
        text: unbracket(unit).as_bytes(),
        pos: 0,
    };
    let r = p.expr()?;
    (p.pos == p.text.len()).then_some(r)
}

struct Cursor<'a> {
    table: &'a UnitTable,
    text: &'a [u8],
    pos: usize,
}

impl Cursor<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.pos).copied()
    }

    fn eat(&mut self, b: u8) -> bool {
        let hit = self.peek() == Some(b);
        self.pos += usize::from(hit);
        hit
    }

    fn expr(&mut self) -> Option<Resolved> {
        let mut acc = self.term()?;
        while let Some(op @ (b'*' | b'/')) = self.peek() {
            self.pos += 1;
            let rhs = self.term()?;
            acc = combine(&acc, &rhs, op == b'/')?;
        }
        Some(acc)
    }

    fn term(&mut self) -> Option<Resolved> {
        let base = self.atom()?;
        if self.eat(b'^') {
            let n = self.int()?;
            return power(&base, n);
        }
        Some(base)
    }

    fn atom(&mut self) -> Option<Resolved> {
        if self.eat(b'(') {
            let inner = self.expr()?;
            return self.eat(b')').then_some(inner);
        }
        let from = self.pos;
        while self
            .peek()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'%')
        {
            self.pos += 1;
        }
        let sym = std::str::from_utf8(&self.text[from..self.pos]).ok()?;
        self.table.lookup(sym).ok().map(|r| Resolved {
            dim: r.dim,
            scale: r.scale,
        })
    }

    fn int(&mut self) -> Option<i32> {
        let from = self.pos;
        self.eat(b'-');
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.pos += 1;
        }
        std::str::from_utf8(&self.text[from..self.pos])
            .ok()?
            .parse()
            .ok()
    }
}

fn combine(a: &Resolved, b: &Resolved, divide: bool) -> Option<Resolved> {
    if divide {
        Some(Resolved {
            dim: a.dim.div(&b.dim)?,
            scale: a.scale.checked_div(b.scale)?,
        })
    } else {
        Some(Resolved {
            dim: a.dim.mul(&b.dim)?,
            scale: a.scale.checked_mul(b.scale)?,
        })
    }
}

fn power(r: &Resolved, n: i32) -> Option<Resolved> {
    let dim: Dimension = r.dim.pow(Rational::new(i128::from(n), 1)?)?;
    Some(Resolved {
        dim,
        scale: r.scale.checked_powi(n)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::builtin;

    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    #[test]
    fn unbracket_strips_one_pair() {
        assert_eq!(unbracket("[req/s]"), "req/s");
        assert_eq!(unbracket("req/s"), "req/s");
    }

    // frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
    #[test]
    fn every_bare_compound_needs_brackets() {
        assert!(is_bare_compound("req/s"));
        assert!(is_bare_compound("%/d"));
        assert!(is_bare_compound("KiB/req/s"));
        assert!(is_bare_compound("req*s"));
        assert!(is_bare_compound("s^2"));
        assert!(is_bare_compound("KiB/(req*s)"));
        assert!(!is_bare_compound("[req/s]"));
        assert!(!is_bare_compound("[KiB/req/s]"));
        assert!(!is_bare_compound("s"));
        assert!(!is_bare_compound("%"));
    }

    // frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
    #[test]
    fn glue_prints_single_units_bare_and_compounds_bracketed() {
        assert_eq!(glue("30", "s"), "30s");
        assert_eq!(glue("30", "[s]"), "30s");
        assert_eq!(glue("99.9", "%"), "99.9%");
        assert_eq!(glue("100", "[req/s]"), "100[req/s]");
        assert_eq!(glue("100", "req/s"), "100[req/s]");
        assert_eq!(glue("3", "KiB/(req*s)"), "3[KiB/(req*s)]");
    }

    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    #[test]
    fn compound_text_has_an_operator() {
        assert!(is_compound("[req/s]"));
        assert!(!is_compound("[req]"));
        assert!(!is_compound("s"));
    }

    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    #[test]
    fn groups_and_powers_resolve_exactly() {
        let t = builtin();
        let a = resolve_compound(t, "[KiB/(req*s)]").unwrap();
        let b = resolve_compound(t, "KiB/req/s").unwrap();
        assert_eq!(a, b);
        assert_eq!(
            resolve_compound(t, "[s^2]").unwrap().dim,
            t.lookup("s")
                .unwrap()
                .dim
                .pow(Rational::new(2, 1).unwrap())
                .unwrap()
        );
        assert_eq!(
            resolve_compound(t, "s*s/s").unwrap(),
            t.lookup("s").unwrap()
        );
    }

    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    #[test]
    fn malformed_compounds_do_not_resolve() {
        let t = builtin();
        for bad in [
            "",
            "/s",
            "req/",
            "(req",
            "req)",
            "s^",
            "furlong/s",
            "req//s",
        ] {
            assert!(resolve_compound(t, bad).is_none(), "{bad}");
        }
    }
}
