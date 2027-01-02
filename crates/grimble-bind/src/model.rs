//! The model side of binding: items with their binding clauses, read from `grimble-model`.
//!
//! Clause anchors are `kind/full/role[n]` (`node/cli/owns[0]`), the same spelling the sibling
//! document uses for provenance (binding.md 2.2 item 5).

// frob:ticket 01M3Z71450ZE377RBK3EG1XSWC
// frob:ticket 01M4FGXX1F6W7Z1K22NFSW5067
// frob:ticket 01M5A75BSA2RK08ERZERAD5ARW

use std::collections::BTreeMap;

use gob_walk::Selector;
use grimble_model::ast::{
    ClaimWhat, ClauseKind, EntityKind, Evidence, FlowVerb, Header, Quantity, RefPath, Value,
};
use grimble_model::binding::{ExplicitBind, explicit_binds};
use grimble_model::model::{Index, LoadedRoot, load_roots};
use grimble_model::plan_index::{PlanEdge, PlanModel, PlanNode};
use grimble_model::{ModelFiles, span::Span};

use crate::types::Role;

/// One binding clause of an item.
#[derive(Clone, Debug)]
pub struct Clause {
    /// `kind/full/role[n]`.
    pub anchor: String,
    /// The role it contributes.
    pub role: Role,
    /// The .grmb file it is written in.
    pub file: String,
    /// The clause span in that file.
    pub span: Span,
    /// The selector, when the clause carries one that parsed.
    pub selector: Option<Selector>,
    /// The selector text as written, for the grant approval ledger.
    pub selector_text: Option<String>,
    /// The symref text of a `ref "S"` or `evidence ref "S"` clause.
    pub symref: Option<String>,
    /// The realization clause kind (`ui`, `handler`, ...) of a planning `realization` clause.
    pub realization_kind: Option<String>,
}

/// The profile a grant with a malformed `profile=` is scoped to: no run selects it, so the grant is inert.
pub const UNREADABLE_PROFILE: &str = "<unreadable>";

/// A `may ATOM [at SEL]` grant of a node (binding.md 7.2: the grants of the capability cell).
#[derive(Clone, Debug)]
pub struct Grant {
    /// The granted atom name without its pack prefix (`fs.read`, or the parent `fs`).
    pub atom: String,
    /// The atom as written, for messages.
    pub written: String,
    /// The constraining string arguments, `may fs.read("a")`.
    pub args: Vec<String>,
    /// The `at` selector when it parsed; `None` grants the atom over the whole node.
    pub at: Option<Selector>,
    /// The `at` selector text as written, `None` when the grant has no `at`.
    pub at_text: Option<String>,
    /// The written `because=` reason, when non-blank.
    pub because: Option<String>,
    /// The written `ticket=` reference, when non-blank.
    pub ticket: Option<String>,
    /// The written `until=YYYY-MM-DD` expiry; the grant is inert after that day.
    // frob:ticket 01M5XNNJTK08K3CB98MCT14W34
    pub until: Option<String>,
    /// The `profile=` names the grant is scoped to; empty means every profile.
    pub profiles: Vec<String>,
    /// The policy the grant came from when applied with `use NAME;`.
    pub via_policy: Option<String>,
    /// The flow anchor the grant is written in (language-v2 L10); the grant then belongs to the flow's subject.
    // frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
    pub via_flow: Option<String>,
    /// The named slots as written, `(name, value)`; empty for a positional grant.
    // frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
    pub slots: Vec<(String, String)>,
    /// The .grmb file the grant is written in.
    pub file: String,
    /// The clause span in that file.
    pub span: Span,
}

impl Grant {
    /// True when `until=` names a day before `today`, or names no readable day (a grant whose
    /// window cannot be read is inert, never permanent).
    pub fn expired(&self, today: gob_time::Day) -> bool {
        self.until
            .as_deref()
            .is_some_and(|u| !u.parse::<gob_time::Day>().is_ok_and(|d| d >= today))
    }

    /// True when the grant applies under `profile` (unscoped grants apply under every profile).
    pub fn in_profile(&self, profile: &str) -> bool {
        self.profiles.is_empty() || self.profiles.iter().any(|p| p == profile)
    }
}

/// A `provides ATOM via SEL` clause of a node: the symbols `via` selects are a capability boundary
/// for the atom (capabilities.md 5.3).
#[derive(Clone, Debug)]
pub struct Provider {
    /// The provided atom name without its pack prefix.
    pub atom: String,
    /// The `via` selector naming the provider symbols.
    pub via: Selector,
    /// The `via` selector text as written.
    pub via_text: String,
    /// The .grmb file the clause is written in.
    pub file: String,
    /// The clause span in that file.
    pub span: Span,
}

/// A `callback PARAM bound ATOMS|none at PATH::FUNCTION` clause of a node: the declared effect bound
/// of one function-typed parameter (callback-bounds.md).
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallbackBound {
    /// The parameter's name.
    pub param: String,
    /// The repo-relative file defining the function.
    pub path: String,
    /// The function's qualname as written (`name` or `Type.name`); its last segment is the name.
    pub qual: String,
    /// The atoms a call through the parameter may use, canonical names; empty for `bound none`.
    pub atoms: Vec<String>,
    /// The `because=` text, `None` when absent.
    pub because: Option<String>,
    /// The .grmb file the clause is written in.
    pub file: String,
    /// The clause span in that file.
    pub span: Span,
}

impl CallbackBound {
    /// The function's own name: the last segment of its qualname.
    #[must_use]
    pub fn function(&self) -> &str {
        self.qual.rsplit(['.', ':']).next().unwrap_or(&self.qual)
    }
}

/// What a `forbid` still allows: the `except` carve-out, parsed.
// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
#[derive(Clone, Debug)]
pub enum ForbidCarve {
    /// `except via SEL`: a use written inside the selected symbols stays allowed.
    Via(Selector),
    /// `except ATOM[(ARGS)]`: a use of the narrower atom (with one of the literal arguments, when
    /// written) stays allowed; an argument that cannot be folded does not.
    Atom {
        /// The narrower atom name without its pack prefix.
        atom: String,
        /// The literal arguments it is limited to; empty is every argument.
        args: Vec<String>,
        /// True when an argument is named (`tmp="**"`): its meaning is not defined, so the carve-out
        /// carves nothing and the forbid still applies (unknown fails closed).
        named: bool,
    },
}

/// A `forbid ATOM [except ...] [at SEL]` clause: removes authority and overrides every `may`
/// (capabilities.md 8.1).
// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
#[derive(Clone, Debug)]
pub struct Forbid {
    /// The forbidden atom name without its pack prefix (or the parent atom).
    pub atom: String,
    /// The atom as written, for messages.
    pub written: String,
    /// The `at` selector. `None` forbids the atom over the whole node, and so does an `at` that
    /// did not parse (`at_text` is then set): a forbid never silently narrows itself.
    pub at: Option<Selector>,
    /// The `at` selector text as written.
    pub at_text: Option<String>,
    /// The carve-out; an `except` that did not parse carves nothing out.
    pub except: Option<ForbidCarve>,
    /// The policy the forbid came from when applied with `use NAME;`.
    pub via_policy: Option<String>,
    /// The .grmb file the clause is written in.
    pub file: String,
    /// The clause span in that file.
    pub span: Span,
}

/// The forbid one `forbid` clause writes.
// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
fn forbid_of(f: &grimble_model::ast::Forbid, file: &str, span: Span) -> Forbid {
    use grimble_model::ast::ForbidExcept;
    let except = match &f.except {
        None => None,
        Some(ForbidExcept::Via(s)) => s.parsed.as_ref().ok().cloned().map(ForbidCarve::Via),
        Some(ForbidExcept::Atom { atom, args }) => Some(ForbidCarve::Atom {
            atom: atom.name.clone(),
            args: args.iter().map(|a| a.value.value.clone()).collect(),
            named: args.iter().any(|a| a.name.is_some()),
        }),
    };
    Forbid {
        atom: f.atom.name.clone(),
        written: f.atom.written(),
        at: f.at.as_ref().and_then(|s| s.parsed.as_ref().ok().cloned()),
        at_text: f.at.as_ref().map(|s| s.text.trim().to_owned()),
        except,
        via_policy: None,
        file: file.to_owned(),
        span,
    }
}

