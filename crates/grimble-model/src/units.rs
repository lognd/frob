//! The unit table: dimension vectors of rational exponents and exact rational scales.
//!
//! One TOML file (`data/units.toml`, embedded with `include_str!`, so cargo tracks it as a
//! build input) defines base dimensions, prefix families and unit rows. A pack fragment may add
//! `def` rows; it may not add a base row, and a duplicate symbol is an error.

// frob:ticket 01MA302DSKXRE1B3664Y611T7C

use std::collections::BTreeMap;
use std::sync::OnceLock;

use thiserror::Error;

const CORE: &str = include_str!("../data/units.toml");

/// An exact rational in lowest terms with a positive denominator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rational {
    num: i128,
    den: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Rational {
    /// Zero.
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// One.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// `num/den` in lowest terms; `None` for a zero denominator or overflow.
    // frob:ticket 01MA302DSKXRE1B3664Y611T7C
    pub fn new(num: i128, den: i128) -> Option<Self> {
        if den == 0 || num == i128::MIN || den == i128::MIN {
            return None;
        }
        let g = gcd(num, den).max(1);
        let s = if den < 0 { -1 } else { 1 };
        Some(Self {
            num: s * num / g,
            den: s * den / g,
        })
    }

    /// The numerator.
    pub fn num(self) -> i128 {
        self.num
    }

    /// The denominator, always positive.
    pub fn den(self) -> i128 {
        self.den
    }

    /// True for zero.
    pub fn is_zero(self) -> bool {
        self.num == 0
    }

    /// Parse `"a"` or `"a/b"`.
    // frob:ticket 01MA302DSKXRE1B3664Y611T7C
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().split_once('/') {
            None => Self::new(text.trim().parse().ok()?, 1),
            Some((n, d)) => Self::new(n.trim().parse().ok()?, d.trim().parse().ok()?),
        }
    }

    /// Checked sum.
    pub fn checked_add(self, o: Self) -> Option<Self> {
        let den = self.den.checked_mul(o.den)?;
        let num = self
            .num
            .checked_mul(o.den)?
            .checked_add(o.num.checked_mul(self.den)?)?;
        Self::new(num, den)
    }

    /// Checked product.
    pub fn checked_mul(self, o: Self) -> Option<Self> {
        Self::new(self.num.checked_mul(o.num)?, self.den.checked_mul(o.den)?)
    }

    /// Checked quotient; `None` when dividing by zero.
    pub fn checked_div(self, o: Self) -> Option<Self> {
        if o.is_zero() {
            return None;
        }
        Self::new(self.num.checked_mul(o.den)?, self.den.checked_mul(o.num)?)
    }

    /// Checked integer power, negative exponents allowed.
    pub fn checked_powi(self, n: i32) -> Option<Self> {
        let mut acc = Self::ONE;
        for _ in 0..n.unsigned_abs() {
            acc = acc.checked_mul(self)?;
        }
        if n < 0 {
            Self::ONE.checked_div(acc)
        } else {
            Some(acc)
        }
    }
}

/// A dimension: one rational exponent per base, in the table's base order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Dimension(Vec<Rational>);

impl Dimension {
    fn zero(n: usize) -> Self {
        Self(vec![Rational::ZERO; n])
    }

    fn unit_base(n: usize, at: usize) -> Self {
        let mut d = Self::zero(n);
        d.0[at] = Rational::ONE;
        d
    }

    /// True when every exponent is zero.
    pub fn is_dimensionless(&self) -> bool {
        self.0.iter().all(|e| e.is_zero())
    }

    /// The exponents, in base order.
    pub fn exponents(&self) -> &[Rational] {
        &self.0
    }

    /// Product of dimensions: exponents add. `None` on overflow.
    pub fn mul(&self, o: &Self) -> Option<Self> {
        let v = self
            .0
            .iter()
            .zip(&o.0)
            .map(|(a, b)| a.checked_add(*b))
            .collect::<Option<Vec<_>>>()?;
        Some(Self(v))
    }

    /// Quotient of dimensions: exponents subtract. `None` on overflow.
    pub fn div(&self, o: &Self) -> Option<Self> {
        self.mul(&o.pow(Rational::new(-1, 1)?)?)
    }

