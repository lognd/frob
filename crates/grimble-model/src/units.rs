//! The unit table: dimension vectors of rational exponents and exact rational scales.
//!
//! One TOML file (`data/units.toml`, embedded with `include_str!`, so cargo tracks it as a
//! build input) defines base dimensions, prefix families and unit rows. A pack fragment may add
//! `def` rows; it may not add a base row (only the opt-in `std.units.si` pack, see [`si`], may), and a
//! duplicate symbol is an error.

// frob:ticket 01MA302DSKXRE1B3664Y611T7C

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use thiserror::Error;

use crate::ast::Quantity;

const CORE: &str = include_str!("../data/units.toml");
const SI: &str = include_str!("../data/units-si.toml");

/// The id a model writes in `pack NAME { ref "std.units.si"; }` to load the SI unit pack (slice QZ8).
pub const SI_PACK: &str = "std.units.si";

/// The log-unit symbols that are refused by name (UNIT015): log units are views of linear quantities and
/// the views are not built, so none may be read as a plain dimensionless unit.
const LOG_SYMBOLS: [&str; 9] = ["dB", "dBm", "dBW", "dBV", "dBu", "dBi", "dBc", "dBFS", "Np"];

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

    /// Parse a decimal as the lexer writes it, `12` or `12.5`, exactly. `None` when the digits
    /// or the power of ten do not fit `i128`, or the text is not a plain decimal.
    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    pub fn parse_decimal(text: &str) -> Option<Self> {
        let (int, frac) = text.split_once('.').unwrap_or((text, "0"));
        if int.is_empty()
            || frac.is_empty()
            || !int.bytes().all(|b| b.is_ascii_digit())
            || !frac.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let num: i128 = format!("{int}{frac}").parse().ok()?;
        let den = 10_i128.checked_pow(u32::try_from(frac.len()).ok()?)?;
        Self::new(num, den)
    }

    /// Checked difference.
    pub fn checked_sub(self, o: Self) -> Option<Self> {
        self.checked_add(Self::new(o.num.checked_neg()?, o.den)?)
    }

    /// Exact order. Never overflows: it compares integer parts, then recurses on the
    /// reciprocals of the fractional parts (a continued-fraction walk).
    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    #[allow(clippy::many_single_char_names)]
    pub fn exact_cmp(self, o: Self) -> Ordering {
        let (mut a, mut b, mut c, mut d) = (self.num, self.den, o.num, o.den);
        let mut flip = false;
        loop {
            let (qa, qc) = (a.div_euclid(b), c.div_euclid(d));
            if qa != qc {
                let ord = qa.cmp(&qc);
                return if flip { ord.reverse() } else { ord };
            }
            let (ra, rc) = (a.rem_euclid(b), c.rem_euclid(d));
            let ord = match (ra == 0, rc == 0) {
                (true, true) => return Ordering::Equal,
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                (false, false) => {
                    // ra/b vs rc/d, both in (0, 1): compare b/ra vs d/rc, order reversed.
                    (a, b, c, d) = (b, ra, d, rc);
                    flip = !flip;
                    continue;
                }
            };
            return if flip { ord.reverse() } else { ord };
        }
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

/// A dimension: one rational exponent per base, in the table's base order. A vector is as wide as its table's
/// bases, and a missing trailing exponent is zero, so a dimension of the core table equals the same dimension of
/// the table with the SI pack loaded.
#[derive(Clone, Eq, Debug)]
pub struct Dimension(Vec<Rational>);

impl PartialEq for Dimension {
    // frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF
    fn eq(&self, o: &Self) -> bool {
        let n = self.0.len().max(o.0.len());
        (0..n).all(|i| {
            self.0.get(i).copied().unwrap_or(Rational::ZERO)
                == o.0.get(i).copied().unwrap_or(Rational::ZERO)
        })
    }
}

impl Dimension {
    pub(crate) fn zero(n: usize) -> Self {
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
    // frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF
    pub fn mul(&self, o: &Self) -> Option<Self> {
        let at = |d: &Self, i: usize| d.0.get(i).copied().unwrap_or(Rational::ZERO);
        let v = (0..self.0.len().max(o.0.len()))
            .map(|i| at(self, i).checked_add(at(o, i)))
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
    /// A log-unit symbol (`dB`, `dBm`), refused by name until log views are built (rule `UNIT015`).
    #[error("`{0}` is a log unit, and log units are not built")]
    LogUnit(String),
    /// A quantity does not fit exact `i128` rational arithmetic (rule `UNIT004`).
    #[error("`{0}` does not fit exact arithmetic")]
    Overflow(String),
}

/// A quantity resolved to an exact rational in base units and its dimension.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Exact {
    /// The magnitude in base units.
    pub value: Rational,
    /// The dimension.
    pub dim: Dimension,
}

impl Exact {
    /// Product: magnitudes multiply, dimensions add. `None` on overflow.
    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    pub fn checked_mul(&self, o: &Self) -> Option<Self> {
        Some(Self {
            value: self.value.checked_mul(o.value)?,
            dim: self.dim.mul(&o.dim)?,
        })
    }

    /// Quotient: magnitudes divide, dimensions subtract. `None` on overflow or a zero divisor.
    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    pub fn checked_div(&self, o: &Self) -> Option<Self> {
        Some(Self {
            value: self.value.checked_div(o.value)?,
            dim: self.dim.div(&o.dim)?,
        })
    }

    /// Sum; `None` on overflow or when the dimensions differ.
    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    pub fn checked_add(&self, o: &Self) -> Option<Self> {
        (self.dim == o.dim).then_some(())?;
        Some(Self {
            value: self.value.checked_add(o.value)?,
            dim: self.dim.clone(),
        })
    }

    /// Difference; `None` on overflow or when the dimensions differ.
    // frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY
    pub fn checked_sub(&self, o: &Self) -> Option<Self> {
        (self.dim == o.dim).then_some(())?;
        Some(Self {
            value: self.value.checked_sub(o.value)?,
            dim: self.dim.clone(),
        })
    }

    /// Exact comparison. `None` (Unknown) when the dimensions differ; never a float, never
    /// wrong on overflow.
    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    pub fn compare(&self, o: &Self) -> Option<Ordering> {
        (self.dim == o.dim).then(|| self.value.exact_cmp(o.value))
    }
}

impl Quantity {
    /// Resolve to an exact magnitude in base units and a dimension. A bare number is
    /// dimensionless at scale one.
    ///
    /// # Errors
    /// `Unknown` for an unresolvable unit; `Overflow` when the number or its product with the
    /// unit scale does not fit `i128` rationals, so the caller reports `UNIT004` and treats the
    /// value as Unknown.
    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    pub fn to_base(&self, table: &UnitTable) -> Result<Exact, UnitError> {
        let overflow = || UnitError::Overflow(format!("{} {}", self.number, self.unit));
        let n = Rational::parse_decimal(&self.number).ok_or_else(overflow)?;
        if self.unit.is_empty() {
            return Ok(Exact {
                value: n,
                dim: Dimension::zero(table.bases().len()),
            });
        }
        let r = table.resolve(&self.unit)?;
        let at = n.checked_mul(r.scale).ok_or_else(overflow)?;
        let offset = table
            .offset(crate::unit_expr::unbracket(&self.unit))
            .unwrap_or(Rational::ZERO);
        Ok(Exact {
            value: at.checked_add(offset).ok_or_else(overflow)?,
            dim: r.dim,
        })
    }
}

#[derive(Debug, Clone)]
struct Row {
    dim: Dimension,
    scale: Rational,
    si: bool,
    binary: bool,
    kind: Option<String>,
    /// Added after scaling: value in def units = magnitude * scale + offset (zero for linear rows).
    offset: Rational,
}

/// A registered kind: what separates quantities of equal dimension.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Kind {
    /// The kind name, `duration`.
    pub name: String,
    /// A position, not an amount: refused in a sum or product unless a `[[kind_op]]` row allows it.
    pub absolute: bool,
    /// The literal syntax that carries this kind (`date`), if any.
    pub literal: Option<String>,
    /// The one dimension every unit of this kind has, if the kind pins one.
    pub dim: Option<Dimension>,
}

/// Why two kinds do not combine (rule `UNIT006` words the first).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KindError {
    /// An absolute operand where no table row allows the operation.
    Absolute(String),
    /// Two different kinds in a sum.
    Mismatch(String, String),
}

