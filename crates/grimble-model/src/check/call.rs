//! Calls of a load-time `fn` in an expression (comptime.md 2.4, 6): the name (DECL001), the words that would read the
//! outside world (DECL008), the count of arguments (DECL005) and each argument against its declared parameter (DECL009).
//! A call is judged against the signature only; no frame from the body is ever shown (R3, R7).

// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC

use crate::ast::{ExprKind, FnDecl, FnParam, Ident, ParamTy, WhereExpr};
use crate::load_time::Label;
use crate::span::Span;

use super::Checker;
use super::where_expr::{Scope, Ty, article};

/// The words an author tries that would read the world outside the model: the word, what it reads and the way out.
const WORLD: [(&str, &str, &str); 8] = [
    (
        "today",
        "the clock",
        "there is no \"today\" at load time: delete this rule. To make something lapse on a date, write the date in the model\nas `until=2027-03-01` on an `accept` (a dated exception); frob itself reports an `accept` whose date has passed",
    ),
    (
        "now",
        "the clock",
        "there is no \"now\" at load time: delete this rule. To make something lapse on a date, write the date in the model\nas `until=2027-03-01` on an `accept` (a dated exception); frob itself reports an `accept` whose date has passed",
    ),
    (
        "env",
        "the environment",
        "write the value into the model as an `attr`, and read that",
    ),
    (
        "read",
        "files",
        "write what the file holds into the model as an `attr`, and read that",
    ),
    (
        "file",
        "files",
        "write what the file holds into the model as an `attr`, and read that",
    ),
    (
        "random",
        "randomness",
        "a model gives one result, so write the value you wanted into the model",
    ),
    (
        "http",
        "the network",
        "write what the page says into the model as an `attr`, and read that",
    ),
    (
        "fetch",
        "the network",
        "write what the page says into the model as an `attr`, and read that",
    ),
];