    /// Raise to a rational power: exponents multiply. `None` on overflow.
    pub fn pow(&self, p: Rational) -> Option<Self> {
        let v = self
            .0
            .iter()
            .map(|e| e.checked_mul(p))
            .collect::<Option<Vec<_>>>()?;
        Some(Self(v))
    }
}

/// A unit resolved to a dimension and the exact scale into base units.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Resolved {
    /// The dimension.
    pub dim: Dimension,
    /// Value in base units per one of this unit.
    pub scale: Rational,
}

/// A table load or lookup failure.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UnitError {
    /// The TOML did not parse or a row is malformed.
    #[error("unit table: {0}")]
    Malformed(String),
    /// A symbol is defined twice.
    #[error("unit table: duplicate symbol `{0}`")]
    Duplicate(String),
    /// A pack fragment tried to add a base row.
    #[error("unit table: `{0}` is a base row; a pack may add only `def` rows")]
    BaseRowInFragment(String),
    /// A symbol is not in the table.
    #[error("`{0}` is not a unit in the closed table")]
    Unknown(String),
}

#[derive(Debug)]
struct Row {
    dim: Dimension,
    scale: Rational,
    si: bool,
    binary: bool,
}

/// The loaded table.
#[derive(Debug)]
pub struct UnitTable {
    bases: Vec<String>,
    rows: BTreeMap<String, Row>,
    si: Vec<(String, Rational)>,
    binary: Vec<(String, Rational)>,
}

fn bad<T>(msg: impl Into<String>) -> Result<T, UnitError> {
    Err(UnitError::Malformed(msg.into()))
}

fn str_field<'a>(t: &'a toml::Table, key: &str) -> Result<Option<&'a str>, UnitError> {
    match t.get(key) {
        None => Ok(None),
        Some(toml::Value::String(s)) => Ok(Some(s)),
        Some(_) => bad(format!("`{key}` must be a string")),
    }
}

fn need<'a>(t: &'a toml::Table, key: &str) -> Result<&'a str, UnitError> {
    str_field(t, key)?.map_or_else(|| bad(format!("missing `{key}`")), Ok)
}

fn rows_of<'a>(doc: &'a toml::Table, key: &str) -> Result<Vec<&'a toml::Table>, UnitError> {
    match doc.get(key) {
        None => Ok(Vec::new()),
        Some(toml::Value::Array(a)) => a
            .iter()
            .map(|v| {
                v.as_table()
                    .map_or_else(|| bad(format!("`{key}` rows are tables")), Ok)
            })
            .collect(),
        Some(_) => bad(format!("`{key}` must be an array of tables")),
    }
}

impl UnitTable {
    /// Load the core table and add pack fragments (each may hold `def` rows only).
    ///
    /// # Errors
    /// A malformed table, a duplicate symbol, or a base row in a fragment.
    // frob:ticket 01MA302DSKXRE1B3664Y611T7C
    pub fn load(core: &str, fragments: &[&str]) -> Result<Self, UnitError> {
        let mut t = Self {
            bases: Vec::new(),
            rows: BTreeMap::new(),
            si: Vec::new(),
            binary: Vec::new(),
        };
        let doc: toml::Table = core
            .parse()
            .map_err(|e| UnitError::Malformed(format!("{e}")))?;
        t.add_prefixes(&doc)?;
        t.add_units(&doc, true)?;
        for f in fragments {
            let doc: toml::Table = f
                .parse()
                .map_err(|e| UnitError::Malformed(format!("{e}")))?;
            if !rows_of(&doc, "prefix")?.is_empty() {
                return bad("a pack fragment may not add prefixes");
            }
            t.add_units(&doc, false)?;
        }
        Ok(t)
    }

    fn add_prefixes(&mut self, doc: &toml::Table) -> Result<(), UnitError> {
        for p in rows_of(doc, "prefix")? {
            let sym = need(p, "symbol")?.to_string();
            let scale = Rational::parse(need(p, "scale")?)
                .map_or_else(|| bad(format!("bad scale for prefix `{sym}`")), Ok)?;
            match need(p, "family")? {
                "si" => self.si.push((sym, scale)),
                "binary" => self.binary.push((sym, scale)),
                other => return bad(format!("unknown prefix family `{other}`")),
            }
        }
        Ok(())
    }

