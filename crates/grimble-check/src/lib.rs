//! `grimble check`: grimble's driver over the shared [`gob_check`] pipeline and the
//! `gob.sibling/1` document it prints (design: `docs/design/shared/sibling-contract.md` and `docs/design/shared/rules.md section 4`,
//! decisions D28 and D67).
//!
//! This crate supplies what is grimble-specific as the [`Grimble`] product:
//!
//! - inputs: the `.grmb` model files found by the walk ([`GrimbleInputs`]) and the items,
//!   exceptions and file status derived from them ([`ModelView`]);
//! - rules: the MDL family through one repo group, SYS001-005 and SYS009-011 through another
//!   (`grimble-bind`, which also fills the document's `bindings`); CAP, CYCLE/LARGE/DEAD, PACK, GPOL, NEAT,
//!   CI and DK register their own groups as their tickets land;
//! - exceptions: `accept`, `defer` and `hotfix` clauses in the model, applied through
//!   `gob-rules` (an `accept` never parks an Unresolved finding, EXC016);
//! - config: `[compute]` and `[packs]` in `grimble.toml` ([`config`]); `[check]` and `[perf]` come
//!   from `gob-check`;
//! - the document: [`sibling_document`].
//!
//! # What the document leaves empty for now
//!
//! | Field | Why | Filled by |
//! |---|---|---|
//! | item `body_digest`, `doc_digest` | the U facet digests are not yet joined to model items | G11 |
//! | finding `anchor`, `entity`, `remedy` | `check_model` returns findings without them | a `grimble-model` change |
//! | `fidelity[].not_applicable_rules` | lists only the SYS rules the model gives nothing to (the `grmb` row); no CAP rule exists | the CAP rules |
//! | `packs` | packs are accepted in `grimble.toml` but not loaded (packs-and-plugins.md 3) | G14 |
//!
//! # Boundaries
//!
//! No frob crate is a dependency, direct or transitive (a test enforces it with the manifests),
//! so the grimble binary never links frob (boundaries.md).

// frob:ticket 01M41H9Y7TTWDN6DAQ5C06R6B7
// frob:ticket 01M4FGXVQTN5NJ0JBGWAMVHK82

// A rule crate that is a dependency but not in `product_rules!` is an unused dependency (D107).
#![cfg_attr(not(test), deny(unused_crate_dependencies))]

use gob_diagnostics as _; // unused today; removal tracked in ~MKG678C

pub mod bind_cache;
pub mod callee_effects;
mod clone_alone_base;
pub mod coh001;
pub mod coh002;
pub mod coh003;
pub mod coh004;
pub mod coh_pass;
pub mod config;
mod envy_facts;
pub mod example_model;
pub mod fidelity;
mod hist_facts;
mod host;
pub mod layers;
pub mod log;
pub mod mermaid;
pub mod model_view;
pub mod neat037;
pub mod pack_pass;
pub mod packs;
mod plan_header;
mod product;
pub mod product_rules;
pub mod project_rules;
pub mod race;
pub mod report_cache;
pub mod rules;
pub mod sibling;
mod sources;
mod stab_facts;
pub mod summary;
pub mod testq_pass;
mod union_find;
pub mod unit_role;
pub mod weaken;
pub mod websec_pack;
pub mod websec_run;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};
use std::time::Instant;

pub use gob_check::{CheckError, CheckReport, FailOn};
pub use host::GrimbleHost;
pub use model_view::ModelView;
pub use product::{Grimble, GrimbleInputs, GrimbleShared, MODEL_EXTENSION, never_baselined};
pub use sibling::{SCHEMA_VERSION, exceptions_json, graph_document, sibling_document};
pub use summary::{SUMMARY_BUDGET, summary_document, summary_with_matrix};

use config::{ComputeTable, GrimbleTable, PRODUCT, PacksTable};
use gob_walk::FileEntry;
use grimble_model::ModelFiles;

/// The reserved words of the grimble language (`KEYWORDS`), for the docs generator.
pub const RESERVED_WORDS: &[&str] = grimble_model::keywords::KEYWORDS;

/// The word tables of the grimble language, for the vocabulary registry in the docs generator.
pub use grimble_model::keywords;