/// A registered `bound` / clause metric: the dimension a quantity must have in that slot.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Metric {
    /// The metric name as written, `latency`.
    pub name: String,
    /// The canonical unit expression the fix-it writes, `s` or `req/s`.
    pub example: String,
    /// The canonical dimension.
    pub dim: Dimension,
    /// Every accepted dimension (the canonical one first); `rate` registers `req/s`, `B/s`, `%/s` and more.
    pub accepts: Vec<Dimension>,
    /// What the metric measures, as the message words it: `duration`, `size`, `rate`, `count`.
    pub noun: String,
}

/// The loaded table.
#[derive(Debug, Clone)]
pub struct UnitTable {
    bases: Vec<String>,
    /// The base symbols that count things (`req`, `msg`), marked `count = true` in the core table.
    counts: Vec<String>,
    rows: BTreeMap<String, Row>,
    metrics: BTreeMap<String, Metric>,
    kinds: BTreeMap<String, Kind>,
    kind_ops: BTreeMap<(String, char, String), String>,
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

/// Read a rational from a string (`"1/3"`, `"-273.15"`), an integer or a float (by its shortest
/// decimal text, so `273.15` is exactly 27315/100).
// frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
fn read_rational(v: &toml::Value) -> Option<Rational> {
    let text = match v {
        toml::Value::String(s) => s.trim().to_string(),
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(f) => f.to_string(),
        _ => return None,
    };
    let (neg, body) = text
        .strip_prefix('-')
        .map_or((false, text.as_str()), |b| (true, b));
    let n = if body.contains('/') {
        Rational::parse(body)?
    } else {
        Rational::parse_decimal(body)?
    };
    if neg {
        Rational::ZERO.checked_sub(n)
    } else {
        Some(n)
    }
}

// frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
fn read_offset(u: &toml::Table, sym: &str) -> Result<Rational, UnitError> {
    u.get("offset").map_or(Ok(Rational::ZERO), |v| {
        read_rational(v).map_or_else(|| bad(format!("bad offset for `{sym}`")), Ok)
    })
}

/// Refuse a unit row whose `pi` is not 0 (regolith's `pi^pi` factor has no place in this table),
/// naming the line of the `pi` key.
// frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
fn refuse_pi(src: &str, doc: &toml::Table) -> Result<(), UnitError> {
    for u in rows_of(doc, "unit")? {
        let Some(pi) = u.get("pi") else { continue };
        if pi.as_integer() == Some(0) {
            continue;
        }
        let sym = str_field(u, "symbol")?.unwrap_or("?");
        let line = pi_line(src, sym);
        return bad(format!(
            "unit row `{sym}` has `pi = {pi}` (line {line})\n  here: `{sym}`, line {line}\n  wants: `pi = 0` or no `pi` key, because grimble's table has no pi factor\n  got: `pi = {pi}`\n  fix: delete the `pi` line and fold the factor into an exact `scale`\n  see: docs/design/grimble/types-quartzite.md (section 5, scaled units)"
        ));
    }
    Ok(())
}

/// The 1-based line of the `pi` key in the row whose `symbol` is `sym` (its symbol line if none).
// frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
fn pi_line(src: &str, sym: &str) -> usize {
    let mut at = 0;
    let mut in_row = false;
    for (i, l) in src.lines().enumerate() {
        let t = l.trim();
        if t.starts_with("[[") {
            in_row = false;
        }
        let key = t.split_once('=').map(|(k, v)| (k.trim(), v.trim()));
        match key {
            Some(("symbol", v)) if v.trim_matches('"') == sym => {
                in_row = true;
                at = i + 1;
            }
            Some(("pi", _)) if in_row => return i + 1,
            _ => {}
        }
    }
    at.max(1)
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
    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    pub fn load(core: &str, fragments: &[&str]) -> Result<Self, UnitError> {
        Self::load_with(core, fragments, false)
    }

    /// [`load`](Self::load), where `bases` lets a fragment add base rows (the SI pack's `m`, `g`, `A`, `K`).
    // frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF
    fn load_with(core: &str, fragments: &[&str], bases: bool) -> Result<Self, UnitError> {
        let mut t = Self {
            bases: Vec::new(),
            counts: Vec::new(),
            rows: BTreeMap::new(),
            metrics: BTreeMap::new(),
            kinds: BTreeMap::new(),
            kind_ops: BTreeMap::new(),
            si: Vec::new(),
            binary: Vec::new(),
        };
        let doc: toml::Table = core
            .parse()
            .map_err(|e| UnitError::Malformed(format!("{e}")))?;
        refuse_pi(core, &doc)?;
        t.add_prefixes(&doc)?;
        t.add_units(&doc, true)?;
        t.add_metrics(&doc)?;
        t.add_kinds(&doc)?;
        for f in fragments {
            let doc: toml::Table = f
                .parse()
                .map_err(|e| UnitError::Malformed(format!("{e}")))?;
            refuse_pi(f, &doc)?;
            if !rows_of(&doc, "prefix")?.is_empty() {
                return bad("a pack fragment may not add prefixes");
            }
            t.add_units(&doc, bases)?;
            t.add_metrics(&doc)?;
            t.add_kinds(&doc)?;
        }
        t.check_kinds()?;
        Ok(t)
    }

    /// Add `[[metric]]` rows (`name`, `dim`, optional `accepts` list and `noun`).
    // frob:ticket 01MA302GTR90HTBSVJ6A70Q0VR
    fn add_metrics(&mut self, doc: &toml::Table) -> Result<(), UnitError> {
        for m in rows_of(doc, "metric")? {
            let name = need(m, "name")?.to_string();
            if self.metrics.contains_key(&name) {
                return Err(UnitError::Duplicate(format!("metric {name}")));
            }
            let example = need(m, "dim")?.to_string();
            let dim = self.eval_def(&example)?.0;
            let mut accepts = vec![dim.clone()];
            match m.get("accepts") {
                None => {}
                Some(toml::Value::Array(a)) => {
                    for v in a {
                        let Some(e) = v.as_str() else {
                            return bad(format!("`accepts` of `{name}` holds strings"));
                        };
                        let d = self.eval_def(e)?.0;
                        if !accepts.contains(&d) {
                            accepts.push(d);
                        }
                    }
                }
                Some(_) => return bad(format!("`accepts` of `{name}` must be an array")),
            }
            let noun = str_field(m, "noun")?.unwrap_or("quantity").to_string();
            self.metrics.insert(
                name.clone(),
                Metric {
                    name,
                    example,
                    dim,
                    accepts,
                    noun,
                },
            );
        }
        Ok(())
    }

    /// Add a model-file alias (`unit sprint = 14d;`) as a row that takes no prefixes. The
    /// alias carries `kind` (an alias of one duration symbol is still a duration).
    ///
    /// # Errors
    /// `Duplicate` when `name` already resolves to a table symbol or an earlier alias.
    // frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    pub fn add_alias(
        &mut self,
        name: &str,
        r: Resolved,
        kind: Option<String>,
    ) -> Result<(), UnitError> {
        if self.lookup(name).is_ok() {
            return Err(UnitError::Duplicate(name.to_string()));
        }
        self.rows.insert(
            name.to_string(),
            Row {
                dim: r.dim,
                scale: r.scale,
                si: false,
                binary: false,
                kind,
                offset: Rational::ZERO,
            },
        );
        Ok(())
    }

