//! Parsing of the planning items (grmb-spec 11.1): contextual words are recognised by position.

// frob:ticket 01M4FDBAAEX7HMVM8H6VKN98M6
// frob:ticket 01M6CFZKEKAJM0YF9FB5820W3Y

use crate::ast::{Ident, Item, RefPath, Spanned};
use crate::keywords::is_planning_word;
use crate::lex::{Punct, Tok};
use crate::plan::{
    Actor, Ambient, Arm, ArmArrow, Chain, Debt, DebtKey, Elem, GoalBlock, Handle, Hop, Impl,
    ImplTarget, OneOf, Outcome, PClause, PClauseKind, Page, Pattern, PlanItem, Policy, Realization,
    ScMember, Scenario, Step, System, Tail, Variant, Verified, Waypoint, WaypointMap,
};
use crate::span::{Diagnostic, Span};

use super::{MAX_NESTING, PResult, ParseErr, Parser, fail};

/// The kind of planning body a clause is parsed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Host {
    System,
    Actor,
    Variant,
    Scenario,
    Impl,
    Page,
    /// The body of an `on_fault` or a waypoint: `verified_by` only.
    Leaf,
}

impl Host {
    fn allows_verified(self) -> bool {
        !matches!(self, Self::Actor)
    }

    fn allows_realization(self) -> bool {
        matches!(self, Self::Impl | Self::Page)
    }
}

/// The clauses of a step body, split by owner (language-v3-exploration.md 6).
#[derive(Default)]
struct StepBody {
    /// Clauses of the step itself (`attr`, `alias`, ...).
    common: Vec<PClause>,
    /// Clauses of the impl for every scenario.
    own: Vec<PClause>,
    /// `in scenario NAME { .. }` overrides: scenario, clauses, span.
    overrides: Vec<(RefPath, Vec<PClause>, Span)>,
}

/// The words every planning body shares: `title`, `verified_by` and the common clauses.
const COMMON_WORDS: [&str; 6] = ["alias", "renamed_from", "attr", "accept", "defer", "hotfix"];

