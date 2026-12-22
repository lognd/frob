//! The GRL reference interpreter (GRL v2 slice S9, `docs/design/shared/grl-v2/06-parity.md` section 2):
//! a direct, naive reading of the semantics of `03-core.md` over a plain fact table, with nested loops
//! and no plan, no lowering and no executor code. It is the third voice of the parity harness: when the
//! production engine and a native rule agree, a bug that lives only in the engine cannot hide, and when
//! they disagree this says which of the two the language definition sides with.
//!
//! It reads the parsed rule ([`crate::grl::ast::Rule`]) and a table of [`Fact`]s, the comments of one file.
//! The facts are the shared base (the trust boundary of parity: parsers and adapters are not under test).
//!
//! Scope, deliberately small: the `comment` and `directive "name"` kinds, `find`/`for`/`where`/`some`/`no`,
//! `and`/`or`/`not`/`any`, `~` against a regex literal or a regex knob, `==` `!=` `<` `<=` `>` `>=`
//! on `text`, `line` and `name`, and the positions `before`, `after`, `adjoins`. The world is closed: no
//! Unknown arises from these facts, so the answer is two-valued. Every other construct is refused with
//! [`Unsupported`], never guessed, so a rule outside the subset cannot pass for agreement.

// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF

use gob_ir::{Operator, Universal};
use gob_symbols::model_of_source_checked;
use gob_text::SourceText;

use crate::grl::Regex;
use crate::grl::ast::{
    Binding, ClauseKind, CmpOp, Cond, CondKind, HeaderKind, Literal, LiteralKind, Object, Position,
    Quant, RelKind, Rule, ShapeKind, Source, TermKind,
};

/// One comment of a file, the only kind of fact the reference reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    /// The comment text as the adapter read it.
    pub text: String,
    /// The first 1-based line.
    pub first_line: u32,
    /// The last 1-based line.
    pub last_line: u32,
    /// Byte offset of the start.
    pub start: u32,
    /// Byte offset one past the end.
    pub end: u32,
    /// The name of the first `frob:<name>` directive in the text, when there is one.
    pub directive: Option<String>,
}

/// A rule construct the reference does not implement; the string names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsupported(pub String);

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the reference interpreter does not implement {}", self.0)
    }
}

/// The name of the first `frob:<name>` directive in comment text (`frob:todo` is `todo`).
// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
#[must_use]
pub fn directive_of(text: &str) -> Option<String> {
    let rest = &text[text.find("frob:")? + "frob:".len()..];
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .unwrap_or(rest.len());
    (end > 0).then(|| rest[..end].to_owned())
}

/// The comment facts of source file `path` with text `text`, in source order.
///
/// # Errors
/// The file cannot be folded to a model (the production side then reports it Unresolved, not clean),
/// or it has a syntax hole (the engine fails closed there; this oracle declines).
// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
pub fn facts_of(path: &str, text: &str) -> Result<Vec<Fact>, String> {
    let model = model_of_source_checked(path, text).map_err(|e| e.to_string())?;
    let source = SourceText::new(text.to_owned()).map_err(|e| e.to_string())?;
    let term = model.term();
    if term.ids().any(|id| term.node(id).op().is_hole()) {
        // The engine is three-valued and fails closed around a syntax hole; this oracle is
        // two-valued, so it declines the file rather than guess what the engine reports there.
        return Err(
            "the file has a syntax hole, which the two-valued reference does not model".to_owned(),
        );
    }
    let mut out = Vec::new();
    for id in term.ids() {
        let n = term.node(id);
        let Operator::Universal(Universal::Comment { text: body }) = n.op() else {
            continue;
        };
        let Some(range) = n.location().span().map(|s| s.range) else {
            continue;
        };
        let last = if range.is_empty() {
            range.start()
        } else {
            gob_text::TextSize::new(u32::from(range.end()) - 1)
        };
        let (Some(a), Some(b)) = (source.line_col(range.start()), source.line_col(last)) else {
            continue;
        };
        out.push(Fact {
            text: body.clone(),
            first_line: a.line,
            last_line: b.line,
            start: u32::from(range.start()),
            end: u32::from(range.end()),
            directive: directive_of(body),
        });
    }
    out.sort_by_key(|f| (f.start, f.end));
    Ok(out)
}

