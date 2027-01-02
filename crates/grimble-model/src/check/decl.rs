//! The declared attr types (comptime.md 3, slice CT1): the table of `declare attr` rows, and the judgement of
//! every written `attr KEY = VALUE;` against it (DECL002, DECL003, DECL004, DECL014, and UNIT002 with the
//! declaration named).
//!
//! The judgement is a pure function of a declaration and a value ([`judge`]); the methods of `Checker` only
//! find the sites, print the errors through the load-time renderer and raise them.

// frob:ticket 01MBAH824487KEMWJR9PFTD2RV

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{
    AttrRange, AttrType, Clause, ClauseKind, Item, Quantity, RangeEnd, Spanned, Value,
};
use crate::load_time::{Label, LoadTimeError};
use crate::model::EntityRec;
use crate::plan::{PClause, PClauseKind, PlanItem, ScMember};
use crate::span::Span;
use crate::units::{Rational, UnitTable};

use super::Checker;

mod count_base;
mod kind_mismatch;
mod quantity_type;
mod range;

/// Where a declaration was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Origin {
    /// The std pack: the keys the std checker reads.
    Std,
    /// A `declare attr` item of the model.
    Model {
        /// Index of the file in the loaded root.
        file: usize,
        /// The whole item.
        span: Span,
    },
    /// A member of an `interface` (comptime.md 4.1).
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    Interface {
        /// The interface's name.
        name: String,
        /// Index of the file in the loaded root.
        file: usize,
        /// The member.
        span: Span,
        /// True for `optional attr`.
        optional: bool,
    },
}

/// The quantity keys the std pack declares: the key and the metric whose dimension its quantity has.
// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
const STD_QUANTITY_KEYS: [(&str, &str); 2] = [("delay", "latency"), ("period", "age")];

/// One declared key.
#[derive(Clone, Debug)]
pub(super) struct Decl {
    pub key: String,
    pub ty: AttrType,
    pub range: Option<AttrRange>,
    pub origin: Origin,
    /// For a std key that is a metric slot: the metric name. Its quantities are judged against the
    /// metric's accepted dimensions (a `rate` takes several), not the one unit the type shows.
    pub metric: Option<String>,
}

/// The declarations of a model: the std keys, then every `declare attr` in load order.
#[derive(Clone, Debug, Default)]
pub(super) struct DeclTable {
    by_key: BTreeMap<String, Decl>,
}

impl DeclTable {
    /// The std pack's keys: every metric slot of the unit table, `period`, and the markers the std checker reads.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    pub(super) fn std(table: &UnitTable) -> Self {
        let mut by_key = BTreeMap::new();
        let mut put = |key: &str, ty: AttrType, metric: Option<String>| {
            by_key.insert(
                key.to_owned(),
                Decl {
                    key: key.to_owned(),
                    ty,
                    range: None,
                    origin: Origin::Std,
                    metric,
                },
            );
        };
        for name in table.metric_names() {
            let Some(m) = table.metric(name) else {
                continue;
            };
            // `latency` is a reserved word: the pack declares it as `delay` below.
            if name == "latency" {
                continue;
            }
            let ty = if m.example == "1" {
                AttrType::Number
            } else {
                AttrType::Unit(format!("[{}]", m.example), None)
            };
            put(name, ty, Some(name.to_owned()));
        }
        // The std pack declares `delay: [s]` and `period: [s]` (types-quartzite.md QZ5); the metric names the
        // dimension a quantity of the key is judged against.
        for (key, metric) in STD_QUANTITY_KEYS {
            if let Some(m) = table.metric(metric) {
                put(
                    key,
                    AttrType::Unit(format!("[{}]", m.example), None),
                    Some((*metric).to_owned()),
                );
            }
        }
        put("stateful", AttrType::Flag, None);
        put("infer", AttrType::Flag, None);
        Self { by_key }
    }

    /// The metric a std-declared quantity key (`delay`, `period`) is judged against, unless the model redeclared it.
    // frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
    pub(super) fn std_metric<'t>(
        &self,
        key: &str,
        table: &'t UnitTable,
    ) -> Option<&'t crate::units::Metric> {
        let d = self.by_key.get(key)?;
        let (_, metric) = STD_QUANTITY_KEYS.iter().find(|(k, _)| *k == key)?;
        (d.origin == Origin::Std).then(|| table.metric(metric))?
    }

    pub(super) fn get(&self, key: &str) -> Option<&Decl> {
        self.by_key.get(key)
    }

    /// The declared key nearest to `key` within two edits, closest first; the first on a tie.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    fn closest(&self, key: &str) -> Option<&Decl> {
        self.by_key
            .values()
            .map(|d| (crate::units::edit_distance(&d.key, key), d))
            .filter(|(n, _)| *n <= 2)
            .min_by_key(|(n, _)| *n)
            .map(|(_, d)| d)
    }

    /// Every declared key with its type, for `explain attrs`.
    pub(super) fn rows(&self) -> impl Iterator<Item = &Decl> {
        self.by_key.values()
    }
}