    /// The registered metric named `name`, or `None` (rule `UNIT007`).
    // frob:ticket 01MA302GTR90HTBSVJ6A70Q0VR
    pub fn metric(&self, name: &str) -> Option<&Metric> {
        self.metrics.get(name)
    }

    /// The registered metric names, sorted.
    // frob:ticket 01MA302GTR90HTBSVJ6A70Q0VR
    pub fn metric_names(&self) -> Vec<&str> {
        self.metrics.keys().map(String::as_str).collect()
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

    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    fn add_units(&mut self, doc: &toml::Table, core: bool) -> Result<(), UnitError> {
        for u in rows_of(doc, "unit")? {
            let sym = need(u, "symbol")?.to_string();
            if self.rows.contains_key(&sym) {
                return Err(UnitError::Duplicate(sym));
            }
            let offset = read_offset(u, &sym)?;
            let scale = match str_field(u, "scale")? {
                None => Rational::ONE,
                Some(s) => {
                    Rational::parse(s).map_or_else(|| bad(format!("bad scale for `{sym}`")), Ok)?
                }
            };
            let (dim, scale) = match (str_field(u, "base")?, str_field(u, "def")?) {
                (Some(_), _) if !core => return Err(UnitError::BaseRowInFragment(sym)),
                (Some(b), None) => {
                    if u.get("count").and_then(toml::Value::as_bool) == Some(true) {
                        self.counts.push(b.to_string());
                    }
                    (self.new_base(b), scale)
                }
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
                    kind: str_field(u, "kind")?.map(str::to_string),
                    offset,
                },
            );
        }
        Ok(())
    }