/// A value of a term.
#[derive(Debug, Clone, PartialEq)]
enum Val {
    Node(usize),
    Str(String),
    Int(i64),
    Re(Regex),
}

/// The fact each bound variable stands for.
type Env = Vec<(String, usize)>;

struct Reader<'a> {
    rule: &'a Rule,
    facts: &'a [Fact],
}

fn unsupported<T>(what: impl Into<String>) -> Result<T, Unsupported> {
    Err(Unsupported(what.into()))
}

/// The 1-based first lines of the facts the rule's reports name, in report order per binding.
///
/// # Errors
/// The rule uses a construct outside the implemented subset.
// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
pub fn fire(rule: &Rule, facts: &[Fact]) -> Result<Vec<u32>, Unsupported> {
    let rd = Reader { rule, facts };
    let mut envs: Vec<Env> = vec![Vec::new()];
    let mut reports = Vec::new();
    for clause in &rule.clauses {
        match &clause.node {
            ClauseKind::Find(b) | ClauseKind::For(b) => {
                let mut next = Vec::new();
                for env in &envs {
                    next.extend(rd.bind(b, env)?);
                }
                envs = next;
            }
            ClauseKind::Where(c) => {
                let mut keep = Vec::new();
                for env in envs {
                    if rd.holds(c, &env)? {
                        keep.push(env);
                    }
                }
                envs = keep;
            }
            ClauseKind::Quant { quant, binding } => {
                let mut keep = Vec::new();
                for env in envs {
                    let any = !rd.bind(binding, &env)?.is_empty();
                    if any == (*quant == Quant::Some) {
                        keep.push(env);
                    }
                }
                envs = keep;
            }
            ClauseKind::Report(r) => reports.push(r),
            ClauseKind::Note(_) | ClauseKind::Fix(_) => {}
            other => return unsupported(format!("the clause {}", clause_word(other))),
        }
    }
    let mut lines = Vec::new();
    for env in &envs {
        for r in &reports {
            if let Some(w) = &r.when
                && !rd.holds(w, env)?
            {
                continue;
            }
            let Some((_, at)) = env.iter().rev().find(|(n, _)| *n == r.target.text) else {
                return unsupported(format!("a report on the unbound `{}`", r.target.text));
            };
            lines.push(facts[*at].first_line);
        }
    }
    lines.sort_unstable();
    lines.dedup();
    Ok(lines)
}

fn clause_word(k: &ClauseKind) -> &'static str {
    match k {
        ClauseKind::Forbid(_) => "forbid",
        ClauseKind::Require(_) => "require",
        ClauseKind::Def(_) => "def",
        ClauseKind::Unresolved(_) => "unresolved",
        _ => "this form",
    }
}

