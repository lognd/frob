//! Rust attribute meta items and `cfg` predicates, evaluated with `test` false.
//!
//! An item is test-gated iff its presence predicate is unsatisfiable once `test` is false, for
//! every assignment of every other cfg atom (docs/design/grimble/test-scope.md 3.2 item 3). The
//! atoms are treated as independent, which over-approximates satisfiability: a predicate whose
//! atoms are in fact exclusive (`all(unix, windows)`) is read as satisfiable, so the item stays
//! `prod`. Anything not understood is `None`, and the caller keeps the item `prod`.

// frob:ticket 01MA0G55APP2PBADSJV1707WNY

/// A `cfg` predicate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Cfg {
    /// `true` / `false`.
    Const(bool),
    /// `name` or `name = "value"`, spelled `name` or `name="value"`.
    Atom(String),
    /// `all(..)`.
    All(Vec<Cfg>),
    /// `any(..)`.
    Any(Vec<Cfg>),
    /// `not(..)`.
    Not(Box<Cfg>),
}

/// One meta item of an attribute argument list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Meta {
    /// `path`.
    Word(String),
    /// `path = literal`; the literal is `Some(text)` for a plain string literal, `None` otherwise.
    KeyValue(String, Option<String>),
    /// `path(items)`.
    List(String, Vec<Meta>),
}

/// The most cfg atoms other than `test` a predicate may hold before it is not decided.
const MAX_ATOMS: usize = 16;

/// One token of an attribute argument list.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Ident(String),
    /// A plain string literal's contents, or `None` for any other literal.
    Lit(Option<String>),
    Punct(char),
}

/// The tokens of `text`, comments dropped; `None` on anything a meta list cannot hold.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn lex(text: &str) -> Option<Vec<Tok>> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if b[i..].starts_with(b"//") {
            i += b[i..]
                .iter()
                .position(|&x| x == b'\n')
                .unwrap_or(b.len() - i);
        } else if b[i..].starts_with(b"/*") {
            i += 2 + text.get(i + 2..)?.find("*/")? + 2;
        } else if matches!(c, b'(' | b')' | b',' | b'=') {
            out.push(Tok::Punct(char::from(c)));
            i += 1;
        } else if c == b'"' {
            let (lit, len) = string_literal(&text[i..])?;
            out.push(Tok::Lit(lit));
            i += len;
        } else if c.is_ascii_alphanumeric() || c == b'_' || c == b':' {
            let len = b[i..]
                .iter()
                .position(|&x| !(x.is_ascii_alphanumeric() || x == b'_' || x == b':'))
                .unwrap_or(b.len() - i);
            let word = &text[i..i + len];
            out.push(if c.is_ascii_digit() {
                Tok::Lit(None)
            } else {
                Tok::Ident(word.to_owned())
            });
            i += len;
        } else {
            return None;
        }
    }
    Some(out)
}

/// The string literal at the start of `s` (which begins with `"`): its contents when it has no
/// escape, `None` contents otherwise, and its byte length. `None` when it is not closed.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn string_literal(s: &str) -> Option<(Option<String>, usize)> {
    let b = s.as_bytes();
    let mut i = 1;
    let mut escaped = false;
    while i < b.len() {
        match b[i] {
            b'\\' => {
                escaped = true;
                i += 2;
            }
            b'"' => {
                let body = (!escaped).then(|| s[1..i].to_owned());
                return Some((body, i + 1));
            }
            _ => i += 1,
        }
    }
    None
}

/// The comma-separated meta items of the argument list `text` (`(a, b = "x", c(d))`, with or
/// without the outer parentheses); `None` when it is not a meta list.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub(crate) fn parse_meta_list(text: &str) -> Option<Vec<Meta>> {
    let toks = lex(text)?;
    let inner = match (toks.first(), toks.last()) {
        (Some(Tok::Punct('(')), Some(Tok::Punct(')'))) => &toks[1..toks.len() - 1],
        _ => &toks[..],
    };
    let mut pos = 0;
    let items = metas(inner, &mut pos)?;
    (pos == inner.len()).then_some(items)
}