/// What a `grimble check` run was asked to do.
#[derive(Debug, Clone, Default)]
pub struct CheckOptions {
    /// Rule families or rule ids to keep; empty keeps everything.
    pub only: Vec<String>,
    /// Overrides `[check] fail_on` of `grimble.toml` when deciding the exit code.
    pub fail_on: Option<FailOn>,
    /// `--base`: echoed in the document; VET001 and VET003 diff the lockfile against it.
    pub base: Option<String>,
    /// `--ticket-scope`: echoed in the document; no per-file rule exists yet to narrow.
    pub ticket_scope: Option<Vec<String>>,
    /// Write no telemetry line and no precision history: for read-only views such as `graph`.
    pub skip_telemetry: bool,
}

/// Everything one run produced, enough to build the document and the verbs' views.
pub struct GrimbleRun {
    /// Repository root.
    pub root: PathBuf,
    /// The pipeline report.
    pub report: CheckReport,
    /// Items, exceptions and file status of the model.
    pub view: Arc<ModelView>,
    /// Finding key to the id of the exception that suppressed it.
    pub parks: BTreeMap<String, String>,
    /// Files per language tag seen by the walk.
    pub languages: BTreeMap<String, usize>,
    /// The `[compute]` knobs in force.
    pub compute: ComputeTable,
    /// The product file the knobs came from (`frob` or `grimble`).
    pub compute_source: &'static str,
    /// The `[packs]` table.
    pub packs: PacksTable,
    /// True when `grimble.toml` exists (the document then carries `packs`).
    pub has_config: bool,
    /// The repository packs that loaded, as `(id, version, digest)`, for the document's `packs`.
    pub loaded_packs: Vec<(String, String, String)>,
    /// Echo of `--ticket-scope`.
    pub ticket_scope: Option<Vec<String>>,
    /// Echo of `--base`.
    pub base: Option<String>,
    /// The rows of the binding relation B, as sibling `bindings` items.
    pub bindings: Vec<serde_json::Value>,
    /// Design status, planning edges and obligations of the planning items.
    pub plan: grimble_bind::plan::PlanReport,
    /// True when the binding result came from the cache instead of being rebuilt.
    pub bind_cached: bool,
    /// The capability matrix cells of the binding: grant cells plus CAP001 undeclared and unknown ones.
    pub cells: Vec<grimble_bind::caps::GrantCell>,
    /// Capability matrix cell counts per node, including cells that raise no finding.
    pub matrix: bind_cache::MatrixCounts,
    /// Rules whose whole scope is `NotApplicable` on this model, with the reason (never findings).
    pub not_applicable: BTreeMap<String, String>,
    /// Policy weakened from outside the model (a `[packs.severity]` demotion, a `[check] exclude` hitting owned files, a selected profile), one sentence each; the `weakened_by_config` array.
    pub weakened_by_config: Vec<String>,
    /// Wall time of the run in milliseconds.
    pub elapsed_ms: u64,
    /// Non-fatal notes: pipeline warnings plus the packs notice.
    pub warnings: Vec<String>,
}

// frob:ticket 01MA2E24R5Y2B8N67XWZQT8J62
/// True when grimble reads the host `frob.toml` and that file declares `[[check.tool]]` stages.
///
/// Those stages (fmt, clippy, generators) are `frob check`'s: grimble read them once it shared the
/// host config and ran cargo on every `check`, `graph`, `matrix` and `exceptions list`. A host
/// that wants a tool under grimble declares it under `[check.grimble]`.
fn host_tools_are_not_ours(root: &Path) -> bool {
    if gob_config::config_file_name(root, PRODUCT) != "frob.toml" {
        return false;
    }
    gob_config::ConfigDocument::read(root, PRODUCT)
        .is_ok_and(|doc| doc.raw("check.grimble.tool").is_none())
}