/// What the judgement of one value decided.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// The value is of the declared type and inside its range.
    Fits,
    /// Wrong type: what the value is, in words, and the fix.
    Type { is: String, fix: String },
    /// Right type, outside the constraint: the statement tail, the got line and the fix.
    Constraint {
        says: String,
        got: String,
        fix: String,
    },
    /// A quantity of the wrong dimension.
    Dimension,
    /// A quantity of the declared dimension whose unit has another kind than the declared one.
    Kind,
}

/// A value in words: `a string`, `a number with a fraction`, `a bare word`.
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
fn kind_of(v: Option<&Value>) -> String {
    match v {
        None => "written with no value (a marker)".to_owned(),
        Some(Value::Str(_)) => "a string".to_owned(),
        Some(Value::Number(n)) if n.contains('.') => "a number with a fraction".to_owned(),
        Some(Value::Number(_)) => "a whole number".to_owned(),
        Some(Value::Quantity(_)) => "a quantity".to_owned(),
        Some(Value::Date(_)) => "a date".to_owned(),
        Some(Value::Ident(i)) if i == "true" || i == "false" => "a bool".to_owned(),
        Some(Value::Ident(_)) => "a bare word".to_owned(),
        Some(Value::List(_)) => "a list".to_owned(),
    }
}

/// `is` for the statement: `a string`, or `written with no value`.
fn value_text(v: &Value) -> String {
    match v {
        Value::Str(s) => format!("\"{s}\""),
        Value::Number(n) => n.clone(),
        Value::Quantity(q) => format!("{}{}", q.number, q.unit),
        Value::Date(d) | Value::Ident(d) => d.clone(),
        Value::List(items) => format!(
            "[{}]",
            items.iter().map(value_text).collect::<Vec<_>>().join(", ")
        ),
    }
}

/// An example value of a type, for a `fix` line.
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
fn example(ty: &AttrType, metric_unit: Option<&str>) -> String {
    match ty {
        AttrType::Bool => "true".to_owned(),
        AttrType::Int => "1".to_owned(),
        AttrType::Number => "1.5".to_owned(),
        AttrType::Str => "\"text\"".to_owned(),
        AttrType::Date => "2026-12-31".to_owned(),
        AttrType::Flag => String::new(),
        AttrType::Unit(u, _) => {
            quantity_example(metric_unit.unwrap_or_else(|| crate::unit_expr::unbracket(u)))
        }
        AttrType::List(t) => format!("[{}]", example(t, None)),
        AttrType::Ref(_) => "name".to_owned(),
        AttrType::OneOf(v) => format!("\"{}\"", v.first().map_or("", String::as_str)),
    }
}

/// `5ms`, or `5[req/s]` for a compound.
fn quantity_example(unit: &str) -> String {
    if crate::unit_expr::is_compound(unit) {
        format!("5[{unit}]")
    } else {
        format!("5{unit}")
    }
}

/// The fix line of a type mismatch: the statement `attr KEY = ...;` that would fit, using the value's text
/// when it converts (`"3"` for an int becomes `3`).
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
fn type_fix(key: &str, decl: &Decl, v: Option<&Value>) -> String {
    let unit = decl
        .metric
        .as_deref()
        .and_then(|m| crate::units::builtin().metric(m))
        .map(|m| m.example.clone());
    if decl.ty == AttrType::Flag {
        return format!("attr {key};");
    }
    let converted = match (&decl.ty, v) {
        (AttrType::Int, Some(Value::Str(s)))
            if s.bytes().all(|b| b.is_ascii_digit()) && !s.is_empty() =>
        {
            Some(s.clone())
        }
        (AttrType::Number, Some(Value::Str(s))) if Rational::parse_decimal(s).is_some() => {
            Some(s.clone())
        }
        (AttrType::Str | AttrType::OneOf(_), Some(Value::Ident(i))) => Some(format!("\"{i}\"")),
        (AttrType::Str | AttrType::OneOf(_), Some(Value::Number(n))) => Some(format!("\"{n}\"")),
        (AttrType::Bool, Some(Value::Str(s))) if s == "true" || s == "false" => Some(s.clone()),
        _ => None,
    };
    let text = converted.unwrap_or_else(|| example(&decl.ty, unit.as_deref()));
    format!("attr {key} = {text};")
}

/// Exact magnitude of a non-negative or negative decimal text.
fn decimal(text: &str) -> Option<Rational> {
    Rational::parse_decimal(text)
}