/// Meta items from `toks[*pos..]` up to (not including) a closing `)` or the end.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn metas(toks: &[Tok], pos: &mut usize) -> Option<Vec<Meta>> {
    let mut out = Vec::new();
    while *pos < toks.len() && toks[*pos] != Tok::Punct(')') {
        out.push(meta(toks, pos)?);
        match toks.get(*pos) {
            Some(Tok::Punct(',')) => *pos += 1,
            Some(Tok::Punct(')')) | None => {}
            Some(_) => return None,
        }
    }
    Some(out)
}

/// One meta item at `toks[*pos]`.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn meta(toks: &[Tok], pos: &mut usize) -> Option<Meta> {
    let Tok::Ident(name) = toks.get(*pos)? else {
        return None;
    };
    *pos += 1;
    match toks.get(*pos) {
        Some(Tok::Punct('=')) => {
            let Tok::Lit(value) = toks.get(*pos + 1)? else {
                return None;
            };
            *pos += 2;
            Some(Meta::KeyValue(name.clone(), value.clone()))
        }
        Some(Tok::Punct('(')) => {
            *pos += 1;
            let items = metas(toks, pos)?;
            (toks.get(*pos) == Some(&Tok::Punct(')'))).then_some(())?;
            *pos += 1;
            Some(Meta::List(name.clone(), items))
        }
        _ => Some(Meta::Word(name.clone())),
    }
}

/// The cfg predicate one meta item spells; `None` when it is not one.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub(crate) fn cfg_of(m: &Meta) -> Option<Cfg> {
    match m {
        Meta::Word(w) if w == "true" => Some(Cfg::Const(true)),
        Meta::Word(w) if w == "false" => Some(Cfg::Const(false)),
        Meta::Word(w) => Some(Cfg::Atom(w.clone())),
        Meta::KeyValue(k, Some(v)) => Some(Cfg::Atom(format!("{k}=\"{v}\""))),
        Meta::KeyValue(_, None) => None,
        Meta::List(op, items) => {
            let parts = items.iter().map(cfg_of).collect::<Option<Vec<_>>>()?;
            match op.as_str() {
                "all" => Some(Cfg::All(parts)),
                "any" => Some(Cfg::Any(parts)),
                "not" if parts.len() == 1 => Some(Cfg::Not(Box::new(parts[0].clone()))),
                _ => None,
            }
        }
    }
}

/// Adds every atom of `c` other than `test` to `out` (deduplicated, in order).
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn atoms<'c>(c: &'c Cfg, out: &mut Vec<&'c str>) {
    match c {
        Cfg::Const(_) => {}
        Cfg::Atom(a) if a == "test" => {}
        Cfg::Atom(a) => {
            if !out.contains(&a.as_str()) {
                out.push(a);
            }
        }
        Cfg::All(xs) | Cfg::Any(xs) => xs.iter().for_each(|x| atoms(x, out)),
        Cfg::Not(x) => atoms(x, out),
    }
}

/// `c` under `test = false` and the atoms in `on` true (every other atom false).
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn eval(c: &Cfg, on: &[&str]) -> bool {
    match c {
        Cfg::Const(b) => *b,
        Cfg::Atom(a) => a != "test" && on.contains(&a.as_str()),
        Cfg::All(xs) => xs.iter().all(|x| eval(x, on)),
        Cfg::Any(xs) => xs.iter().any(|x| eval(x, on)),
        Cfg::Not(x) => !eval(x, on),
    }
}

/// Whether some assignment of the atoms other than `test` makes `c` true with `test` false;
/// `None` when `c` has more than [`MAX_ATOMS`] such atoms (not decided).
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub(crate) fn satisfiable_without_test(c: &Cfg) -> Option<bool> {
    let mut names = Vec::new();
    atoms(c, &mut names);
    if names.len() > MAX_ATOMS {
        return None;
    }
    let found = (0u32..1 << names.len()).any(|mask| {
        let on: Vec<&str> = names
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, n)| *n)
            .collect();
        eval(c, &on)
    });
    Some(found)
}

/// True iff `c` is decided to be false whenever `test` is false: the item it guards is test-gated.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub(crate) fn is_test_gated(c: &Cfg) -> bool {
    satisfiable_without_test(c) == Some(false)
}