/// Run `grimble check` for the repository at `root`.
///
/// # Errors
///
/// [`CheckError`] for a bad `grimble.toml` or `frob.toml` table, a failed walk or an unknown
/// `--only` name. Findings are never errors.
pub fn run(root: &Path, opts: &CheckOptions) -> Result<GrimbleRun, CheckError> {
    let started = Instant::now();
    let (compute, compute_source) = ComputeTable::load_for_product(root, PRODUCT)?;
    let packs = PacksTable::load(root)?;
    let product = Grimble::with_base(opts.base.clone());
    let run_opts = gob_check::RunOptions {
        only: opts.only.clone(),
        fail_on: opts.fail_on,
        skip_telemetry: opts.skip_telemetry,
        skip_tools: host_tools_are_not_ours(root),
        ..gob_check::RunOptions::default()
    };
    let report = gob_check::run(&product, root, &run_opts)?;
    let trace = product
        .trace
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    let loaded_packs: Vec<(String, String, String)> = packs::load(root, &packs)
        .pins
        .into_iter()
        .map(|(id, pin)| (id, pin.version, pin.digest.unwrap_or_default()))
        .collect();
    let mut warnings = report.warnings.clone();
    let weakened_by_config = trace.weakened.clone();
    if !weakened_by_config.is_empty() {
        warnings.insert(
            0,
            format!(
                "policy is weakened outside the model by config ({}): {}",
                weakened_by_config.len(),
                weakened_by_config.join("; ")
            ),
        );
    }
    // frob:ticket 01M9XWQH2SAJNKJCZJQ3QM6R8G
    if let Some(line) = exception_header(trace.view.as_ref()) {
        warnings.insert(0, line);
    }
    if packs.requests_packs() {
        warnings.push(config::PACKS_NOT_LOADED.to_owned());
    }
    for (rule, why) in &trace.not_applicable {
        tracing::info!(%rule, %why, "rule is not applicable on this model");
    }
    let elapsed_ms = finished_ms(started, &report);
    Ok(GrimbleRun {
        root: root.to_path_buf(),
        report,
        view: trace.view.unwrap_or_default(),
        parks: trace.parks,
        languages: trace.languages,
        compute,
        compute_source,
        packs,
        loaded_packs,
        has_config: gob_config::config_path(root, PRODUCT).is_file(),
        ticket_scope: opts.ticket_scope.clone(),
        base: opts.base.clone(),
        bindings: trace.bindings,
        plan: trace.plan,
        bind_cached: trace.bind_cached,
        cells: trace.cells,
        matrix: trace.matrix,
        not_applicable: trace.not_applicable,
        elapsed_ms,
        warnings,
        weakened_by_config,
    })
}

/// The split exception counter and the atom-wide list (debt-forms.md 6.2), printed whether the gate passes or not.
///
/// `None` when the model writes no accept and no atom-wide exception. A parent-atom ("family") exception is not distinguished yet.
// frob:ticket 01MAF60DWFK002AVR9411QE91E
fn exception_header(view: Option<&Arc<ModelView>>) -> Option<String> {
    let view = view?;
    let wide: Vec<String> = view
        .exceptions
        .iter()
        .filter(|e| e.atom_wide)
        .map(|e| format!("{} {}:{}", e.rule, e.file, e.line))
        .collect();
    let count = |kind: &str| view.exceptions.iter().filter(|e| e.kind == kind).count();
    if wide.is_empty() {
        return (count("accept") > 0).then(|| {
            format!(
                "accepted {} (debt to burn down, like the baseline)   exempt {}",
                count("accept"),
                count("exempt")
            )
        });
    }
    Some(format!(
        "accepted {} ({} atom-wide)   exempt {}   atom-wide exceptions cover every use of the atom in the node: {}",
        count("accept"),
        wide.len(),
        count("exempt"),
        wide.join("; ")
    ))
}

/// Milliseconds since `started`, logged together with the counts of `report`.
fn finished_ms(started: Instant, report: &CheckReport) -> u64 {
    let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    tracing::info!(
        findings = report.findings.len(),
        suppressed = report.suppressed.len(),
        elapsed_ms,
        "grimble check finished"
    );
    elapsed_ms
}

/// What a walk of the repository found: its model files and its files per language.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Survey {
    /// Repo-relative paths of every `.grmb` file, sorted.
    pub models: Vec<String>,
    /// Files per language tag (`opaque` for unadapted files, `grmb` for models).
    pub languages: BTreeMap<String, usize>,
}

