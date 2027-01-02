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
        (pos, param): (usize, &FnParam),
        arg: &WhereExpr,
    ) -> bool {
        let decl = &info.decl;
        let at = self.at(info.file, param.span);
        let site = Site {
            pos,
            decl,
            wants: format!(
                "{}: {}   (fn {}, {at})",
                param.name.text,
                param.ty.written(),
                decl.name.text
            ),
        };
        match &param.ty {
            ParamTy::Key(ty) => self.key_argument(sc, &site, ty, arg),
            ParamTy::Iface(want) => self.iface_argument(sc, &site, want, arg),
            ParamTy::Type(ty) => {
                let (want, got) = (Ty::of(ty), self.type_of(sc, arg));
                if got == Ty::Broken || want.comparable(&got) {
                    return true;
                }
                let shown = self.text_of(sc.file, arg.span);
                let says = format!(
                    "argument {pos} of `{}` must be {}, but `{shown}` is {}",
                    decl.name.text,
                    article(&want.name()),
                    article(&got.name())
                );
                let fix = format!("pass {} value", article(&want.name()));
                self.bad_argument(sc, arg, &says, (&site.wants, &format!("`{shown}`"), &fix));
                false
            }
        }
    }

    /// A `key<T>` argument: a bare word naming a declared attr of type T, or a `key<T>` parameter of the same type.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn key_argument(
        &mut self,
        sc: &Scope<'_>,
        site: &Site<'_>,
        ty: &crate::ast::AttrType,
        arg: &WhereExpr,
    ) -> bool {
        let want = Ty::of(ty);
        let word = match &arg.kind {
            ExprKind::Ref(r) if r.segments.len() == 1 && !r.rooted => Some(r.segments[0].clone()),
            ExprKind::Var(v) => Some(v.text.clone()),
            _ => None,
        };
        let shown = self.text_of(sc.file, arg.span);
        let (pos, func) = (site.pos, &site.decl.name.text);
        let example = self.example_key(&want, None);
        let such_as = example
            .as_ref()
            .map_or_else(String::new, |k| format!(", such as `{k}`"));
        let Some(word) = word else {
            let says = format!(
                "argument {pos} of `{func}` must name {} attr, but `{shown}` is not an attr name",
                article(&want.name())
            );
            let fix = format!("pass {} attr of the node{such_as}", article(&want.name()));
            self.bad_argument(sc, arg, &says, (&site.wants, &format!("`{shown}`"), &fix));
            return false;
        };
        let same_key_param = sc
            .params
            .iter()
            .find(|q| q.name.text == word)
            .is_some_and(|q| matches!(&q.ty, ParamTy::Key(qt) if Ty::of(qt) == want));
        if same_key_param {
            return true;
        }
        let declared = self.decls.get(&word).cloned();
        match declared {
            Some(d) if Ty::of(&d.ty) == want => true,
            Some(d) => {
                let says = format!(
                    "argument {pos} of `{func}` must name {} attr, but `{word}` is declared {}",
                    article(&want.name()),
                    d.ty.written()
                );
                let site_of = self.declared_site(&d);
                let of_iface = site
                    .decl
                    .params
                    .iter()
                    .find_map(|q| match &q.ty {
                        ParamTy::Iface(i) => Some(format!(" of {}", i.text)),
                        _ => None,
                    })
                    .unwrap_or_default();
                let fix = format!("pass {} attr{of_iface}{such_as}", article(&want.name()));
                self.bad_argument(
                    sc,
                    arg,
                    &says,
                    (&site.wants, &format!("{word}, {site_of}"), &fix),
                );
                false
            }
            None => {
                let says = format!(
                    "argument {pos} of `{func}` must name {} attr, but `{word}` is not a declared attr",
                    article(&want.name())
                );
                let fix = format!(
                    "declare it (`declare attr {word}: {};`), or pass a declared {} attr{such_as}",
                    ty.written(),
                    want.name()
                );
                let got = format!("`{word}`, which no `declare attr` or interface declares");
                self.bad_argument(sc, arg, &says, (&site.wants, &got, &fix));
                false
            }
        }
    }

    /// An interface argument: a variable bound to that interface (or one that extends it), or a node that implements it.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn iface_argument(
        &mut self,
        sc: &Scope<'_>,
        site: &Site<'_>,
        want: &Ident,
        arg: &WhereExpr,
    ) -> bool {
        let shown = self.text_of(sc.file, arg.span);
        let bound = match &arg.kind {
            ExprKind::Var(v) => sc
                .bound
                .iter()
                .find(|(name, _)| *name == v.text)
                .map(|(_, i)| i.map(|i| i.text.clone())),
            _ => None,
        };
        let have = match (&arg.kind, bound) {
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
                if crate::where_claim::implementers(&self.idx, &want.text).contains(&full) {
                    return true;
                }
                format!("`{full}`, which does not implement {}", want.text)
            }
            _ => format!("`{shown}`"),
        };
        let says = format!(
            "argument {} of `{}` must be a node that implements {}, but {have}",
            site.pos, site.decl.name.text, want.text
        );
        let fix = format!("pass a variable or node that implements {}", want.text);
        self.bad_argument(sc, arg, &says, (&site.wants, &have, &fix));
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

    /// The DECL009 error at argument `arg`, with the `wants`, `got` and `fix` lines.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn bad_argument(
        &mut self,
        sc: &Scope<'_>,
        arg: &WhereExpr,
        says: &str,
        (wants, got, fix): (&str, &str, &str),
    ) {
        let err = self
            .load_error("DECL009", sc.file, arg.span, says)
            .map(|x| self.quote(x, sc.file, arg.span))
            .map(|x| {
                x.with(Label::Wants, wants)
                    .with(Label::Got, got)
                    .with(Label::Fix, fix)
            });
        self.raise_load(err, sc.file, arg.span, sc.anchor);
    }
}

/// Which argument of which call is judged, and the parameter it meets as the `wants` line prints it.
struct Site<'a> {
    pos: usize,
    decl: &'a FnDecl,
    wants: String,
}