/// The conjunction of `parts`, flattened; `Const(true)` when empty.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
// frob:ticket 01MB6H7W72S99NPRKYWEB62ZHY
pub(crate) fn all_of(parts: Vec<Cfg>) -> Cfg {
    let mut flat = Vec::new();
    for p in parts {
        match p {
            Cfg::Const(true) => {}
            Cfg::All(xs) => flat.extend(xs),
            other => flat.push(other),
        }
    }
    match flat.len() {
        0 => Cfg::Const(true),
        1 => flat.pop().unwrap_or(Cfg::Const(true)),
        _ => Cfg::All(flat),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(text: &str) -> Cfg {
        let items = parse_meta_list(text).expect("meta list");
        assert_eq!(items.len(), 1, "{items:?}");
        cfg_of(&items[0]).expect("cfg")
    }

    // frob:tests crates/gob-symbols/src/test_scope/cfg.rs::parse_meta_list
    #[test]
    fn meta_lists_read_words_values_and_nested_lists() {
        let m = parse_meta_list("(a, b = \"x\", c(d, e = 1), /* c */ f::g)").expect("meta");
        assert_eq!(
            m,
            [
                Meta::Word("a".into()),
                Meta::KeyValue("b".into(), Some("x".into())),
                Meta::List(
                    "c".into(),
                    vec![Meta::Word("d".into()), Meta::KeyValue("e".into(), None)]
                ),
                Meta::Word("f::g".into()),
            ]
        );
        assert_eq!(
            parse_meta_list("(k = \"a\\\"b\")"),
            Some(vec![Meta::KeyValue("k".into(), None)])
        );
        for bad in ["(a b)", "(a(b)", "(a = )", "($x)", "(\"open)"] {
            assert_eq!(parse_meta_list(bad), None, "{bad}");
        }
    }

    // frob:tests crates/gob-symbols/src/test_scope/cfg.rs::is_test_gated
    #[test]
    fn a_predicate_false_without_test_gates_and_any_other_does_not() {
        for gated in [
            "(test)",
            "(all(test, unix))",
            "(not(not(test)))",
            "(all(test, any(unix, windows)))",
            "(false)",
            "(all(unix, not(unix)))",
        ] {
            assert!(is_test_gated(&cfg(gated)), "{gated}");
        }
        for open in [
            "(any(test, feature = \"x\"))",
            "(debug_assertions)",
            "(not(feature = \"x\"))",
            "(not(test))",
            "(unix)",
            "(true)",
        ] {
            assert!(!is_test_gated(&cfg(open)), "{open}");
        }
    }

    // frob:tests crates/gob-symbols/src/test_scope/cfg.rs::satisfiable_without_test
    #[test]
    fn too_many_atoms_is_not_decided() {
        let many: Vec<String> = (0..=MAX_ATOMS).map(|i| format!("f{i}")).collect();
        let text = format!("(all(test, {}))", many.join(", "));
        assert_eq!(satisfiable_without_test(&cfg(&text)), None);
        assert!(!is_test_gated(&cfg(&text)));
    }

    // frob:tests crates/gob-symbols/src/test_scope/cfg.rs::cfg_of
    #[test]
    fn unknown_operators_and_non_string_values_are_not_predicates() {
        for bad in ["(maybe(test))", "(not(a, b))", "(feature = 1)"] {
            let items = parse_meta_list(bad).expect("meta");
            assert_eq!(cfg_of(&items[0]), None, "{bad}");
        }
    }

    // frob:tests crates/gob-symbols/src/test_scope/cfg.rs::all_of
    #[test]
    fn all_of_flattens_and_drops_true() {
        assert_eq!(all_of(vec![]), Cfg::Const(true));
        assert_eq!(
            all_of(vec![Cfg::Const(true), Cfg::Atom("a".into())]),
            Cfg::Atom("a".into())
        );
        let nested = all_of(vec![
            Cfg::All(vec![Cfg::Atom("a".into()), Cfg::Atom("b".into())]),
            Cfg::Atom("c".into()),
        ]);
        assert_eq!(
            nested,
            Cfg::All(vec![
                Cfg::Atom("a".into()),
                Cfg::Atom("b".into()),
                Cfg::Atom("c".into())
            ])
        );
    }
}
