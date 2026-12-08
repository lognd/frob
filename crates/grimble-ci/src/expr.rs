//! GitHub Actions expressions (`if:` conditions and `${{ }}` values), parsed and evaluated
//! structurally.
//!
//! The grammar is the documented one: literals, contexts (`github.ref`, `a['b']`, `a.*.c`),
//! function calls, `!`, the comparisons `== != < <= > >=`, `&&` and `||`. What the rules need from
//! it is a sound answer to "does this condition being true (or false) imply property P", so
//! [`Expr::when_true`] and [`Expr::when_false`] fold `&&`, `||` and `!` by their truth tables over
//! caller-supplied leaf judgements; a leaf the caller does not know implies nothing, so an
//! `always() || <guard>` never counts as the guard.

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6

/// A literal value.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Lit {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A number.
    Num(f64),
    /// A string.
    Str(String),
}

/// A parsed expression.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expr {
    /// A literal.
    Lit(Lit),
    /// A context path, lowercased; `*` is a wildcard and `[]` a dynamic index.
    Ctx(Vec<String>),
    /// A function call, name lowercased.
    Call(String, Vec<Expr>),
    /// `!e`.
    Not(Box<Expr>),
    /// `a == b`.
    Eq(Box<Expr>, Box<Expr>),
    /// `a && b`.
    And(Box<Expr>, Box<Expr>),
    /// `a || b`.
    Or(Box<Expr>, Box<Expr>),
    /// An ordering comparison (opaque to the rules).
    Cmp(Box<Expr>, Box<Expr>),
}

/// A lexical token.
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    /// A literal.
    Lit(Lit),
    /// A name or dotted path piece.
    Name(String),
    /// Punctuation or an operator.
    Op(&'static str),
}

/// The operators and punctuation, longest first.
const OPS: [&str; 15] = [
    "==", "!=", "<=", ">=", "&&", "||", "<", ">", "!", "(", ")", "[", "]", ",", ".",
];

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
/// The tokens of `s`, or None for a character outside the grammar.
fn lex(s: &str) -> Option<Vec<Tok>> {
    let chars: Vec<char> = s.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == '\'' {
            let mut text = String::new();
            i += 1;
            loop {
                match (chars.get(i), chars.get(i + 1)) {
                    (Some('\''), Some('\'')) => {
                        text.push('\'');
                        i += 2;
                    }
                    (Some('\''), _) => {
                        i += 1;
                        break;
                    }
                    (Some(&ch), _) => {
                        text.push(ch);
                        i += 1;
                    }
                    (None, _) => return None,
                }
            }
            toks.push(Tok::Lit(Lit::Str(text)));
        } else if c.is_ascii_digit()
            || (c == '-' && chars.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '.') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            toks.push(Tok::Lit(Lit::Num(text.parse().ok()?)));
        } else if c.is_alphabetic() || c == '_' || c == '*' {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_alphanumeric() || matches!(chars[i], '_' | '-')) {
                i += 1;
            }
            toks.push(Tok::Name(chars[start..i].iter().collect()));
        } else {
            let rest: String = chars[i..].iter().take(2).collect();
            let op = OPS.iter().find(|o| rest.starts_with(**o))?;
            toks.push(Tok::Op(op));
            i += op.len();
        }
    }
    Some(toks)
}

/// A recursive-descent parser over tokens.
struct Parser {
    /// The tokens.
    toks: Vec<Tok>,
    /// The next token.
    at: usize,
}