impl Reader<'_> {
    /// Every environment extending `env` by one fact for the binding's variable.
    fn bind(&self, b: &Binding, env: &Env) -> Result<Vec<Env>, Unsupported> {
        let Source::Shape(shape) = &b.source else {
            return unsupported("a side relation source");
        };
        let mut out = Vec::new();
        for (i, f) in self.facts.iter().enumerate() {
            if !shape_has(&shape.node, f)? {
                continue;
            }
            let mut e = env.clone();
            e.push((b.name.text.clone(), i));
            let mut ok = true;
            for rel in &b.rels {
                ok &= self.rel_holds(&Val::Node(i), &rel.node, &e)?;
            }
            if ok && let Some(c) = &b.filter {
                ok = self.holds(c, &e)?;
            }
            if ok {
                out.push(e);
            }
        }
        Ok(out)
    }

    fn holds(&self, c: &Cond, env: &Env) -> Result<bool, Unsupported> {
        Ok(match &c.node {
            CondKind::Or(cs) | CondKind::Any(cs) => {
                let mut any = false;
                for c in cs {
                    any |= self.holds(c, env)?;
                }
                any
            }
            CondKind::And(cs) => {
                let mut all = true;
                for c in cs {
                    all &= self.holds(c, env)?;
                }
                all
            }
            CondKind::Not(c) => !self.holds(c, env)?,
            CondKind::Quant { quant, binding } => {
                let any = !self.bind(binding, env)?.is_empty();
                any == (*quant == Quant::Some)
            }
            CondKind::RegexMatch { lhs, rhs } => {
                let (Val::Str(s), Val::Re(r)) = (self.term(lhs, env)?, self.term(rhs, env)?) else {
                    return unsupported("`~` with a non-regex pattern or a non-text subject");
                };
                compile(&r)?.is_match(&s)
            }
            CondKind::Cmp { op, lhs, rhs } => {
                let (a, b) = (self.term(lhs, env)?, self.term(rhs, env)?);
                let ord = match (a, b) {
                    (Val::Str(a), Val::Str(b)) => a.cmp(&b),
                    (Val::Int(a), Val::Int(b)) => a.cmp(&b),
                    _ => return unsupported("a comparison of mixed or non-scalar values"),
                };
                match op {
                    CmpOp::Eq => ord.is_eq(),
                    CmpOp::Ne => ord.is_ne(),
                    CmpOp::Lt => ord.is_lt(),
                    CmpOp::Le => ord.is_le(),
                    CmpOp::Gt => ord.is_gt(),
                    CmpOp::Ge => ord.is_ge(),
                }
            }
            CondKind::Rel { subject, rel } => {
                let s = self.term(subject, env)?;
                self.rel_holds(&s, &rel.node, env)?
            }
            _ => return unsupported("this condition form"),
        })
    }

    fn rel_holds(&self, subject: &Val, rel: &RelKind, env: &Env) -> Result<bool, Unsupported> {
        let (Val::Node(a), RelKind::Position { position, object }) = (subject, rel) else {
            return unsupported("a relation other than before, after, adjoins");
        };
        let others: Vec<usize> = match object {
            Object::Term(t) => match self.term(t, env)? {
                Val::Node(b) => vec![b],
                _ => return unsupported("a position object that is not a variable"),
            },
            Object::Shape(s) => {
                let mut v = Vec::new();
                for (i, f) in self.facts.iter().enumerate() {
                    if shape_has(&s.node, f)? {
                        v.push(i);
                    }
                }
                v
            }
        };
        let fa = &self.facts[*a];
        Ok(others.iter().any(|&b| {
            let fb = &self.facts[b];
            match position {
                Position::Before => fa.end <= fb.start,
                Position::After => fb.end <= fa.start,
                Position::Adjoins => {
                    let near = |end: u32, start: u32| end == start || end + 1 == start;
                    near(fa.last_line, fb.first_line) || near(fb.last_line, fa.first_line)
                }
            }
        }))
    }

    fn term(&self, term: &crate::grl::ast::Term, env: &Env) -> Result<Val, Unsupported> {
        match &term.node {
            TermKind::Literal(lit) => literal(lit),
            TermKind::Knob(w) => self.knob(&w.text),
            TermKind::Path(p) => {
                let segs: Vec<&str> = p.segments.iter().map(|w| w.text.as_str()).collect();
                let var = |name: &str| env.iter().rev().find(|b| b.0 == name).map(|b| b.1);
                match segs.as_slice() {
                    ["knob", name] => self.knob(name),
                    [bound] => var(bound)
                        .map(Val::Node)
                        .map_or_else(|| unsupported(format!("the unbound name `{bound}`")), Ok),
                    [bound, field] => {
                        let Some(idx) = var(bound) else {
                            return unsupported(format!("the unbound name `{bound}`"));
                        };
                        let fact = &self.facts[idx];
                        match *field {
                            "text" => Ok(Val::Str(fact.text.clone())),
                            "line" => Ok(Val::Int(i64::from(fact.first_line))),
                            "name" => fact.directive.clone().map_or_else(
                                || unsupported("`name` of a comment that is no directive"),
                                |d| Ok(Val::Str(d)),
                            ),
                            other => unsupported(format!("the field `{other}`")),
                        }
                    }
                    _ => unsupported("a path of more than two segments"),
                }
            }
            _ => unsupported("this term form"),
        }
    }

    fn knob(&self, name: &str) -> Result<Val, Unsupported> {
        for h in &self.rule.headers {
            if let HeaderKind::Knob(k) = &h.node
                && k.name.text == name
            {
                return literal(&k.default);
            }
        }
        unsupported(format!("the unknown knob `{name}`"))
    }
}