impl Checker<'_> {
    /// The type a call gives; a finding is raised for every fault and the type is then `Broken`.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    pub(super) fn call_type(
        &mut self,
        sc: &Scope<'_>,
        e: &WhereExpr,
        name: &Ident,
        args: &[WhereExpr],
    ) -> Ty {
        let Some(info) = self.fns.get(&name.text).cloned() else {
            self.unknown_call(sc, e, name);
            return Ty::Broken;
        };
        let f = &info.decl;
        let mut sound = true;
        if f.params.len() != args.len() {
            self.arity(sc, e, &info, args);
            sound = false;
        }
        for (i, (p, a)) in f.params.iter().zip(args).enumerate() {
            sound &= self.argument(sc, &info, (i + 1, p), a);
        }
        if sound { Ty::of(&f.ret) } else { Ty::Broken }
    }

    /// DECL008 for a word that reads the world, DECL001 for anything else.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn unknown_call(&mut self, sc: &Scope<'_>, e: &WhereExpr, name: &Ident) {
        let anchor = sc.anchor.to_owned();
        if let Some((_, reads, way)) = WORLD.iter().find(|(w, _, _)| *w == name.text) {
            let says = format!(
                "`{}()` reads {reads}; load-time code may not read the clock, files, the network or the environment",
                name.text
            );
            let err = self
                .load_error("DECL008", sc.file, e.span, &says)
                .map(|x| self.quote(x, sc.file, e.span))
                .map(|x| {
                    x.with(
                        Label::Why,
                        "a model must give the same result on every machine and every day, so its results can be cached",
                    )
                    .with(Label::Fix, way)
                });
            self.raise_load(err, sc.file, e.span, &anchor);
            return;
        }
        let says = format!("`{}(...)` calls a name that is not declared", name.text);
        let known = self.decls.get(&name.text).is_some();
        let close = self
            .fns
            .keys()
            .map(|k| (crate::units::edit_distance(k, &name.text), k.clone()))
            .filter(|(n, _)| *n <= 2)
            .min_by_key(|(n, _)| *n)
            .map(|(_, k)| k);
        let mut err = self
            .load_error("DECL001", sc.file, e.span, &says)
            .map(|x| self.quote(x, sc.file, e.span));
        if let Some(c) = close {
            let sig = self.fns[&c].decl.signature();
            err = err.map(|x| x.with(Label::Closest, &format!("fn {sig}")));
        }
        err = err.map(|x| {
            x.with(
                Label::Why,
                "the only names a call may use are `fn`s declared in the model; there are no builtins",
            )
        });
        let fix = if known {
            format!(
                "`{0}` is an attr, not a fn: write `attr {0} of A` to read it",
                name.text
            )
        } else {
            format!(
                "declare it, for example `fn {}(n: node) -> bool = ...;`, or write the condition out in full",
                name.text
            )
        };
        let err = err.map(|x| x.with(Label::Fix, &fix));
        self.raise_load(err, sc.file, e.span, &anchor);
    }

    /// The text of `span` in `file`.
    fn text_of(&self, file: usize, span: Span) -> String {
        self.root.files[file]
            .parsed
            .text
            .get(span.start..span.end)
            .unwrap_or("")
            .to_owned()
    }

    /// An example key of type `ty`, preferring the keys of `iface`.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn example_key(&self, ty: &Ty, iface: Option<&Ident>) -> Option<String> {
        let own = iface.and_then(|i| self.ifaces.get(&i.text));
        if let Some(i) = own
            && let Some(m) = i.members.iter().find(|m| Ty::of(&m.ty) == *ty)
        {
            return Some(m.key.clone());
        }
        self.decls
            .rows()
            .find(|d| Ty::of(&d.ty) == *ty)
            .map(|d| d.key.clone())
    }

    /// DECL005: the count of arguments against the signature.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn arity(
        &mut self,
        sc: &Scope<'_>,
        e: &WhereExpr,
        info: &super::func::FnInfo,
        args: &[WhereExpr],
    ) {
        let f = &info.decl;
        let (want, got) = (f.params.len(), args.len());
        let plural = |n: usize| if n == 1 { "argument" } else { "arguments" };
        let says = format!(
            "fn `{}` takes {want} {}, but {got} {} given",
            f.name.text,
            plural(want),
            if got == 1 { "was" } else { "were" }
        );
        let at = self.at(info.file, f.span);
        let mut written: Vec<String> = args.iter().map(|a| self.text_of(sc.file, a.span)).collect();
        let mut err = self
            .load_error("DECL005", sc.file, e.span, &says)
            .map(|x| self.quote(x, sc.file, e.span))
            .map(|x| x.with(Label::Wants, &format!("{}   ({at})", f.signature())));
        let fix = if got < want {
            for p in &f.params[got..] {
                let (ex, note) = self.placeholder(p);
                err = err.map(|x| x.with(Label::Missing, &format!("{}: {note}", p.name.text)));
                written.push(ex);
            }
            format!("{}({})", f.name.text, written.join(", "))
        } else {
            written.truncate(want);
            format!(
                "remove the extra argument: `{}({})`",
                f.name.text,
                written.join(", ")
            )
        };
        let err = err.map(|x| x.with(Label::Fix, &fix));
        self.raise_load(err, sc.file, e.span, sc.anchor);
    }

    /// The example argument for a parameter and what it is, in words.
    fn placeholder(&self, p: &FnParam) -> (String, String) {
        match &p.ty {
            ParamTy::Key(t) => {
                let ty = Ty::of(t);
                let key = self
                    .example_key(&ty, None)
                    .unwrap_or_else(|| "layer".to_owned());
                (
                    key.clone(),
                    format!("the name of {} attr, e.g. `{key}`", article(&ty.name())),
                )
            }
            ParamTy::Iface(i) => (
                "A".to_owned(),
                format!(
                    "a node that implements {}, e.g. a variable `A: {}`",
                    i.text, i.text
                ),
            ),
            ParamTy::Type(t) => {
                let ty = Ty::of(t);
                ("VALUE".to_owned(), format!("{} value", article(&ty.name())))
            }
        }
    }

    /// DECL009 for one argument; true when it meets its parameter.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn argument(
        &mut self,
        sc: &Scope<'_>,
        info: &super::func::FnInfo,
        (n, p): (usize, &FnParam),
        a: &WhereExpr,
    ) -> bool {
        let f = &info.decl;
        let at = self.at(info.file, p.span);
        let wants = format!(
            "{}: {}   (fn {}, {at})",
            p.name.text,
            p.ty.written(),
            f.name.text
        );
        match &p.ty {
            ParamTy::Key(t) => self.key_argument(sc, (n, f, &wants), t, a),
            ParamTy::Iface(i) => self.iface_argument(sc, (n, f, &wants), i, a),
            ParamTy::Type(t) => {
                let (want, got) = (Ty::of(t), self.type_of(sc, a));
                if got == Ty::Broken || want.comparable(&got) {
                    return true;
                }
                let says = format!(
                    "argument {n} of `{}` must be {}, but `{}` is {}",
                    f.name.text,
                    article(&want.name()),
                    self.text_of(sc.file, a.span),
                    article(&got.name())
                );
                let w = wants.clone();
                self.bad_argument(
                    sc,
                    a,
                    &says,
                    &w,
                    &format!("`{}`", self.text_of(sc.file, a.span)),
                    &format!("pass {} value", article(&want.name())),
                );
                false
            }
        }
    }

    /// A `key<T>` argument: a bare word naming a declared attr of type T, or a `key<T>` parameter of the same type.
    fn key_argument(
        &mut self,
        sc: &Scope<'_>,
        (n, f, wants): (usize, &FnDecl, &str),
        t: &crate::ast::AttrType,
        a: &WhereExpr,
    ) -> bool {
        let want = Ty::of(t);
        let word = match &a.kind {
            ExprKind::Ref(r) if r.segments.len() == 1 && !r.rooted => Some(r.segments[0].clone()),
            ExprKind::Var(v) => Some(v.text.clone()),
            _ => None,
        };
        let shown = self.text_of(sc.file, a.span);
        let Some(word) = word else {
            let says = format!(
                "argument {n} of `{}` must name {} attr, but `{shown}` is not an attr name",
                f.name.text,
                article(&want.name())
            );
            let fix = format!(
                "pass {} attr of the node, such as `{}`",
                article(&want.name()),
                self.example_key(&want, None)
                    .unwrap_or_else(|| "layer".to_owned())
            );
            self.bad_argument(sc, a, &says, wants, &format!("`{shown}`"), &fix);
            return false;
        };
        if let Some(q) = sc.params.iter().find(|q| q.name.text == word)
            && let ParamTy::Key(qt) = &q.ty
        {
            if Ty::of(qt) == want {
                return true;
            }
        }
        let got_ty = self.decls.get(&word).map(|d| (Ty::of(&d.ty), d.clone()));
        match got_ty {
            Some((ty, _)) if ty == want => true,
            Some((ty, d)) => {
                let says = format!(
                    "argument {n} of `{}` must name {} attr, but `{word}` is declared {}",
                    f.name.text,
                    article(&want.name()),
                    d.ty.written()
                );
                let decl = self.declared_site(&d);
                let mut fix = format!("pass {} attr", article(&want.name()));
                if let Some(i) = f.params.iter().find_map(|q| match &q.ty {
                    ParamTy::Iface(i) => Some(i.text.clone()),
                    _ => None,
                }) {
                    fix.push_str(&format!(" of {i}"));
                }
                if let Some(k) = self.example_key(&want, None) {
                    fix.push_str(&format!(", such as `{k}`"));
                }
                let _ = ty;
                self.bad_argument(sc, a, &says, wants, &format!("{word}, {decl}"), &fix);
                false
            }
            None => {
                let says = format!(
                    "argument {n} of `{}` must name {} attr, but `{word}` is not a declared attr",
                    f.name.text,
                    article(&want.name())
                );
                let mut fix = format!(
                    "declare it (`declare attr {word}: {};`), or pass a declared {} attr",
                    t.written(),
                    want.name()
                );
                if let Some(k) = self.example_key(&want, None) {
                    fix.push_str(&format!(", such as `{k}`"));
                }
                self.bad_argument(
                    sc,
                    a,
                    &says,
                    wants,
                    &format!("`{word}`, which no `declare attr` or interface declares"),
                    &fix,
                );
                false
            }
        }
    }

    /// An interface argument: a variable bound to that interface (or one that extends it), or a node that implements it.
    fn iface_argument(
        &mut self,
        sc: &Scope<'_>,
        (n, f, wants): (usize, &FnDecl, &str),
        want: &Ident,
        a: &WhereExpr,
    ) -> bool {
        let shown = self.text_of(sc.file, a.span);
        let bound = match &a.kind {
            ExprKind::Var(v) => sc
                .bound
                .iter()
                .find(|(name, _)| *name == v.text)
                .map(|(_, i)| i.map(|i| i.text.clone())),
            _ => None,
        };
        let have = match (&a.kind, bound) {
            (_, Some(Some(i))) => {
                if i == want.text || self.ancestors(&i).contains(&want.text) {
                    return true;
                }
                format!("`{shown}`, which is a `{i}`")
            }
            (ExprKind::Var(_), Some(None)) => {
                format!("`{shown}`, which is a node with no interface")
            }
            (ExprKind::Ref(r), _) => {
                let full = r.dotted();
                let ok = crate::where_claim::implementers(&self.idx, &want.text).contains(&full);
                if ok {
                    return true;
                }
                format!("`{full}`, which does not implement {}", want.text)
            }
            _ => format!("`{shown}`"),
        };
        let says = format!(
            "argument {n} of `{}` must be a node that implements {}, but {}",
            f.name.text,
            want.text,
            have.replace('`', "`")
        );
        let fix = format!("pass a variable or node that implements {}", want.text);
        self.bad_argument(sc, a, &says, wants, &have, &fix);
        false
    }

    /// `declared `attr crate: str;` (interface crate_node, FILE:L:C)`.
    fn declared_site(&mut self, d: &super::decl::Decl) -> String {
        let text = Self::declared_text(d);
        match &d.origin {
            super::decl::Origin::Std => format!("declared `{text}` by the std pack"),
            super::decl::Origin::Model { .. } => {
                let at = self.where_declared(d);
                format!("declared `{text}` ({at})")
            }
            super::decl::Origin::Interface { name, .. } => {
                let at = self.where_declared(d);
                format!("declared `{text}` (interface {name}, {at})")
            }
        }
    }

    /// The DECL009 error at argument `a`.
    fn bad_argument(
        &mut self,
        sc: &Scope<'_>,
        a: &WhereExpr,
        says: &str,
        wants: &str,
        got: &str,
        fix: &str,
    ) {
        let err = self
            .load_error("DECL009", sc.file, a.span, says)
            .map(|x| self.quote(x, sc.file, a.span))
            .map(|x| {
                x.with(Label::Wants, wants)
                    .with(Label::Got, got)
                    .with(Label::Fix, fix)
            });
        self.raise_load(err, sc.file, a.span, sc.anchor);
    }
}