/// Whether `value` is below, inside or above a bound: `Less` under the lower end, `Greater` over the upper.
/// Quantities compare in base units; a bound that cannot be compared (a unit that does not resolve) counts as
/// satisfied, because its own error is raised where it is written.
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
fn outside(range: &AttrRange, v: &Value, table: &UnitTable) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering::{Equal, Greater, Less};
    let number = |text: &str, unit: &str| -> Option<Rational> {
        if unit.is_empty() {
            decimal(text)
        } else {
            let q = Quantity {
                number: text.to_owned(),
                unit: unit.to_owned(),
                span: Span::new(0, 0),
            };
            q.to_base(table).ok().map(|e| e.value)
        }
    };
    let (val, date): (Option<Rational>, Option<&str>) = match v {
        Value::Number(n) => (decimal(n), None),
        Value::Quantity(q) => (number(&q.number, &q.unit), None),
        Value::Date(d) => (None, Some(d.as_str())),
        _ => return None,
    };
    let cmp = |end: &RangeEnd| -> Option<std::cmp::Ordering> {
        match (val, date) {
            (Some(x), _) => number(&end.text, &end.unit).map(|b| x.exact_cmp(b)),
            (None, Some(d)) => Some(d.cmp(end.text.as_str())),
            _ => None,
        }
    };
    if let Some(lo) = &range.lo
        && cmp(lo) == Some(Less)
    {
        return Some(Less);
    }
    if let Some(hi) = &range.hi {
        match cmp(hi) {
            Some(Greater) => return Some(Greater),
            Some(Equal) if !range.closed => return Some(Greater),
            _ => {}
        }
    }
    None
}

/// The sentence of what a range allows: `from 0 to 8`, `1 or more`, `8 or less`.
fn range_words(r: &AttrRange, int: bool) -> String {
    let word = |end: &RangeEnd| end.written();
    match (&r.lo, &r.hi) {
        (Some(lo), Some(hi)) if r.closed => format!("from {} to {}", word(lo), word(hi)),
        (Some(lo), Some(hi)) => match hi.text.parse::<i128>() {
            Ok(n) if int => format!("from {} to {}", word(lo), n - 1),
            _ => format!("from {} up to, not including, {}", word(lo), word(hi)),
        },
        (Some(lo), None) => format!("{} or more", word(lo)),
        (None, Some(hi)) => format!("{} or less", word(hi)),
        (None, None) => String::new(),
    }
}

/// Judges one written value (`None` for the marker form) against `decl`.
#[allow(clippy::match_same_arms)] // the int arm needs its own guard
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
pub(super) fn judge(decl: &Decl, key: &str, value: Option<&Value>, table: &UnitTable) -> Verdict {
    let wrong = |value: Option<&Value>| Verdict::Type {
        is: kind_of(value),
        fix: type_fix(key, decl, value),
    };
    let Some(v) = value else {
        return if decl.ty == AttrType::Flag {
            Verdict::Fits
        } else {
            wrong(None)
        };
    };
    match (&decl.ty, v) {
        (AttrType::Flag, _) => wrong(Some(v)),
        (AttrType::Bool, Value::Ident(i)) if i == "true" || i == "false" => Verdict::Fits,
        (AttrType::Int, Value::Number(n)) if !n.contains('.') => constraint(decl, v, table),
        (AttrType::Number, Value::Number(_)) | (AttrType::Date, Value::Date(_)) => {
            constraint(decl, v, table)
        }
        (AttrType::Str, Value::Str(_)) | (AttrType::Ref(_), Value::Ident(_)) => Verdict::Fits,
        (AttrType::OneOf(set), Value::Str(s)) => {
            if set.contains(s) {
                Verdict::Fits
            } else {
                let all = set
                    .iter()
                    .map(|x| format!("\"{x}\""))
                    .collect::<Vec<_>>()
                    .join(", ");
                Verdict::Constraint {
                    says: format!("is \"{s}\", not one of its declared values"),
                    got: format!("\"{s}\""),
                    fix: format!("use one of {all}"),
                }
            }
        }
        (AttrType::Unit(..), Value::Quantity(q)) => unit_of(decl, q, table),
        (AttrType::Unit(..), Value::Number(_))
            if decl.metric.is_some() && accepts_bare(decl, table) =>
        {
            Verdict::Fits
        }
        (AttrType::Unit(..), Value::Date(_))
            if decl
                .metric
                .as_deref()
                .and_then(|m| table.metric(m))
                .is_some_and(|m| table.class(&m.dim) == "Time") =>
        {
            // UNIT006 owns a date where a duration is expected.
            Verdict::Fits
        }
        (AttrType::List(inner), Value::List(items)) => {
            let el = Decl {
                ty: (**inner).clone(),
                range: None,
                ..decl.clone()
            };
            items
                .iter()
                .map(|i| judge(&el, key, Some(i), table))
                .find(|v| *v != Verdict::Fits)
                .unwrap_or(Verdict::Fits)
        }
        _ => wrong(Some(v)),
    }
}

/// True when the metric of `decl` takes a bare number (a count or a ratio).
fn accepts_bare(decl: &Decl, table: &UnitTable) -> bool {
    decl.metric
        .as_deref()
        .and_then(|m| table.metric(m))
        .is_some_and(|m| {
            m.accepts
                .iter()
                .any(crate::units::Dimension::is_dimensionless)
        })
}