/// A template `exempt ATOM at SEL because="..."` clause with its selector parsed (grmb-spec 4.7).
#[derive(Clone, Debug)]
pub struct TemplateExcuse {
    /// The excused atom name without its pack prefix.
    pub atom: String,
    /// The `for` selector; the clause is skipped when it is missing or does not parse.
    pub selector: Selector,
    /// The written `because=` reason (empty when missing, which MDL008 reports).
    pub because: String,
    /// The .grmb file the excuse is written in.
    pub file: String,
    /// The clause span in that file.
    pub span: Span,
}

impl TemplateExcuse {
    /// Read the AST clause `x`; `None` when its `for` selector is missing or did not parse.
    pub fn read(x: &grimble_model::ast::TemplateExcuse, file: &str, span: Span) -> Option<Self> {
        let Some(Ok(sel)) = x.selector.as_ref().map(|s| &s.parsed) else {
            return None;
        };
        let because = x
            .attrs
            .iter()
            .find_map(|kv| match &kv.value.value {
                Value::Str(s) if kv.key.text == "because" => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        Some(Self {
            atom: x.atom.name.clone(),
            selector: sel.clone(),
            because,
            file: file.to_owned(),
            span,
        })
    }
}

/// An `exempt FLOW013` on a node: a permanent legal hold that answers every label resting there.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hold {
    /// The written `owner=`.
    pub owner: String,
    /// The written `because=`.
    pub because: String,
}

impl Hold {
    /// The hold written by `x`, or `None` for any other exception.
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    pub fn read(x: &grimble_model::ast::Exception) -> Option<Self> {
        if x.kind != grimble_model::ast::ExcKind::Exempt || x.rule.text != "FLOW013" {
            return None;
        }
        let text = |key: &str| {
            x.attrs
                .iter()
                .find_map(|a| match &a.value.value {
                    Value::Str(s) | Value::Ident(s) if a.key.text == key => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_default()
        };
        Some(Self {
            owner: text("owner"),
            because: text("because"),
        })
    }
}

/// An `accept`/`defer`/`hotfix` of a CAP rule: it silences exactly one atom of one node until a date.
#[derive(Clone, Debug)]
pub struct CapException {
    /// `accept`, `defer` or `hotfix`.
    pub kind: &'static str,
    /// The excepted rule, `CAP001` or `CAP002`.
    pub rule: String,
    /// The atom as written in `atom=`.
    pub written: String,
    /// The canonical atom (an alias such as `exec` resolves to `process.spawn`); the written name when unregistered.
    pub atom: String,
    /// The `until=` date text (`YYYY-MM-DD`).
    pub until: Option<String>,
    /// The `ticket=` exit event: the accept is live only while this ticket is open (debt-forms.md 4.2).
    // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
    pub ticket: Option<String>,
    /// What the ledger says about `ticket=`; `None` until [`Model::stamp_tickets`] ran, which reads as unavailable.
    pub standing: Option<crate::tickets::Standing>,
    /// The written `because=` reason.
    pub because: Option<String>,
    /// The `at="SELECTOR"` restriction: the exception silences only uses in the selected files; `None` covers every file.
    pub at: Option<Selector>,
    /// The `at=` text as written, `None` when the exception is unrestricted.
    pub at_text: Option<String>,
    /// The .grmb file the exception is written in.
    pub file: String,
    /// The exception span in that file.
    pub span: Span,
    /// The written `owner=` (an identifier or an email).
    pub owner: Option<String>,
    /// The written `reason=` code (`unresolved-edge`, `no-detector`, ...): the kind of undecidable use the exception passes.
    // frob:ticket 01M9X0DXEKKWG38QJS3PHSRJW8
    pub reason: Option<String>,
    /// How many uses or grants this exception silenced; an active one that silenced nothing is CAP009.
    // frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
    pub hits: std::sync::Arc<std::sync::atomic::AtomicU32>,
}

impl CapException {
    /// Read the CAP exception `x` written at `span` in `file`; `None` for any non-CAP rule or one without an atom.
    pub fn read(x: &grimble_model::ast::Exception, file: &str, span: Span) -> Option<Self> {
        if !grimble_model::check::is_cap_exception_rule(&x.rule.text) {
            return None;
        }
        let text = |key: &str| {
            x.attrs.iter().find_map(|a| match &a.value.value {
                Value::Str(s) if a.key.text == key => Some(s.clone()),
                Value::Date(s) if a.key.text == key => Some(s.clone()),
                _ => None,
            })
        };
        let written = text("atom").filter(|a| !a.trim().is_empty())?;
        // An `at=` that parses to no selector must not widen the exception to every file: drop it.
        if text("at").is_some_and(|t| grimble_model::check::parse_exception_at(&t).is_none()) {
            tracing::debug!(rule = %x.rule.text, atom = %written, "exception `at=` did not parse; exception dropped");
            return None;
        }
        let atom = canonical_atom(&written);
        Some(Self {
            kind: x.kind.keyword(),
            rule: x.rule.text.clone(),
            written,
            atom,
            until: text("until"),
            ticket: text("ticket"),
            standing: None,
            because: text("because"),
            at: text("at").and_then(|t| grimble_model::check::parse_exception_at(&t)),
            at_text: text("at"),
            file: file.to_owned(),
            span,
            owner: text("owner").or_else(|| {
                x.attrs.iter().find_map(|a| match &a.value.value {
                    Value::Ident(s) if a.key.text == "owner" => Some(s.clone()),
                    _ => None,
                })
            }),
            reason: text("reason").or_else(|| {
                x.attrs.iter().find_map(|a| match &a.value.value {
                    Value::Ident(s) if a.key.text == "reason" => Some(s.clone()),
                    _ => None,
                })
            }),
            hits: std::sync::Arc::default(),
        })
    }

    /// True when the exception silenced at least one use or grant in this run.
    pub fn used(&self) -> bool {
        self.hits.load(std::sync::atomic::Ordering::Relaxed) > 0
    }

    /// Why this exception may never park anything (it names an `arbitrary-execution` site), or `None`.
    // frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
    pub fn refusal(&self) -> Option<String> {
        gob_rules::unbounded::refused_accept_message(&self.written)
            .or_else(|| gob_rules::unbounded::refused_accept_message(&self.atom))
    }
}

impl CapException {
    /// True when the exception still silences on `today`.
    ///
    /// It needs an exit: a well-formed `until=` not yet passed and/or a `ticket=` that is open in
    /// the ledger. With both, the earlier exit wins (either one failing ends it). No exit, a
    /// malformed date, or a ticket that is closed, missing or unreadable never silences.
    // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
    pub fn active(&self, today: gob_time::Day) -> bool {
        self.exit_problem(today).is_none() && (self.until.is_some() || self.ticket.is_some())
    }

    /// The reason an exit has fired or cannot be trusted, `None` while every written exit holds.
    // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
    pub fn exit_problem(&self, today: gob_time::Day) -> Option<String> {
        crate::tickets::exit_problem(
            self.until.as_deref(),
            self.ticket.as_deref(),
            self.standing.as_ref(),
            today,
        )
    }
}

/// True when `ent` holds an active exception of `rule` for `atom` on `today` that covers `file`
/// (an exception with `at=` covers only the selected files; `None` file matches only unrestricted ones),
/// and records that the exception silenced a finding. Call it only for a use or grant that would
/// otherwise fire, so CAP009 does not take a use a grant already covers for proof the accept is needed.
pub fn silenced(
    ent: &Entity,
    rule: &str,
    atom: &str,
    file: Option<(&str, &[String])>,
    today: gob_time::Day,
) -> bool {
    silencer(ent, rule, atom, file, today, None).is_some_and(|x| {
        x.hits.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    })
}

/// Like [`silenced`] for an undecidable use: the exception must also carry `reason=` equal to the
/// use's reason `code`, so an `accept` written for a decided finding never parks an unknown, and
/// an unknown is parked for the kind the author named. An `atom="*"` exception with the
/// `no-detector` or `unseen-remainder` reason covers every atom of a file no detector reads.
// frob:ticket 01M9X0DXEKKWG38QJS3PHSRJW8
pub fn silenced_undecided(
    ent: &Entity,
    rule: &str,
    atom: &str,
    file: Option<(&str, &[String])>,
    today: gob_time::Day,
    code: &str,
) -> bool {
    silencer(ent, rule, atom, file, today, Some(code)).is_some_and(|x| {
        x.hits.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    })
}

/// True when the `at=` selector `sel` covers the site `file` + `qual` (the use's enclosing symbol).
///
/// A bare file selector covers every site of the file. A selector naming a symbol
/// (`PATH::SYMBOL`) covers only a use whose enclosing symbol is that literal symbol or nested in
/// it, and fails closed otherwise: a use with no resolved enclosing symbol (module-level code, a
/// whole-file finding) or a symbol written with wildcards never matches, so a symbol `at=` can
/// never widen into a whole file (debt-forms 4.4: a vouched unknown covers one site).
// frob:ticket 01M9ZKKYV2S83R0S9V8C88H88X
fn at_covers(sel: &gob_walk::Selector, file: &str, qual: &[String]) -> bool {
    let symbols = gob_walk::selector_symbols(sel);
    if symbols.is_empty() {
        return gob_walk::selects_unit_or_enclosing::<&str>(sel, file, &[]);
    }
    let literal = symbols
        .iter()
        .all(|q| !q.contains(['*', '?', '[', ']', '{', '}', '!']));
    if qual.is_empty() || !literal {
        tracing::debug!(%sel, file, "symbol `at=` does not resolve to one unit; it silences nothing");
        return false;
    }
    gob_walk::selects_unit_or_enclosing(sel, file, qual)
}

/// The active exception of `rule` for `atom` that covers `file` on `today`, without recording a hit.
/// With `reason` it must also carry that `reason=` code. A use whose cause is
/// `unbounded-effect/arbitrary-execution` (an evaluator) is never parked, and an exception naming
/// that cause never parks anything (CAP009 says why).
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
fn silencer<'a>(
    ent: &'a Entity,
    rule: &str,
    atom: &str,
    file: Option<(&str, &[String])>,
    today: gob_time::Day,
    reason: Option<&str>,
) -> Option<&'a CapException> {
    let canon = canonical_atom(atom);
    if gob_rules::unbounded::Cause::of_use(&canon, reason).is_some_and(|c| !c.acceptable()) {
        tracing::debug!(node = %ent.anchor, rule, atom = %canon, "arbitrary execution: no accept parks it");
        return None;
    }
    let hit = ent
        .cap_exceptions
        .iter()
        .filter(|x| {
            x.rule == rule
                && (x.atom == canon
                    || (x.atom == "*"
                        && matches!(reason, Some("no-detector" | "unseen-remainder"))))
        })
        // frob:ticket 01M9ZQW91T39JSKHS5FWZ3F4Z1
        // A decided finding (`reason` None) is parked only by an accept with no `reason=`: an accept
        // written for an unknown never silences a certain use of the same atom (B1).
        .filter(|x| match reason {
            Some(r) => x.reason.as_deref() == Some(r),
            None => x.reason.is_none(),
        })
        .filter(|x| match (&x.at, file) {
            (None, _) => true,
            (Some(sel), Some((f, qual))) => at_covers(sel, f, qual),
            (Some(_), None) => false,
        });
    for x in hit {
        if x.active(today) {
            tracing::debug!(node = %ent.anchor, rule, atom = %canon, "CAP exception silences the atom");
            return Some(x);
        }
        tracing::debug!(node = %ent.anchor, rule, atom = %canon, until = ?x.until, "CAP exception expired; the atom is enforced again");
    }
    None
}

/// The canonical name of the atom `name` (aliases resolve); an unregistered name is kept as written.
pub fn canonical_atom(name: &str) -> String {
    gob_ir::registry::canonical(name).map_or_else(|| name.trim().to_owned(), str::to_owned)
}

/// A count budget claim `bound METRIC TARGET <= N;` (language-v2 L11).
// frob:ticket 01MA5DR08428SVB225X3K8SCFH
#[derive(Clone, Debug)]
pub struct CountBound {
    /// `fan_out`, `fan_in`, `writers` or `units_used`.
    pub metric: String,
    /// The target as written.
    pub written: String,
    /// The anchor of the item the target resolves to, if it resolves.
    pub target: Option<String>,
    /// The limit, when it is a whole count.
    pub limit: Option<u64>,
}

/// A dependency claim `never A depends on B` or `A depends on B only via C, D` (language-v2 L6, premise `E1`).
// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
#[derive(Clone, Debug)]
pub struct DepClaim {
    /// The anchors of the subject and the object, `None` for an operand that resolves to no node.
    pub ends: (Option<String>, Option<String>),
    /// The mediator anchors of `only via`; empty for `never ... depends on`. A mediator that
    /// resolves to no node is `None`, and the claim stays Unresolved.
    pub via: Vec<Option<String>>,
    /// The sentence as written, for messages.
    pub text: String,
}

/// An outage claim `GOAL survives NODE, ...;` or `GOAL survives all but NODE, ...;` (language-v2 L12).
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
#[derive(Clone, Debug)]
pub struct SurvivesClaim {
    /// The planning anchors the subject may name, most specific first (a goal or a scenario).
    pub subjects: Vec<String>,
    /// True for the exact form `survives all but ...`.
    pub all_but: bool,
    /// The named units as `(written, anchor)`; the anchor is `None` for a name that resolves to no node.
    pub units: Vec<(String, Option<String>)>,
    /// The sentence as written, for messages.
    pub text: String,
}

/// An item of the model (binding.md 1.1, the set E).
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent declared flags of one item (external, test, assumed, ...), each read on its own"
)]
#[derive(Clone, Debug)]
pub struct Entity {
    /// `kind/full-name`.
    pub anchor: String,
    /// The kind.
    pub kind: EntityKind,
    /// The .grmb file of the declaration.
    pub file: String,
    /// The whole item span of the declaration.
    pub span: Span,
    /// Binding clauses in declaration then extension order.
    pub clauses: Vec<Clause>,
    /// For a flow: the anchors of the `from` and `to` nodes, when they resolve to nodes.
    pub ends: Option<(Option<String>, Option<String>)>,
    /// True for a node with `kind external` (it owns no code).
    pub external: bool,
    /// True for a node with `kind test`: the code it owns is judged under the `test` profile.
    pub test_node: bool,
    /// The declared trust level of a node (`node x : foreign`), when written.
    pub trust: Option<String>,
    /// The `may` grants (nodes only carry them).
    pub grants: Vec<Grant>,
    /// The `provides ... via` boundaries (nodes only carry them).
    pub providers: Vec<Provider>,
    /// The callback bounds this node declares (`callback f bound ... at PATH::FN`).
    pub callbacks: Vec<CallbackBound>,
    /// The `forbid` clauses (a node carries its own and those of the policies it uses).
    // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
    pub forbids: Vec<Forbid>,
    /// The `accept`/`defer` exceptions of CAP rules, each naming one atom.
    pub cap_exceptions: Vec<CapException>,
    /// The matrix-build `exempt` clauses (templates only carry them).
    pub excuses: Vec<TemplateExcuse>,
    /// True when the claim is `assumed`.
    pub assumed: bool,
    /// True when the item asked for pack inference (`attr infer`).
    pub infer_requested: bool,
    /// For a flow: the anchors of the contracts its `sends` and `returns` clauses name, when they resolve.
    pub contracts: Vec<String>,
    /// For a flow: the verb of its head (`calls`, `reads`, `writes`).
    pub verb: Option<FlowVerb>,
    /// For a contract: the `compat=` value of its `versioning` clause (grmb-spec 4.3).
    pub compat: Option<String>,
    /// For a contract: the `current=` value of its `versioning` clause.
    pub current: Option<String>,
    /// For a claim `never NODE uses ATOM`: the subject node anchor and the canonical atom.
    // frob:ticket 01M5XNNJQN463MG3PT8NBEC70D
    pub never: Option<NeverClaim>,
    /// For a claim `noflow A -> B`: the anchors of the nodes `A` and `B`, when both resolve.
    // frob:ticket 01MA229YD4EH1BSHMWT61SKQEM
    pub noflow: Option<(String, String)>,
    /// For a claim `bound fan_out|fan_in|writers|units_used TARGET <= N`: the budget (language-v2 L11).
    // frob:ticket 01MA5DR08428SVB225X3K8SCFH
    pub bound: Option<CountBound>,
    /// For a claim `never A depends on B` or `A depends on B only via C`: the claim, read by premise `E1`.
    // frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
    pub dep: Option<DepClaim>,
    /// For a claim `GOAL survives ...` or `GOAL survives all but ...`: the outage claim (language-v2 L12).
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    pub survives: Option<SurvivesClaim>,
    /// A node's `kind` word as written (`queue`, `store`, ...).
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    pub node_kind: Option<String>,
    /// True when the claim sentence is critical by derivation, not by a written `critical;`:
    /// every `never` sentence and every `only via` (evidence-strength.md 5, cohesion.md R7).
    // frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
    pub derived_critical: bool,
    /// A node's `surface SEL;` selectors: the symbols it intends to expose (SYS014); empty when none is written.
    // frob:ticket 01M9XQJ65K88WZ7AKDAZHVPZ1Y
    pub surface: Vec<Selector>,
    /// A flow's `only SEL, ...;` selectors: the units of its object node the subject may touch (SYS014, language-v2 L5); empty when none is written.
    pub only: Vec<Selector>,
    /// A node's `config SEL;` selectors: the infrastructure files that hold the allow rows of its resource (language-v2 L19).
    // frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
    pub config: Vec<Selector>,
    /// The text of each `surface` and `only` operand as written, in the order of `surface` then `only`.
    pub seam_text: SeamText,
    /// A flow's `only (slot=V, ...)` groups as written: the part of a codeless object its grants may reach (language-v2 L10).
    // frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
    pub only_slots: Vec<String>,
    /// A `critical;` clause is written (artifact, claim, flow, contract): evidence-strength.md 5.
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    pub critical: bool,
    /// For a flow: the labels of its `sends` and `returns` clauses, as written (the `labels` facet of a `flow` approval).
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    pub labels: Vec<String>,
    /// For a flow: each `sends` and `returns` direction with the contract it names (FLOW014).
    // frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
    pub directions: Vec<Direction>,
    /// For a node: each `ships with` name as written and the node anchor it resolves to (language-v2 L13).
    // frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
    pub ships_with: Vec<(String, Option<String>)>,
    /// For a node: each `exempt FLOW013` written on it or `on` it, a legal hold (the `held` answer, language-v2 L15).
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    pub holds: Vec<Hold>,
    /// For a node: `offers retention = Q` and `offers retention(backup) = Q` (language-v2 L15).
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    pub retention: (Option<Quantity>, Option<Quantity>),
    /// For a flow: each `declassify` boundary on it as `(from label, to label, part)`: the label arrives as the second; `part` is `sends` or `returns` when the boundary is written `for` one direction (language-v2 L15, L5).
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    pub declassified: Vec<(String, String, Option<String>)>,
    /// For a `double`: what it stands for and the fake's units (language-v2 L18).
    // frob:ticket 01MACVB571YM1F9SA4MYJS39PD
    pub double: Option<DoubleFacts>,
    /// For a `link`: its mechanism, ends and key (links.md 4.1).
    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    pub link: Option<LinkFacts>,
    /// For a node: its `key "K"`, the name a slot value may use to name it (language-v2 L10, A8).
    // frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
    pub key: Option<String>,
}