    /// Add `[[kind]]` rows (`name`, `absolute`, `literal`) and `[[kind_op]]` rows (`a`, `op`, `b`, `result`).
    // frob:ticket 01MA302HQCVSXD6GHY40646PX3
    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    fn add_kinds(&mut self, doc: &toml::Table) -> Result<(), UnitError> {
        for k in rows_of(doc, "kind")? {
            let name = need(k, "name")?.to_string();
            let absolute = match k.get("absolute") {
                None => false,
                Some(toml::Value::Boolean(b)) => *b,
                Some(_) => return bad(format!("`absolute` of kind `{name}` must be a boolean")),
            };
            let literal = str_field(k, "literal")?.map(str::to_string);
            let dim = match str_field(k, "dim")? {
                None => None,
                Some(e) => Some(self.eval_def(e)?.0),
            };
            let kind = Kind {
                name: name.clone(),
                absolute,
                literal,
                dim,
            };
            if self.kinds.insert(name.clone(), kind).is_some() {
                return Err(UnitError::Duplicate(format!("kind {name}")));
            }
        }
        for o in rows_of(doc, "kind_op")? {
            let op = match need(o, "op")? {
                "+" | "add" => '+',
                "-" | "sub" => '-',
                "*" | "mul" => '*',
                "/" | "div" => '/',
                other => {
                    return bad(format!(
                        "kind_op `op` is one of + - * / or add sub mul div, found `{other}`"
                    ));
                }
            };
            let key = (need(o, "a")?.to_string(), op, need(o, "b")?.to_string());
            let result = need(o, "result")?.to_string();
            if self.kind_ops.insert(key.clone(), result).is_some() {
                return Err(UnitError::Duplicate(format!(
                    "kind_op {} {} {}",
                    key.0, key.1, key.2
                )));
            }
        }
        Ok(())
    }

    /// Every kind a unit row or `[[kind_op]]` row names is a registered kind.
    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    fn check_kinds(&self) -> Result<(), UnitError> {
        let known = |k: &str| self.kinds.contains_key(k);
        for (sym, r) in &self.rows {
            let Some(k) = r.kind.as_deref() else { continue };
            let Some(kind) = self.kinds.get(k) else {
                return bad(format!("unit `{sym}` names unregistered kind `{k}`"));
            };
            if kind.dim.as_ref().is_some_and(|d| *d != r.dim) {
                return bad(format!(
                    "unit `{sym}` is of kind `{k}`, which pins another dimension than `{}`",
                    self.describe(&r.dim)
                ));
            }
        }
        for ((a, _, b), res) in &self.kind_ops {
            for k in [a, b, res] {
                if !known(k) {
                    return bad(format!("kind_op names unregistered kind `{k}`"));
                }
            }
        }
        Ok(())
    }

    /// The registered kind names, sorted.
    // frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
    pub fn kind_names(&self) -> Vec<&str> {
        self.kinds.keys().map(String::as_str).collect()
    }

    /// The kind of a unit as written, or `None` for a kind-free unit (a compound `a/b` is kind-free).
    // frob:ticket 01MA302HQCVSXD6GHY40646PX3
    pub fn unit_kind(&self, unit: &str) -> Option<&str> {
        let unit = crate::unit_expr::unbracket(unit);
        if crate::unit_expr::is_compound(unit) {
            return None;
        }
        if let Some(r) = self.rows.get(unit) {
            return r.kind.as_deref();
        }
        let split = |fam: &[(String, Rational)], want_binary: bool| {
            fam.iter().find_map(|(p, _)| {
                let row = self.rows.get(unit.strip_prefix(p.as_str())?)?;
                (if want_binary { row.binary } else { row.si }).then_some(row.kind.as_deref())
            })
        };
        split(&self.binary, true)
            .or_else(|| split(&self.si, false))
            .flatten()
    }

    /// The kind a literal syntax carries (`date` is `instant`).
    // frob:ticket 01MA302HQCVSXD6GHY40646PX3
    pub fn literal_kind(&self, literal: &str) -> Option<&str> {
        self.kinds
            .values()
            .find(|k| k.literal.as_deref() == Some(literal))
            .map(|k| k.name.as_str())
    }