/// The range judgement of a value of the right type.
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
fn constraint(decl: &Decl, v: &Value, table: &UnitTable) -> Verdict {
    let Some(range) = &decl.range else {
        return Verdict::Fits;
    };
    let Some(side) = outside(range, v, table) else {
        return Verdict::Fits;
    };
    let shown = range.written();
    let int = decl.ty == AttrType::Int;
    let at = match &decl.origin {
        Origin::Std => "the std pack".to_owned(),
        Origin::Model { .. } | Origin::Interface { .. } => "its declaration".to_owned(),
    };
    let _ = side;
    Verdict::Constraint {
        says: format!("is {}, outside its declared range {shown}", value_text(v)),
        got: value_text(v),
        fix: format!(
            "use a value {}, or widen the range at {at}",
            range_words(range, int)
        ),
    }
}

/// A quantity against a declared unit or metric: the dimension, the kind, then the range.
// frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
fn unit_of(decl: &Decl, q: &Quantity, table: &UnitTable) -> Verdict {
    if q.unit.is_empty() {
        return if accepts_bare(decl, table) {
            Verdict::Fits
        } else {
            // UNIT003 owns a bare number where a quantity is expected.
            Verdict::Fits
        };
    }
    let Ok(r) = table.resolve(&q.unit) else {
        return Verdict::Fits; // UNIT001, raised where the quantity is written
    };
    let fits = if let Some(m) = decl.metric.as_deref().and_then(|m| table.metric(m)) {
        m.accepts.contains(&r.dim)
    } else if let AttrType::Unit(u, _) = &decl.ty {
        match table.resolve(u) {
            Ok(d) => d.dim == r.dim,
            Err(_) => true, // the declaration's own UNIT001
        }
    } else {
        true
    };
    if !fits {
        return Verdict::Dimension;
    }
    if kind_mismatch::kind_clash(decl, q, table).is_some() {
        return Verdict::Kind;
    }
    constraint(decl, &Value::Quantity(q.clone()), table)
}

/// One `attr` clause found by the walk of the planning items.
struct PlanSite<'x> {
    owner: String,
    clause: &'x Clause,
}

