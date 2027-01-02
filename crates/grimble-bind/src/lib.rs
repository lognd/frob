//! The binding relation B and the SYS binding rules (design: `binding.md`, ticket G11).
//!
//! B is `(item, role, identity, status, source, provenance)`, built from four ranked sources:
//!
//! | Rank | Source | Module |
//! |---|---|---|
//! | 1 | `grimble:binds` directives, in code and inside `.grmb` items | [`directives`], [`relation`] |
//! | 2 | model selector clauses (`owns`, `producer`, `consumer`, `shape`, `evidence`, `ref`) | [`relation`] |
//! | 3 | pack inference | a stub: packs do not load yet (G04); an `attr infer` request is `inference-unavailable` |
//! | 4 | nothing: the hidden remainder, as rows with status `unknown` | [`relation`] |
//!
//! [`owner`] merges the ranks into the owner function of binding.md 2.6 and [`eval`] evaluates
//! `SYS001`-`SYS005`, `SYS010`-`SYS013`, `CAP001`, `CAP002` and `CAP004` ([`rules`], [`caps`]). [`bind`] runs the whole pipeline.
//!
//! # Known limits, each a decision-log proposal
//!
//! - A directive's row is Must even when its target unit sits behind a May edge
//!   (`rank1/through-phase` of binding.md 10 is not implemented).
//! - Oversized files never reach this crate (the check core drops them), so they are not an
//!   unseen remainder; unreadable files are.
//! - `SYS005` does not consult effects (no `effects` query exists) and `SYS010`/`SYS011`
//!   recognise tests by path and qualified name (no `test_items` query exists).
//! - `SYS001`, `SYS002` roll up per directory and per file.
//! - `SYS012` is not here: it moved to the capability-matrix ticket (G14) by owner decision.
//! - The `grimble:node`, `grimble:channel` and `grimble:boundary` sugar spellings are not
//!   registered; only `grimble:binds` is.

// frob:ticket 01M3Z71450ZE377RBK3EG1XSWC
// frob:ticket 01M404FZ1G52F6QMYYGS3AFCP4
// frob:ticket 01M41H9Y7TTWDN6DAQ5C06R6B7
// frob:ticket 01M4FGXX1F6W7Z1K22NFSW5067

pub mod ack;
pub mod anchors;
pub mod assertions;
pub mod behaviour;
pub mod budget;
pub mod caps;
pub mod claim_approval;
pub mod code;
pub mod dep_claims;
pub mod directives;
pub mod double_outage;
pub mod drift;
pub mod edges;
pub mod error_facts;
pub mod evidence;
pub mod flow_approval;
pub mod flow_double;
pub mod flow_grants;
pub mod flow_sig;
pub mod flow_view;
pub mod frob_owned;
pub mod grant_ack;
pub mod grants;
pub mod infra;
pub mod infra_sql;
pub(crate) mod judge; // slice-6 seam: unwired, see its module doc
pub mod link_approval;
pub mod live;
pub mod model;
pub mod noflow;
pub mod outage;
pub mod outcome;
pub mod owner;
pub mod plan;
mod proof_facts;
pub mod relation;
pub mod rest;
pub mod runner;
pub mod shrink;
mod sig_index;
mod tier;
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
pub mod sql;
pub mod tickets;

pub mod crossing;
pub mod eval;
pub mod flow_ends;
pub mod host;
pub mod rules;
pub mod seam;
pub mod seam_pin;
pub mod skew;
pub mod types;
pub mod vmodel_status;
pub mod wire;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_walk::{FileEntry, Selector};
use grimble_model::ModelFiles;
use serde_json::Value;

/// Run `f` and log its wall time as a `bind stage` event (`FROB_LOG=grimble_bind=info`).
///
/// The per-stage report of a slow `grimble check`: it names the stage and its milliseconds and
/// never changes what `f` returns.
// frob:ticket 01MA2E24R5Y2B8N67XWZQT8J62
pub(crate) fn timed<T>(stage: &'static str, f: impl FnOnce() -> T) -> T {
    let started = std::time::Instant::now();
    let out = f();
    tracing::info!(
        stage,
        ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        "bind stage"
    );
    out
}

pub use noflow::NoflowItem;
pub use types::{BindFinding, Reason, Role, Row, Source, Status};