/// A `link` item as the bind layer reads it (links.md 4.1): the facts of its identity.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
#[derive(Clone, Debug, Default)]
pub struct LinkFacts {
    /// The mechanism (`http`, `queue`, ...).
    pub mechanism: String,
    /// The `from` selector text; empty when absent.
    pub from: String,
    /// The `to` selector text; empty when absent.
    pub to: String,
    /// The `key` string; empty when absent.
    pub key: String,
}

impl LinkFacts {
    /// The approval subject: the canonical identity `(mechanism, from unit, to unit, key)`; the
    /// name, `because` and clause order are not part of it (links.md 4.1).
    #[must_use]
    pub fn subject(&self) -> String {
        format!(
            "link:{}:{}:{}:{}",
            self.mechanism, self.from, self.to, self.key
        )
    }

    /// The facets an approval pins, one `;`-joined line.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        format!(
            "mechanism={};from={};to={};key={}",
            self.mechanism, self.from, self.to, self.key
        )
    }
}

/// A `double` item as the bind layer reads it (design-guarantees.md 10).
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
#[derive(Clone, Debug, Default)]
pub struct DoubleFacts {
    /// The selectors of the fake's `unit` clauses.
    pub units: Vec<Selector>,
    /// The flow anchor `stands_for` names, when it names a flow that resolves.
    pub flow: Option<String>,
    /// True when `stands_for` names a unit selector instead of a flow.
    pub stands_for_unit: bool,
    /// The number of `verified_by ... for outage` clauses.
    pub outage_cases: usize,
}