impl Checker<'_> {
    /// The `line:column` (1-based, in characters) of byte `at` of `file`.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn place(&mut self, file: usize, at: usize) -> (usize, usize) {
        let line = self.line_of(file, at);
        let text = &self.root.files[file].parsed.text;
        let at = at.min(text.len());
        let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let col = text.get(start..at).map_or(0, |s| s.chars().count()) + 1;
        (line, col)
    }

    /// `file:line:column` of a model declaration, for a `wants` or `first` line.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn where_declared(&mut self, d: &Decl) -> String {
        match &d.origin {
            Origin::Std => "the std pack".to_owned(),
            Origin::Model { file, span } | Origin::Interface { file, span, .. } => {
                let (l, c) = self.place(*file, span.start);
                format!("{}:{l}:{c}", self.root.files[*file].parsed.path)
            }
        }
    }

    /// `   (interface crate_node)` for an interface member, empty for any other declaration.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn origin_note(d: &Decl) -> String {
        match &d.origin {
            Origin::Interface { name, .. } => format!("   (interface {name})"),
            _ => String::new(),
        }
    }

    /// The declaration as written: `declare attr layer: int in 0..=8;`, or the member `attr layer: int;`.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn declared_text(d: &Decl) -> String {
        let lead = match &d.origin {
            Origin::Interface { optional: true, .. } => "optional attr".to_owned(),
            Origin::Interface { .. } => "attr".to_owned(),
            _ => "declare attr".to_owned(),
        };
        let mut out = format!("{lead} {}: {}", d.key, d.ty.written());
        if let Some(r) = &d.range {
            out.push_str(" in ");
            out.push_str(&r.written());
        }
        out.push(';');
        out
    }

    /// The `wants` text: `int in 0..=8, declared at FILE:L:C`.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn wants_text(&mut self, d: &Decl) -> String {
        let mut ty = d.ty.written();
        if let Some(r) = &d.range {
            ty.push_str(" in ");
            ty.push_str(&r.written());
        }
        match &d.origin {
            Origin::Std => format!(
                "{ty}, declared by the std pack: `{}`",
                Self::declared_text(d)
            ),
            Origin::Model { .. } => {
                let at = self.where_declared(d);
                format!("{ty}, declared at {at}")
            }
            Origin::Interface { name, .. } => {
                let at = self.where_declared(d);
                format!("{ty}, declared at {at} (interface {name})")
            }
        }
    }

    /// Quote the source line of `span` on `here`.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn quote(&mut self, e: LoadTimeError, file: usize, span: Span) -> LoadTimeError {
        let (line, col) = self.place(file, span.start);
        let len = self.root.files[file]
            .parsed
            .text
            .get(span.start..span.end.max(span.start))
            .map_or(0, |s| s.chars().count());
        let text = &self.root.files[file].parsed.text;
        e.quoting(Label::Here, text, line, (col, len))
    }

    /// Start an error of `code` at `span` of `file`.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn load_error(
        &mut self,
        code: &str,
        file: usize,
        span: Span,
        says: &str,
    ) -> Option<LoadTimeError> {
        let (line, col) = self.place(file, span.start);
        let path = self.root.files[file].parsed.path.clone();
        LoadTimeError::new(code, &path, (line, col), says).ok()
    }

    /// Raise a finished error as a finding.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn raise_load(
        &mut self,
        e: Option<LoadTimeError>,
        file: usize,
        span: Span,
        anchor: &str,
    ) {
        if let Some(e) = e {
            self.raise(e.code(), None, file, span, e.message(false), anchor);
        }
    }

    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    /// Collects every `declare attr` of the model into the table; a key declared a second time is DECL014.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn collect_declarations(&mut self) {
        let root = self.root;
        let mut found: Vec<(usize, &crate::ast::DeclareAttr)> = Vec::new();
        for (fi, f) in root.files.iter().enumerate() {
            collect_items(&f.parsed.items, fi, &mut found);
        }
        for (file, d) in found {
            let decl = Decl {
                key: d.key.text.clone(),
                ty: d.ty.clone(),
                range: d.range.clone(),
                origin: Origin::Model { file, span: d.span },
                metric: None,
            };
            self.declare_bounds(file, &d.key.text, &d.ty, d.range.as_ref());
            self.quantity_type(file, &d.key.text, (&d.ty, d.repr.as_ref()), d.span);
            self.declare_key(
                file,
                &d.key.text,
                d.span,
                decl,
                &format!("declare/{}", d.key.text),
            );
        }
        self.collect_interfaces();
        self.collect_fns();
    }

    /// Adds `decl` to the table, or raises DECL014 at `span` when its key is already declared.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn declare_key(
        &mut self,
        file: usize,
        key: &str,
        span: Span,
        decl: Decl,
        anchor: &str,
    ) {
        if let Some(first) = self.decls.get(key).cloned() {
            self.declared_twice(file, key, span, &first, &decl, anchor);
        } else {
            self.decls.by_key.insert(key.to_owned(), decl);
        }
    }

    /// UNIT002 for a quantity bound of a range whose unit is not of the declared dimension.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn declare_bounds(
        &mut self,
        file: usize,
        key: &str,
        ty: &AttrType,
        range: Option<&AttrRange>,
    ) {
        let (AttrType::Unit(u, _), Some(range)) = (ty, range) else {
            return;
        };
        self.range_shape(file, key, u, range);
        let table = self.table.clone();
        let Ok(want) = table.resolve(u) else {
            return;
        };
        for end in [&range.lo, &range.hi].into_iter().flatten() {
            let Ok(got) = table.resolve(&end.unit) else {
                continue;
            };
            if got.dim == want.dim {
                continue;
            }
            let says = format!(
                "the range of attr `{}` has a bound of {}, but its declared type is {}",
                key,
                table.class(&got.dim).to_lowercase(),
                ty.written()
            );
            let e = self
                .load_error("UNIT002", file, end.span, &says)
                .map(|e| self.quote(e, file, end.span))
                .map(|e| {
                    e.with(
                        Label::Wants,
                        &format!(
                            "a quantity of {}, the dimension of {u}",
                            table.describe(&want.dim)
                        ),
                    )
                    .with(
                        Label::Got,
                        &format!("{} (dimension {})", end.written(), table.describe(&got.dim)),
                    )
                    .with(
                        Label::Fix,
                        &format!(
                            "write each bound in {u}, for example `{}`",
                            quantity_example(crate::unit_expr::unbracket(u))
                        ),
                    )
                });
            self.raise_load(e, file, end.span, &format!("declare/{key}"));
        }
    }

    /// DECL014 at the second declaration of a key.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn declared_twice(
        &mut self,
        file: usize,
        key: &str,
        span: Span,
        first: &Decl,
        second: &Decl,
        anchor: &str,
    ) {
        let same = first.ty == second.ty && first.range == second.range;
        let tys = |x: &Decl| {
            let mut t = x.ty.written();
            if let Some(r) = &x.range {
                t.push_str(" in ");
                t.push_str(&r.written());
            }
            t
        };
        let says = if same {
            format!("attr `{key}` is declared twice, both as {}", tys(first))
        } else {
            format!(
                "attr `{key}` is declared twice with different types: {} and {}",
                tys(first),
                tys(second)
            )
        };
        let at = self.where_declared(first);
        let first_line = format!(
            "{at}: {}{}",
            Self::declared_text(first),
            Self::origin_note(first)
        );
        let e = self
            .load_error("DECL014", file, span, &says)
            .map(|e| self.quote(e, file, span))
            .map(|e| {
                e.with(Label::First, &first_line)
                    .with(
                        Label::Why,
                        "one key has one declared type in the whole model, so `attr KEY` always means the same thing",
                    )
                    .with(
                        Label::Fix,
                        &format!("remove this declaration, or rename one key (for example `{key}_2`)"),
                    )
            });
        self.raise_load(e, file, span, anchor);
    }

    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    // frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
    /// Judges one written `attr KEY [= VALUE];` against the declared type. `owner` reads the node `a.b`.
    pub(super) fn declared_attr(
        &mut self,
        file: usize,
        owner: &str,
        key: &crate::ast::Ident,
        value: Option<&Spanned<Value>>,
        clause: Span,
        anchor: &str,
    ) {
        let Some(decl) = self.decls.get(&key.text).cloned() else {
            self.undeclared(file, owner, key, value, clause, anchor);
            return;
        };
        let table = self.table.clone();
        let v = value.map(|s| &s.value);
        let span = value.map_or(key.span, |s| s.span);
        let name = &key.text;
        match judge(&decl, name, v, &table) {
            Verdict::Fits => {}
            Verdict::Type { is, fix } => {
                let says = if decl.ty == AttrType::Flag && v.is_some() {
                    format!(
                        "attr `{name}` of {owner} is given a value, but it is a flag: it is written with no value"
                    )
                } else {
                    format!(
                        "attr `{name}` of {owner} is {is}, but its declared type is {}",
                        decl.ty.written()
                    )
                };
                let wants = self.wants_text(&decl);
                let got = v.map_or_else(
                    || "no value (a marker)".to_owned(),
                    |v| format!("{} ({})", value_text(v), kind_of(Some(v))),
                );
                let e = self
                    .load_error("DECL003", file, span, &says)
                    .map(|e| self.quote(e, file, span))
                    .map(|e| {
                        e.with(Label::Wants, &wants)
                            .with(Label::Got, &got)
                            .with(Label::Fix, &fix)
                    });
                self.raise_load(e, file, span, anchor);
            }
            Verdict::Constraint { says, got, fix } => {
                let wants = self.wants_text(&decl);
                let at = self.where_declared(&decl);
                let fix = fix.replace("its declaration", &at);
                let e = self
                    .load_error(
                        "DECL004",
                        file,
                        span,
                        &format!("attr `{name}` of {owner} {says}"),
                    )
                    .map(|e| self.quote(e, file, span))
                    .map(|e| {
                        e.with(Label::Wants, &wants)
                            .with(Label::Got, &got)
                            .with(Label::Fix, &fix)
                    });
                self.raise_load(e, file, span, anchor);
            }
            Verdict::Dimension => {
                let Some(Value::Quantity(q)) = v else {
                    return;
                };
                self.dimension_error(file, owner, name, &decl, q, anchor);
            }
            Verdict::Kind => {
                let Some(Value::Quantity(q)) = v else {
                    return;
                };
                self.kind_error(file, (owner, name), (&decl, q), anchor);
            }
        }
    }

    /// UNIT002 with the declaration: the quantity is of another dimension than the declared type.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    // frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
    fn dimension_error(
        &mut self,
        file: usize,
        owner: &str,
        name: &str,
        decl: &Decl,
        q: &Quantity,
        anchor: &str,
    ) {
        let table = self.table.clone();
        let Ok(got) = table.resolve(&q.unit) else {
            return;
        };
        let metric = decl.metric.as_deref().and_then(|m| table.metric(m));
        let want_dim = metric.map(|m| m.dim.clone()).or_else(|| match &decl.ty {
            AttrType::Unit(u, _) => table.resolve(u).ok().map(|r| r.dim),
            _ => None,
        });
        let Some(want_dim) = want_dim else {
            return;
        };
        let (wc, gc) = (table.class(&want_dim), table.class(&got.dim));
        let noun = |c: &str, m: Option<&crate::units::Metric>| match (c, m) {
            ("Time", _) => "a duration".to_owned(),
            ("Size", _) => "a data size".to_owned(),
            (_, Some(m)) => format!("a {}", m.noun),
            ("Count", None) => "a count".to_owned(),
            ("Rate", None) => "a rate".to_owned(),
            ("Ratio", None) => "a ratio".to_owned(),
            _ => "a compound quantity".to_owned(),
        };
        let (want_noun, got_noun) = (noun(wc, metric), noun(gc, None));
        let says =
            format!("attr `{name}` of {owner} is {got_noun}, but its declared type is {want_noun}");
        let wants = format!(
            "{want_noun}, declared {}: `{}`",
            match &decl.origin {
                Origin::Std => "by the std pack".to_owned(),
                Origin::Model { .. } | Origin::Interface { .. } =>
                    format!("at {}", self.where_declared(decl)),
            },
            Self::declared_text(decl)
        );
        let unit_ex = metric.map_or_else(
            || match &decl.ty {
                AttrType::Unit(u, _) => crate::unit_expr::unbracket(u).to_owned(),
                _ => String::new(),
            },
            |m| m.example.clone(),
        );
        if let Some(diff) = table.count_difference(&want_dim, &got.dim) {
            let clash = count_base::CountClash {
                want: &want_dim,
                got: &got.dim,
                want_unit: &unit_ex,
            };
            self.count_base_error(file, (owner, name), (decl, q), (&clash, &diff), anchor);
            return;
        }
        let got_line = format!(
            "{}{}, a quantity of dimension {}, not of dimension {}",
            q.number,
            q.unit,
            table.describe(&got.dim),
            table.describe(&want_dim)
        );
        let fix = format!(
            "write {want_noun}, for example `attr {name} = {};`",
            quantity_example(&unit_ex)
        );
        let e = self
            .load_error("UNIT002", file, q.span, &says)
            .map(|e| self.quote(e, file, q.span))
            .map(|e| {
                e.with(Label::Wants, &wants)
                    .with(Label::Got, &got_line)
                    .with(Label::Fix, &fix)
            });
        self.raise_load(e, file, q.span, anchor);
    }

    /// DECL002: the key is not declared.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn undeclared(
        &mut self,
        file: usize,
        owner: &str,
        key: &crate::ast::Ident,
        value: Option<&Spanned<Value>>,
        _clause: Span,
        anchor: &str,
    ) {
        let name = &key.text;
        let close = self.decls.closest(name).cloned();
        let ty = guess_type(value.map(|v| &v.value));
        let mut e = self
            .load_error(
                "DECL002",
                file,
                key.span,
                &format!("attr `{name}` of {owner} is not declared"),
            )
            .map(|e| self.quote(e, file, key.span));
        if let (Some(c), Some(x)) = (&close, if close.is_some() { e.take() } else { None }) {
            let at = match &c.origin {
                Origin::Std => "by the std pack".to_owned(),
                Origin::Model { .. } | Origin::Interface { .. } => {
                    format!("at {}", self.where_declared(c))
                }
            };
            let mut x = x.with(
                Label::Closest,
                &format!(
                    "`{}` (declared {at}: `{}`{})",
                    c.key,
                    Self::declared_text(c),
                    Self::origin_note(c).replace("   (", ", ").replace(')', "")
                ),
            );
            x = x.with(Label::Fix, &replace_key(name, &c.key, value));
            e = Some(x.with(
                Label::Or,
                &format!("for a new key, declare it: `declare attr {name}: {ty};`"),
            ));
        } else if let Some(x) = e.take() {
            e = Some(x.with(
                Label::Fix,
                &format!("declare it: `declare attr {name}: {ty};`"),
            ));
        }
        self.raise_load(e, file, key.span, anchor);
    }

    /// Every `attr` clause of the planning items, judged like the clauses of an item.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn plan_attrs(&mut self) {
        let root = self.root;
        for (fi, f) in root.files.iter().enumerate() {
            let mut sites = Vec::new();
            plan_sites(&f.parsed.items, &mut sites);
            for s in sites {
                if let ClauseKind::Attr { key, value } = &s.clause.kind {
                    let anchor = format!("plan/{}", s.owner.replace('`', ""));
                    self.declared_attr(fi, &s.owner, key, value.as_ref(), s.clause.span, &anchor);
                    let none = BTreeSet::new();
                    self.outside_interface(fi, &s.owner, key, s.clause, &none, &none, &anchor);
                }
            }
        }
    }

    /// The declared attrs of `rec`'s clause, called from the item checker.
    pub(super) fn entity_attr(&mut self, rec: &EntityRec<'_>, c: &Clause, anchor: &str) {
        if let ClauseKind::Attr { key, value } = &c.kind {
            let owner = format!("{} `{}`", rec.entity.kind.keyword(), rec.full);
            self.declared_attr(rec.file, &owner, key, value.as_ref(), c.span, anchor);
        }
    }
}