/// The product name: the lock is `grimble.lock`.
pub const PRODUCT: &str = "grimble";

/// What binding reads.
pub struct BindInput<'a> {
    /// Repository root.
    pub root: &'a Path,
    /// The walked files.
    pub entries: &'a [FileEntry],
    /// The `.grmb` files.
    pub model: &'a ModelFiles,
    /// `[grimble] modeled`: selectors whose public units must have an owner (SYS005).
    pub modeled: &'a [String],
    /// `[grimble] strict`.
    pub strict: bool,
    /// `[grimble] rename_min_tokens`: smaller Bodies are never paired as a rename.
    pub rename_min_tokens: usize,
    /// The ledger directory (`[tickets] dir` of `frob.toml`), a frob-owned path: never SYS001's subject.
    pub ledger_dir: &'a str,
}

/// B, its findings and the subject counts.
#[derive(Debug, Default)]
pub struct Binding {
    /// Rows of B.
    pub rows: Vec<Row>,
    /// Findings of the SYS rules.
    pub findings: Vec<BindFinding>,
    /// Subjects examined per rule; empty when the model has no item.
    pub subjects: BTreeMap<&'static str, usize>,
    /// Ownership per identity.
    pub owners: owner::Owners,
    /// The relation C (code-to-code `binds`).
    pub edges: Vec<relation::CEdge>,
    /// Every symbol of the walk with its facet digests (what an ack records).
    pub live: live::Live,
    /// For each flow anchor, the contract it names (`contract` clause) and that contract's compat.
    pub flow_contracts: BTreeMap<String, model::FlowContract>,
    /// Rules whose whole scope is `NotApplicable` on this model, with the reason (never a finding).
    pub not_applicable: BTreeMap<&'static str, &'static str>,
    /// The grant approval state (`grimble approve grants` writes the ledger from it).
    pub grants: grant_ack::GrantState,
    /// Every selector and ref clause result, for `grimble status --view vmodel`.
    pub clauses: Vec<relation::ClauseResult>,
    /// Design status, planning edges and PLAN obligations of the planning items.
    pub plan: plan::PlanReport,
    /// Where each node's `owns` clauses sit, for `grimble shrink` owns proposals.
    pub owns_sites: Vec<shrink::OwnsSite>,
    /// The capability matrix cells: grant cells plus CAP001 undeclared and unknown ones.
    pub cells: Vec<caps::GrantCell>,
    /// Capability matrix cell counts per node anchor, keyed by cell spelling (includes `denied`).
    pub matrix: BTreeMap<String, BTreeMap<&'static str, usize>>,
    /// CLAIM004 certificates of unrefuted `never` claims, by node; read through
    /// [`Binding::never_certificate_reasons`].
    never_certs: Vec<(String, grimble_model::proof::Certificate)>,
    /// The automatic `static` item of each `noflow` claim, by claim anchor (evidence-strength.md 4).
    pub noflow_items: BTreeMap<String, noflow::NoflowItem>,
    /// The dependency claims proven on premise `E1`: they hold on the declared graph, no edge the
    /// model cannot place could break them, and no FLOW010 leak is open (flows-v2.md 5.3). They owe
    /// no class C evidence. The model checker's own verdict (CLAIM001, CLAIM003 on a degraded model)
    /// is not seen here: a reader joins it from the check's findings.
    // frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
    pub proven_claims: std::collections::BTreeSet<String>,
    /// The measured view of each flow with two distinct ends, by flow anchor (`grimble explain flow`).
    // frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
    pub flow_views: BTreeMap<String, flow_view::FlowView>,
    /// Every scenario against every unit it crosses into, for `explain outage`; empty unless the model
    /// has a `survives` claim or a `critical;` goal (language-v2 L12).
    pub outage: Vec<outage::OutageRow>,
    /// Every owed label that rests at a keeping node, for `explain rest` (language-v2 L15).
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    pub rest: Vec<rest::RestRow>,
    /// The flow subjects whose edit needs a `flow` approval and has none (`grimble approve flows`).
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    pub flows: Vec<flow_approval::Pending>,
    /// The live seam of each flow with two distinct ends, by flow anchor: what `grimble ack flow/NAME` pins.
    // frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
    pub seam_now: BTreeMap<String, seam_pin::SeamNow>,
}