/// One data direction of a flow: `sends LABEL [contract C]` or `returns LABEL [contract C]`.
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Direction {
    /// `sends` or `returns`.
    pub word: &'static str,
    /// The label as written.
    pub label: String,
    /// The contract name as written, when there is one.
    pub contract: Option<String>,
    /// The contract anchor, when the name resolves to a contract.
    pub contract_anchor: Option<String>,
}

/// The target of a `never NODE uses ATOM` claim, resolved against the model.
// frob:ticket 01M5XNNJQN463MG3PT8NBEC70D
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeverClaim {
    /// The subject node anchor, `node/full-name`.
    pub node: String,
    /// The forbidden atom, canonical.
    pub atom: String,
    /// The atom as written.
    pub written: String,
    /// The `(ARGS)` written after the atom; empty claims every use of the atom.
    pub args: Vec<String>,
    /// `except via SEL`, parsed: a use written inside the selected symbols is the allowed route.
    /// A selector that does not parse carves nothing out (unknown fails closed).
    // frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
    pub except_via: Option<Selector>,
    /// True when `except via` is written, whether or not its selector parsed.
    pub carved: bool,
}

/// The contract a flow names and what its `versioning` clause allows skew to be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowContract {
    /// The contract anchor, `contract/full-name`.
    pub anchor: String,
    /// The contract's `versioning compat=` value, when written.
    pub compat: Option<String>,
    /// The contract's `versioning current=` value, when written.
    pub current: Option<String>,
}

/// The source text of the `surface` and `only` operands of an item (flow messages print them).
#[derive(Debug, Clone, Default)]
pub struct SeamText {
    /// `surface` operands, in order.
    pub surface: Vec<String>,
    /// `only` operands, in order.
    pub only: Vec<String>,
}

impl Entity {
    /// True when some clause is an `owns` clause (the node is expected to own code).
    pub fn owns_code(&self) -> bool {
        self.clauses.iter().any(|c| c.role == Role::Owns)
    }

    /// The clauses of `role`.
    pub fn clauses_of(&self, role: Role) -> impl Iterator<Item = &Clause> {
        self.clauses.iter().filter(move |c| c.role == role)
    }
}

/// A planning item with its `realization` and `verified_by` clauses ready to bind.
#[derive(Clone, Debug)]
pub struct PlanEntity {
    /// The resolved planning node.
    pub node: PlanNode,
    /// The .grmb file of the declaration.
    pub file: String,
    /// The `realization` and `verified_by` clauses whose selector parsed.
    pub clauses: Vec<Clause>,
}

/// Everything binding reads from the model files.
#[derive(Clone, Debug, Default)]
pub struct Model {
    /// Planning items (grmb-spec 11) in anchor order within each root.
    pub plan: Vec<PlanEntity>,
    /// The edges of the planning graph.
    pub plan_edges: Vec<PlanEdge>,
    /// Items by anchor.
    pub entities: BTreeMap<String, Entity>,
    /// `grimble:binds` directives written inside .grmb items (rank 1, model side).
    pub explicit: Vec<ExplicitBind>,
    /// The trust-level capability ceilings declared by `ceiling LEVEL forbids ATOM;` items.
    pub ceilings: Vec<CeilingDecl>,
    /// Flows judged as if their edit were absent because it lacks a live `flow` approval
    /// (l9-l12.md D4): `(subject node, object node)` to the flow subject `flow:A:VERB:B`.
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    pub unapproved: BTreeMap<(String, String), String>,
}

/// One `ceiling LEVEL forbids ATOMS;` item: nodes at or below `level` may not be granted `atoms`.
// frob:ticket 01M5XNNJMSCGPFS84V3PZQKTNC
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CeilingDecl {
    /// The trust level the ceiling is declared for, as written.
    pub level: String,
    /// The forbidden atom names without pack prefix, as written.
    pub atoms: Vec<String>,
    /// The .grmb file of the declaration.
    pub file: String,
    /// The whole item span.
    pub span: Span,
}