/// `attr layer = 3;` with the typo replaced.
fn replace_key(_typo: &str, right: &str, value: Option<&Spanned<Value>>) -> String {
    match value {
        Some(v) => format!("attr {right} = {};", value_text(&v.value)),
        None => format!("attr {right};"),
    }
}

/// The type a new key would be declared with, from its first value.
fn guess_type(v: Option<&Value>) -> String {
    match v {
        None => "flag".to_owned(),
        Some(Value::Ident(i)) if i == "true" || i == "false" => "bool".to_owned(),
        Some(Value::Str(_) | Value::Ident(_)) => "str".to_owned(),
        Some(Value::Number(n)) if n.contains('.') => "number".to_owned(),
        Some(Value::Number(_)) => "int".to_owned(),
        Some(Value::Quantity(q)) => {
            if q.unit.starts_with('[') {
                q.unit.clone()
            } else {
                format!("[{}]", q.unit)
            }
        }
        Some(Value::Date(_)) => "date".to_owned(),
        Some(Value::List(items)) => format!("list<{}>", guess_type(items.first())),
    }
}

/// Every `declare attr` of `items`, descending into systems.
fn collect_items<'x>(
    items: &'x [Item],
    file: usize,
    out: &mut Vec<(usize, &'x crate::ast::DeclareAttr)>,
) {
    for it in items {
        match it {
            Item::Declare(d) => out.push((file, d)),
            Item::Plan(p) => {
                if let PlanItem::System(s) = &**p {
                    collect_items(&s.items, file, out);
                }
            }
            _ => {}
        }
    }
}