impl Binding {
    /// The unresolved premises of the CLAIM004 certificate on `node`, as `(P-label, reason)`, one
    /// entry per reason (a premise with several reasons repeats its label, in reason order).
    /// For the corpus harness only; it changes no verdict.
    // frob:ticket 01M9YZXE032QP5Q57MCE3A5Y0N
    // frob:ticket 01M9Z2KWK2VX1S5T1RR8WHXWGG
    #[doc(hidden)]
    pub fn never_certificate_reasons(&self, node: &str) -> Option<Vec<(String, &'static str)>> {
        let (_, c) = self.never_certs.iter().find(|(n, _)| n == node)?;
        Some(
            c.premises()
                .iter()
                .flat_map(|(id, p)| p.reasons().iter().map(move |r| (id.label(), r.kind)))
                .collect(),
        )
    }
}

/// Declare the rules whose subject fact is absent, before any rule runs.
///
/// Each predicate sits next to its rule (`eval::sysNNN_inapplicable`,
/// `drift::sys008_inapplicable`) and reads model, code or lock facts, never an evaluation result:
/// a rule that is applicable and then examines zero subjects stays a framework bug. An unreadable
/// lock leaves SYS008 applicable (the fact is unknown, not absent).
// frob:ticket 01MA5J9YD69T2CDTKJSSJJWGXQ
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
// frob:ticket 01MB75HPDAJYRGMSYN0V5Q24X3
fn inapplicable_verdicts(
    root: &std::path::Path,
    model: &model::Model,
    rel: &relation::Relation,
    graph: &gob_symbols::SymbolGraph,
    lock: &Result<gob_lock::LockFile, gob_lock::LockError>,
) -> BTreeMap<&'static str, &'static str> {
    let verdicts = [
        ("SYS001", eval::sys001_inapplicable(model)),
        ("SYS002", eval::sys002_inapplicable(rel)),
        ("SYS003", eval::sys003_inapplicable(model, rel)),
        ("SYS004", eval::sys004_inapplicable(model)),
        (
            "SYS008",
            lock.as_ref().ok().and_then(drift::sys008_inapplicable),
        ),
        ("SYS010", eval::sys010_inapplicable(model)),
        ("SYS011", eval::sys011_inapplicable(model)),
        ("SYS012", caps::sys012_inapplicable(model)),
        ("SYS013", edges::sys013_inapplicable(model, graph)),
        ("SYS014", seam::sys014_inapplicable(model, graph)),
        (
            "FLOW008",
            seam::seam_inapplicable(model).filter(|_| {
                !budget::has_claims(model)
                    && !outage::has_claims(model)
                    && wire::flow016_inapplicable(model).is_some()
            }),
        ),
        ("FLOW012", outage::flow012_inapplicable(model)),
        ("FLOW009", seam::seam_inapplicable(model)),
        ("FLOW013", rest::flow013_inapplicable(model)),
        ("FLOW014", wire::flow014_inapplicable(model)),
        ("FLOW015", skew::flow015_inapplicable(model)),
        ("FLOW016", wire::flow016_inapplicable(model)),
        ("FLOW017", flow_double::flow017_inapplicable(model)),
        ("VMOD023", link_approval::vmod023_inapplicable(model)),
        (
            "FLOW021",
            seam_pin::flow021_inapplicable(model, lock.as_ref().ok()),
        ),
        ("GUAR005", infra::guar005_inapplicable(model)),
        ("FLOW010", flow_sig::flow010_inapplicable(model)),
        ("FLOW011", flow_grants::flow011_inapplicable(model)),
        ("FLOW019", flow_grants::flow019_inapplicable(model)),
        ("FLOW020", flow_grants::flow020_inapplicable(model)),
        ("FLOW018", flow_ends::flow018_inapplicable(model)),
        ("FLOW006", crossing::flow006_inapplicable(model)),
        ("FLOW007", crossing::flow007_inapplicable(model)),
        ("CAP001", caps::caps_inapplicable(model)),
        ("CAP002", caps::caps_inapplicable(model)),
        ("CAP004", caps::cap004_inapplicable(model)),
        ("CAP006", caps::cap006_inapplicable(model)),
        ("CLAIM003", dep_claims::claim003_inapplicable(model)),
        ("CLAIM004", caps::claim004_inapplicable(model)),
        ("CLAIM005", caps::taint::claim005_inapplicable(model)),
        ("CLAIM006", caps::claim006_inapplicable(model)),
        ("CAP007", caps::cap007_inapplicable(model)),
        ("CAP009", caps::cap009_inapplicable(model)),
        ("VMOD026", runner::vmod026_inapplicable(root)),
    ];
    let mut out = BTreeMap::new();
    for (rule, why) in verdicts {
        if let Some(why) = why {
            tracing::info!(rule, why, "rule is not applicable on this model");
            out.insert(rule, why);
        }
    }
    out
}