    fn add_units(&mut self, doc: &toml::Table, core: bool) -> Result<(), UnitError> {
        for u in rows_of(doc, "unit")? {
            let sym = need(u, "symbol")?.to_string();
            if self.rows.contains_key(&sym) {
                return Err(UnitError::Duplicate(sym));
            }
            let scale = match str_field(u, "scale")? {
                None => Rational::ONE,
                Some(s) => {
                    Rational::parse(s).map_or_else(|| bad(format!("bad scale for `{sym}`")), Ok)?
                }
            };
            let (dim, scale) = match (str_field(u, "base")?, str_field(u, "def")?) {
                (Some(_), _) if !core => return Err(UnitError::BaseRowInFragment(sym)),
                (Some(b), None) => (self.new_base(b), scale),
                (None, Some(d)) => {
                    let (dim, s) = self.eval_def(d)?;
                    (
                        dim,
                        s.checked_mul(scale)
                            .map_or_else(|| bad("scale overflow"), Ok)?,
                    )
                }
                _ => return bad(format!("`{sym}` needs exactly one of `base` or `def`")),
            };
            let fam = str_field(u, "prefixes")?.unwrap_or("none");
            let (si, binary) = match fam {
                "none" => (false, false),
                "si" => (true, false),
                "binary" => (false, true),
                "si,binary" => (true, true),
                other => return bad(format!("unknown prefixes `{other}`")),
            };
            self.rows.insert(
                sym,
                Row {
                    dim,
                    scale,
                    si,
                    binary,
                },
            );
        }
        Ok(())
    }

    fn new_base(&mut self, name: &str) -> Dimension {
        // Bases are fixed by the core table, so earlier dimension vectors stay valid: a base
        // row always precedes every def row that is evaluated against the final width.
        self.bases.push(name.to_string());
        let n = self.bases.len();
        for r in self.rows.values_mut() {
            r.dim.0.resize(n, Rational::ZERO);
        }
        Dimension::unit_base(n, n - 1)
    }

    /// Evaluate a def expression: `1` or factors joined by `*` and `/`, each `sym` or `sym^n`.
    fn eval_def(&self, expr: &str) -> Result<(Dimension, Rational), UnitError> {
        let mut dim = Dimension::zero(self.bases.len());
        let mut scale = Rational::ONE;
        let mut div = false;
        let mut rest = expr.trim();
        loop {
            let end = rest.find(['*', '/']).unwrap_or(rest.len());
            let factor = rest[..end].trim();
            if factor != "1" {
                let (name, pow) = match factor.split_once('^') {
                    None => (factor, 1),
                    Some((n, p)) => (
                        n.trim(),
                        p.trim()
                            .parse::<i32>()
                            .map_or_else(|_| bad(format!("bad exponent in `{expr}`")), Ok)?,
                    ),
                };
                let row = self.rows.get(name).map_or_else(
                    || bad(format!("`{expr}` names unknown or later row `{name}`")),
                    Ok,
                )?;
                let p = Rational::new(
                    if div {
                        -i128::from(pow)
                    } else {
                        i128::from(pow)
                    },
                    1,
                )
                .map_or_else(|| bad("exponent overflow"), Ok)?;
                let ovf = || bad::<()>("def overflow").unwrap_err();
                dim = dim.mul(&row.dim.pow(p).ok_or_else(ovf)?).ok_or_else(ovf)?;
                let s = row
                    .scale
                    .checked_powi(if div { -pow } else { pow })
                    .ok_or_else(ovf)?;
                scale = scale.checked_mul(s).ok_or_else(ovf)?;
            }
            match rest[end..].chars().next() {
                None => return Ok((dim, scale)),
                Some(c) => {
                    div = c == '/';
                    rest = &rest[end + 1..];
                }
            }
        }
    }

    /// The base symbols in dimension-vector order.
    pub fn bases(&self) -> &[String] {
        &self.bases
    }