fn pclauses<'x>(owner: &str, cs: &'x [PClause], out: &mut Vec<PlanSite<'x>>) {
    for c in cs {
        if let PClauseKind::Common(cl) = &c.kind
            && matches!(cl.kind, ClauseKind::Attr { .. })
        {
            out.push(PlanSite {
                owner: owner.to_owned(),
                clause: cl,
            });
        }
    }
}

/// The `attr` clauses of the planning items, with the item they belong to.
fn plan_sites<'x>(items: &'x [Item], out: &mut Vec<PlanSite<'x>>) {
    for it in items {
        let Item::Plan(p) = it else {
            continue;
        };
        match &**p {
            PlanItem::System(s) => {
                pclauses(&format!("system `{}`", s.name.text), &s.clauses, out);
                plan_sites(&s.items, out);
            }
            PlanItem::Actor(a) => pclauses(&format!("actor `{}`", a.name.text), &a.clauses, out),
            PlanItem::Goal(g) => {
                let variants = g
                    .variants
                    .iter()
                    .chain(g.groups.iter().flat_map(|o| &o.variants));
                for v in variants {
                    pclauses(
                        &format!("goal variant `{}.{}`", g.path.written(), v.name.text),
                        &v.clauses,
                        out,
                    );
                }
            }
            PlanItem::Step(s) => {
                pclauses(&format!("step `{}`", s.target.written()), &s.clauses, out);
            }
            PlanItem::Scenario(s) => {
                let owner = format!("scenario `{}`", s.name.text);
                for m in &s.members {
                    if let ScMember::Clause(c) = m {
                        pclauses(&owner, std::slice::from_ref(c), out);
                    }
                }
            }
            PlanItem::Impl(i) => pclauses(&format!("impl `{}`", i.step.written()), &i.clauses, out),
            PlanItem::Page(pg) => pclauses(&format!("page `{}`", pg.name.text), &pg.clauses, out),
            PlanItem::NeverUses(_) => {}
        }
    }
}