impl Binding {
    /// The rows as the sibling document's `bindings` array.
    pub fn bindings_json(&self) -> Vec<Value> {
        self.rows.iter().map(Row::to_json).collect()
    }
}

fn expand_files(
    rel: &relation::Relation,
    modeled: &[Selector],
    code: &code::Code,
) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = rel
        .dir_owns
        .keys()
        .map(|s| eval::path_of(s).to_owned())
        .collect();
    for s in modeled {
        out.extend(
            gob_walk::select_files(s, &code.walk)
                .into_iter()
                .map(|m| m.path),
        );
    }
    out
}

/// Whether `HEAD` of the repository at `root` contains the grant ledger (false with no repository or commit).
fn ledger_in_head(root: &Path) -> bool {
    gob_git::Repo::discover(root)
        .and_then(|r| r.read_blob_at("HEAD", grant_ack::LEDGER_FILE))
        .is_ok_and(|b| b.is_some())
}

/// The grant approvals ledger and attesters of `root`; `None` when there is no ledger or it is unreadable (logged).
// frob:ticket 01M8MRTD3NZ9QTVDC2GESFQA1G
fn read_grant_ledger(root: &Path) -> Option<grant_ack::Ledger> {
    let ledger = |removed: bool, problem: Option<String>| grant_ack::Ledger {
        approvals: Vec::new(),
        attesters: grant_ack::attesters(root),
        reviewer_agents: grant_ack::reviewer_agents(root),
        require_verdict: gob_review::review_at_base(root).require_verdict,
        root: root.to_path_buf(),
        approval: gob_review::approval_at_base(root),
        removed,
        problem,
    };
    match grant_ack::load(root) {
        Ok(Some(approvals)) => Some(grant_ack::Ledger {
            approvals,
            ..ledger(false, None)
        }),
        Ok(None) if ledger_in_head(root) => {
            tracing::debug!("grant ledger was deleted after it existed; CAP005 reports it");
            Some(ledger(true, None))
        }
        Ok(None) => match grant_ack::require_ledger(root) {
            Ok(true) => {
                tracing::debug!("grant ledger is required but absent; CAP005 reports it");
                Some(ledger(
                    false,
                    Some(format!(
                        "`{}` is absent but `[grimble] require_ledger = true`; restore it or approve every grant with `grimble approve grants --reason \"...\"`",
                        grant_ack::LEDGER_FILE
                    )),
                ))
            }
            Ok(false) => None,
            Err(why) => {
                tracing::error!(%why, "grimble.toml is unusable; CAP005 cannot tell whether a ledger is required");
                Some(ledger(
                    false,
                    Some(format!(
                        "{why}, so it is unknown whether `{}` is required; fix it or restore the ledger",
                        grant_ack::LEDGER_FILE
                    )),
                ))
            }
        },
        Err(err) => {
            tracing::error!(%err, "grant ledger is unreadable; CAP005 reports it");
            Some(ledger(
                false,
                Some(format!(
                    "`{}` cannot be used, so no grant is approved: {err}",
                    grant_ack::LEDGER_FILE
                )),
            ))
        }
    }
}

/// Who may approve a flow, read the way the grant ledger reads it (attesters, base-ref reviewers).
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
fn flow_judge(root: &Path) -> flow_approval::Judge {
    flow_approval::Judge {
        attesters: grant_ack::attesters(root),
        reviewers: grant_ack::reviewer_agents(root),
        require_verdict: gob_review::review_at_base(root).require_verdict,
        root: root.to_path_buf(),
    }
}