impl Parser<'_> {
    /// Parses one planning item whose head word (already checked) is at the cursor.
    pub(super) fn plan_item(&mut self, word: &str) -> PResult<PlanItem> {
        tracing::trace!(word, "planning item");
        match word {
            "system" => self.system().map(PlanItem::System),
            "actor" => self.actor().map(PlanItem::Actor),
            "goal" => self.goal().map(PlanItem::Goal),
            "step" => self.step_item(),
            "scenario" => self.scenario().map(PlanItem::Scenario),
            "impl" => self.impl_item().map(PlanItem::Impl),
            _ => self.page().map(PlanItem::Page),
        }
    }

    // frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
    /// `never ACTOR uses STEP, ...;` at the top level, the cursor on `never`.
    pub(super) fn top_never(&mut self) -> PResult<crate::plan::TopNever> {
        let start = self.bump().span;
        let actor = self.ref_path("an actor")?;
        self.expect_kw("uses")?;
        let steps = self.ref_list_of("a step")?;
        let semi = self.expect_p(Punct::Semi)?;
        let (id, span) = self.finish(start, semi.span, semi.span.end, None);
        Ok(crate::plan::TopNever {
            actor,
            steps,
            span,
            id,
        })
    }

    fn finish(
        &mut self,
        start: Span,
        end: Span,
        head_end: usize,
        close: Option<usize>,
    ) -> (usize, Span) {
        let id = self.id();
        let span = start.to(end);
        self.register(id, span.start, head_end, span.end, close);
        (id, span)
    }

    /// Either `;` (returns `None`) or a braced body parsed by `body` (returns the close token).
    fn semi_or_body(
        &mut self,
        host: Host,
        out: &mut Vec<PClause>,
    ) -> PResult<(bool, Span, usize, Option<usize>)> {
        if self.at_p(Punct::Semi) {
            let semi = self.bump();
            return Ok((false, semi.span, semi.span.end, None));
        }
        let open = self.expect_p(Punct::LBrace)?;
        self.pclauses(host, out);
        let close = self.expect_p(Punct::RBrace)?;
        Ok((true, close.span, open.span.end, Some(close.span.start)))
    }

    fn system(&mut self) -> PResult<System> {
        let start = self.bump().span;
        if self.depth >= MAX_NESTING {
            return fail(start, format!("systems nest at most {MAX_NESTING} deep"));
        }
        let name = self.name("a system name")?;
        let mut clauses = Vec::new();
        let mut items = Vec::new();
        if self.at_p(Punct::Semi) {
            let semi = self.bump();
            let (id, span) = self.finish(start, semi.span, semi.span.end, None);
            return Ok(System {
                id,
                name,
                braced: false,
                items,
                clauses,
                span,
            });
        }
        let open = self.expect_p(Punct::LBrace)?;
        self.depth += 1;
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let pos = self.pos;
            if self.at_system_clause() {
                self.pclause_into(Host::System, &mut clauses);
            } else {
                let item = self.item();
                items.push(item);
                items.append(&mut self.extra_items);
            }
            if self.pos == pos && !self.at_eof() {
                self.bump();
            }
        }
        self.depth -= 1;
        let close = self.expect_p(Punct::RBrace)?;
        let (id, span) = self.finish(start, close.span, open.span.end, Some(close.span.start));
        Ok(System {
            id,
            name,
            braced: true,
            items,
            clauses,
            span,
        })
    }

    /// True when the cursor is on a clause of the system itself rather than on an item.
    fn at_system_clause(&self) -> bool {
        matches!(&self.peek().tok, Tok::Ident(w)
            if w == "title" || w == "verified_by" || w == "on_fault" || w == "non_goal"
                || w == "ambient" || w == "assumed"
                || COMMON_WORDS.contains(&w.as_str()))
    }

    fn actor(&mut self) -> PResult<Actor> {
        let start = self.bump().span;
        let name = self.name("an actor name")?;
        self.expect_p(Punct::Colon)?;
        let kind = self.any_ident("an actor kind")?;
        let mut clauses = Vec::new();
        let (braced, end, head_end, close) = self.semi_or_body(Host::Actor, &mut clauses)?;
        let (id, span) = self.finish(start, end, head_end, close);
        Ok(Actor {
            id,
            name,
            kind,
            braced,
            clauses,
            span,
        })
    }

    fn goal(&mut self) -> PResult<GoalBlock> {
        let start = self.bump().span;
        let path = self.ref_path("an actor or goal")?;
        let mut key = if self.at_kw("as") {
            let kw = self.bump();
            let key = self.any_ident("a dimension key")?;
            tracing::debug!(span = %kw.span, "bridged `goal P as K` spelling; reporting MDL012");
            self.diags.push(Diagnostic::new(
                "MDL012",
                kw.span.to(key.span),
                format!(
                    "`goal P as {}` is a deprecated spelling; write `attr dimension = {};` in the block (grmb-spec 11.1)",
                    key.text, key.text
                ),
            ));
            Some(key)
        } else {
            None
        };
        let open = self.expect_p(Punct::LBrace)?;
        let mut variants = Vec::new();
        let mut groups = Vec::new();
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let pos = self.pos;
            let s = self.peek().span;
            let parsed = if self.at_dimension_attr() {
                // `attr dimension = KEY;` names the dimension (grmb-spec 11.4)
                self.dimension_attr().map(|k| {
                    tracing::debug!(key = %k.text, "goal dimension attr");
                    key = Some(k);
                })
            } else if self.misplaced_evidence() {
                Ok(())
            } else if self.at_misplaced_survives() {
                self.misplaced_survives()
            } else if self.at_one_of() {
                self.one_of().map(|g| groups.push(g))
            } else {
                self.variant().map(|v| variants.push(v))
            };
            match parsed {
                Ok(()) => {}
                Err(e) => {
                    self.hole_diag(&e);
                    if self.pos == pos && self.at_p(Punct::Semi) {
                        self.bump();
                    }
                    self.resync(true);
                    let _ = s;
                }
            }
            if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                self.bump();
            }
        }
        let close = self.expect_p(Punct::RBrace)?;
        let (id, span) = self.finish(start, close.span, open.span.end, Some(close.span.start));
        Ok(GoalBlock {
            id,
            path,
            key,
            variants,
            groups,
            span,
        })
    }

    // frob:ticket 01M97F8YKWXXJG09PB9BZSPNXT
    /// True, after reporting it, when the cursor is on a `verified_by` written directly in a goal
    /// or `one_of` body: evidence belongs to a goal leaf, so it goes inside the variant. The clause
    /// is skipped to its `;`, so one misplaced clause is one finding.
    fn misplaced_evidence(&mut self) -> bool {
        let next = &self.peek_n(1).tok;
        let clause = self.at_kw("verified_by")
            && (matches!(next, Tok::Str(_)) || matches!(next, Tok::Ident(w) if w == "manual"));
        if !clause {
            return false;
        }
        let kw = self.bump();
        self.diags.push(Diagnostic::new(
            "MDL000",
            kw.span,
            "`verified_by` does not go directly in a goal body; evidence belongs to a goal leaf, so write it inside the variant: `NAME { verified_by \"path::test\"; }` (grmb-spec 11.4)",
        ));
        while !self.at_p(Punct::Semi) && !self.at_p(Punct::RBrace) && !self.at_eof() {
            self.bump();
        }
        self.eat_p(Punct::Semi);
        true
    }

    /// True on `attr dimension` (the spec spelling of a goal block's dimension key).
    fn at_dimension_attr(&self) -> bool {
        self.at_kw("attr") && matches!(&self.peek_n(1).tok, Tok::Ident(w) if w == "dimension")
    }

    /// `attr dimension = KEY;`
    fn dimension_attr(&mut self) -> PResult<Ident> {
        self.bump();
        self.bump();
        self.expect_p(Punct::Eq)?;
        let key = self.any_ident("a dimension key")?;
        self.expect_p(Punct::Semi)?;
        Ok(key)
    }

    /// True on `one_of` followed by `{` or `exclusive` (a variant may still be named `one_of`).
    fn at_one_of(&self) -> bool {
        self.at_kw("one_of")
            && (self.peek_n(1).tok == Tok::P(Punct::LBrace)
                || matches!(&self.peek_n(1).tok, Tok::Ident(w) if w == "exclusive"))
    }

    /// `one_of [exclusive] { variant ... }`
    fn one_of(&mut self) -> PResult<OneOf> {
        let start = self.bump().span;
        let exclusive = self.eat_kw("exclusive");
        let open = self.expect_p(Punct::LBrace)?;
        let mut variants = Vec::new();
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let pos = self.pos;
            if self.misplaced_evidence() {
                continue;
            }
            match self.variant() {
                Ok(v) => variants.push(v),
                Err(e) => {
                    self.hole_diag(&e);
                    if self.pos == pos && self.at_p(Punct::Semi) {
                        self.bump();
                    }
                    self.resync(true);
                }
            }
            if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                self.bump();
            }
        }
        let close = self.expect_p(Punct::RBrace)?;
        tracing::debug!(exclusive, variants = variants.len(), "one_of group");
        let (id, span) = self.finish(start, close.span, open.span.end, Some(close.span.start));
        Ok(OneOf {
            id,
            exclusive,
            variants,
            span,
        })
    }

    fn variant(&mut self) -> PResult<Variant> {
        let start = self.peek().span;
        let name = self.name("a goal variant name")?;
        let mut requires = Vec::new();
        if self.eat_kw("requires") {
            loop {
                requires.push(self.ref_path("a goal")?);
                if !self.eat_p(Punct::Comma) {
                    break;
                }
            }
        }
        let mut clauses = Vec::new();
        let (braced, end, head_end, close) = self.semi_or_body(Host::Variant, &mut clauses)?;
        let (id, span) = self.finish(start, end, head_end, close);
        Ok(Variant {
            id,
            name,
            requires,
            braced,
            clauses,
            span,
        })
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// One `step` item. `step OWNER { name ... }` is a group of steps; `step OWNER.NAME ...` is one.
    /// A step body is its impl (language-v3-exploration.md 6): the parser lowers it to the `Step` plus
    /// one `impl STEP for *` per body and one `impl STEP for SCENARIO` per `in scenario` override, so the
    /// planning model reads old and new spellings alike. The first item is returned, the rest queued.
    fn step_item(&mut self) -> PResult<PlanItem> {
        let start = self.bump().span;
        let target = self.ref_path("a step name")?;
        let mut items = if self.at_p(Punct::LBrace) && target.segments.len() == 1 {
            self.step_group(start, &target)?
        } else {
            self.step_rest(start, &target)?
        };
        let first = items.remove(0);
        self.extra_items
            .extend(items.into_iter().map(|p| Item::Plan(Box::new(p))));
        Ok(first)
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// `{ [doc] name [: outcomes] facts ( ; | { body } ) ... }` after `step OWNER`.
    ///
    /// The first step spans from the `step` word (`head`), so a comment before `step OWNER {` binds to it.
    fn step_group(&mut self, head: Span, owner: &RefPath) -> PResult<Vec<PlanItem>> {
        let open = self.expect_p(Punct::LBrace)?;
        if self.depth >= MAX_NESTING {
            return fail(
                open.span,
                format!("step groups nest at most {MAX_NESTING} deep"),
            );
        }
        self.depth += 1;
        let mut out = Vec::new();
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let pos = self.pos;
            let start = if out.is_empty() {
                head
            } else {
                self.peek().span
            };
            let parsed = self.name("a step name").and_then(|name| {
                let mut target = owner.clone();
                target.segments.push(name.text.clone());
                target.span = owner.span.to(name.span);
                self.step_rest(start, &target)
            });
            match parsed {
                Ok(items) => out.extend(items),
                Err(e) => {
                    self.hole_diag(&e);
                    if self.pos == pos && self.at_p(Punct::Semi) {
                        self.bump();
                    }
                    self.resync(true);
                }
            }
            if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                self.bump();
            }
        }
        self.depth -= 1;
        let close = self.expect_p(Punct::RBrace)?;
        if out.is_empty() {
            return fail(
                open.span.to(close.span),
                "a step group declares at least one step",
            );
        }
        Ok(out)
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// The rest of one step after its target: outcome set, facts, then `;` or the body.
    fn step_rest(&mut self, start: Span, target: &RefPath) -> PResult<Vec<PlanItem>> {
        let mut open = false;
        let outcome = if self.eat_p(Punct::Colon) {
            // cycle 1: `step S : [closed|open] { .. }` (grmb-spec 11.5)
            if self.eat_kw("open") {
                tracing::debug!("step outcome set marked `open`");
                open = true;
            } else {
                self.eat_kw("closed");
            }
            Some(self.outcome()?)
        } else if self.at_p(Punct::Arrow) {
            let arrow = self.bump();
            tracing::debug!("bridged `step S -> {{ .. }}` spelling");
            self.diags.push(Diagnostic::new(
                "MDL012",
                arrow.span,
                "`step S -> { .. }` is a deprecated spelling; write `step S : { .. }` (grmb-spec 11.1)",
            ));
            Some(self.outcome()?)
        } else {
            None
        };
        // frob:ticket 01M9Z99TPDN8ZYABYV3ZJ4JJK2
        // step facts (step-properties.md 1): `idempotent` and `atomic`, in either order, each repeatable
        let (mut idempotent, mut atomic) = (false, false);
        loop {
            if self.eat_kw("idempotent") {
                tracing::debug!("`idempotent` marker");
                idempotent = true;
            } else if self.eat_kw("atomic") {
                tracing::debug!("`atomic` marker");
                atomic = true;
            } else {
                break;
            }
        }
        let (braced, end, head_end, close, body) = if self.at_p(Punct::Semi) {
            let semi = self.bump();
            (false, semi.span, semi.span.end, None, StepBody::default())
        } else {
            let open_tok = self.expect_p(Punct::LBrace)?;
            let body = self.step_body(target);
            let close = self.expect_p(Punct::RBrace)?;
            (
                true,
                close.span,
                open_tok.span.end,
                Some(close.span.start),
                body,
            )
        };
        let StepBody {
            common,
            own,
            overrides,
        } = body;
        let (id, span) = self.finish(start, end, head_end, close);
        let mut items = vec![PlanItem::Step(Step {
            id,
            target: target.clone(),
            outcome,
            open,
            idempotent,
            atomic,
            braced: braced && !common.is_empty(),
            clauses: common,
            span,
        })];
        // the impl nodes are lowered, not written: no comment target is registered for them
        if !own.is_empty() {
            let id = self.id();
            items.push(PlanItem::Impl(Impl {
                id,
                step: target.clone(),
                target: ImplTarget::Any(start),
                clauses: own,
                span,
            }));
        }
        for (scenario, clauses, ospan) in overrides {
            let id = self.id();
            items.push(PlanItem::Impl(Impl {
                id,
                step: target.clone(),
                target: ImplTarget::Scenario(scenario),
                clauses,
                span: ospan,
            }));
        }
        Ok(items)
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// The body of a step up to its `}` (not consumed). Common clauses (`attr`, `alias`, ...) belong to
    /// the step; every other clause is the impl's. Broken clauses become holes in the impl.
    fn step_body(&mut self, step: &RefPath) -> StepBody {
        let mut body = StepBody::default();
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let pos = self.pos;
            if self.at_kw("in") && matches!(&self.peek_n(1).tok, Tok::Ident(w) if w == "scenario") {
                let start = self.peek().span;
                match self.scenario_override(step) {
                    Ok((scenario, clauses, end)) => {
                        body.overrides.push((scenario, clauses, start.to(end)));
                    }
                    Err(e) => {
                        self.hole_diag(&e);
                        self.resync(true);
                    }
                }
            } else if self.at_kw("critical") {
                // a step has no level, so no tier (cycle1 critical rules)
                if let Err::<(), _>(e) =
                    fail(self.peek().span, "`critical` does not apply to a step")
                {
                    self.hole_diag(&e);
                }
                self.resync(true);
            } else {
                let mut one = Vec::new();
                self.impl_clause_into(step, &mut one);
                for c in one {
                    if matches!(c.kind, PClauseKind::Common(_)) {
                        body.common.push(c);
                    } else {
                        body.own.push(c);
                    }
                }
            }
            if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                self.bump();
            }
        }
        body
    }

    /// `in scenario NAME { clauses }` inside a step body.
    fn scenario_override(&mut self, step: &RefPath) -> PResult<(RefPath, Vec<PClause>, Span)> {
        self.bump();
        self.bump();
        let scenario = self.ref_path("a scenario")?;
        self.expect_p(Punct::LBrace)?;
        let mut clauses = Vec::new();
        self.impl_clauses(step, &mut clauses);
        let close = self.expect_p(Punct::RBrace)?;
        Ok((scenario, clauses, close.span))
    }

    fn outcome(&mut self) -> PResult<Vec<Outcome>> {
        self.expect_p(Punct::LBrace)?;
        let mut out = Vec::new();
        while !self.at_p(Punct::RBrace) {
            let name = self.name("an outcome variant")?;
            let payload = if self.eat_p(Punct::LParen) {
                let p = self.ref_path("a contract")?;
                self.expect_p(Punct::RParen)?;
                Some(p)
            } else {
                None
            };
            out.push(Outcome { name, payload });
            if !self.eat_p(Punct::Comma) {
                break;
            }
        }
        self.expect_p(Punct::RBrace)?;
        Ok(out)
    }

    fn scenario(&mut self) -> PResult<Scenario> {
        let start = self.bump().span;
        let name = self.name("a scenario name")?;
        let mut realizes = Vec::new();
        if self.at_kw("realizes") {
            return fail(
                self.peek().span,
                crate::keywords::renamed_message("realizes").unwrap_or_default(),
            );
        }
        if self.eat_kw("satisfies") {
            loop {
                realizes.push(self.ref_path("a goal")?);
                if !self.eat_p(Punct::Comma) {
                    break;
                }
            }
        }
        let fails = if self.eat_kw("fails") {
            self.expect_kw("with")?;
            self.expect_p(Punct::LBrace)?;
            let mut names = Vec::new();
            while !self.at_p(Punct::RBrace) {
                names.push(self.name("an error variant")?);
                if !self.eat_p(Punct::Comma) {
                    break;
                }
            }
            self.expect_p(Punct::RBrace)?;
            Some(names)
        } else {
            None
        };
        // frob:ticket 01M6BYK3QNNF0WHQW2Y0Q2TMVM
        if self.at_kw("sorry") {
            // whole-body hole: the body is one `sorry` terminal chain (grmb-spec 15.3)
            let head_end = self.peek().span.start;
            let (cid, chain) = self.chain_stmt()?;
            let end = chain.span;
            let (id, span) = self.finish(start, end, head_end, None);
            tracing::debug!("whole-body sorry scenario");
            return Ok(Scenario {
                id,
                name,
                realizes,
                fails,
                members: vec![ScMember::Chain(cid, chain)],
                span,
            });
        }
        let open = self.expect_p(Punct::LBrace)?;
        let mut members = Vec::new();
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let pos = self.pos;
            let s = self.peek().span;
            self.scenario_member(&mut members);
            let _ = s;
            if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                self.bump();
            }
        }
        let close = self.expect_p(Punct::RBrace)?;
        let (id, span) = self.finish(start, close.span, open.span.end, Some(close.span.start));
        Ok(Scenario {
            id,
            name,
            realizes,
            fails,
            members,
            span,
        })
    }

    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    fn scenario_member(&mut self, out: &mut Vec<ScMember>) {
        let word = match &self.peek().tok {
            Tok::Ident(w) => w.clone(),
            _ => String::new(),
        };
        if matches!(word.as_str(), "erases" | "deletes" | "forgets" | "purges") {
            let start_pos = self.pos;
            let start = self.peek().span;
            match self.erases_clause() {
                Ok(c) => out.push(ScMember::Clause(PClause {
                    id: c.id,
                    span: c.span,
                    kind: PClauseKind::Common(c),
                })),
                Err(e) => self.member_hole(start_pos, start, &e),
            }
        } else if word == "handle" && self.peek_n(1).tok == Tok::P(Punct::LBrace) {
            let start_pos = self.pos;
            let start = self.peek().span;
            match self.handle() {
                Ok(h) => out.push(ScMember::Handle(h)),
                Err(e) => self.member_hole(start_pos, start, &e),
            }
        } else if word == "title"
            || (word == "critical" && self.peek_n(1).tok == Tok::P(Punct::Semi))
            || word == "verified_by"
            || word == "on_fault"
            || word == "ambient"
            || COMMON_WORDS.contains(&word.as_str())
        {
            let mut cl = Vec::new();
            self.pclause_into(Host::Scenario, &mut cl);
            out.extend(cl.into_iter().map(ScMember::Clause));
        } else {
            let start_pos = self.pos;
            let start = self.peek().span;
            match self.chain_stmt() {
                Ok((id, c)) => out.push(ScMember::Chain(id, c)),
                Err(e) => self.member_hole(start_pos, start, &e),
            }
        }
    }

    /// `erases LABEL everywhere within QUANTITY;`, parsed and refused as not built (slice L15).
    // frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
    fn erases_clause(&mut self) -> PResult<crate::ast::Clause> {
        let from = self.pos;
        let head = self.any_ident("`erases`")?;
        if head.text != "erases" {
            return fail(
                head.span,
                crate::keywords::renamed_message(&head.text).unwrap_or_default(),
            );
        }
        self.any_ident("a label")?;
        if self.at_kw("within") {
            return fail(
                self.peek().span,
                "`erases L within Q` was respelled; write `erases L everywhere within Q;` (language-v2.md 3.7)",
            );
        }
        self.expect_kw("everywhere")?;
        self.expect_kw("within")?;
        self.quantity()?;
        let kind = self.unbuilt(from, "erases", "L15");
        let semi = self.expect_p(Punct::Semi)?;
        let id = self.id();
        let span = self.toks[from].span.to(semi.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(crate::ast::Clause { id, kind, span })
    }

    /// Reports a broken scenario member and resynchronises inside the scenario block.
    fn member_hole(&mut self, start_pos: usize, _start: Span, e: &ParseErr) {
        self.hole_diag(e);
        if self.pos == start_pos && self.at_p(Punct::Semi) {
            self.bump();
        }
        self.resync(true);
    }

    fn handle(&mut self) -> PResult<Handle> {
        let start = self.bump().span;
        let (arms, close) = self.arms(None)?;
        let id = self.id();
        let span = start.to(close);
        self.register(id, span.start, span.end, span.end, None);
        Ok(Handle { id, arms, span })
    }

    /// `"{" { arm } "}"`, returning the arms and the closing span.
    fn arms(&mut self, matched: Option<&RefPath>) -> PResult<(Vec<Arm>, Span)> {
        if self.depth >= MAX_NESTING {
            return fail(
                self.peek().span,
                format!("arms nest at most {MAX_NESTING} deep"),
            );
        }
        self.expect_p(Punct::LBrace)?;
        self.depth += 1;
        let mut arms = Vec::new();
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let pos = self.pos;
            match self.arm(matched) {
                Ok(a) => arms.push(a),
                Err(e) => {
                    self.hole_diag(&e);
                    if self.pos == pos && self.at_p(Punct::Semi) {
                        self.bump();
                    }
                    self.resync(true);
                }
            }
            if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                self.bump();
            }
        }
        self.depth -= 1;
        let close = self.expect_p(Punct::RBrace)?;
        Ok((arms, close.span))
    }

    fn arm(&mut self, matched: Option<&RefPath>) -> PResult<Arm> {
        let start = self.peek().span;
        let pattern = if matches!(&self.peek().tok, Tok::Ident(w) if w == "_") {
            Pattern::Wild(self.bump().span)
        } else {
            Pattern::Path(self.ref_path("an arm pattern")?)
        };
        let mut arrow_kind = ArmArrow::Fat;
        if !self.eat_p(Punct::FatArrow) {
            // the bridged `pattern -> chain` spelling
            arrow_kind = ArmArrow::Thin;
            let arrow = self.expect_p(Punct::Arrow)?;
            tracing::debug!(span = %arrow.span, "bridged arm `p -> c` spelling; reporting MDL012");
            self.diags.push(Diagnostic::new(
                "MDL012",
                arrow.span,
                "arm `p -> c` is a deprecated spelling; write `p => c` (grmb-spec 11.1)",
            ));
        }
        // the default `retry` target: the matched element, or the step part of a handle pattern
        let default = matched.cloned().or_else(|| match &pattern {
            Pattern::Path(p) if p.segments.len() >= 2 => {
                let mut step = p.clone();
                step.segments.pop();
                Some(step)
            }
            _ => None,
        });
        let saved = std::mem::replace(&mut self.retry_default, default);
        let chain = self.chain_stmt();
        self.retry_default = saved;
        let (_, chain) = chain?;
        let id = self.id();
        let span = start.to(chain.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(Arm {
            id,
            pattern,
            arrow: arrow_kind,
            chain,
            span,
        })
    }

    /// A chain with its `;` (optional when the chain ends with `}`).
    fn chain_stmt(&mut self) -> PResult<(usize, Chain)> {
        let c = self.chain()?;
        let mut span = c.span;
        if c.ends_with_brace() {
            if self.at_p(Punct::Semi) {
                span = span.to(self.bump().span);
            }
        } else {
            span = span.to(self.expect_p(Punct::Semi)?.span);
        }
        let id = self.id();
        self.register(id, span.start, span.end, span.end, None);
        Ok((id, c))
    }

    // frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
    fn chain(&mut self) -> PResult<Chain> {
        let start = self.peek().span;
        let mut links = Vec::new();
        let mut vias = Vec::new();
        loop {
            if self.at_kw("end") {
                let tail = self.end_tail()?;
                let evidence = self.end_evidence()?;
                let mut chain = self.chain_of(start, links, vias, tail);
                chain.end_evidence = evidence;
                return Ok(chain);
            }
            if self.at_kw("retry") {
                let tail = self.retry_tail()?;
                return Ok(self.chain_of(start, links, vias, tail));
            }
            if self.at_kw("sorry") {
                let tail = Tail::Sorry(self.debt()?);
                return Ok(self.chain_of(start, links, vias, tail));
            }
            let elem = self.elem()?;
            if self.eat_kw("via") {
                vias.push((links.len(), self.ref_path("a flow name")?));
            }
            if self.eat_p(Punct::Arrow) {
                links.push((elem, Hop::Seq));
            } else if self.eat_p(Punct::TryArrow) {
                links.push((elem, Hop::Try));
            } else if self.eat_p(Punct::FatArrow) {
                let matched = match &elem {
                    Elem::Step(p) | Elem::Include(p) => p.clone(),
                };
                let (arms, _) = self.arms(Some(&matched))?;
                return Ok(self.chain_of(start, links, vias, Tail::Match { elem, arms }));
            } else {
                return Ok(self.chain_of(start, links, vias, Tail::Open(elem)));
            }
        }
    }

    fn chain_of(
        &self,
        start: Span,
        links: Vec<(Elem, Hop)>,
        vias: Vec<(usize, RefPath)>,
        tail: Tail,
    ) -> Chain {
        Chain {
            links,
            vias,
            end_evidence: Vec::new(),
            tail,
            span: start.to(Span::new(
                self.prev_end().saturating_sub(1),
                self.prev_end(),
            )),
        }
    }

    fn elem(&mut self) -> PResult<Elem> {
        if self.at_kw("include") {
            self.bump();
            Ok(Elem::Include(self.ref_path("a scenario")?))
        } else {
            Ok(Elem::Step(self.ref_path("a step")?))
        }
    }

    /// `sorry { (because|ticket|until|owner) = value }`
    fn debt(&mut self) -> PResult<Debt> {
        let span = self.bump().span;
        let mut keys = Vec::new();
        while matches!(&self.peek().tok, Tok::Ident(w)
            if matches!(w.as_str(), "because" | "ticket" | "until" | "owner"))
            && self.peek_n(1).tok == Tok::P(Punct::Eq)
        {
            let key = self.any_ident("a debt key")?;
            self.bump();
            let t = self.peek().clone();
            let value = match t.tok {
                Tok::Str(_) => self.string("a debt value")?,
                Tok::Date(d) => {
                    self.bump();
                    Spanned {
                        value: d,
                        span: t.span,
                    }
                }
                Tok::Ident(w) | Tok::RawIdent(w) => {
                    self.bump();
                    Spanned {
                        value: w,
                        span: t.span,
                    }
                }
                _ => return self.unexpected("a string, a date or an identifier"),
            };
            keys.push(DebtKey { key, value });
        }
        tracing::debug!(keys = keys.len(), "sorry hole");
        Ok(Debt { span, keys })
    }

    fn end_tail(&mut self) -> PResult<Tail> {
        let end = self.bump().span;
        if self.at_kw("ok") {
            let ok = self.bump().span;
            return Ok(Tail::EndOk(end.to(ok)));
        }
        self.expect_kw("err")?;
        self.expect_p(Punct::LParen)?;
        let v = self.name("an error variant")?;
        self.expect_p(Punct::RParen)?;
        Ok(Tail::EndErr(v))
    }

    fn retry_tail(&mut self) -> PResult<Tail> {
        let start = self.bump().span;
        let step_written = matches!(&self.peek().tok, Tok::Ident(w)
            if !matches!(w.as_str(), "max" | "within" | "else"));
        let step = if step_written {
            self.ref_path("a step")?
        } else if let Some(d) = self.retry_default.clone() {
            // grmb-spec 12.5: the target defaults to the matched element
            tracing::debug!(step = %d.written(), "retry without a step: using the matched element");
            d
        } else {
            return fail(
                start,
                "`retry` has no matched element to default to; name the step",
            );
        };
        let max = if self.eat_kw("max") {
            match self.peek().tok.clone() {
                Tok::Number(n) => {
                    let span = self.bump().span;
                    Some(Spanned { value: n, span })
                }
                _ => return self.unexpected("a retry bound"),
            }
        } else {
            None
        };
        let within = if self.eat_kw("within") {
            let q = self.quantity()?;
            tracing::debug!(within = %q.number, "retry `within`");
            Some(q)
        } else {
            None
        };
        let otherwise = if self.eat_kw("else") {
            if self.depth >= MAX_NESTING {
                return fail(
                    self.peek().span,
                    format!("`retry ... else` chains nest at most {MAX_NESTING} deep"),
                );
            }
            self.depth += 1;
            let chain = self.chain();
            self.depth -= 1;
            Some(Box::new(chain?))
        } else {
            None
        };
        let span = start.to(Span::new(
            self.prev_end().saturating_sub(1),
            self.prev_end(),
        ));
        Ok(Tail::Retry {
            step,
            step_written,
            max,
            within,
            otherwise,
            span,
        })
    }

    fn impl_item(&mut self) -> PResult<Impl> {
        let start = self.bump().span;
        let step = self.ref_path("a step")?;
        // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
        // `impl STEP { .. }` binds code to a step declared elsewhere (for every scenario); the
        // `for TARGET` spelling is read for one release (language-v3-exploration.md 8)
        let target = if self.eat_kw("for") {
            if self.at_p(Punct::Star) {
                ImplTarget::Any(self.bump().span)
            } else {
                ImplTarget::Scenario(self.ref_path("a scenario")?)
            }
        } else {
            ImplTarget::Any(step.span)
        };
        if self.at_p(Punct::Semi) {
            let semi = self.bump();
            let (id, span) = self.finish(start, semi.span, semi.span.end, None);
            return Ok(Impl {
                id,
                step,
                target,
                clauses: Vec::new(),
                span,
            });
        }
        let mut clauses = Vec::new();
        if self.at_kw("sorry") {
            let head_end = self.peek().span.start;
            let c = self.pclause(Host::Impl)?;
            let end = c.span;
            clauses.push(c);
            let (id, span) = self.finish(start, end, head_end, None);
            tracing::debug!("whole-body sorry impl");
            return Ok(Impl {
                id,
                step,
                target,
                clauses,
                span,
            });
        }
        let open = self.expect_p(Punct::LBrace)?;
        self.impl_clauses(&step, &mut clauses);
        let close = self.expect_p(Punct::RBrace)?;
        let (id, span) = self.finish(start, close.span, open.span.end, Some(close.span.start));
        Ok(Impl {
            id,
            step,
            target,
            clauses,
            span,
        })
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// Parses impl clauses up to the closing `}` (not consumed): the arm lines of `step` and the
    /// ordinary impl clauses.
    fn impl_clauses(&mut self, step: &RefPath, out: &mut Vec<PClause>) {
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let pos = self.pos;
            self.impl_clause_into(step, out);
            if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                self.bump();
            }
        }
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// True on an arm line `PART verified_by ...` or `PART { verified_by ...; }`: a word that names a
    /// part of the step, then its evidence (language-v3-exploration.md 7).
    fn at_arm_line(&self) -> bool {
        let Tok::Ident(w) = &self.peek().tok else {
            return false;
        };
        if matches!(w.as_str(), "verified_by" | "chain" | "in" | "sorry") {
            return false;
        }
        match &self.peek_n(1).tok {
            Tok::Ident(n) => n == "verified_by",
            Tok::P(Punct::LBrace) => {
                matches!(&self.peek_n(2).tok, Tok::Ident(n) if n == "verified_by")
            }
            _ => false,
        }
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// Parses one impl clause (an arm line or an ordinary clause) onto `out`; a broken one becomes a hole.
    fn impl_clause_into(&mut self, step: &RefPath, out: &mut Vec<PClause>) {
        if !self.at_arm_line() {
            self.pclause_into(Host::Impl, out);
            return;
        }
        let pos = self.pos;
        let start = self.peek().span;
        match self.arm_evidence(step) {
            Ok(mut cs) => out.append(&mut cs),
            Err(e) => {
                self.hole_diag(&e);
                if self.pos == pos && self.at_p(Punct::Semi) {
                    self.bump();
                }
                self.resync(true);
                let span = Span::new(start.start, self.prev_end().max(start.end));
                let id = self.id();
                self.register(id, span.start, span.end, span.end, None);
                out.push(PClause {
                    id,
                    kind: PClauseKind::Hole(e.message),
                    span,
                });
            }
        }
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// `PART verified_by SEL {, SEL};` or `PART { verified_by SEL; ... }`: evidence for one part of
    /// `step`. The part is an outcome name (`for STEP.PART`) or `idempotent` (`for idempotent`).
    fn arm_evidence(&mut self, step: &RefPath) -> PResult<Vec<PClause>> {
        let start = self.peek().span;
        let part = self.any_ident("an outcome name")?;
        if matches!(part.text.as_str(), "atomic" | "within" | "compensate") {
            return fail(
                part.span,
                format!(
                    "evidence for the step property `{}` is not built yet (step-properties.md 3)",
                    part.text
                ),
            );
        }
        let idempotent = part.text == "idempotent";
        let pair = (!idempotent).then(|| {
            let mut p = step.clone();
            p.segments.push(part.text.clone());
            p.span = part.span;
            p
        });
        let mut out = Vec::new();
        let one = |this: &mut Self, out: &mut Vec<PClause>, kw: Span| -> PResult<()> {
            let rows = this.evidence_list()?;
            let semi = this.expect_p(Punct::Semi)?;
            for (planned, sel) in rows {
                let id = this.id();
                let span = start.to(semi.span);
                this.register(id, span.start, span.end, span.end, None);
                let _ = kw;
                out.push(PClause {
                    id,
                    kind: PClauseKind::Verified(Verified {
                        planned,
                        sel,
                        pair: pair.clone(),
                        idempotent: idempotent.then_some(part.span),
                    }),
                    span,
                });
            }
            Ok(())
        };
        if self.eat_p(Punct::LBrace) {
            while !self.at_p(Punct::RBrace) && !self.at_eof() {
                let kw = self.expect_kw("verified_by")?;
                one(self, &mut out, kw.span)?;
            }
            self.expect_p(Punct::RBrace)?;
        } else {
            let kw = self.expect_kw("verified_by")?;
            one(self, &mut out, kw.span)?;
        }
        tracing::debug!(part = %part.text, clauses = out.len(), "arm evidence");
        Ok(out)
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// `[planned] SEL {, SEL}` after a `verified_by` word: one row per selector.
    fn evidence_list(&mut self) -> PResult<Vec<(Option<Span>, crate::ast::Sel)>> {
        let mut rows = Vec::new();
        loop {
            let planned = (self.at_kw("planned") && matches!(self.peek_n(1).tok, Tok::Str(_)))
                .then(|| self.bump().span);
            let saved = std::mem::replace(&mut self.stop_at_comma, true);
            let sel = self.selector_stop(false, false);
            self.stop_at_comma = saved;
            rows.push((planned, sel?));
            if !self.eat_p(Punct::Comma) {
                break;
            }
        }
        Ok(rows)
    }

    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// `verified_by SEL {, SEL}` written after `end ok` or `end err(v)`; no `;` (the chain's own `;` ends it).
    fn end_evidence(&mut self) -> PResult<Vec<PClause>> {
        if !self.at_kw("verified_by") {
            return Ok(Vec::new());
        }
        let kw = self.bump().span;
        let rows = self.evidence_list()?;
        let span = kw.to(Span::new(
            self.prev_end().saturating_sub(1),
            self.prev_end(),
        ));
        let mut out = Vec::new();
        for (planned, sel) in rows {
            let id = self.id();
            self.register(id, span.start, span.end, span.end, None);
            out.push(PClause {
                id,
                kind: PClauseKind::Verified(Verified {
                    planned,
                    sel,
                    pair: None,
                    idempotent: None,
                }),
                span,
            });
        }
        Ok(out)
    }

    fn page(&mut self) -> PResult<Page> {
        let start = self.bump().span;
        let name = self.name("a page name")?;
        let mut clauses = Vec::new();
        if self.at_kw("sorry") {
            let head_end = self.peek().span.start;
            let c = self.pclause(Host::Page)?;
            let end = c.span;
            clauses.push(c);
            let (id, span) = self.finish(start, end, head_end, None);
            tracing::debug!("whole-body sorry page");
            return Ok(Page {
                id,
                name,
                braced: false,
                clauses,
                span,
            });
        }
        let (braced, end, head_end, close) = self.semi_or_body(Host::Page, &mut clauses)?;
        let (id, span) = self.finish(start, end, head_end, close);
        Ok(Page {
            id,
            name,
            braced,
            clauses,
            span,
        })
    }

    // ----- clauses -----

    /// `KIND [NAME] = SELECTOR` (no terminator).
    fn realization(&mut self) -> PResult<Realization> {
        let kind = self.any_ident("a realization kind")?;
        let named = self.peek().tok.is_word() && matches!(self.peek_n(1).tok, Tok::Str(_));
        let name = if named {
            Some(self.name("a realization name")?)
        } else {
            None
        };
        if self.at_p(Punct::Eq)
            || (!named && self.peek().tok.is_word() && self.peek_n(1).tok == Tok::P(Punct::Eq))
        {
            return fail(
                self.peek().span,
                "a realization takes no `=`; write `handler \"path\";` or `cli check \"path\";` (language-v2.md 3.7)",
            );
        }
        let sel = self.selector()?;
        Ok(Realization { kind, name, sel })
    }

    /// `propagate | terminate | (retry|restart) [max N] [within Q] [else POLICY]`
    fn policy(&mut self) -> PResult<Policy> {
        if self.depth >= MAX_NESTING {
            return fail(
                self.peek().span,
                format!("policies nest at most {MAX_NESTING} deep"),
            );
        }
        let action = self.any_ident("a policy action")?;
        if !matches!(
            action.text.as_str(),
            "propagate" | "terminate" | "retry" | "restart"
        ) {
            return fail(
                action.span,
                crate::keywords::renamed_message(&action.text).unwrap_or_else(|| {
                    format!(
                        "`{}` is not a policy; expected `propagate`, `terminate`, `retry` or `restart`",
                        action.text
                    )
                }),
            );
        }
        let counted = matches!(action.text.as_str(), "retry" | "restart");
        let max = if counted && self.eat_kw("max") {
            match self.peek().tok.clone() {
                Tok::Number(n) => {
                    let span = self.bump().span;
                    Some(Spanned { value: n, span })
                }
                _ => return self.unexpected("a policy bound"),
            }
        } else {
            None
        };
        let within = if counted && self.eat_kw("within") {
            Some(self.quantity()?)
        } else {
            None
        };
        let otherwise = if self.eat_kw("else") {
            self.depth += 1;
            let p = self.policy();
            self.depth -= 1;
            Some(Box::new(p?))
        } else {
            None
        };
        Ok(Policy {
            action,
            max,
            within,
            otherwise,
        })
    }

    /// `KIND [NAME] = SELECTOR ( ; | { SOURCE {, SOURCE} => NAME ; | verified_by ... } )`
    fn waypoint(&mut self) -> PResult<Waypoint> {
        let start = self.peek().span;
        let real = self.realization()?;
        let mut maps = Vec::new();
        let mut clauses = Vec::new();
        let braced = self.at_p(Punct::LBrace);
        let end = if braced {
            self.bump();
            while !self.at_p(Punct::RBrace) && !self.at_eof() {
                let pos = self.pos;
                if self.at_kw("verified_by") {
                    self.pclause_into(Host::Leaf, &mut clauses);
                } else {
                    match self.waypoint_map() {
                        Ok(m) => maps.push(m),
                        Err(e) => {
                            self.hole_diag(&e);
                            if self.pos == pos && self.at_p(Punct::Semi) {
                                self.bump();
                            }
                            self.resync(true);
                        }
                    }
                }
                if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                    self.bump();
                }
            }
            self.expect_p(Punct::RBrace)?.span
        } else {
            self.expect_p(Punct::Semi)?.span
        };
        let id = self.id();
        let span = start.to(end);
        self.register(id, span.start, span.end, span.end, None);
        Ok(Waypoint {
            id,
            real,
            braced,
            maps,
            clauses,
            span,
        })
    }

    /// `SOURCE {, SOURCE} => NAME ;`
    fn waypoint_map(&mut self) -> PResult<WaypointMap> {
        let mut sources = Vec::new();
        loop {
            let t = self.peek().clone();
            match t.tok {
                Tok::Ident(w) | Tok::RawIdent(w) => {
                    self.bump();
                    sources.push(Spanned {
                        value: w,
                        span: t.span,
                    });
                }
                Tok::Number(n) => {
                    self.bump();
                    sources.push(Spanned {
                        value: n,
                        span: t.span,
                    });
                }
                _ => return self.unexpected("an exception name, a status number or `_`"),
            }
            if !self.eat_p(Punct::Comma) {
                break;
            }
        }
        self.expect_p(Punct::FatArrow)?;
        let target = self.name("an outcome variant")?;
        self.expect_p(Punct::Semi)?;
        Ok(WaypointMap { sources, target })
    }

    /// `REF {, REF}`.
    fn ref_list_of(&mut self, what: &str) -> PResult<Vec<RefPath>> {
        let mut out = vec![self.ref_path(what)?];
        while self.eat_p(Punct::Comma) {
            out.push(self.ref_path(what)?);
        }
        Ok(out)
    }

    /// Parses clauses up to the closing `}` (not consumed); broken ones become holes.
    fn pclauses(&mut self, host: Host, out: &mut Vec<PClause>) {
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let pos = self.pos;
            self.pclause_into(host, out);
            if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                self.bump();
            }
        }
    }

    /// Parses one clause, pushing it (or a hole) onto `out`.
    fn pclause_into(&mut self, host: Host, out: &mut Vec<PClause>) {
        let pos = self.pos;
        let start = self.peek().span;
        match self.pclause(host) {
            Ok(c) => out.push(c),
            Err(e) => {
                self.hole_diag(&e);
                if self.pos == pos && self.at_p(Punct::Semi) {
                    self.bump();
                }
                self.resync(true);
                let span = Span::new(start.start, self.prev_end().max(start.end));
                let id = self.id();
                self.register(id, span.start, span.end, span.end, None);
                out.push(PClause {
                    id,
                    kind: PClauseKind::Hole(e.message),
                    span,
                });
            }
        }
    }

    #[allow(clippy::too_many_lines)] // one arm per clause keyword
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    fn pclause(&mut self, host: Host) -> PResult<PClause> {
        let start = self.peek().span;
        let word = match self.peek().tok.clone() {
            Tok::Ident(w) => w,
            // a raw word is never a clause keyword (grmb-spec 2.2): `r#` keeps it out of every keyword arm
            Tok::RawIdent(w) => format!("r#{w}"),
            _ => return self.unexpected("a clause keyword"),
        };
        // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
        // `assumed NAME "..." because= owner= until=;` is a system clause (language-v3-exploration.md 3)
        if COMMON_WORDS.contains(&word.as_str()) || (word == "assumed" && host == Host::System) {
            let c = self.clause()?;
            return Ok(PClause {
                id: c.id,
                span: c.span,
                kind: PClauseKind::Common(c),
            });
        }
        if word == "verified_by" && matches!(&self.peek_n(1).tok, Tok::Ident(w) if w == "manual") {
            // `verified_by manual` was removed: the common clause parser names its replacement
            let c = self.clause()?;
            return Ok(PClause {
                id: c.id,
                span: c.span,
                kind: PClauseKind::Common(c),
            });
        }
        let kind = match (word.as_str(), host) {
            ("title", _) => {
                let kw = self.bump().span;
                let t = self.string("a title string")?;
                tracing::debug!(span = %kw, "bridged `title` clause; reporting MDL012");
                self.diags.push(Diagnostic::new(
                    "MDL012",
                    kw.to(t.span),
                    "`title` is a deprecated spelling; write a `///` line (grmb-spec 11.1)",
                ));
                PClauseKind::Title(t)
            }
            ("verified_by", h) if h.allows_verified() => {
                let kw = self.bump();
                if h == Host::System {
                    tracing::debug!(span = %kw.span, "bridged `verified_by` on a system; reporting MDL012");
                    self.diags.push(Diagnostic::new(
                        "MDL012",
                        kw.span,
                        "`verified_by` on a system is a deprecated spelling and is ignored; a system has no status, put the evidence on a step or goal (grmb-spec 11.1, 12.8)",
                    ));
                }
                // frob:ticket 01M9PNSY1RAXAV8K2MM9C2EJE2
                // `planned` is the marker only before a string selector, so a selector may still start with the word
                let planned = (self.at_kw("planned") && matches!(self.peek_n(1).tok, Tok::Str(_)))
                    .then(|| self.bump().span);
                let sel = self.selector_for()?;
                // frob:ticket 01M9WXZ80AX255ZB5S864DVW47
                let (mut pair, mut idempotent) = (None, None);
                if self.eat_kw("for") {
                    if self.at_kw("idempotent") {
                        idempotent = Some(self.bump().span);
                    } else {
                        pair = Some(self.ref_path("a step variant")?);
                    }
                }
                PClauseKind::Verified(Verified {
                    planned,
                    sel,
                    pair,
                    idempotent,
                })
            }
            ("node", Host::Actor) => {
                let kw = self.bump();
                tracing::debug!(span = %kw.span, "bridged actor `node` clause; reporting MDL012");
                self.diags.push(Diagnostic::new(
                    "MDL012",
                    kw.span,
                    "actor `node N;` is a deprecated spelling; write `in node N;` (grmb-spec 11.1)",
                ));
                PClauseKind::Node(self.ref_path("a node")?)
            }
            ("entry", Host::Page) => {
                self.bump();
                PClauseKind::Entry
            }
            // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
            ("critical", Host::Variant | Host::Scenario | Host::Impl | Host::Page) => {
                self.bump();
                PClauseKind::Critical
            }
            ("from", Host::Page) => {
                self.bump();
                let mut pages = vec![self.ref_path("a page")?];
                while self.eat_p(Punct::Comma) {
                    pages.push(self.ref_path("a page")?);
                }
                PClauseKind::From(pages)
            }
            ("requires" | "on", Host::Impl) => {
                // `on page P` is the spec spelling; `requires page P` is the legacy one (same meaning)
                let kw = self.bump();
                if word == "requires" {
                    tracing::debug!(span = %kw.span, "bridged `requires page` clause; reporting MDL012");
                    self.diags.push(Diagnostic::new(
                        "MDL012",
                        kw.span,
                        "`requires page` is a deprecated spelling; write `on page` (grmb-spec 11.1)",
                    ));
                }
                self.expect_kw("page")?;
                PClauseKind::RequiresPage(self.ref_path("a page")?)
            }
            // frob:ticket 01M6BYK3QNNF0WHQW2Y0Q2TMVM
            ("sorry", Host::Impl | Host::Page) => {
                // whole-body hole: `impl s for t sorry ...;` / `page p sorry ...;`
                PClauseKind::Sorry(self.debt()?)
            }
            ("in", Host::Impl | Host::Actor) => {
                self.bump();
                self.expect_kw("node")?;
                PClauseKind::InNode(self.ref_path("a node")?)
            }
            // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
            ("never", Host::Actor) => {
                self.bump();
                self.expect_kw("uses")?;
                PClauseKind::NeverUses(self.ref_list_of("a step")?)
            }
            // frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
            ("channel", Host::Actor) => {
                self.bump();
                let mut kinds = vec![self.name("a channel kind")?];
                while self.eat_p(Punct::Comma) {
                    kinds.push(self.name("a channel kind")?);
                }
                PClauseKind::Channel(kinds)
            }
            // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
            ("survives", Host::Variant) => {
                self.bump();
                PClauseKind::Survives(self.ref_list_of("an outage unit")?)
            }
            // frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
            ("bound", Host::Variant) => {
                self.bump();
                let metric = self.any_ident("a metric")?;
                if let Some(msg) = crate::keywords::bound_metric_message(&metric.text) {
                    return fail(metric.span, msg);
                }
                self.expect_p(Punct::Le)?;
                PClauseKind::Bound {
                    metric,
                    limit: self.quantity()?,
                }
            }
            ("non_goal", Host::System) => {
                self.bump();
                PClauseKind::NonGoal(self.name("a non-goal name")?)
            }
            ("on_fault", Host::System | Host::Scenario) => {
                self.bump();
                let policy = self.policy()?;
                let mut clauses = Vec::new();
                let braced = self.at_p(Punct::LBrace);
                let end = if braced {
                    self.bump();
                    self.pclauses(Host::Leaf, &mut clauses);
                    self.expect_p(Punct::RBrace)?.span
                } else {
                    self.expect_p(Punct::Semi)?.span
                };
                let id = self.id();
                let span = start.to(end);
                self.register(id, span.start, span.end, span.end, None);
                tracing::debug!(braced, "on_fault policy");
                return Ok(PClause {
                    id,
                    kind: PClauseKind::Ambient(Ambient {
                        policy,
                        braced,
                        clauses,
                    }),
                    span,
                });
            }
            ("chain", Host::Impl) if self.peek_n(1).tok == Tok::P(Punct::LBrace) => {
                self.bump();
                self.bump();
                let mut wps = Vec::new();
                while !self.at_p(Punct::RBrace) && !self.at_eof() {
                    let pos = self.pos;
                    match self.waypoint() {
                        Ok(w) => wps.push(w),
                        Err(e) => {
                            self.hole_diag(&e);
                            if self.pos == pos && self.at_p(Punct::Semi) {
                                self.bump();
                            }
                            self.resync(true);
                        }
                    }
                    if self.pos == pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                        self.bump();
                    }
                }
                let close = self.expect_p(Punct::RBrace)?;
                let id = self.id();
                let span = start.to(close.span);
                self.register(id, span.start, span.end, span.end, None);
                tracing::debug!(waypoints = wps.len(), "impl chain");
                return Ok(PClause {
                    id,
                    kind: PClauseKind::Chain(wps),
                    span,
                });
            }
            (w, h) if h.allows_realization() && !is_planning_word(w) => {
                PClauseKind::Realization(self.realization()?)
            }
            (w, _) => {
                return fail(
                    start,
                    crate::keywords::renamed_message(w)
                        .unwrap_or_else(|| format!("`{w}` is not a clause of this planning item")),
                );
            }
        };
        let semi = self.expect_p(Punct::Semi)?;
        let id = self.id();
        let span = start.to(semi.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(PClause { id, kind, span })
    }
}
