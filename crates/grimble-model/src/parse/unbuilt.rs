//! Productions the grammar parses and prints but no rule reads yet (language-v2.md 8, slice L3).
//!
//! Each one is checked for shape with the real helpers (`ref_path`, `selector`, `atom`, `value`),
//! then kept as [`ClauseKind::Unbuilt`] with one canonical line, so fmt round-trips it and check
//! refuses it as MDL000 `not-built` naming the slice that reads it.

// frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB

use super::{PResult, Parser, fail};
use crate::args::SlotArg;
use crate::ast::{
    ClaimWhat, ClauseKind, Evidence, GrantSlot, KeyVal, RefPath, Sel, StandsFor, Unbuilt,
};
use crate::lex::{Punct, Tok};

impl Parser<'_> {
    /// The canonical one-line text of the tokens from `from` to the cursor: single spaces, none
    /// before `, ; )` or around `. :: =`, none after `(`, and one before `(` only after `only`.
    pub(super) fn canon_text(&self, from: usize) -> String {
        let mut out = String::new();
        let mut prev: Option<&Tok> = None;
        for t in &self.toks[from..self.pos] {
            let glued = !matches!((prev, &t.tok), (Some(Tok::Ident(w)), Tok::P(Punct::LParen)) if w == "only")
                && matches!(
                    (prev, &t.tok),
                    (
                        None | Some(Tok::P(
                            Punct::LParen | Punct::Dot | Punct::ColonColon | Punct::Eq
                        )),
                        _
                    ) | (
                        _,
                        Tok::P(
                            Punct::Comma
                                | Punct::Semi
                                | Punct::RParen
                                | Punct::Dot
                                | Punct::ColonColon
                                | Punct::Eq
                                | Punct::LParen
                        )
                    )
                );
            if !glued {
                out.push(' ');
            }
            out.push_str(t.span.slice(self.src));
            prev = Some(&t.tok);
        }
        out
    }

    /// The clause for the tokens from `from` to the cursor, refused later by check.
    pub(super) fn unbuilt(
        &self,
        from: usize,
        word: &'static str,
        slice: &'static str,
    ) -> ClauseKind {
        ClauseKind::Unbuilt(Unbuilt {
            word,
            slice,
            text: self.canon_text(from),
        })
    }

    /// A comma list of names: `ref, ref`.
    // frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
    pub(super) fn ref_list(&mut self, what: &str) -> PResult<Vec<RefPath>> {
        let mut out = vec![self.ref_path(what)?];
        while self.eat_p(Punct::Comma) {
            out.push(self.ref_path(what)?);
        }
        Ok(out)
    }

    /// `DIM [(name)]` of a distributed-stacks offer or need.
    fn dimension_ref(&mut self) -> PResult<()> {
        self.any_ident("a dimension")?;
        if self.eat_p(Punct::LParen) {
            self.any_ident("an operation name")?;
            self.expect_p(Punct::RParen)?;
        }
        Ok(())
    }

    /// The node and flow clauses `key`, `only`, `needs` and `offers DIM = V`
    /// (cursor after the head word).
    // frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
    pub(super) fn node_unbuilt(&mut self, word: &str, from: usize) -> PResult<ClauseKind> {
        let slice = match word {
            "key" => {
                self.string("a key string")?;
                ("key", "L10")
            }
            "needs" => {
                self.dimension_ref()?;
                if !(self.eat_p(Punct::Ge) || self.eat_p(Punct::Eq) || self.eat_p(Punct::Le)) {
                    return self.unexpected("`>=`, `=` or `<=`");
                }
                self.value()?;
                ("needs", "DS")
            }
            _ => {
                self.dimension_ref()?;
                self.expect_p(Punct::Eq)?;
                self.value()?;
                ("offers", "DS")
            }
        };
        Ok(self.unbuilt(from, slice.0, slice.1))
    }

    /// `only PART {, PART};` (cursor after `only`): selectors (slice L5) and `(slot=V, ...)` groups
    /// (slice L10).
    // frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
    // frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
    pub(super) fn only_clause(&mut self) -> PResult<ClauseKind> {
        let mut picked = Vec::new();
        let mut groups = Vec::new();
        loop {
            if self.eat_p(Punct::LParen) {
                groups.push(self.only_group()?);
            } else {
                self.stop_at_comma = true;
                let sel = self.selector();
                self.stop_at_comma = false;
                picked.push(sel?);
            }
            if !self.eat_p(Punct::Comma) {
                return Ok(ClauseKind::Only(picked, groups));
            }
        }
    }

    /// `slot=V {, slot=V} )` of an `only` slot group (the `(` is read): a quoted string or a port.
    // frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
    fn only_group(&mut self) -> PResult<Vec<GrantSlot>> {
        let mut group = Vec::new();
        loop {
            let name = self.any_ident("a slot name")?;
            self.expect_p(crate::lex::SLOT_SEP_PUNCT)?;
            let t = self.peek().clone();
            let value = match &t.tok {
                Tok::Str(_) => SlotArg::Str(self.string("a string")?.value),
                Tok::Number(n) => {
                    self.bump();
                    match n.parse::<u16>() {
                        Ok(p) if p >= 1 => SlotArg::Port(p),
                        _ => return fail(t.span, "a port is a number in 1..65535"),
                    }
                }
                _ => return self.unexpected("a quoted value or a port number"),
            };
            group.push(GrantSlot {
                name,
                value,
                value_span: t.span,
            });
            if !self.eat_p(Punct::Comma) {
                break;
            }
        }
        self.expect_p(Punct::RParen)?;
        Ok(group)
    }

    /// The sentence clauses that start with a name: `A depends on B only via C`, `G survives ...`,
    /// and the removed `A reaches B` and `N uses A only via U` (cursor on the first name).
    pub(super) fn relation_clause(&mut self, word: &str) -> PResult<Option<ClauseKind>> {
        // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
        // a goal path (`s.customer.buy survives ...`) has dots between the name and the verb
        let mut n = 1;
        while matches!(self.peek_n(n).tok, Tok::P(Punct::Dot))
            && matches!(self.peek_n(n + 1).tok, Tok::Ident(_))
        {
            n += 2;
        }
        if n > 1 && matches!(&self.peek_n(n).tok, Tok::Ident(w) if w == "survives") {
            return self.survives_clause();
        }
        let Tok::Ident(second) = self.peek_n(1).tok.clone() else {
            return Ok(None);
        };
        if word == "never" {
            return Ok(None);
        }
        let at = self.peek_n(1).span;
        match second.as_str() {
            "reaches" => fail(
                at,
                "`A reaches B` was removed; write `A flows to B;` (language-v2.md 3.7)",
            ),
            "uses" => fail(
                at,
                "`N uses A only via U` was respelled; write `never N uses A except via U;` (language-v2.md 3.7)",
            ),
            "depends" => {
                let a = self.ref_path("a node name")?;
                self.expect_kw("depends")?;
                self.expect_kw("on")?;
                let b = self.ref_path("a node name")?;
                if !self.eat_kw("only") {
                    return self.unexpected("`only via`");
                }
                self.expect_kw("via")?;
                let mut via = vec![self.ref_path("a mediator node")?];
                while self.eat_p(Punct::Comma) {
                    via.push(self.ref_path("a mediator node")?);
                }
                Ok(Some(ClauseKind::What(ClaimWhat::DependsVia(a, b, via))))
            }
            "survives" => self.survives_clause(),
            _ => Ok(None),
        }
    }

    /// `GOAL survives UNIT, ...;` and `GOAL survives all but UNIT, ...;`, cursor on the goal path.
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    fn survives_clause(&mut self) -> PResult<Option<ClauseKind>> {
        let subject = self.ref_path("a goal name")?;
        self.expect_kw("survives")?;
        let all_but =
            self.at_kw("all") && matches!(&self.peek_n(1).tok, Tok::Ident(b) if b == "but");
        if all_but {
            self.bump();
            self.bump();
            if self.at_p(Punct::Semi) {
                return fail(
                    self.peek().span,
                    "`survives all but` needs a list; write `GOAL survives NODE;` to name what survives",
                );
            }
        }
        let mut units = vec![self.ref_path("an outage unit")?];
        while self.eat_p(Punct::Comma) {
            units.push(self.ref_path("an outage unit")?);
        }
        Ok(Some(ClauseKind::What(ClaimWhat::Survives {
            subject,
            all_but,
            units,
        })))
    }

    /// True on a `survives` sentence written where no node body or goal variant holds it: either
    /// the bare word (`survives a, b;`) or `PATH survives ...`.
    // frob:ticket 01MA567N6YHPAX0DQZJ7AZX5KH
    pub(super) fn at_misplaced_survives(&self) -> bool {
        let is = |n: usize| matches!(&self.peek_n(n).tok, Tok::Ident(w) if w == "survives");
        if is(0) {
            return true;
        }
        let mut n = 0;
        while matches!(self.peek_n(n).tok, Tok::Ident(_)) {
            if is(n + 1) {
                return true;
            }
            if self.peek_n(n + 1).tok != Tok::P(Punct::Dot) {
                return false;
            }
            n += 2;
        }
        false
    }

    /// The refusal for a misplaced `survives`, cursor on its first token; the recovery skips to `;`.
    // frob:ticket 01MA567N6YHPAX0DQZJ7AZX5KH
    pub(super) fn misplaced_survives<T>(&self) -> PResult<T> {
        fail(
            self.peek().span,
            "`survives` is misplaced: write the claim `GOAL survives UNIT, ...;` (or `GOAL survives all but UNIT, ...;`) inside a `claim NAME { ... }`, and `survives UNIT, ...;` inside a goal variant, `NAME { survives f.a; }` (design-guarantees.md 6.1)",
        )
    }

    /// `except via SEL` after `never N uses A` (cursor on `except`); the one carve-out a claim has.
    // frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
    pub(super) fn never_except(&mut self) -> PResult<Sel> {
        self.bump();
        self.expect_kw("via")?;
        self.selector_to(true)
    }

    /// `for outage|sends|returns [keys]` after a `verified_by` selector (cursor on `for`): `outage`
    /// is the fault case of a `double` (L18); `sends` and `returns` stay unbuilt.
    // frob:ticket 01MACVB571YM1F9SA4MYJS39PD
    pub(super) fn verified_part(&mut self, from: usize, sel: Sel) -> PResult<ClauseKind> {
        self.bump();
        let part = self.any_ident("`outage`, `sends` or `returns`")?;
        if !matches!(part.text.as_str(), "outage" | "sends" | "returns") {
            return fail(
                part.span,
                "a verified part is `outage`, `sends` or `returns`",
            );
        }
        let keys = self.key_vals()?;
        if part.text == "outage" && keys.is_empty() {
            return Ok(ClauseKind::Evidence(Evidence::Outage(sel)));
        }
        Ok(self.unbuilt(from, "verified_by for", "L18"))
    }

    /// `stands_for X;`: a selector literal names a unit, a bare name a flow (cursor after the word).
    // frob:ticket 01MACVB571YM1F9SA4MYJS39PD
    pub(super) fn stands_for(&mut self) -> PResult<StandsFor> {
        if matches!(self.peek().tok, Tok::Str(_)) {
            return Ok(StandsFor::Unit(self.selector()?));
        }
        Ok(StandsFor::Flow(
            self.ref_path("a flow name or a unit selector")?,
        ))
    }

    /// `(key=value, ...)` after `versioning` (language-v2.md 3.7: `name=value` lives in parentheses).
    pub(super) fn versioning_keys(&mut self) -> PResult<Vec<KeyVal>> {
        if !self.at_p(Punct::LParen) {
            return fail(
                self.peek().span,
                "`versioning scheme=...` was respelled; write `versioning(scheme=semver, current=\"1.0.0\", compat=backward);` (language-v2.md 3.7)",
            );
        }
        self.bump();
        let mut out = Vec::new();
        while !self.at_p(Punct::RParen) {
            let key = self.any_ident("an attribute key")?;
            self.expect_p(Punct::Eq)?;
            let value = self.value()?;
            out.push(KeyVal { key, value });
            if !self.eat_p(Punct::Comma) {
                break;
            }
        }
        self.expect_p(Punct::RParen)?;
        Ok(out)
    }
}