/// Collect every `ceiling` item of `root` into `out`.
// frob:ticket 01MAN76VDAR02EM75NCR67PVHD
fn collect_ceilings(root: &LoadedRoot, out: &mut Model) {
    fn walk(file: &str, items: &[grimble_model::ast::Item], out: &mut Model) {
        for item in items {
            let grimble_model::ast::Item::Ceiling(c) = item else {
                continue;
            };
            tracing::debug!(level = %c.level.text, file, "ceiling declared");
            out.ceilings.push(CeilingDecl {
                level: c.level.text.clone(),
                atoms: c.forbids.iter().map(|a| a.name.clone()).collect(),
                file: file.to_owned(),
                span: c.span,
            });
        }
    }
    for f in &root.files {
        walk(&f.parsed.path, &f.parsed.items, out);
    }
}

impl Model {
    /// True when some CAP exception rests on a `ticket=` (so the ledger is worth reading).
    // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
    pub fn has_ticket_exits(&self) -> bool {
        self.entities
            .values()
            .any(|e| e.cap_exceptions.iter().any(|x| x.ticket.is_some()))
    }

    /// The tickets the `ticket=` exceptions name.
    // frob:ticket 01M9ZW44Z1QK3C31KZXG5MAJPA
    pub fn ticket_ids(&self) -> std::collections::BTreeSet<String> {
        self.entities
            .values()
            .flat_map(|e| e.cap_exceptions.iter())
            .filter_map(|x| x.ticket.as_deref().map(|t| t.trim().to_owned()))
            .collect()
    }

    /// Record each `ticket=` exception's standing in `tickets`.
    // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
    pub fn stamp_tickets(&mut self, tickets: &crate::tickets::Tickets) {
        for x in self
            .entities
            .values_mut()
            .flat_map(|e| e.cap_exceptions.iter_mut())
        {
            x.standing = x.ticket.as_deref().map(|t| tickets.standing(t));
        }
    }

    /// Flow anchor to the contract it names (the first of its `sends` and `returns`); flows naming none are absent.
    // frob:ticket 01MACSR191X642EF234Y9MBBMW
    pub fn flow_contracts(&self) -> BTreeMap<String, FlowContract> {
        self.entities
            .values()
            .filter_map(|e| {
                let anchor = e.contracts.first().cloned()?;
                let compat = self.entities.get(&anchor).and_then(|c| c.compat.clone());
                let current = self.entities.get(&anchor).and_then(|c| c.current.clone());
                Some((
                    e.anchor.clone(),
                    FlowContract {
                        anchor,
                        compat,
                        current,
                    },
                ))
            })
            .collect()
    }

    /// The `(node anchor, selector)` pairs of every `owns` clause, for the owner function.
    pub fn owner_inputs(&self) -> Vec<(gob_walk::EntityName, Selector)> {
        let mut out = Vec::new();
        for e in self
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Node)
        {
            for c in e.clauses_of(Role::Owns) {
                if let Some(sel) = &c.selector {
                    out.push((gob_walk::EntityName::from(e.anchor.clone()), sel.clone()));
                }
            }
        }
        out
    }
}

const fn role_keyword(role: Role) -> &'static str {
    role.as_str()
}

fn selector_role(kind: &ClauseKind) -> Option<(Role, &grimble_model::ast::Sel)> {
    match kind {
        ClauseKind::Owns(s) => Some((Role::Owns, s)),
        ClauseKind::Shape(s) => Some((Role::Shape, s)),
        ClauseKind::Evidence(Evidence::Tests(s) | Evidence::VerifiedBy(s)) => {
            Some((Role::Evidence, s))
        }
        _ => None,
    }
}

/// The grant one `may` clause writes, or `None` when its `at` selector does not parse.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn grant_of(ent: &Entity, m: &grimble_model::ast::May, file: &str, span: Span) -> Option<Grant> {
    let at = parsed_at(ent, m).ok()?;
    Some(Grant {
        atom: m.atom.name.clone(),
        written: m.atom.written(),
        args: m.args.iter().map(|a| a.value.clone()).collect(),
        at,
        at_text: m.at.as_ref().map(|s| s.text.trim().to_owned()),
        because: m.reason("because").map(str::to_owned),
        ticket: m.reason("ticket").map(str::to_owned),
        until: written_until(m),
        profiles: written_profiles(m),
        via_policy: None,
        via_flow: None,
        slots: m
            .slots
            .iter()
            .map(|s| {
                let v = match &s.value {
                    grimble_model::args::SlotArg::Str(t) => t.clone(),
                    grimble_model::args::SlotArg::Port(p) => p.to_string(),
                };
                (s.name.text.clone(), v)
            })
            .collect(),
        file: file.to_owned(),
        span,
    })
}

/// The parsed `at` selector of a `may` clause: `Ok(None)` when it has none, `Err` when it does not parse.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn parsed_at(ent: &Entity, m: &grimble_model::ast::May) -> Result<Option<Selector>, ()> {
    match m.at.as_ref().map(|s| s.parsed.as_ref()) {
        None => Ok(None),
        Some(Ok(sel)) => Ok(Some(sel.clone())),
        Some(Err(_)) => {
            tracing::debug!(entity = %ent.anchor, atom = %m.atom.name, "grant selector did not parse; grant skipped");
            Err(())
        }
    }
}

/// The `until=` of a `may` clause. A written one that is not a date is an empty (unreadable) window,
/// which `Grant::expired` judges expired: a grant is never more permanent than written.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn written_until(m: &grimble_model::ast::May) -> Option<String> {
    m.until().map(|kv| match &kv.value.value {
        Value::Date(d) => d.clone(),
        _ => String::new(),
    })
}

/// The `profile=` of a `may` clause. A written one that is malformed names no real profile: the grant applies nowhere.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn written_profiles(m: &grimble_model::ast::May) -> Vec<String> {
    m.profiles().unwrap_or_else(|| {
        if m.attrs.iter().any(|kv| kv.key.text == "profile") {
            vec![UNREADABLE_PROFILE.to_owned()]
        } else {
            Vec::new()
        }
    })
}

/// The bound one `callback` clause declares, `None` unless its `at` is one literal `PATH::FUNCTION`.
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
fn callback_of(cb: &grimble_model::ast::Callback, file: &str, span: Span) -> Option<CallbackBound> {
    let glob = cb.at.parsed.as_ref().ok()?.literal()?;
    let qual = glob.qual()?;
    let mut atoms: Vec<String> = cb.atoms.iter().map(|a| canonical_atom(&a.name)).collect();
    atoms.sort();
    atoms.dedup();
    Some(CallbackBound {
        param: cb.param.text.clone(),
        path: glob.path().to_owned(),
        qual: qual.to_owned(),
        atoms,
        because: cb.reason("because").map(str::to_owned),
        file: file.to_owned(),
        span,
    })
}

/// Fold one clause of a `link` into its facts.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
fn read_link(ent: &mut Entity, kind: &ClauseKind) {
    if ent.kind != EntityKind::Link {
        return;
    }
    let l = ent.link.get_or_insert_with(LinkFacts::default);
    match kind {
        ClauseKind::LinkFrom(s) => s.text.trim().trim_matches('"').clone_into(&mut l.from),
        ClauseKind::LinkTo(s) => s.text.trim().trim_matches('"').clone_into(&mut l.to),
        ClauseKind::LinkKey(k) => l.key.clone_from(&k.value),
        _ => {}
    }
}

/// Fold one clause of a `double` into its facts.
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
fn read_double(ent: &mut Entity, idx: &Index<'_>, ctx: &[String], kind: &ClauseKind) {
    use grimble_model::ast::StandsFor;
    if ent.kind != EntityKind::Double {
        return;
    }
    let d = ent.double.get_or_insert_with(DoubleFacts::default);
    match kind {
        ClauseKind::Unit(s) => {
            if let Ok(sel) = &s.parsed {
                d.units.push(sel.clone());
            }
        }
        ClauseKind::StandsFor(StandsFor::Unit(_)) => d.stands_for_unit = true,
        ClauseKind::StandsFor(StandsFor::Flow(p)) => {
            d.flow = idx.resolve(ctx, p).and_then(|r| {
                (idx.kind(r.rec) == EntityKind::Flow)
                    .then(|| format!("flow/{}", idx.entities[r.rec].full))
            });
        }
        ClauseKind::Evidence(Evidence::Outage(_)) => d.outage_cases += 1,
        _ => {}
    }
}