    /// Resolve one symbol: a whole row wins, then a binary prefix, then an SI prefix.
    ///
    /// # Errors
    /// `Unknown` when the symbol is in no row and splits into no allowed prefix.
    // frob:ticket 01MA302DSKXRE1B3664Y611T7C
    pub fn lookup(&self, symbol: &str) -> Result<Resolved, UnitError> {
        if let Some(r) = self.rows.get(symbol) {
            return Ok(Resolved {
                dim: r.dim.clone(),
                scale: r.scale,
            });
        }
        let split = |fam: &[(String, Rational)], want_binary: bool| {
            fam.iter().find_map(|(p, ps)| {
                let row = self.rows.get(symbol.strip_prefix(p.as_str())?)?;
                if !(if want_binary { row.binary } else { row.si }) {
                    return None;
                }
                Some(Resolved {
                    dim: row.dim.clone(),
                    scale: row.scale.checked_mul(*ps)?,
                })
            })
        };
        split(&self.binary, true)
            .or_else(|| split(&self.si, false))
            .ok_or_else(|| UnitError::Unknown(symbol.to_string()))
    }

    /// Resolve a unit as written in a quantity: a symbol, or `a/b` of two symbols. A compound
    /// whose dimension cancels to nothing (`ms/s`) is not a unit.
    ///
    /// # Errors
    /// `Unknown` for an unresolvable symbol or a cancelled compound.
    // frob:ticket 01MA302DSKXRE1B3664Y611T7C
    pub fn resolve(&self, unit: &str) -> Result<Resolved, UnitError> {
        let unknown = || UnitError::Unknown(unit.to_string());
        let Some((n, d)) = unit.split_once('/') else {
            return self.lookup(unit);
        };
        let (n, d) = (self.lookup(n)?, self.lookup(d)?);
        let dim = n.dim.div(&d.dim).ok_or_else(unknown)?;
        let scale = n.scale.checked_div(d.scale).ok_or_else(unknown)?;
        if dim.is_dimensionless() {
            return Err(unknown());
        }
        Ok(Resolved { dim, scale })
    }

    /// The coarse family of a dimension, as the checker words it: `Time`, `Size`, `Count`,
    /// `Ratio` (dimensionless), `Rate` (a count, size or ratio per time) or `Compound`.
    // frob:ticket 01MA302DSKXRE1B3664Y611T7C
    pub fn class(&self, dim: &Dimension) -> &'static str {
        const COUNTS: [&str; 4] = ["req", "msg", "evt", "op"];
        let one = |b: &str| self.base_dim(b);
        let is_count = |d: &Dimension| COUNTS.iter().any(|c| one(c).as_ref() == Some(d));
        let (Some(time), Some(size)) = (one("s"), one("B")) else {
            return "Compound";
        };
        if dim.is_dimensionless() {
            return "Ratio";
        }
        if *dim == time {
            return "Time";
        }
        if *dim == size {
            return "Size";
        }
        if ["req", "msg", "evt", "op"]
            .iter()
            .any(|c| one(c).as_ref() == Some(dim))
        {
            return "Count";
        }
        let Some(per_time) = dim.mul(&time) else {
            return "Compound";
        };
        if per_time.is_dimensionless() || per_time == size || is_count(&per_time) {
            "Rate"
        } else {
            "Compound"
        }
    }

    /// The dimension as exponents of the table's bases, `req^1 s^-1`; `1` when dimensionless.
    // frob:ticket 01MA302EQBJCY8G5PFD76E91MQ
    pub fn describe(&self, dim: &Dimension) -> String {
        let parts: Vec<String> = self
            .bases
            .iter()
            .zip(dim.exponents())
            .filter(|(_, e)| !e.is_zero())
            .map(|(b, e)| {
                if e.den() == 1 {
                    format!("{b}^{}", e.num())
                } else {
                    format!("{b}^({}/{})", e.num(), e.den())
                }
            })
            .collect();
        if parts.is_empty() {
            "1".to_string()
        } else {
            parts.join(" ")
        }
    }

    /// Up to `n` known unit symbols nearest to `symbol` by edit distance, closest first.
    // frob:ticket 01MA302EQBJCY8G5PFD76E91MQ
    pub fn nearest(&self, symbol: &str, n: usize) -> Vec<String> {
        let mut all: Vec<String> = self.rows.keys().cloned().collect();
        for (p, _) in &self.si {
            all.extend(
                self.rows
                    .iter()
                    .filter(|(_, r)| r.si)
                    .map(|(k, _)| format!("{p}{k}")),
            );
        }
        for (p, _) in &self.binary {
            all.extend(
                self.rows
                    .iter()
                    .filter(|(_, r)| r.binary)
                    .map(|(k, _)| format!("{p}{k}")),
            );
        }
        all.sort();
        all.dedup();
        let mut scored: Vec<(usize, String)> = all
            .into_iter()
            .map(|c| (edit_distance(symbol, &c), c))
            .collect();
        scored.sort();
        scored.into_iter().take(n).map(|(_, c)| c).collect()
    }

    /// The dimension of the named base alone, `None` for a non-base name.
    pub fn base_dim(&self, base: &str) -> Option<Dimension> {
        let at = self.bases.iter().position(|b| b == base)?;
        Some(Dimension::unit_base(self.bases.len(), at))
    }
}