/// Walk `root` honouring `[check] exclude` and `size_cap`: the one walk of grimble's verbs.
///
/// # Errors
///
/// [`CheckError`] for a bad `grimble.toml` table or a failed walk.
pub fn walk_repo(root: &Path) -> Result<Vec<FileEntry>, CheckError> {
    let table = gob_check::CheckTable::load(root, PRODUCT)?;
    let mut exclude = vec![format!("/.{PRODUCT}/"), "/target/".to_owned()];
    exclude.extend(table.exclude.iter().cloned());
    let walked = gob_walk::walk(
        root,
        &gob_walk::WalkConfig {
            exclude,
            size_cap: table.size_cap,
            ..gob_walk::WalkConfig::default()
        },
    )?;
    Ok(walked.files)
}

/// Walk `root` as [`walk_repo`] does but ignoring `[check] exclude`: the files that may be cited
/// as evidence or ref targets. `exclude` limits what is scanned for findings, never what resolves.
///
/// # Errors
///
/// The [`CheckError`] for an unreadable `[check]` table or a failed walk.
// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT
pub fn walk_repo_unfiltered(root: &Path) -> Result<Vec<FileEntry>, CheckError> {
    let table = gob_check::CheckTable::load(root, PRODUCT)?;
    let walked = gob_walk::walk(
        root,
        &gob_walk::WalkConfig {
            exclude: vec![format!("/.{PRODUCT}/"), "/target/".to_owned()],
            size_cap: table.size_cap,
            ..gob_walk::WalkConfig::default()
        },
    )?;
    Ok(walked.files)
}