/// Say, in the log, that `may` grants exist but no ledger gates them (CAP005 stays quiet by design).
// frob:ticket 01M9N1MMYQ9B2SH1BY760HR8Z0
fn note_ungated_grants(grants: &grant_ack::GrantState, no_ledger: bool) {
    if no_ledger && !grants.pending.is_empty() {
        tracing::warn!(
            grants = grants.pending.len(),
            "`may` grants have no approval ledger, so CAP005 is off; preview them with `grimble approve grants --dry-run --reason \"...\"` and have an attester run it without --dry-run"
        );
    }
}

/// The grant state of the snapshot against `ledger` (an empty ledger when none exists).
fn grants_state(
    root: &Path,
    model: &model::Model,
    code: &code::Code,
    ledger: Option<grant_ack::Ledger>,
) -> grant_ack::GrantState {
    let ledger = ledger.unwrap_or_else(|| grant_ack::Ledger {
        approvals: Vec::new(),
        attesters: grant_ack::attesters(root),
        reviewer_agents: grant_ack::reviewer_agents(root),
        require_verdict: gob_review::review_at_base(root).require_verdict,
        root: root.to_path_buf(),
        approval: gob_review::approval_at_base(root),
        removed: false,
        problem: None,
    });
    grant_ack::state(model, &code.walk, &ledger)
}