/// Add the binding facts of one AST clause to `ent`.
#[allow(clippy::too_many_lines)]
// one arm per clause kind
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MACSR191X642EF234Y9MBBMW
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn add_clause(ent: &mut Entity, file: &str, c: &grimble_model::ast::Clause) {
    let push =
        |ent: &mut Entity, role: Role, sel: Option<(&Selector, &str)>, sym: Option<String>| {
            let n = ent.clauses.iter().filter(|x| x.role == role).count();
            ent.clauses.push(Clause {
                anchor: format!("{}/{}[{n}]", ent.anchor, role_keyword(role)),
                role,
                file: file.to_owned(),
                span: c.span,
                selector: sel.map(|(s, _)| s.clone()),
                selector_text: sel.map(|(_, t)| t.trim().to_owned()),
                symref: sym,
                realization_kind: None,
            });
        };
    if let Some((role, s)) = selector_role(&c.kind) {
        if let Ok(sel) = &s.parsed {
            push(ent, role, Some((sel, s.text.as_str())), None);
        } else {
            tracing::debug!(entity = %ent.anchor, role = role.as_str(), "selector did not parse; clause skipped");
        }
        return;
    }
    match &c.kind {
        ClauseKind::Evidence(Evidence::Ref(s)) => {
            push(ent, Role::Evidence, None, Some(s.value.clone()));
        }
        ClauseKind::May(m) => {
            if let Some(g) = grant_of(ent, m, file, c.span) {
                ent.grants.push(g);
            }
        }
        ClauseKind::Forbid(f) => ent.forbids.push(forbid_of(f, file, c.span)),
        // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
        ClauseKind::Callback(cb) => match callback_of(cb, file, c.span) {
            Some(bound) => ent.callbacks.push(bound),
            None => {
                tracing::debug!(entity = %ent.anchor, param = %cb.param.text, "callback selector is not PATH::FUNCTION; bound skipped");
            }
        },
        ClauseKind::Retention { backup, quantity } => {
            let slot = if *backup {
                &mut ent.retention.1
            } else {
                &mut ent.retention.0
            };
            *slot = Some(quantity.clone());
        }
        ClauseKind::Provides(pv) => match &pv.via.parsed {
            Ok(sel) => {
                tracing::debug!(entity = %ent.anchor, atom = %pv.atom.name, via = %pv.via.text.trim(), "provider boundary declared");
                ent.providers.push(Provider {
                    atom: pv.atom.name.clone(),
                    via: sel.clone(),
                    via_text: pv.via.text.trim().to_owned(),
                    file: file.to_owned(),
                    span: c.span,
                });
            }
            Err(_) => {
                tracing::debug!(entity = %ent.anchor, atom = %pv.atom.name, "provider selector did not parse; provider skipped");
            }
        },
        ClauseKind::Exception(x) => {
            if let Some(exc) = CapException::read(x, file, c.span) {
                ent.cap_exceptions.push(exc);
            }
            ent.holds.extend(Hold::read(x));
        }
        ClauseKind::Excuse(x) => match TemplateExcuse::read(x, file, c.span) {
            Some(ex) => {
                tracing::debug!(entity = %ent.anchor, atom = %ex.atom, "template excuse declared");
                ent.excuses.push(ex);
            }
            None => {
                tracing::debug!(entity = %ent.anchor, atom = %x.atom.name, "excuse selector missing or did not parse; excuse skipped");
            }
        },
        ClauseKind::Config(s) => match &s.parsed {
            Ok(sel) => ent.config.push(sel.clone()),
            Err(_) => {
                tracing::debug!(entity = %ent.anchor, "config selector did not parse; clause skipped");
            }
        },
        ClauseKind::Surface(s) => match &s.parsed {
            Ok(sel) => {
                ent.surface.push(sel.clone());
                ent.seam_text.surface.push(s.text.trim().to_owned());
            }
            Err(_) => {
                tracing::debug!(entity = %ent.anchor, "surface selector did not parse; clause skipped");
            }
        },
        ClauseKind::Only(v, groups) => {
            ent.only_slots.extend(
                groups
                    .iter()
                    .map(|g| grimble_model::text::slot_group_text(g)),
            );
            for s in v {
                match &s.parsed {
                    Ok(sel) => {
                        ent.only.push(sel.clone());
                        ent.seam_text.only.push(s.text.trim().to_owned());
                    }
                    Err(_) => {
                        tracing::debug!(entity = %ent.anchor, "only selector did not parse; operand skipped");
                    }
                }
            }
        }
        ClauseKind::Ref(s) => push(ent, Role::Ref, None, Some(s.value.clone())),
        ClauseKind::Kind(k) if k.text == "external" => {
            ent.external = true;
            ent.node_kind = Some(k.text.clone());
        }
        ClauseKind::Kind(k) if k.text == "test" && ent.kind == EntityKind::Node => {
            ent.test_node = true;
            ent.node_kind = Some(k.text.clone());
        }
        ClauseKind::Kind(k) if ent.kind == EntityKind::Node => ent.node_kind = Some(k.text.clone()),
        ClauseKind::Assumed(_) => ent.assumed = true,
        ClauseKind::Critical => ent.critical = true,
        ClauseKind::Attr { key, .. } if key.text == "infer" => ent.infer_requested = true,
        ClauseKind::Versioning(v) => {
            ent.compat = v.attrs.iter().find_map(|kv| match &kv.value.value {
                Value::Ident(i) if kv.key.text == "compat" => Some(i.clone()),
                _ => None,
            });
            ent.current = v.attrs.iter().find_map(|kv| match &kv.value.value {
                Value::Str(i) if kv.key.text == "current" => Some(i.clone()),
                _ => None,
            });
        }
        _ => {}
    }
}

/// Copy the grants a flow writes onto its subject node, tagged with the flow (language-v2 L10).
/// A flow's grant is its subject's grant for every capability rule; the flow keeps its own copy for
/// FLOW011. Run after the flow approvals, so a flow judged as absent grants nothing.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
impl Model {
    /// Merge each flow's grants into the item of its subject node (idempotent per call site: run once).
    pub fn merge_flow_grants(&mut self) {
        let mut moved: Vec<(String, Vec<Grant>)> = Vec::new();
        for e in self.entities.values() {
            if e.kind != EntityKind::Flow || e.grants.is_empty() {
                continue;
            }
            let Some((Some(subject), _)) = &e.ends else {
                continue;
            };
            let grants = e
                .grants
                .iter()
                .map(|g| Grant {
                    via_flow: Some(e.anchor.clone()),
                    ..g.clone()
                })
                .collect();
            moved.push((subject.clone(), grants));
        }
        for (node, grants) in moved {
            if let Some(n) = self.entities.get_mut(&node) {
                n.grants.extend(grants);
            }
        }
    }
}

/// Merge the grants of every `use NAME;` policy into the using node, transitively and cycle-safe.
// frob:ticket 01M5XNNJTK08K3CB98MCT14W34
fn apply_policies(idx: &Index<'_>, out: &mut Model) {
    let uses_of = |rec: &grimble_model::model::EntityRec<'_>| -> Vec<usize> {
        rec.entity
            .clauses
            .iter()
            .filter_map(|c| match &c.kind {
                ClauseKind::Use(n) => {
                    let path = grimble_model::ast::RefPath {
                        rooted: false,
                        segments: vec![n.text.clone()],
                        span: n.span,
                    };
                    idx.resolve(&rec.ctx, &path)
                        .map(|r| r.rec)
                        .filter(|i| idx.kind(*i) == EntityKind::Policy)
                }
                _ => None,
            })
            .collect()
    };
    for rec in idx.entities.iter().chain(idx.extensions.iter()) {
        if rec.entity.kind != EntityKind::Node {
            continue;
        }
        let node = format!("node/{}", rec.full);
        let mut seen = std::collections::BTreeSet::new();
        let mut stack = uses_of(rec);
        let mut merged = Vec::new();
        let mut merged_forbids = Vec::new();
        while let Some(i) = stack.pop() {
            if !seen.insert(i) {
                continue;
            }
            let prec = &idx.entities[i];
            let anchor = format!("policy/{}", prec.full);
            if let Some(pent) = out.entities.get(&anchor) {
                for g in pent.grants.iter().filter(|g| g.via_policy.is_none()) {
                    let mut g = g.clone();
                    g.via_policy = Some(prec.full.clone());
                    merged.push(g);
                }
                for f in pent.forbids.iter().filter(|f| f.via_policy.is_none()) {
                    let mut f = f.clone();
                    f.via_policy = Some(prec.full.clone());
                    merged_forbids.push(f);
                }
            }
            stack.extend(uses_of(prec));
        }
        tracing::debug!(%node, grants = merged.len(), policies = seen.len(), "policies applied");
        if let Some(ent) = out.entities.get_mut(&node) {
            ent.grants.extend(merged);
            ent.forbids.extend(merged_forbids);
        }
    }
}