/// One key written in a model and not declared: how often, where first, and the type its first value suggests.
struct Undeclared {
    uses: usize,
    first: String,
    ty: String,
}

/// The page of `explain attrs [suggest]`: every declared key with its type and where it was declared, then
/// the keys the model writes that no declaration names. With `suggest`, each of those gets the `declare attr`
/// line its first value suggests, so a model written before declarations migrates by pasting them.
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
#[must_use]
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
pub fn attrs_page(files: &crate::model::ModelFiles, suggest: bool) -> Vec<String> {
    let roots = crate::model::load_roots(files);
    let mut ids = super::file_table(files);
    let mut rows: BTreeMap<String, String> = BTreeMap::new();
    let mut missing: BTreeMap<String, Undeclared> = BTreeMap::new();
    for root in &roots {
        let mut ck = Checker::new(files, root, &mut ids);
        ck.collect_declarations();
        let decls: Vec<Decl> = ck.decls.rows().cloned().collect();
        for d in decls {
            let at = ck.where_declared(&d);
            let mut ty = d.ty.written();
            if let Some(r) = &d.range {
                ty.push_str(" in ");
                ty.push_str(&r.written());
            }
            let note = Checker::origin_note(&d);
            rows.entry(d.key.clone())
                .or_insert_with(|| format!("{:<16}{:<28}{at}{note}", d.key, ty));
        }
        let mut seen: Vec<(usize, crate::ast::Ident, Option<Spanned<Value>>)> = Vec::new();
        for rec in ck.idx.entities.iter().chain(ck.idx.extensions.iter()) {
            for c in &rec.entity.clauses {
                if let ClauseKind::Attr { key, value } = &c.kind {
                    seen.push((rec.file, key.clone(), value.clone()));
                }
            }
        }
        for (fi, f) in root.files.iter().enumerate() {
            let mut sites = Vec::new();
            plan_sites(&f.parsed.items, &mut sites);
            for s in sites {
                if let ClauseKind::Attr { key, value } = &s.clause.kind {
                    seen.push((fi, key.clone(), value.clone()));
                }
            }
        }
        for (file, key, value) in seen {
            if ck.decls.get(&key.text).is_some() {
                continue;
            }
            let (line, col) = ck.place(file, key.span.start);
            let at = format!("{}:{line}:{col}", root.files[file].parsed.path);
            let ty = guess_type(value.as_ref().map(|v| &v.value));
            missing
                .entry(key.text.clone())
                .and_modify(|u| u.uses += 1)
                .or_insert(Undeclared {
                    uses: 1,
                    first: at,
                    ty,
                });
        }
    }
    let mut out = vec![format!("declared attrs ({}):", rows.len())];
    out.extend(rows.into_values().map(|r| format!("  {r}")));
    if missing.is_empty() {
        out.push("every attr key the model writes is declared".to_owned());
    } else {
        out.push(format!("written and not declared ({}):", missing.len()));
        for (k, u) in &missing {
            if suggest {
                out.push(format!(
                    "  declare attr {k}: {};   ({} use{}, first at {})",
                    u.ty,
                    u.uses,
                    if u.uses == 1 { "" } else { "s" },
                    u.first
                ));
            } else {
                out.push(format!(
                    "  {k}   ({} use{}, first at {})",
                    u.uses,
                    if u.uses == 1 { "" } else { "s" },
                    u.first
                ));
            }
        }
        if !suggest {
            out.push(
                "next: `grimble explain attrs suggest` prints a `declare attr` line for each"
                    .to_owned(),
            );
        }
    }
    out.push("next: declare a key with `declare attr KEY: TYPE;` (types and ranges: `grimble explain declare`); each error has its own page, `grimble explain DECL002`".to_owned());
    out
}