/// The slice that reads the plan facts of an `artifact`; until it lands they are inert (work-truth.md section 9).
pub const PLAN_FACT_SLICE: &str = "W4";

/// What a `delivers` clause may name (work-truth.md 2.1).
const DELIVERS_KINDS: [&str; 6] = [
    "rule",
    "verb",
    "keyword",
    "production",
    "config_key",
    "pack",
];

impl Parser<'_> {
    /// The plan facts of a deliverable (work-truth.md 2.1): `delivers KIND NAME`, `ticket "ID"`,
    /// `after ITEM`, `size S` and `lane A, B`. Kept as [`ClauseKind::Unbuilt`] with the slice
    /// [`PLAN_FACT_SLICE`]: check lets them through on an `artifact` and `grimble status --view plan`
    /// reads them. `None` when the cursor is not on one (cursor on the word).
    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    pub(super) fn plan_fact(&mut self, word: &str, from: usize) -> PResult<Option<ClauseKind>> {
        let name: &'static str = match word {
            "delivers" => "delivers",
            "ticket" => "ticket",
            "after" => "after",
            "lane" => "lane",
            "size" if matches!(self.peek_n(1).tok, Tok::Ident(_)) => "size",
            _ => return Ok(None),
        };
        self.bump();
        match name {
            "delivers" => {
                let kind = self.any_ident("a delivery kind")?;
                if !DELIVERS_KINDS.contains(&kind.text.as_str()) {
                    return fail(
                        kind.span,
                        format!(
                            "`delivers` names one of {}; found `{}`",
                            DELIVERS_KINDS.join(", "),
                            kind.text
                        ),
                    );
                }
                if matches!(self.peek().tok, Tok::Str(_)) {
                    self.string("a name")?;
                } else {
                    self.any_ident("the delivered name")?;
                }
            }
            "ticket" => {
                self.string("a ticket id string")?;
            }
            "after" => {
                self.ref_path("an item name")?;
            }
            "size" => {
                self.any_ident("a size")?;
            }
            _ => {
                self.any_ident("a lane")?;
                while self.eat_p(Punct::Comma) {
                    self.any_ident("a lane")?;
                }
            }
        }
        Ok(Some(self.unbuilt(from, name, PLAN_FACT_SLICE)))
    }
}