    /// The kind of `a op b`: a `[[kind_op]]` row first, else the fallback (an absolute operand is
    /// refused; `+` and `-` of one kind keep it; `*` and `/` are kind-free). `None` is kind-free.
    ///
    /// # Errors
    /// `Absolute` for an absolute operand with no row; `Mismatch` for two kinds in a sum.
    // frob:ticket 01MA302HQCVSXD6GHY40646PX3
    pub fn kind_op(
        &self,
        a: Option<&str>,
        op: char,
        b: Option<&str>,
    ) -> Result<Option<String>, KindError> {
        if let (Some(x), Some(y)) = (a, b)
            && let Some(r) = self.kind_ops.get(&(x.to_string(), op, y.to_string()))
        {
            return Ok(Some(r.clone()));
        }
        for k in [a, b].into_iter().flatten() {
            if self.kinds.get(k).is_some_and(|d| d.absolute) {
                return Err(KindError::Absolute(k.to_string()));
            }
        }
        if matches!(op, '*' | '/') {
            return Ok(None);
        }
        match (a, b) {
            (Some(x), Some(y)) if x != y => Err(KindError::Mismatch(x.to_string(), y.to_string())),
            (Some(x), _) | (_, Some(x)) => Ok(Some(x.to_string())),
            (None, None) => Ok(None),
        }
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

    /// The count bases (`req`, `msg`) in which `a` and `b` differ when they differ in nothing else, else `None`.
    /// Two dimensions that differ only this way are UNIT010 (no conversion), never UNIT002.
    // frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
    #[must_use]
    pub fn count_difference(&self, a: &Dimension, b: &Dimension) -> Option<Vec<&str>> {
        let mut differing = Vec::new();
        for ((base, x), y) in self.bases.iter().zip(a.exponents()).zip(b.exponents()) {
            if x == y {
                continue;
            }
            if !self.counts.contains(base) {
                return None;
            }
            differing.push(base.as_str());
        }
        (!differing.is_empty()).then_some(differing)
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
            .ok_or_else(|| {
                if LOG_SYMBOLS.contains(&symbol) {
                    UnitError::LogUnit(symbol.to_string())
                } else {
                    UnitError::Unknown(symbol.to_string())
                }
            })
    }

    /// Resolve a unit as written in a quantity: a symbol, a compound (`a/b`, or the bracket
    /// form `[a/(b*c)]`). A compound whose dimension cancels to nothing (`ms/s`) is not a unit.
    ///
    /// # Errors
    /// `Unknown` for an unresolvable symbol, a malformed compound or a cancelled compound.
    // frob:ticket 01MA302DSKXRE1B3664Y611T7C
    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    pub fn resolve(&self, unit: &str) -> Result<Resolved, UnitError> {
        let unknown = || UnitError::Unknown(unit.to_string());
        if !crate::unit_expr::is_compound(unit) {
            return self.lookup(crate::unit_expr::unbracket(unit));
        }
        let r = crate::unit_expr::resolve_compound(self, unit).ok_or_else(unknown)?;
        if r.dim.is_dimensionless() {
            return Err(unknown());
        }
        Ok(r)
    }

    /// The coarse family of a dimension, as the checker words it: `Time`, `Size`, `Count`,
    /// `Ratio` (dimensionless), `Rate` (a count, size or ratio per time) or `Compound`.
    // frob:ticket 01MA302DSKXRE1B3664Y611T7C
    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    pub fn class(&self, dim: &Dimension) -> &'static str {
        const COUNTS: [&str; 4] = ["req", "msg", "evt", "op"];
        let one = |b: &str| self.base_dim(b);
        let is_count = |d: &Dimension| COUNTS.iter().any(|c| one(c).as_ref() == Some(d));
        let (Some(time), Some(size)) = (one("s"), one("bit")) else {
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

    /// The dimension of the named base alone; a row symbol that is not a base (`B` is 8 `bit`)
    /// gives that row's dimension; `None` for an unknown name.
    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    pub fn base_dim(&self, base: &str) -> Option<Dimension> {
        let Some(at) = self.bases.iter().position(|b| b == base) else {
            return self.rows.get(base).map(|r| r.dim.clone());
        };
        Some(Dimension::unit_base(self.bases.len(), at))
    }

    /// The additive offset of a row (`degC`), zero for a linear row; `None` for a non-row symbol.
    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    pub fn offset(&self, symbol: &str) -> Option<Rational> {
        self.rows.get(symbol).map(|r| r.offset)
    }
}

/// Levenshtein distance between two symbols.
pub(crate) fn edit_distance(a: &str, b: &str) -> usize {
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

/// The built-in table with the `std.units.si` pack loaded, parsed once.
///
/// # Panics
/// Never at run time: a malformed `data/units-si.toml` fails the unit tests.
// frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF
pub fn si() -> &'static UnitTable {
    static T: OnceLock<UnitTable> = OnceLock::new();
    T.get_or_init(|| UnitTable::load_with(CORE, &[SI], true).expect("data/units-si.toml is valid"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i128, d: i128) -> Rational {
        Rational::new(n, d).unwrap()
    }

    impl UnitTable {
        /// Scale of `unit` measured in bytes (`B`), for the size tests.
        fn to_bytes(&self, unit: &str) -> Rational {
            let per = self.lookup(unit).unwrap().scale;
            per.checked_div(self.lookup("B").unwrap().scale).unwrap()
        }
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

    fn q(number: &str, unit: &str) -> Exact {
        let span = crate::span::Span::default();
        Quantity {
            number: number.into(),
            unit: unit.into(),
            span,
        }
        .to_base(builtin())
        .unwrap()
    }

    // frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
    #[test]
    fn exact_comparison_without_floats() {
        use Ordering::*;
        assert_eq!(q("1500", "ms").compare(&q("2", "s")), Some(Less));
        assert_eq!(q("1000", "ms").compare(&q("1", "s")), Some(Equal));
        assert_eq!(q("0.1", "s").compare(&q("100", "ms")), Some(Equal));
        assert_eq!(q("2", "s").compare(&q("1", "KiB")), None);
    }

    // frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
    #[test]
    fn rates_times_durations_are_counts() {
        use Ordering::*;
        let rate = q("100", "req/s");
        let got = rate.checked_mul(&q("30", "s")).unwrap();
        assert_eq!(got.value, r(3000, 1));
        assert_eq!(got.dim, builtin().base_dim("req").unwrap());
        assert_eq!(got.compare(&q("3000", "req")), Some(Equal));
    }

    // frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
    #[test]
    fn sums_and_quotients_are_exact() {
        use Ordering::*;
        assert_eq!(
            q("1", "h").checked_add(&q("30", "min")).unwrap().value,
            r(5400, 1)
        );
        assert!(q("1", "s").checked_add(&q("1", "B")).is_none());
        // 0.1 + 0.2 == 0.3 exactly, which no binary float gives.
        let sum = q("0.1", "s").checked_add(&q("0.2", "s")).unwrap();
        assert_eq!(sum.compare(&q("0.3", "s")), Some(Equal));
        assert_eq!(q("1", "s").checked_div(&q("0", "s")), None);
    }

    #[test]
    fn overflow_is_an_error_not_a_panic() {
        let big = "9".repeat(60);
        let span = crate::span::Span::default();
        let mk = |n: &str, u: &str| Quantity {
            number: n.into(),
            unit: u.into(),
            span,
        };
        assert!(matches!(
            mk(&big, "s").to_base(builtin()),
            Err(UnitError::Overflow(_))
        ));
        // 10^38 fits i128 as a number but not once scaled by a tebi.
        let near = format!("1{}", "0".repeat(38));
        assert!(matches!(
            mk(&near, "TiB").to_base(builtin()),
            Err(UnitError::Overflow(_))
        ));
        assert!(matches!(
            mk("1.", "s").to_base(builtin()),
            Err(UnitError::Overflow(_))
        ));
        assert!(matches!(
            mk("5", "parsec").to_base(builtin()),
            Err(UnitError::Unknown(_))
        ));
        let huge = Exact {
            value: r(i128::MAX, 1),
            dim: builtin().base_dim("s").unwrap(),
        };
        assert!(huge.checked_mul(&huge).is_none());
        assert!(huge.checked_add(&huge).is_none());
    }

    #[test]
    fn decimals_parse_exactly() {
        assert_eq!(Rational::parse_decimal("12.5"), Some(r(25, 2)));
        assert_eq!(Rational::parse_decimal("0.001"), Some(r(1, 1000)));
        assert_eq!(Rational::parse_decimal("7"), Some(r(7, 1)));
        assert_eq!(Rational::parse_decimal(""), None);
        assert_eq!(Rational::parse_decimal("-1"), None);
        assert_eq!(Rational::parse_decimal("1e3"), None);
    }

    proptest::proptest! {
        #[test]
        fn rational_round_trips(n in -1_000_000_i64..1_000_000, d in 1_i64..1_000_000) {
            let a = r(i128::from(n), i128::from(d));
            let b = r(7, 13);
            let sum = a.checked_add(b).unwrap();
            proptest::prop_assert_eq!(sum.checked_sub(b), Some(a));
            if !b.is_zero() {
                proptest::prop_assert_eq!(a.checked_mul(b).unwrap().checked_div(b), Some(a));
            }
            proptest::prop_assert_eq!(Rational::parse(&format!("{}/{}", a.num(), a.den())), Some(a));
        }

        #[test]
        fn decimal_round_trips(i in 0_u64..1_000_000_000, f in 0_u32..1_000_000) {
            let text = format!("{i}.{f:06}");
            let v = Rational::parse_decimal(&text).unwrap();
            let back = v.checked_mul(r(1_000_000, 1)).unwrap();
            proptest::prop_assert_eq!(back.den(), 1);
            proptest::prop_assert_eq!(back.num(), i128::from(i) * 1_000_000 + i128::from(f));
        }

        #[test]
        fn order_matches_cross_multiplication(
            a in -1_000_000_i64..1_000_000, b in 1_i64..100_000,
            c in -1_000_000_i64..1_000_000, d in 1_i64..100_000,
        ) {
            let (x, y) = (r(i128::from(a), i128::from(b)), r(i128::from(c), i128::from(d)));
            let want = (i128::from(a) * i128::from(d)).cmp(&(i128::from(c) * i128::from(b)));
            proptest::prop_assert_eq!(x.exact_cmp(y), want);
            proptest::prop_assert_eq!(y.exact_cmp(x), want.reverse());
        }

        #[test]
        fn order_never_panics_at_the_extremes(
            a in proptest::num::i128::ANY, b in 1_i128..=i128::MAX,
            c in proptest::num::i128::ANY, d in 1_i128..=i128::MAX,
        ) {
            if let (Some(x), Some(y)) = (Rational::new(a, b), Rational::new(c, d)) {
                proptest::prop_assert_eq!(x.exact_cmp(y), y.exact_cmp(x).reverse());
                proptest::prop_assert_eq!(x.exact_cmp(x), Ordering::Equal);
            }
        }
    }

    // frob:tests crates/grimble-model/src/units.rs::UnitTable.count_difference
    #[test]
    fn count_difference_names_only_count_bases() {
        let t = builtin();
        let dim = |u: &str| t.resolve(u).unwrap().dim;
        assert_eq!(
            t.count_difference(&dim("req/s"), &dim("msg/s")),
            Some(vec!["req", "msg"])
        );
        assert_eq!(t.count_difference(&dim("req/s"), &dim("req/s")), None);
        assert_eq!(t.count_difference(&dim("req/s"), &dim("B/s")), None);
        assert_eq!(t.count_difference(&dim("s"), &dim("MiB")), None);
        assert_eq!(
            t.count_difference(&dim("s"), &dim("req*s")),
            Some(vec!["req"])
        );
    }

    #[test]
    fn builtin_parses_and_has_the_bases() {
        assert_eq!(builtin().bases(), ["s", "bit", "req", "msg", "evt", "op"]);
    }

    #[test]
    fn scales_are_exact() {
        let t = builtin();
        assert_eq!(t.lookup("ms").unwrap().scale, r(1, 1000));
        assert_eq!(t.lookup("us").unwrap().scale, r(1, 1_000_000));
        assert_eq!(t.lookup("min").unwrap().scale, r(60, 1));
        assert_eq!(t.lookup("d").unwrap().scale, r(86400, 1));
        assert_eq!(t.lookup("KiB").unwrap().scale, r(8 * 1024, 1));
        assert_eq!(t.lookup("TiB").unwrap().scale, r(8 << 40, 1));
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
        assert_eq!(t.lookup("kB").unwrap().scale, r(8000, 1));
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

    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    #[test]
    fn bytes_are_eight_bits_and_prefixes_are_exact_and_case_sensitive() {
        let t = builtin();
        let byte = |u: &str| t.to_bytes(u);
        assert_eq!(byte("kB"), r(1000, 1));
        assert_eq!(byte("KiB"), r(1024, 1));
        assert_eq!(t.lookup("B").unwrap().dim, t.lookup("bit").unwrap().dim);
        assert_eq!(t.base_dim("B"), t.base_dim("bit"));
        assert_eq!(t.lookup("kbit").unwrap().scale, r(1000, 1));
        assert_eq!(t.class(&t.lookup("B").unwrap().dim), "Size");
        assert_eq!(t.lookup("PB").unwrap().scale, r(8_000_000_000_000_000, 1));
        assert_eq!(t.lookup("ps").unwrap().scale, r(1, 1_000_000_000_000));
        assert_eq!(t.lookup("ys").unwrap().scale, r(1, 10_i128.pow(24)));
        assert_eq!(t.lookup("Ts").unwrap().scale, r(10_i128.pow(12), 1));
        assert_eq!(t.lookup("ppm").unwrap().scale, r(1, 1_000_000));
        assert!(t.lookup("ppm").unwrap().dim.is_dimensionless());
        // Case matters: `Ms` is mega, `ms` is milli, `mS` and `MS` are nothing.
        assert_eq!(t.lookup("Ms").unwrap().scale, r(1_000_000, 1));
        assert!(t.lookup("mS").is_err() && t.lookup("MS").is_err());
        assert!(t.lookup("KB").is_err() && t.lookup("kiB").is_err());
    }

    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    #[test]
    fn a_whole_symbol_shadows_its_prefix_split_and_c_d_da_h_are_no_prefixes() {
        let t = builtin();
        // `min` is the minute (not milli-`in`), `d` the day, `h` the hour, `ppm` not pico-`pm`.
        assert_eq!(t.lookup("min").unwrap().scale, r(60, 1));
        assert_eq!(t.lookup("d").unwrap().scale, r(86_400, 1));
        assert_eq!(t.lookup("h").unwrap().scale, r(3600, 1));
        assert_eq!(t.lookup("ppm").unwrap().scale, r(1, 1_000_000));
        // `c`, `d`, `da`, `h` do not prefix: centi-, deci-, deca-, hecto-seconds are unknown.
        for bad in ["cs", "ds", "das", "hs", "cB", "dB", "hB"] {
            assert!(t.lookup(bad).is_err(), "{bad}");
        }
    }

    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    #[test]
    fn a_pi_row_is_refused_with_its_line_and_pi_zero_loads() {
        let row = |pi: &str| format!("[[unit]]\nsymbol = \"w\"\ndef = \"s\"\n{pi}\n");
        let UnitError::Malformed(msg) = UnitTable::load(CORE, &[&row("pi = 1")]).unwrap_err()
        else {
            panic!("a pi = 1 row is malformed");
        };
        assert!(
            msg.contains("line 4") && msg.contains("here:") && msg.contains("fix:"),
            "{msg}"
        );
        assert!(UnitTable::load(CORE, &[&row("pi = \"1\"")]).is_err());
        assert!(UnitTable::load(CORE, &[&row("pi = 0")]).is_ok());
        assert!(UnitTable::load(CORE, &[&row("")]).is_ok());
    }

    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    #[test]
    fn offset_reads_as_a_rational_and_kind_dim_pins_its_units() {
        let off = |v: &str| {
            let f = format!("[[unit]]\nsymbol = \"dC\"\ndef = \"s\"\noffset = {v}\n");
            UnitTable::load(CORE, &[&f]).map(|t| t.offset("dC").unwrap())
        };
        assert_eq!(off("273.15"), Ok(r(27_315, 100)));
        assert_eq!(off("\"-1/3\""), Ok(r(-1, 3)));
        assert_eq!(off("5"), Ok(r(5, 1)));
        assert!(off("true").is_err());
        assert_eq!(builtin().offset("s"), Some(Rational::ZERO));
        let ok = "[[kind]]\nname=\"wide\"\ndim=\"B\"\n[[unit]]\nsymbol=\"wd\"\ndef=\"B\"\nkind=\"wide\"\n";
        assert!(UnitTable::load(CORE, &[ok]).is_ok());
        let wrong = "[[kind]]\nname=\"wide\"\ndim=\"B\"\n[[unit]]\nsymbol=\"wd\"\ndef=\"s\"\nkind=\"wide\"\n";
        assert!(matches!(
            UnitTable::load(CORE, &[wrong]),
            Err(UnitError::Malformed(m)) if m.contains("wd")
        ));
    }

    // frob:ticket 01MBAMHKNS34XDWD3WJMPPR6E8
    #[test]
    fn kind_op_accepts_word_and_symbol_spellings() {
        let frag = "[[kind]]\nname=\"e\"\nabsolute=true\n[[kind_op]]\na=\"e\"\nop=\"sub\"\nb=\"e\"\nresult=\"duration\"\n[[kind_op]]\na=\"e\"\nop=\"add\"\nb=\"duration\"\nresult=\"e\"\n";
        let t = UnitTable::load(CORE, &[frag]).unwrap();
        let (e, d) = (Some("e"), Some("duration"));
        assert_eq!(t.kind_op(e, '-', e), Ok(Some("duration".into())));
        assert_eq!(t.kind_op(e, '+', d), Ok(Some("e".into())));
        let mulish = "[[kind_op]]\na=\"duration\"\nop=\"mul\"\nb=\"duration\"\nresult=\"duration\"\n[[kind_op]]\na=\"duration\"\nop=\"div\"\nb=\"duration\"\nresult=\"duration\"\n";
        let t = UnitTable::load(CORE, &[mulish]).unwrap();
        assert_eq!(t.kind_op(d, '*', d), Ok(Some("duration".into())));
        let nope = "[[kind_op]]\na=\"duration\"\nop=\"pow\"\nb=\"duration\"\nresult=\"duration\"\n";
        assert!(UnitTable::load(CORE, &[nope]).is_err());
    }

    #[test]
    fn pack_fragment_adds_a_def_row() {
        let frag = "[[unit]]\nsymbol = \"wk\"\ndef = \"d\"\nscale = \"7\"\n";
        let t = UnitTable::load(CORE, &[frag]).unwrap();
        assert_eq!(t.lookup("wk").unwrap().scale, r(604_800, 1));
        assert_eq!(t.lookup("wk").unwrap().dim, t.lookup("s").unwrap().dim);
    }

    // frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
    #[test]
    fn metrics_are_data_and_packs_add_rows() {
        let t = builtin();
        let lat = t.metric("latency").unwrap();
        assert_eq!(lat.dim, t.lookup("s").unwrap().dim);
        assert!(t.metric("fan_out").unwrap().dim.is_dimensionless());
        let rate = t.metric("rate").unwrap();
        for u in ["req/s", "msg/s", "evt/s", "op/s", "B/s", "%/s"] {
            assert!(rate.accepts.contains(&t.resolve(u).unwrap().dim), "{u}");
        }
        assert!(!rate.accepts.contains(&t.resolve("s").unwrap().dim));
    }

    // frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
    #[test]
    fn a_pack_fragment_adds_a_metric_row() {
        let frag = "[[metric]]\nname = \"jitter\"\ndim = \"s\"\n";
        let t = UnitTable::load(CORE, &[frag]).unwrap();
        assert_eq!(t.metric("jitter").unwrap().example, "s");
        assert!(builtin().metric("jitter").is_none());
    }

    // frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
    #[test]
    fn a_duplicate_metric_is_refused() {
        let dup = "[[metric]]\nname = \"age\"\ndim = \"s\"\n";
        assert!(matches!(
            UnitTable::load(CORE, &[dup]),
            Err(UnitError::Duplicate(_))
        ));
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

    // frob:ticket 01MA302HQCVSXD6GHY40646PX3
    #[test]
    fn kind_op_is_table_lookup_then_fallback() {
        let t = builtin();
        assert_eq!(t.unit_kind("ms"), Some("duration"));
        assert_eq!(t.unit_kind("d"), Some("duration"));
        assert_eq!(t.unit_kind("KiB"), None);
        assert_eq!(t.unit_kind("req/s"), None);
        assert_eq!(t.literal_kind("date"), Some("instant"));
        let (i, d) = (Some("instant"), Some("duration"));
        assert_eq!(t.kind_op(i, '-', i), Ok(Some("duration".into())));
        assert_eq!(t.kind_op(i, '+', d), Ok(Some("instant".into())));
        assert_eq!(t.kind_op(d, '+', i), Ok(Some("instant".into())));
        assert_eq!(
            t.kind_op(i, '+', i),
            Err(KindError::Absolute("instant".into()))
        );
        assert_eq!(t.kind_op(d, '+', d), Ok(Some("duration".into())));
        assert_eq!(t.kind_op(d, '*', None), Ok(None));
        assert_eq!(
            t.kind_op(i, '*', None),
            Err(KindError::Absolute("instant".into()))
        );
    }

    // frob:ticket 01MA302HQCVSXD6GHY40646PX3
    #[test]
    fn a_pack_adds_kind_rows_and_unknown_kinds_are_refused() {
        let frag = "[[kind]]\nname=\"epoch\"\nabsolute=true\n[[kind_op]]\na=\"epoch\"\nop=\"-\"\nb=\"epoch\"\nresult=\"duration\"\n";
        let t = UnitTable::load(CORE, &[frag]).unwrap();
        assert_eq!(
            t.kind_op(Some("epoch"), '-', Some("epoch")),
            Ok(Some("duration".into()))
        );
        let bad_kind = "[[unit]]\nsymbol=\"x\"\ndef=\"s\"\nkind=\"nope\"\n";
        assert!(matches!(
            UnitTable::load(CORE, &[bad_kind]),
            Err(UnitError::Malformed(_))
        ));
    }

    // frob:tests crates/grimble-model/src/units.rs::UnitTable.add_alias
    #[test]
    fn an_alias_row_resolves_and_never_shadows_a_symbol() {
        let mut t = builtin().clone();
        let d = t.resolve("d").unwrap();
        let sprint = Resolved {
            scale: d.scale.checked_mul(r(14, 1)).unwrap(),
            dim: d.dim,
        };
        t.add_alias("sprint", sprint.clone(), Some("duration".into()))
            .unwrap();
        assert_eq!(t.resolve("sprint").unwrap(), sprint);
        assert_eq!(t.unit_kind("sprint"), Some("duration"));
        assert!(t.resolve("ksprint").is_err(), "an alias takes no prefix");
        for taken in ["sprint", "s", "ms", "KiB"] {
            assert!(matches!(
                t.add_alias(taken, sprint.clone(), None),
                Err(UnitError::Duplicate(_))
            ));
        }
    }
}