/// Levenshtein distance between two symbols.
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let sub = prev[j] + usize::from(ca != *cb);
            cur.push(sub.min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// The built-in table, parsed once.
///
/// # Panics
/// Never at run time: a malformed `data/units.toml` fails the unit tests.
// frob:ticket 01MA302DSKXRE1B3664Y611T7C
pub fn builtin() -> &'static UnitTable {
    static T: OnceLock<UnitTable> = OnceLock::new();
    T.get_or_init(|| UnitTable::load(CORE, &[]).expect("data/units.toml is valid"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i128, d: i128) -> Rational {
        Rational::new(n, d).unwrap()
    }

    #[test]
    fn rational_normalizes_and_computes() {
        assert_eq!(r(2, -4), r(-1, 2));
        assert_eq!(r(1, 2).checked_add(r(1, 3)), Some(r(5, 6)));
        assert_eq!(r(2, 3).checked_mul(r(3, 4)), Some(r(1, 2)));
        assert_eq!(r(1, 2).checked_div(r(1, 4)), Some(r(2, 1)));
        assert_eq!(r(1, 2).checked_div(Rational::ZERO), None);
        assert_eq!(r(10, 1).checked_powi(-2), Some(r(1, 100)));
        assert_eq!(Rational::new(1, 0), None);
        assert_eq!(Rational::parse("1/1000"), Some(r(1, 1000)));
        assert_eq!(Rational::parse("x"), None);
        assert_eq!(r(i128::MAX, 1).checked_mul(r(2, 1)), None);
    }

    #[test]
    fn builtin_parses_and_has_the_bases() {
        assert_eq!(builtin().bases(), ["s", "B", "req", "msg", "evt", "op"]);
    }

    #[test]
    fn scales_are_exact() {
        let t = builtin();
        assert_eq!(t.lookup("ms").unwrap().scale, r(1, 1000));
        assert_eq!(t.lookup("us").unwrap().scale, r(1, 1_000_000));
        assert_eq!(t.lookup("min").unwrap().scale, r(60, 1));
        assert_eq!(t.lookup("d").unwrap().scale, r(86400, 1));
        assert_eq!(t.lookup("KiB").unwrap().scale, r(1024, 1));
        assert_eq!(t.lookup("TiB").unwrap().scale, r(1 << 40, 1));
        assert_eq!(t.lookup("%").unwrap().scale, r(1, 100));
    }

    #[test]
    fn dimension_equality() {
        let t = builtin();
        assert_eq!(t.lookup("ms").unwrap().dim, t.lookup("h").unwrap().dim);
        assert_ne!(t.lookup("req").unwrap().dim, t.lookup("msg").unwrap().dim);
        assert_eq!(t.lookup("%").unwrap().dim, Dimension::zero(t.bases().len()));
        let rate = t.resolve("req/s").unwrap();
        assert_eq!(
            rate.dim,
            t.base_dim("req")
                .unwrap()
                .div(&t.base_dim("s").unwrap())
                .unwrap()
        );
        assert_eq!(t.resolve("req/ms").unwrap().scale, r(1000, 1));
        assert_ne!(
            t.resolve("req/s").unwrap().dim,
            t.resolve("msg/s").unwrap().dim
        );
    }

    #[test]
    fn spellings() {
        let t = builtin();
        assert!(t.resolve("KiB/req").is_ok());
        assert!(t.resolve("%/s").is_ok());
        assert!(t.resolve("KiB/min").is_ok());
        assert_eq!(t.lookup("kB"), Err(UnitError::Unknown("kB".into())));
        assert!(t.lookup("d").is_ok());
        assert_eq!(t.lookup("ds"), Err(UnitError::Unknown("ds".into())));
        assert_eq!(t.class(&t.resolve("KiB/min").unwrap().dim), "Rate");
        assert_eq!(t.class(&t.resolve("%/s").unwrap().dim), "Rate");
        assert_eq!(t.class(&t.resolve("KiB/req").unwrap().dim), "Compound");
        assert_eq!(t.class(&t.lookup("op").unwrap().dim), "Count");
        assert_eq!(t.class(&t.lookup("%").unwrap().dim), "Ratio");
        assert!(t.resolve("ms/s").is_err());
        assert!(t.resolve("%/%").is_err());
        assert!(t.resolve("furlong").is_err());
        assert!(t.resolve("").is_err());
    }

    #[test]
    fn whole_symbol_wins_over_prefix() {
        let t = builtin();
        // `min` is the minute, never milli-`in`; `m` alone is no unit.
        assert_eq!(t.lookup("min").unwrap().scale, r(60, 1));
        assert!(t.lookup("m").is_err());
    }

    #[test]
    fn pack_fragment_adds_a_def_row() {
        let frag = "[[unit]]\nsymbol = \"wk\"\ndef = \"d\"\nscale = \"7\"\n";
        let t = UnitTable::load(CORE, &[frag]).unwrap();
        assert_eq!(t.lookup("wk").unwrap().scale, r(604_800, 1));
        assert_eq!(t.lookup("wk").unwrap().dim, t.lookup("s").unwrap().dim);
    }

    #[test]
    fn duplicate_symbol_is_a_build_failure() {
        let frag = "[[unit]]\nsymbol = \"min\"\ndef = \"s\"\nscale = \"61\"\n";
        assert_eq!(
            UnitTable::load(CORE, &[frag]).unwrap_err(),
            UnitError::Duplicate("min".into())
        );
        let twice =
            "[[unit]]\nsymbol = \"a\"\ndef = \"s\"\n[[unit]]\nsymbol = \"a\"\ndef = \"s\"\n";
        assert!(matches!(
            UnitTable::load(CORE, &[twice]),
            Err(UnitError::Duplicate(_))
        ));
    }

    #[test]
    fn base_row_in_a_fragment_is_refused() {
        let frag = "[[unit]]\nsymbol = \"rad\"\nbase = \"rad\"\n";
        assert_eq!(
            UnitTable::load(CORE, &[frag]).unwrap_err(),
            UnitError::BaseRowInFragment("rad".into())
        );
    }

    #[test]
    fn def_may_name_only_earlier_rows() {
        let bad_ref = "[[unit]]\nsymbol = \"a\"\ndef = \"later\"\n";
        assert!(matches!(
            UnitTable::load(CORE, &[bad_ref]),
            Err(UnitError::Malformed(_))
        ));
        assert!(matches!(
            UnitTable::load("not toml [", &[]),
            Err(UnitError::Malformed(_))
        ));
    }

    #[test]
    fn def_expressions() {
        let core = "[[unit]]\nsymbol=\"s\"\nbase=\"s\"\n[[unit]]\nsymbol=\"B\"\nbase=\"B\"\n\
                    [[unit]]\nsymbol=\"Bps\"\ndef=\"B/s\"\n[[unit]]\nsymbol=\"s2\"\ndef=\"s^2\"\n";
        let t = UnitTable::load(core, &[]).unwrap();
        let bps = t.lookup("Bps").unwrap();
        assert_eq!(
            bps.dim,
            t.base_dim("B")
                .unwrap()
                .div(&t.base_dim("s").unwrap())
                .unwrap()
        );
        let s = t.base_dim("s").unwrap();
        assert_eq!(t.lookup("s2").unwrap().dim, s.mul(&s).unwrap());
    }
}