/// Read the `.grmb` files among `entries` and declare the `[grimble] models` roots.
pub fn read_models(
    root: &Path,
    entries: &[FileEntry],
    table: &GrimbleTable,
    read: &mut dyn FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> ModelFiles {
    let mut model = ModelFiles::new();
    let mut walk = Vec::with_capacity(entries.len());
    for e in entries {
        walk.push(e.path.clone());
        if !e.path.ends_with(MODEL_EXTENSION) {
            continue;
        }
        match read(&e.path) {
            Ok(bytes) => {
                tracing::debug!(path = %e.path, bytes = bytes.len(), "model file read");
                model.files.insert(e.path.clone(), bytes);
            }
            Err(err) => tracing::warn!(path = %e.path, %err, "model file unreadable; skipped"),
        }
    }
    // frob:ticket 01MA57MR6CG7JMT33JF374814W
    plan_header::fill(&mut model, &walk, read);
    model.walk = Some(walk);
    match PacksTable::load(root) {
        Ok(table) => {
            let loaded = packs::load(root, &table);
            model.packs = loaded.pins;
            model.pack_problems = loaded.problems;
            model.pack_severity = table.severity.clone();
        }
        Err(err) => tracing::warn!(%err, "[packs] unreadable; no pack is loaded"),
    }
    tracing::info!(roots = ?table.models, files = model.files.len(), "model roots declared");
    // frob:ticket 01M48R04HAG82FJV1T77Z6YH8P
    let model = grimble_bind::rules::METAS
        .iter()
        .fold(model, |m, def| m.with_rule(def.id));
    // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
    // An unknown spelling fails closed: it reads as the default `error`.
    let unknowns = grimble_model::Unknowns::parse(&table.unknowns).unwrap_or_else(|| {
        tracing::warn!(value = %table.unknowns, "`[grimble] unknowns` is not error, warn or trusted-exempt; using error");
        grimble_model::Unknowns::Error
    });
    model
        .with_declared_roots(table.models.clone())
        .with_accept_horizon(
            &gob_time::Clock::today(&gob_time::SystemClock::pin()).to_string(),
            u32::try_from(table.accept_max_days)
                .unwrap_or(u32::MAX)
                .min(grimble_model::check::MAX_ACCEPT_MAX_DAYS),
        )
        .with_profile(&table.profile)
        .with_unknowns(unknowns)
        .with_component_reach(table.reach.trim() != "off")
        .with_composition(table.composition)
}

/// Build the binding relation over `entries` with the `[grimble]` knobs in force.
///
/// The one bind step of `grimble check` (through the product's collection) and `grimble ack`.
pub fn bind_models(
    root: &Path,
    entries: &[FileEntry],
    model: &ModelFiles,
    table: &GrimbleTable,
) -> grimble_bind::Binding {
    let ledger_dir = config::ledger_dir(root);
    grimble_bind::bind(&grimble_bind::BindInput {
        root,
        entries,
        model,
        modeled: &table.modeled,
        // `[grimble] strict` is a deprecated no-op (rules.md 6.1.6).
        strict: false,
        rename_min_tokens: usize::try_from(table.rename_min_tokens).unwrap_or(usize::MAX),
        ledger_dir: &ledger_dir,
    })
}

/// The vmodel v2 slice 1 report of the repository at `root` (`grimble status --view vmodel`).
///
/// `.grmb` files are scanned honouring `[check] exclude` (grimble.toml only); the binding that
/// resolves evidence and refs runs over the unexcluded walk, so an excluded directory can still
/// hold a cited case or a ref'd document.
///
/// # Errors
///
/// [`CheckError`] for a bad `grimble.toml` table or a failed walk.
// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT
// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
// frob:ticket 01MA5M8VXEHXEYQ8R45PZG4K9H
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
pub fn vmodel_report(root: &Path) -> Result<grimble_bind::vmodel_status::VReport, CheckError> {
    use grimble_bind::vmodel_status::{NodeStatus, VInput};
    let scanned = walk_repo(root)?;
    let resolvable = walk_repo_unfiltered(root)?;
    let table = GrimbleTable::load(root)?;
    let vtable = config::VmodelTable::load(root)?;
    let default_status = NodeStatus::parse(vtable.default_status.trim()).ok_or_else(|| {
        CheckError::Config(gob_config::ConfigError::Invalid {
            table: "vmodel".to_owned(),
            message: "`default_status` must be `accepted`, `draft` or `retired`".to_owned(),
        })
    })?;
    let pattern = vtable.task_id_pattern.trim();
    if !pattern.is_empty() {
        grimble_bind::vmodel_status::check_task_id_pattern(pattern).map_err(|message| {
            CheckError::Config(gob_config::ConfigError::Invalid {
                table: "vmodel".to_owned(),
                message: format!("`task_id_pattern` is not a regex: {message}"),
            })
        })?;
    }
    let content = gob_walk::ContentSource::locate(root);
    let model = content.with_reader(|r| read_models(root, &scanned, &table, &mut |p| r.read(p)));
    let binding = bind_models(root, &resolvable, &model, &table);
    let walk: std::collections::BTreeSet<String> =
        resolvable.iter().map(|e| e.path.clone()).collect();
    let read =
        |p: &str| content.with_reader(|r| r.read(p).ok().and_then(|b| String::from_utf8(b).ok()));
    let runners = grimble_bind::runner::load(root);
    let (_, facts) = grimble_model::check_model_facts(&model);
    let verdicts = grimble_bind::vmodel_status::derive_verdicts(&facts, &binding);
    Ok(grimble_bind::vmodel_status::report(&VInput {
        model: &model,
        binding: &binding,
        walk: &walk,
        read: &read,
        default_status,
        task_id_pattern: (!pattern.is_empty()).then_some(pattern),
        narrow_via_children: vtable.narrow_via_children,
        verdicts: &verdicts,
        runners: runners.as_deref(),
    }))
}

/// True when grimble reports a rule with this id (the full registry: model, binding, architecture,
/// CI, vet, lint, cohesion, log and pack rules); the `delivers rule` probe of `status --view plan`.
// frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
#[must_use]
pub fn knows_rule(id: &str) -> bool {
    product::registry().by_id(id).is_some()
}

/// Walk and bind the repository at `root` exactly as `grimble check` does; what `grimble ack` plans over.
///
/// # Errors
///
/// [`CheckError`] for a bad `grimble.toml` table or a failed walk.
pub fn bind_repo(root: &Path) -> Result<grimble_bind::Binding, CheckError> {
    let entries = walk_repo(root)?;
    let table = GrimbleTable::load(root)?;
    let content = gob_walk::ContentSource::locate(root);
    let model = content.with_reader(|r| read_models(root, &entries, &table, &mut |p| r.read(p)));
    Ok(bind_models(root, &entries, &model, &table))
}

/// The `.grmb` files of the repository at `root`, read as `grimble check` reads them.
///
/// # Errors
///
/// [`CheckError`] for a bad `grimble.toml` table or a failed walk.
// frob:ticket 01MA59QQTQQE4TDBAMKQP3VV3M
pub fn read_repo_models(root: &Path) -> Result<ModelFiles, CheckError> {
    let entries = walk_repo(root)?;
    let table = GrimbleTable::load(root)?;
    let content = gob_walk::ContentSource::locate(root);
    Ok(content.with_reader(|r| read_models(root, &entries, &table, &mut |p| r.read(p))))
}

// frob:ticket 01MAF60DWFK002AVR9411QE91E
/// The number of `accept` clauses written in `design`-style `.grmb` text: the `accept` words the lexer finds, so one inside a string or comment is not counted.
pub fn count_accepts_in(text: &str) -> usize {
    grimble_model::lex::lex(text)
        .tokens
        .iter()
        .filter(|t| matches!(&t.tok, grimble_model::lex::Tok::Ident(w) if w == "accept"))
        .count()
}

// frob:ticket 01MAF60DWFK002AVR9411QE91E
/// The accepts written in every `.grmb` model of the repository at `root`: the second baseline, shown beside the first.
///
/// An unreadable survey or file counts as zero for that part; the count is advice, never a gate.
pub fn accept_count(root: &Path) -> usize {
    let Ok(survey) = survey(root) else {
        return 0;
    };
    survey
        .models
        .iter()
        .filter_map(|m| {
            gob_fs::read_repo_file_capped(root, m, gob_fs::MAX_CONFIG_BYTES)
                .ok()
                .flatten()
        })
        .map(|t| count_accepts_in(&t))
        .sum()
}

/// Walk `root` honouring `[check] exclude` and `size_cap` and tally models and languages.
///
/// # Errors
///
/// [`CheckError`] for a bad `grimble.toml` table or a failed walk.
pub fn survey(root: &Path) -> Result<Survey, CheckError> {
    let walked = walk_repo(root)?;
    let mut out = Survey::default();
    for f in walked {
        let tag = fidelity::language_tag(&f.path, &f.language);
        *out.languages.entry(tag.to_owned()).or_default() += 1;
        if tag == "grmb" {
            out.models.push(f.path);
        }
    }
    out.models.sort();
    Ok(out)
}

#[cfg(test)]
mod accept_count_tests {
    use super::count_accepts_in;

    // frob:ticket 01MAF60DWFK002AVR9411QE91E
    // frob:tests crates/grimble-check/src/lib.rs::count_accepts_in
    /// Only real `accept` clauses count; the word in a string or comment does not, and none counts zero.
    #[test]
    fn counts_accept_clauses_not_the_word_in_strings_or_comments() {
        let text = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/**\";\n  // accept this\n  accept SYS005 owner=x until=2999-01-01 because=\"accept me\";\n  accept SYS004 owner=x until=2999-01-01 because=\"y\";\n}\n";
        assert_eq!(count_accepts_in(text), 2);
        assert_eq!(count_accepts_in("grimble = \"2\";\nmodule m;\n"), 0);
    }
}

#[cfg(test)]
mod host_tool_tests {
    use super::host_tools_are_not_ours;

    // frob:ticket 01MA2E24R5Y2B8N67XWZQT8J62
    // frob:tests crates/grimble-check/src/lib.rs::host_tools_are_not_ours
    /// The host `frob.toml` tool stages are frob's; a `[check.grimble]` tool or a `grimble.toml` keeps them.
    #[test]
    fn host_tool_stages_belong_to_frob_unless_grimble_declares_its_own() {
        let tool = "[[check.tool]]\nname = \"t\"\ncommand = \"true\"\n";
        let host = tempfile::tempdir().unwrap();
        std::fs::write(host.path().join("frob.toml"), tool).unwrap();
        assert!(host_tools_are_not_ours(host.path()));
        let own = tempfile::tempdir().unwrap();
        std::fs::write(own.path().join("grimble.toml"), tool).unwrap();
        assert!(!host_tools_are_not_ours(own.path()));
    }
}