fn literal(l: &Literal) -> Result<Val, Unsupported> {
    match &l.node {
        LiteralKind::Str(s) => Ok(Val::Str(s.clone())),
        LiteralKind::Int(i) => i64::try_from(*i)
            .map(Val::Int)
            .or_else(|_| unsupported("a huge int")),
        LiteralKind::Regex(r) => Ok(Val::Re(r.clone())),
        _ => unsupported("this literal form"),
    }
}

fn shape_has(shape: &ShapeKind, f: &Fact) -> Result<bool, Unsupported> {
    match shape {
        ShapeKind::Kind { kind, fields, arg } => {
            if !fields.is_empty() {
                return unsupported("field equalities in a shape");
            }
            match (kind.text.as_str(), arg) {
                ("comment", None) => Ok(true),
                ("directive", None) => Ok(f.directive.is_some()),
                ("directive", Some(a)) => Ok(f.directive.as_deref() == Some(a.value.as_str())),
                (other, _) => unsupported(format!("the kind `{other}`")),
            }
        }
        ShapeKind::Alt(alts) => {
            let mut any = false;
            for a in alts {
                any |= shape_has(&a.node, f)?;
            }
            Ok(any)
        }
        ShapeKind::Snippet { .. } => unsupported("a snippet shape"),
    }
}

fn compile(r: &Regex) -> Result<regex::Regex, Unsupported> {
    regex::RegexBuilder::new(&r.pattern.replace("\\/", "/"))
        .case_insensitive(r.ignore_case)
        .multi_line(r.multi_line)
        .build()
        .or_else(|e| unsupported(format!("a regex the engine rejects: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grl::parse;
    use gob_text::FileInterner;

    const TODO001: &str = r#"rule TODO001 "bare-work-marker" {
  lang *
  severity error
  knob markers: regex = /\b(TODO|FIXME|XXX|HACK)\b/ "words that need an owner"

  find c: comment where c.text ~ knob.markers
  where not c.text ~ /\b[A-Z]+\([0-9A-Z]{26}\)/
  no d: directive "todo" where d adjoins c
  report c "bare work marker"
  explain """
    Own it.
  """
}
"#;

    fn rule(text: &str) -> Rule {
        let parsed = parse(FileInterner::new().intern("r.grl"), text);
        assert!(parsed.is_ok(), "{:?}", parsed.errors);
        parsed.file.rules.into_iter().next().expect("one rule")
    }

    fn lines(rule_text: &str, src: &str) -> Vec<u32> {
        fire(&rule(rule_text), &facts_of("a.rs", src).expect("folds")).expect("supported")
    }

    // frob:tests crates/gob-plan/src/reference.rs::fire
    #[test]
    fn a_bare_marker_fires_and_an_owned_or_directive_marked_one_does_not() {
        let src = "// TODO a\nfn a() {}\n// TODO(01J9QKX3M8Z4T7N2V5B6C0D1E2) b\n// frob:todo 01J9QKX3M8Z4T7N2V5B6C0D1E2\n// FIXME c\nfn b() {}\n/* HACK d */\n";
        assert_eq!(lines(TODO001, src), [1, 7]);
    }

    // frob:tests crates/gob-plan/src/reference.rs::facts_of
    #[test]
    fn facts_carry_lines_offsets_and_the_directive_name() {
        let f = facts_of("a.rs", "fn a() {}\n// frob:todo X\n").expect("folds");
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].first_line, f[0].last_line), (2, 2));
        assert_eq!(f[0].directive.as_deref(), Some("todo"));
    }

    // frob:tests crates/gob-plan/src/reference.rs::directive_of
    #[test]
    fn a_directive_name_stops_at_the_first_non_word_character() {
        assert_eq!(directive_of("x frob:todo-a 1").as_deref(), Some("todo-a"));
        assert_eq!(directive_of("frob: x"), None);
        assert_eq!(directive_of("plain"), None);
    }

    // frob:tests crates/gob-plan/src/reference.rs::fire
    #[test]
    fn a_construct_outside_the_subset_is_refused_not_guessed() {
        let r = rule(
            "rule X001 \"x\" {\n  lang *\n  severity error\n  find c: call\n  report c \"m\"\n  explain \"\"\"\n    x\n  \"\"\"\n}\n",
        );
        let err = fire(&r, &facts_of("a.rs", "// c\n").expect("folds"))
            .expect_err("call kind is not implemented");
        assert!(err.to_string().contains("call"), "{err}");
    }
}