// frob:doc docs/design/grimble/binding.md#12-the-relation-b
// frob:ticket 01M99N5NVV4SH15E2BJT6YKWE3
// frob:ticket 01M9N1MMYQ9B2SH1BY760HR8Z0
/// Build B and evaluate the SYS rules for one snapshot.
///
/// Returns an empty [`Binding`] when the model declares no item: with nothing to bind there
/// is no subject, and every file reading as unowned would be noise.
// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA2E24R5Y2B8N67XWZQT8J62
pub fn bind(input: &BindInput<'_>) -> Binding {
    bind_with_error_facts(input, &BTreeMap::new())
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// The `modeled` selector tokens that parse; one that does not is warned about and ignored.
fn parse_modeled(tokens: &[String]) -> Vec<Selector> {
    tokens
        .iter()
        .filter_map(|t| match Selector::parse(t) {
            Ok(s) => Some(s),
            Err(err) => {
                tracing::warn!(selector = %t, ?err, "modeled selector does not parse; ignored");
                None
            }
        })
        .collect()
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// Flag each `owns` row whose unit the owner pass gave to a different item.
fn mark_overridden(rel: &mut relation::Relation, owners: &owner::Owners) {
    for r in &mut rel.rows {
        if r.role == Role::Owns
            && let Some(uo) = r.identity.as_ref().and_then(|i| owners.units.get(i))
            && let gob_walk::Owner::Must(n) = &uo.merged.owner
        {
            r.overridden = n.as_str() != r.entity;
        }
    }
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// Put each planning item's evidence items into the `plan` payload of its plan fields.
fn attach_plan_evidence(
    plan: &mut plan::PlanReport,
    model: &model::Model,
    rel: &relation::Relation,
    reach: evidence::Reach<'_>,
) {
    for (anchor, items) in timed("plan-evidence", || plan::evidence_items(model, rel, reach)) {
        if let Some(fields) = plan.fields.get_mut(&anchor) {
            // The entity's open `plan` payload carries it; the entity itself is closed.
            let slot = fields
                .entry("plan".to_owned())
                .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
            if slot.is_null() {
                *slot = serde_json::Value::Object(serde_json::Map::new());
            }
            if let Some(plan_obj) = slot.as_object_mut() {
                plan_obj.insert("evidence".into(), serde_json::Value::Array(items));
            }
        }
    }
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// SYS007 and SYS008 over the lock; an unreadable lock leaves SYS007 Unresolved instead.
fn evaluate_drift(
    lock: Result<gob_lock::LockFile, gob_lock::LockError>,
    code: &code::Code,
    live: &live::Live,
    rows: &[Row],
    rename_min_tokens: usize,
    out: &mut eval::Output,
) {
    match lock {
        Ok(lock) => drift::evaluate(
            &drift::DriftCx {
                code,
                live,
                rows,
                lock: &lock,
                rename_min_tokens,
            },
            out,
        ),
        Err(err) => {
            tracing::error!(%err, "grimble.lock is unreadable; SYS007 and SYS008 cannot run");
            out.unresolved(
                "SYS007",
                Reason::LockUnreadable,
                &format!("grimble.lock cannot be read: {err}"),
                drift::LOCK_ANCHOR,
                Some((drift::LOCK_ANCHOR, (0, 0))),
            );
        }
    }
}

/// [`bind`] with the error facts of the waypoints, keyed by waypoint anchor (`impl/.../wp[NAME]`).
///
/// `bind` reads the facts of Rust waypoints from the code itself (`error_facts`); a caller that has
/// more (a test, a code-level analysis) passes them here and they win over the code's.
#[expect(
    clippy::too_many_lines,
    reason = "one linear pipeline: model, relation, owners, rules, drift, grants"
)]
// frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
pub fn bind_with_error_facts(
    input: &BindInput<'_>,
    error_facts: &BTreeMap<String, gob_ir::error_flow::ErrorFacts>,
) -> Binding {
    let mut model = model::load(input.model);
    // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
    // A ticket-bounded accept is judged against the ledger; without a readable one it fails closed.
    if model.has_ticket_exits() {
        model.stamp_tickets(&tickets::Tickets::read(
            input.root,
            input.ledger_dir,
            &model.ticket_ids(),
        ));
    }
    let lock_path = input.root.join(gob_lock::file_name(PRODUCT));
    let lock = gob_lock::LockFile::load(&lock_path);
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    let flows = timed("flow approvals", || {
        flow_approval::gate(
            input.root,
            input.model,
            &mut model,
            lock.as_ref().ok(),
            &flow_judge(input.root),
        )
    });
    model.merge_flow_grants();
    if model.entities.is_empty() && model.plan.is_empty() {
        tracing::info!("no model items; binding skipped");
        let not_applicable = inapplicable_verdicts(
            input.root,
            &model,
            &relation::Relation::default(),
            &gob_symbols::SymbolGraph::default(),
            &lock,
        );
        return Binding {
            not_applicable,
            ..Binding::default()
        };
    }
    let code = timed("code", || code::Code::build(input.root, input.entries))
        .with_runners(runner::load(input.root))
        .with_shared(runner::load_shared(input.root));
    let directives = timed("directives", || directives::scan(&code));
    let mut rel = timed("relation", || relation::build(&model, &code, &directives));
    let modeled = parse_modeled(input.modeled);
    let expand = expand_files(&rel, &modeled, &code);
    let owners = timed("owners", || {
        owner::build(&model.owner_inputs(), &code, &rel, &expand)
    });
    mark_overridden(&mut rel, &owners);
    let graph_built = edges::needs_graph(&model)
        || noflow::has_claims(&model)
        || budget::has_claims(&model)
        || outage::has_claims(&model)
        || evidence::needs_reach(&model)
        || input.model.component_reach
        || caps::caps_inapplicable(&model).is_none()
        || link_approval::vmod023_inapplicable(&model).is_none();
    let graph = if graph_built {
        timed("graph", || edges::build_graph(input.root, &code))
    } else {
        gob_symbols::SymbolGraph::default()
    };
    let grant_ledger = read_grant_ledger(input.root);
    let cx = eval::Cx {
        model: &model,
        code: &code,
        rel: &rel,
        owners: &owners,
        modeled: &modeled,
        strict: input.strict,
        graph: &graph,
        ledger_dir: input.ledger_dir,
        profile: input.model.profile.as_deref(),
        packs: &input.model.packs,
        pack_severity: &input.model.pack_severity,
        grant_ledger: grant_ledger.as_ref(),
        unknowns: input.model.unknowns,
        crossing: std::sync::OnceLock::new(),
    };
    let not_applicable = inapplicable_verdicts(input.root, &model, &rel, &graph, &lock);
    let mut out = timed("evaluate", || eval::evaluate(&cx));
    // frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F
    claim_approval::judge_removed(input.model, &model, &flows, &mut out);
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    let outage_rows = if outage::has_claims(&model) {
        timed("outage", || {
            // the facts the code proves, then the caller's (a test or a code-level analysis) over them
            let mut facts = error_facts::of_waypoints(input.root, input.entries, &code, &model);
            facts.extend(error_facts.iter().map(|(k, v)| (k.clone(), v.clone())));
            outage::evaluate(&cx, cx.crossing_table(), &facts, &mut out)
        })
    } else {
        Vec::new()
    };
    directives::report_unscanned(&code, &mut out);
    let live = timed("live", || live::Live::build(&code));
    let flow_contracts = model.flow_contracts();
    let lock_err = lock.as_ref().err().map(ToString::to_string);
    skew::evaluate(
        &cx,
        lock.as_ref().map_err(|_| lock_err.as_deref().unwrap_or("")),
        &mut out,
    );
    // frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
    // frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
    let seam_now = timed("seam-pin", || seam_pin::now(&cx));
    seam_pin::evaluate(
        &cx,
        lock.as_ref().map_err(|_| lock_err.as_deref().unwrap_or("")),
        &seam_now,
        &mut out,
    );
    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    link_approval::evaluate(
        &model,
        &link_approval::rows(lock.as_ref().ok()),
        &flow_judge(input.root),
        &graph,
        &mut out,
    );
    // frob:ticket 01MB7AE8EMH8QYGFBM347AVS0A
    runner::evaluate(input.root, &mut out);
    evaluate_drift(
        lock,
        &code,
        &live,
        &rel.rows,
        input.rename_min_tokens,
        &mut out,
    );
    for rule in not_applicable.keys() {
        out.subjects.remove(rule);
    }
    let mut plan = timed("plan", || plan::report(&model, &rel));
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    let reach = evidence::Reach {
        code: &code,
        graph: &graph,
        writes: graph_built.then_some(&out.writes),
        component: input.model.component_reach,
        composition: !input.model.composition_off,
    };
    attach_plan_evidence(&mut plan, &model, &rel, reach);
    let lifted = timed("plan-lift", || {
        plan::findings_with_evidence(&model, &rel, &owners, error_facts, Some(reach))
    });
    // frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
    let erase = plan::erase_facts(&model, &rel, reach, &out.deletes);
    // frob:ticket 01MADSSWAK9EBJA8ZYMTM60JEG
    let outage_hits = double_outage::evaluate(&model, &rel, reach);
    for hit in outage_hits {
        hit.fire(&mut out);
    }
    out.findings.extend(lifted.findings);
    for (rule, n) in lifted.subjects {
        out.count(rule, n);
    }
    if !not_applicable.contains_key("FLOW013") {
        timed("rest", || rest::evaluate(&model, &erase, &mut out));
    }
    let no_ledger = grant_ledger.is_none();
    let grants = timed("grants", || {
        grants_state(input.root, &model, &code, grant_ledger)
    });
    note_ungated_grants(&grants, no_ledger);
    Binding {
        plan,
        owns_sites: shrink::owns_sites(&model),
        cells: out.cells,
        never_certs: out.never_certs,
        noflow_items: out.noflow_items,
        proven_claims: flow_view::proven(&out.findings, out.proven_claims),
        flow_views: out.flow_views,
        outage: outage_rows,
        rest: rest::closure(&model, &erase),
        matrix: out.matrix,
        rows: rel.rows,
        findings: out.findings,
        subjects: out.subjects,
        not_applicable,
        owners,
        edges: rel.edges,
        clauses: rel.clauses,
        live,
        flow_contracts,
        grants,
        flows,
        seam_now,
    }
}

#[cfg(test)]
mod spec_citations {
    //! Code comments cite grmb-spec sections, never the retired planning document.

    use std::fs;
    use std::path::{Path, PathBuf};

    /// Every `.rs` file under `dir`, recursively.
    fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).expect("read_dir").flatten() {
            let path = entry.path();
            if path.is_dir() {
                rust_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    // frob:ticket 01M6C5NQDM26VYBAWDN1AMTK0M
    #[test]
    fn no_source_cites_the_retired_planning_document() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let needle = ["grmb", "planning"].join("-");
        let mut files = Vec::new();
        rust_files(&src, &mut files);
        let offenders: Vec<_> = files
            .iter()
            .filter(|f| {
                let text = fs::read_to_string(f).expect("read");
                // The needle is built at run time, so this file never matches itself.
                text.contains(&needle)
            })
            .collect();
        assert!(offenders.is_empty(), "retired citation in {offenders:?}");
    }
}