/// Record each `declassify` boundary on the flow it acts on.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
fn apply_declassify(idx: &Index<'_>, out: &mut Model) {
    for rec in &idx.entities {
        let Header::Boundary {
            direction: grimble_model::ast::Direction::Declassify,
            flow,
            part,
            from,
            to,
            ..
        } = &rec.entity.header
        else {
            continue;
        };
        let Some(r) = idx.resolve(&rec.ctx, flow) else {
            continue;
        };
        let anchor = format!("flow/{}", idx.entities[r.rec].full);
        if let Some(f) = out.entities.get_mut(&anchor) {
            f.declassified.push((
                from.text.clone(),
                to.text.clone(),
                part.as_ref().map(|p| p.text.clone()),
            ));
        }
    }
}

// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
/// One synthetic claim per member of every `where` claim, named `C[X, Y]` (claim-compaction.md 4.3): the claim with its
/// `where` sentence replaced by `never X depends on Y` or `never X flows to Y` over the full names, and every other
/// clause copied, so the checks that read a claim see the twin a person would have written. Returns the file index, the
/// full name and the item.
fn member_entities(idx: &Index<'_>) -> Vec<(usize, String, grimble_model::ast::Entity)> {
    let mut out = Vec::new();
    for rec in idx.entities.iter().chain(idx.extensions.iter()) {
        for c in &rec.entity.clauses {
            let ClauseKind::What(w @ ClaimWhat::Where { depends, .. }) = &c.kind else {
                continue;
            };
            for (x, y) in grimble_model::member_pairs(idx, (rec.file, &rec.ctx), w, c.span) {
                let path = |full: &str| RefPath {
                    rooted: false,
                    segments: full.split('.').map(str::to_owned).collect(),
                    span: c.span,
                };
                let what = if *depends {
                    ClaimWhat::Depends(path(&x), path(&y))
                } else {
                    ClaimWhat::Noflow(path(&x), path(&y))
                };
                let mut member = rec.entity.clone();
                for k in &mut member.clauses {
                    if matches!(&k.kind, ClauseKind::What(ClaimWhat::Where { .. })) {
                        k.kind = ClauseKind::What(what.clone());
                    }
                }
                out.push((rec.file, format!("{}[{x}, {y}]", rec.full), member));
            }
        }
    }
    out.extend(family_entities(idx));
    out
}

// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
/// One synthetic claim per member of every one-variable family, named `C[X]`: the family sentence replaced by
/// `never X uses ATOM` or `never X depends on END` over full names, every other clause copied (comptime.md 11.5).
fn family_entities(idx: &Index<'_>) -> Vec<(usize, String, grimble_model::ast::Entity)> {
    use grimble_model::ast::FamilyEnd;
    let mut out = Vec::new();
    for rec in idx.entities.iter().chain(idx.extensions.iter()) {
        for c in &rec.entity.clauses {
            let ClauseKind::What(w @ ClaimWhat::Family { end, .. }) = &c.kind else {
                continue;
            };
            let path = |full: &str| RefPath {
                rooted: false,
                segments: full.split('.').map(str::to_owned).collect(),
                span: c.span,
            };
            let fixed = match end {
                FamilyEnd::Depends(r) => match idx.resolve(&rec.ctx, r) {
                    Some(h) => Some(idx.entities[h.rec].full.clone()),
                    None => continue,
                },
                FamilyEnd::Uses(_) => None,
            };
            for x in grimble_model::family_members(idx, (rec.file, &rec.ctx), w, c.span) {
                let what = match (end, &fixed) {
                    (FamilyEnd::Uses(atom), _) => ClaimWhat::Never {
                        subject: path(&x),
                        atom: atom.clone(),
                        args: Vec::new(),
                        slots: Vec::new(),
                        except_via: None,
                    },
                    (FamilyEnd::Depends(_), Some(y)) => ClaimWhat::Depends(path(&x), path(y)),
                    (FamilyEnd::Depends(_), None) => continue,
                };
                let mut member = rec.entity.clone();
                for k in &mut member.clauses {
                    if matches!(&k.kind, ClauseKind::What(ClaimWhat::Family { .. })) {
                        k.kind = ClauseKind::What(what.clone());
                    }
                }
                out.push((rec.file, format!("{}[{x}]", rec.full), member));
            }
        }
    }
    out
}

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
#[allow(clippy::too_many_lines)] // one entity constructor with every field
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
fn collect(root: &LoadedRoot, out: &mut Model) {
    let idx = Index::build(root);
    let node_anchor = |ctx: &[String], p: &grimble_model::ast::RefPath| -> Option<String> {
        let r = idx.resolve(ctx, p)?;
        (idx.kind(r.rec) == EntityKind::Node).then(|| format!("node/{}", idx.entities[r.rec].full))
    };
    // frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
    // A `where` claim is judged member by member: each member is an entity of its own, as its hand-written twin is.
    let synth = member_entities(&idx);
    let member_recs: Vec<grimble_model::model::EntityRec<'_>> = synth
        .iter()
        .map(|(file, full, entity)| grimble_model::model::EntityRec {
            file: *file,
            entity,
            ctx: Vec::new(),
            full: full.clone(),
        })
        .collect();
    for rec in idx
        .entities
        .iter()
        .chain(idx.extensions.iter())
        .chain(member_recs.iter())
    {
        let e = rec.entity;
        // frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
        // The parent of a `where` claim owes nothing itself: its clauses sit on its members.
        let where_parent = e.clauses.iter().any(|c| {
            matches!(
                &c.kind,
                ClauseKind::What(ClaimWhat::Where { .. } | ClaimWhat::Family { .. })
            )
        });
        let anchor = format!("{}/{}", e.kind.keyword(), rec.full);
        let file = idx.path(rec.file).to_owned();
        let ent = out
            .entities
            .entry(anchor.clone())
            .or_insert_with(|| Entity {
                anchor: anchor.clone(),
                kind: e.kind,
                file: file.clone(),
                span: e.span,
                clauses: Vec::new(),
                ends: None,
                external: false,
                test_node: false,
                trust: None,
                grants: Vec::new(),
                providers: Vec::new(),
                callbacks: Vec::new(),
                forbids: Vec::new(),
                cap_exceptions: Vec::new(),
                excuses: Vec::new(),
                assumed: false,
                infer_requested: false,
                contracts: Vec::new(),
                verb: None,
                compat: None,
                current: None,
                never: None,
                noflow: None,
                bound: None,
                dep: None,
                survives: None,
                node_kind: None,
                derived_critical: false,
                surface: Vec::new(),
                only: Vec::new(),
                config: Vec::new(),
                seam_text: SeamText::default(),
                only_slots: Vec::new(),
                critical: false,
                labels: Vec::new(),
                directions: Vec::new(),
                ships_with: Vec::new(),
                holds: Vec::new(),
                retention: (None, None),
                double: None,
                link: None,
                key: None,
                declassified: Vec::new(),
            });
        if let Header::Node { trust: Some(t) } = &e.header {
            ent.trust = Some(t.text.clone());
        }
        if let Header::Link { mechanism } = &e.header {
            ent.link
                .get_or_insert_with(LinkFacts::default)
                .mechanism
                .clone_from(&mechanism.text);
        }
        if let Header::Flow { verb, from, to } = &e.header {
            ent.verb = Some(*verb);
            ent.ends = Some((node_anchor(&rec.ctx, from), node_anchor(&rec.ctx, to)));
        }
        for c in e.clauses.iter().filter(|_| !where_parent) {
            add_clause(ent, &file, c);
            if let ClauseKind::What(grimble_model::ast::ClaimWhat::Never {
                subject,
                atom,
                args,
                except_via,
                ..
            }) = &c.kind
                && let Some(node) = node_anchor(&rec.ctx, subject)
            {
                tracing::debug!(entity = %ent.anchor, %node, atom = %atom.name, "never claim declared");
                ent.never = Some(NeverClaim {
                    node,
                    atom: canonical_atom(&atom.name),
                    written: atom.name.clone(),
                    args: args.iter().map(|a| a.value.clone()).collect(),
                    except_via: except_via
                        .as_ref()
                        .and_then(|s| s.parsed.as_ref().ok().cloned()),
                    carved: except_via.is_some(),
                });
            }
            // frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
            if let ClauseKind::What(w) = &c.kind {
                use grimble_model::ast::ClaimWhat;
                let anchor = |p: &grimble_model::ast::RefPath| node_anchor(&rec.ctx, p);
                match w {
                    ClaimWhat::Depends(a, b) => {
                        ent.dep = Some(DepClaim {
                            ends: (anchor(a), anchor(b)),
                            via: Vec::new(),
                            text: format!("never {} depends on {}", a.written(), b.written()),
                        });
                    }
                    ClaimWhat::DependsVia(a, b, via) => {
                        ent.dep = Some(DepClaim {
                            ends: (anchor(a), anchor(b)),
                            via: via.iter().map(anchor).collect(),
                            text: format!(
                                "{} depends on {} only via {}",
                                a.written(),
                                b.written(),
                                via.iter()
                                    .map(grimble_model::ast::RefPath::written)
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ),
                        });
                    }
                    ClaimWhat::Survives {
                        subject,
                        all_but,
                        units,
                    } => {
                        let written = subject.written();
                        let subjects = (0..=rec.ctx.len())
                            .rev()
                            .flat_map(|i| {
                                let pre = rec.ctx[..i].join(".");
                                let full = if pre.is_empty() {
                                    written.clone()
                                } else {
                                    format!("{pre}.{written}")
                                };
                                [format!("goal/{full}"), format!("scenario/{full}")]
                            })
                            .collect();
                        ent.survives = Some(SurvivesClaim {
                            subjects,
                            all_but: *all_but,
                            units: units.iter().map(|u| (u.written(), anchor(u))).collect(),
                            text: format!(
                                "{written} survives {}{}",
                                if *all_but { "all but " } else { "" },
                                units
                                    .iter()
                                    .map(grimble_model::ast::RefPath::written)
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ),
                        });
                    }
                    _ => {}
                }
                if matches!(
                    w,
                    ClaimWhat::Never { .. }
                        | ClaimWhat::Noflow(..)
                        | ClaimWhat::Depends(..)
                        | ClaimWhat::DependsVia(..)
                ) {
                    ent.derived_critical = true;
                    ent.critical = true;
                }
            }
            if let ClauseKind::What(grimble_model::ast::ClaimWhat::Noflow(a, b)) = &c.kind
                && let (Some(a), Some(b)) = (node_anchor(&rec.ctx, a), node_anchor(&rec.ctx, b))
            {
                ent.noflow = Some((a, b));
            }
            if let ClauseKind::What(grimble_model::ast::ClaimWhat::Bound {
                metric,
                target,
                limit,
            }) = &c.kind
                && grimble_model::keywords::COUNT_BOUND_METRICS.contains(&metric.text.as_str())
            {
                ent.bound = Some(CountBound {
                    metric: metric.text.clone(),
                    written: target.written(),
                    target: idx.resolve(&rec.ctx, target).map(|r| {
                        format!("{}/{}", idx.kind(r.rec).keyword(), idx.entities[r.rec].full)
                    }),
                    limit: grimble_model::claim::count_limit(limit),
                });
            }
            if let ClauseKind::Sends(l) | ClauseKind::Returns(l) = &c.kind {
                ent.labels.push(l.label.text.clone());
                ent.directions.push(Direction {
                    word: if matches!(&c.kind, ClauseKind::Sends(_)) {
                        "sends"
                    } else {
                        "returns"
                    },
                    label: l.label.text.clone(),
                    contract: l
                        .contract
                        .as_ref()
                        .map(grimble_model::ast::RefPath::written),
                    contract_anchor: l.contract.as_ref().and_then(|p| {
                        let r = idx.resolve(&rec.ctx, p)?;
                        (idx.kind(r.rec) == EntityKind::Contract)
                            .then(|| format!("contract/{}", idx.entities[r.rec].full))
                    }),
                });
            }
            read_double(ent, &idx, &rec.ctx, &c.kind);
            read_link(ent, &c.kind);
            if let ClauseKind::NodeKey(k) = &c.kind {
                ent.key = Some(k.value.clone());
            }
            if let ClauseKind::ShipsWith(names) = &c.kind {
                ent.ships_with.extend(
                    names
                        .iter()
                        .map(|p| (p.written(), node_anchor(&rec.ctx, p))),
                );
            }
            if let ClauseKind::Sends(l) | ClauseKind::Returns(l) = &c.kind
                && let Some(p) = &l.contract
                && let Some(r) = idx.resolve(&rec.ctx, p)
                && idx.kind(r.rec) == EntityKind::Contract
            {
                ent.contracts
                    .push(format!("contract/{}", idx.entities[r.rec].full));
            }
        }
    }
    apply_policies(&idx, out);
    apply_declassify(&idx, out);
    for top in &idx.top_exceptions {
        let x = &top.exc.exception;
        let Some(on) = &x.on else { continue };
        // frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
        // `accept ... on C[X, Y]` holds one member of a `where` claim.
        let anchor = if x.member.is_some() {
            grimble_model::accept_member_anchor(&idx, &top.ctx, x)
        } else {
            node_anchor(&top.ctx, on)
        };
        let Some(anchor) = anchor else {
            continue;
        };
        if let Some(ent) = out.entities.get_mut(&anchor) {
            ent.holds.extend(Hold::read(x));
            if let Some(exc) = CapException::read(x, idx.path(top.file), top.exc.span) {
                ent.cap_exceptions.push(exc);
            }
        }
    }
    out.explicit.extend(explicit_binds(root));
    collect_ceilings(root, out);
    collect_plan(root, &idx, out);
    // frob:ticket 01M8MA2XBXMHP0RQ4VVX5HAS9X
    // A node that owns code is never exempt as external (MDL008 reports the model; this keeps
    // the capability rules judging its code either way).
    for ent in out.entities.values_mut() {
        if ent.external && ent.owns_code() {
            ent.external = false;
        }
    }
}

/// One planning clause as a bindable [`Clause`]; `None` when its selector did not parse.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn bindable(c: &grimble_model::plan_index::PlanClause, file: &str) -> Option<Clause> {
    let Ok(sel) = &c.sel.parsed else {
        tracing::debug!(clause = %c.anchor, "planning selector did not parse; clause skipped");
        return None;
    };
    Some(Clause {
        anchor: c.anchor.clone(),
        role: if c.realization_kind.is_some() {
            Role::Realization
        } else {
            Role::VerifiedBy
        },
        file: file.to_owned(),
        span: c.span,
        selector: Some(sel.clone()),
        selector_text: Some(c.sel.text.trim().to_owned()),
        symref: None,
        realization_kind: c.realization_kind.clone(),
    })
}

/// Read the planning graph of `root` into `out`, turning each clause into a bindable [`Clause`].
///
/// A waypoint's own `verified_by` clauses are bound under its impl: their anchors
/// (`impl/.../wp[K]/verified_by[n]`) keep them apart from the impl's own clauses.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn collect_plan(root: &LoadedRoot, idx: &Index<'_>, out: &mut Model) {
    let plan = PlanModel::build(idx);
    for node in plan.nodes {
        let file = root.files[node.file].parsed.path.clone();
        let clauses = node
            .clauses
            .iter()
            .chain(node.waypoints.iter().flat_map(|w| w.clauses.iter()))
            // frob:ticket 01MA5B1N5CF8BEX7Y01W22CQZ0
            .chain(node.ambient_clauses.iter())
            .filter_map(|c| bindable(c, &file))
            .collect();
        out.plan.push(PlanEntity {
            node,
            file,
            clauses,
        });
    }
    out.plan_edges.extend(plan.edges);
}

/// Load every model of `files` and collect its items and binding clauses.
pub fn load(files: &ModelFiles) -> Model {
    let mut out = Model::default();
    for root in load_roots(files) {
        collect(&root, &mut out);
    }
    tracing::info!(
        entities = out.entities.len(),
        explicit = out.explicit.len(),
        "model loaded for binding"
    );
    out
}