impl Parser {
    /// True and consume when the next token is operator `op`.
    fn eat(&mut self, op: &str) -> bool {
        if matches!(self.toks.get(self.at), Some(Tok::Op(o)) if *o == op) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    // frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
    /// `a || b || ..`.
    fn or(&mut self) -> Option<Expr> {
        let mut left = self.and()?;
        while self.eat("||") {
            left = Expr::Or(Box::new(left), Box::new(self.and()?));
        }
        Some(left)
    }

    /// `a && b && ..`.
    fn and(&mut self) -> Option<Expr> {
        let mut left = self.equality()?;
        while self.eat("&&") {
            left = Expr::And(Box::new(left), Box::new(self.equality()?));
        }
        Some(left)
    }

    /// `a == b`, `a != b` (the latter as `Not(Eq)`).
    fn equality(&mut self) -> Option<Expr> {
        let mut left = self.compare()?;
        loop {
            if self.eat("==") {
                left = Expr::Eq(Box::new(left), Box::new(self.compare()?));
            } else if self.eat("!=") {
                let eq = Expr::Eq(Box::new(left), Box::new(self.compare()?));
                left = Expr::Not(Box::new(eq));
            } else {
                return Some(left);
            }
        }
    }

    /// `a < b` and friends.
    fn compare(&mut self) -> Option<Expr> {
        let mut left = self.unary()?;
        while ["<=", ">=", "<", ">"].iter().any(|o| self.eat(o)) {
            left = Expr::Cmp(Box::new(left), Box::new(self.unary()?));
        }
        Some(left)
    }

    /// `!e`.
    fn unary(&mut self) -> Option<Expr> {
        if self.eat("!") {
            return Some(Expr::Not(Box::new(self.unary()?)));
        }
        self.primary()
    }

    /// A literal, a parenthesised expression, a call or a context.
    fn primary(&mut self) -> Option<Expr> {
        let tok = self.toks.get(self.at)?.clone();
        self.at += 1;
        match tok {
            Tok::Lit(l) => Some(Expr::Lit(l)),
            Tok::Op("(") => {
                let inner = self.or()?;
                self.eat(")").then_some(inner)
            }
            Tok::Name(n) => match n.as_str() {
                "true" => Some(Expr::Lit(Lit::Bool(true))),
                "false" => Some(Expr::Lit(Lit::Bool(false))),
                "null" => Some(Expr::Lit(Lit::Null)),
                _ if self.eat("(") => self.call(&n),
                _ => self.context(&n),
            },
            Tok::Op(_) => None,
        }
    }

    /// The arguments of a call whose `(` was eaten.
    fn call(&mut self, name: &str) -> Option<Expr> {
        let mut args = Vec::new();
        if !self.eat(")") {
            loop {
                args.push(self.or()?);
                if self.eat(")") {
                    break;
                }
                if !self.eat(",") {
                    return None;
                }
            }
        }
        Some(Expr::Call(name.to_ascii_lowercase(), args))
    }

    /// The rest of a context path after its first name.
    fn context(&mut self, first: &str) -> Option<Expr> {
        let mut path = vec![first.to_ascii_lowercase()];
        loop {
            if self.eat(".") {
                match self.toks.get(self.at)? {
                    Tok::Name(n) => path.push(n.to_ascii_lowercase()),
                    _ => return None,
                }
                self.at += 1;
            } else if self.eat("[") {
                let index = self.or()?;
                if !self.eat("]") {
                    return None;
                }
                path.push(match index {
                    Expr::Lit(Lit::Str(s)) => s.to_ascii_lowercase(),
                    _ => "[]".to_owned(),
                });
            } else {
                return Some(Expr::Ctx(path));
            }
        }
    }
}

/// The text between `${{` and `}}` when `s` is exactly one expression, else None.
fn unwrap_single(s: &str) -> Option<&str> {
    let inner = s.trim().strip_prefix("${{")?.strip_suffix("}}")?;
    (!inner.contains("}}") && !inner.contains("${{")).then_some(inner)
}

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
/// Parse the `if:` text `s` (wrapped in `${{ }}` or bare). None when it is not one expression of
/// the grammar, in which case the caller must treat the condition as not proving anything.
pub(crate) fn parse(s: &str) -> Option<Expr> {
    let body = unwrap_single(s).unwrap_or(s);
    if body.contains("${{") {
        return None;
    }
    let mut p = Parser {
        toks: lex(body)?,
        at: 0,
    };
    let e = p.or()?;
    (p.at == p.toks.len()).then_some(e)
}

// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
/// Every expression inside the `${{ }}` spans of `text`; a span that does not parse is returned
/// as its raw text in the second list.
pub(crate) fn spans(text: &str) -> (Vec<Expr>, Vec<String>) {
    let (mut ok, mut raw) = (Vec::new(), Vec::new());
    let mut rest = text;
    while let Some(at) = rest.find("${{") {
        let Some(len) = rest[at..].find("}}") else {
            raw.push(rest[at..].to_owned());
            break;
        };
        let inner = &rest[at + 3..at + len];
        match parse(inner) {
            Some(e) => ok.push(e),
            None => raw.push(inner.to_owned()),
        }
        rest = &rest[at + len + 2..];
    }
    (ok, raw)
}

impl Expr {
    /// Every context path mentioned anywhere in the expression.
    pub(crate) fn contexts(&self) -> Vec<&[String]> {
        let mut out = Vec::new();
        self.collect(&mut out);
        out
    }

    /// Push the context paths of `self` onto `out`.
    fn collect<'a>(&'a self, out: &mut Vec<&'a [String]>) {
        match self {
            Self::Ctx(p) => out.push(p),
            Self::Call(_, args) => args.iter().for_each(|a| a.collect(out)),
            Self::Not(a) => a.collect(out),
            Self::Eq(a, b) | Self::And(a, b) | Self::Or(a, b) | Self::Cmp(a, b) => {
                a.collect(out);
                b.collect(out);
            }
            Self::Lit(_) => {}
        }
    }

    /// `x == false` is `!x` and `x == true` is `x`; every other node is unchanged.
    fn simplified(&self) -> Self {
        if let Self::Eq(a, b) = self {
            match (&**a, &**b) {
                (Self::Lit(Lit::Bool(v)), x) | (x, Self::Lit(Lit::Bool(v))) => {
                    return if *v {
                        x.clone()
                    } else {
                        Self::Not(Box::new(x.clone()))
                    };
                }
                _ => {}
            }
        }
        self.clone()
    }

    /// True when the expression being truthy implies the property `leaf` judges: `leaf(e)` returns
    /// `(implied when e is truthy, implied when e is falsy)` for a node that is not `&&`, `||`
    /// or `!`.
    pub(crate) fn when_true(&self, leaf: &dyn Fn(&Self) -> (bool, bool)) -> bool {
        match self.simplified() {
            Self::And(a, b) => a.when_true(leaf) || b.when_true(leaf),
            Self::Or(a, b) => a.when_true(leaf) && b.when_true(leaf),
            Self::Not(a) => a.when_false(leaf),
            e => leaf(&e).0,
        }
    }

    /// True when the expression being falsy implies the property (see [`Self::when_true`]).
    pub(crate) fn when_false(&self, leaf: &dyn Fn(&Self) -> (bool, bool)) -> bool {
        match self.simplified() {
            Self::And(a, b) => a.when_false(leaf) && b.when_false(leaf),
            Self::Or(a, b) => a.when_false(leaf) || b.when_false(leaf),
            Self::Not(a) => a.when_true(leaf),
            e => leaf(&e).1,
        }
    }

    /// The string literal and the context path of an `==` between them, either order.
    pub(crate) fn eq_ctx_str(&self) -> Option<(String, String)> {
        let Self::Eq(a, b) = self else { return None };
        match (&**a, &**b) {
            (Self::Ctx(p), Self::Lit(Lit::Str(s))) | (Self::Lit(Lit::Str(s)), Self::Ctx(p)) => {
                Some((p.join("."), s.to_ascii_lowercase()))
            }
            _ => None,
        }
    }
}
