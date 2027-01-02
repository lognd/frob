//! frob's input collection, done once per run: graph, directives, lock and ledger (the walk is gob-check's).

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use frob_ack::{DocDirective, Inputs, doc_pair};
use frob_ledger::{Ledger, LedgerConfig};
use frob_obligations::{InvariantsConfig, ObligationInputs};
use gob_cache::{ArtifactKey, Cache};
use gob_check::{CollectCx, Collected};
use gob_directives::{
    DirectiveRecord, ScanConfig, Scanner, WIRE_VERSION, decode_records, encode_records,
};
use gob_languages::{Language, grammar_identity};
use gob_lock::{LockFile, file_name};
use gob_rules::Finding;
use gob_symbols::{EXTRACTOR_VERSION, Target, build_graph_with_stats_typed, extract_file};
use gob_text::{FileId, FileInterner};
use gob_walk::{FileEntry, Roles};
use rayon::prelude::*;

use gob_check::CheckError;

use crate::options::CheckOptions;
use crate::product::Frob;

/// The product whose `frob.lock` and `.frob/` the check reads.
pub(crate) const PRODUCT: &str = "frob";

/// Substring that makes a file worth scanning for directives (cheap prefilter).
const DIRECTIVE_MARKER: &str = "frob:";

/// The ledger and the commit it was read at.
pub(crate) struct LedgerState {
    /// The open ledger.
    pub ledger: Ledger,
    /// Ledger tip commit, hex; the side-input digest of ledger-reading rules.
    pub tip: String,
    /// Tickets the ledger held at `tip`; the subjects of the ledger-reading `must_measure` rules.
    pub tickets: usize,
    /// Milestone objects at `tip`; `PM034` is not applicable at zero.
    pub milestones: usize,
}

impl LedgerState {
    /// True when the ledger holds any ticket or milestone: the one predicate for ledger-rule applicability.
    pub(crate) fn is_populated(&self) -> bool {
        self.tickets > 0 || self.milestones > 0
    }
}

/// Thread-safe facts frob's checks read while deciding applicability and cache keys.
pub struct FrobShared {
    /// Ledger tip commit (hex), or the empty string without a ledger.
    pub ledger_tip: String,
    /// Per file, the sorted ticket references that resolve to neither an open nor a terminal ticket: the whole ledger input of `REF001`.
    pub ref_unsettled: std::collections::BTreeMap<String, String>,
    /// Files the obligation rules evaluate: graph file nodes plus files holding a directive.
    pub obligation_paths: BTreeSet<String>,
    /// True when a ledger is open (the ledger-reading rules can run).
    pub has_ledger: bool,
    /// Fidelity and parse facts of every walked file, by path.
    pub file_info: std::collections::BTreeMap<String, gob_symbols::FileInfo>,
    /// Walked files the graph build could not read, with reasons (`READ001`).
    pub unreadable: Vec<gob_symbols::SkippedFile>,
    /// Project files (`.csproj`, `.sln`, ...) the graph build could not model (`READ001`).
    // frob:ticket 01M5GCNBD6AT6HNQKF3MQTXQC5
    pub malformed_projects: Vec<gob_symbols::MalformedProject>,
    /// Structural file roles: ledger files are data, never examined by the obligation rules.
    pub roles: Roles,
}

/// Everything frob's rules read besides the walk, built once per pass.
pub struct FrobInputs {
    /// Repository root.
    pub(crate) root: std::path::PathBuf,
    /// Graph, lock, `frob:doc` directives and the shared interner (frob-ack's input bundle).
    pub(crate) ack: Inputs,
    /// Every well-formed directive, in file then source order.
    pub(crate) directives: Vec<DirectiveRecord>,
    /// The ledger when the repository has one holding tickets or milestones.
    pub(crate) ledger: Option<LedgerState>,
    /// Why the ledger exists but could not be read; ledger rules then report required Unresolved, never silence.
    pub(crate) ledger_error: Option<String>,
    /// Why a configured ledger ref is absent from a repository that has commits (a clone or a minimal `.git`); reported once, never as zero-subject ledger rules.
    // frob:ticket 01M44VQ57WQW4G5JTZDDYEVJPW
    pub(crate) ledger_missing: Option<String>,
    /// Count of walked source files in a language COV001 judges or reports Unresolved for, read or not (`COV001`).
    // frob:ticket 01M561ZF9TSJF59M2CAXW3KTP0
    pub(crate) test_capable_files: usize,
    /// `[invariants]`.
    pub(crate) invariants: InvariantsConfig,
    /// True when `frob.toml` carries a `[tickets]` table, so a ledger is expected.
    pub(crate) tickets_configured: bool,
    /// True when the caller declared the checked ticket exempt from the changelog fragment.
    pub(crate) changelog_exempt: bool,
    /// `--skip-tools`: rules that need a tool report unresolved instead of failing.
    pub(crate) skip_tools: bool,
    /// The unity pack and its gate when the root config enables it, read once per pass.
    pub(crate) unity: Option<frob_obligations::EnabledPack>,
    // frob:ticket 01M3Z713C4RW0T6XK1ZB7VH1B4
    /// Tool ids bound to frob rules by the `[[check.tool]]` `id_map`s (EXC017).
    pub(crate) tool_ids: std::collections::BTreeMap<String, gob_rules::RuleId>,
    // frob:ticket 01M3Z713C4RW0T6XK1ZB7VH1B4
    /// The UTC day `until=` dates are compared with, from the pass's one clock.
    pub(crate) today: gob_time::Day,
    /// Lease settings the caller supplied (`PM033` counts doable tickets under them); loaded from `frob.toml` when absent.
    // frob:ticket 01M48R03CM670YGJ6V3P8VPKKP
    pub(crate) lease: Option<frob_lease::LeaseConfig>,
    /// The ledger doctor's findings, computed once for the four `TICK` rules that read them.
    // frob:ticket 01M48R03CM670YGJ6V3P8VPKKP
    pub(crate) doctor: std::sync::OnceLock<Result<Vec<gob_rules::Finding>, String>>,
    /// The `PM001` and `PM002` findings, evaluated once for the two rules that read them.
    pub(crate) milestone_eval: std::sync::OnceLock<Result<Vec<gob_rules::Finding>, String>>,
    /// The `grimble graph show --json` export, loaded once for `PM037` and `PM038`; `None` when it is unavailable.
    // frob:ticket 01M9GNEFYWF8KTPV3HZ0APFXK1
    pub(crate) design_graph: std::sync::OnceLock<Option<frob_ledger::design::DesignGraph>>,
    /// Walked text of every file declaring a `frob:tests` target (`TEST001`), read through the core, never the disk.
    pub(crate) test_sources: std::collections::BTreeMap<String, String>,
    /// The working-tree `frob-baseline.toml`, `None` when absent or unreadable (BASE001, BASE002).
    // frob:ticket 01M7KME88Y8N7JD506Y0WRG2MX
    pub(crate) baseline_head: Option<gob_rules::Baseline>,
    /// The `frob-baseline.toml` at the `[check] base` ref, `None` when the base has none or cannot be read (BASE001).
    // frob:ticket 01M7KME88Y8N7JD506Y0WRG2MX
    pub(crate) baseline_base: Option<gob_rules::Baseline>,
    /// Hand-made moves whose old path still carries pins (`REFAC001`).
    // frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
    pub(crate) hand_moves: Vec<gob_rules::HandMove>,
    /// `directives` grouped by file, built once so a per-file check never rescans every directive.
    // frob:ticket 01M42301J2JXZBNPKYTAKMV3C3
    pub(crate) by_file:
        std::sync::OnceLock<std::collections::HashMap<FileId, Vec<DirectiveRecord>>>,
}

/// `directives` grouped by the file they were written in, in source order within each file.
// frob:ticket 01M42301J2JXZBNPKYTAKMV3C3
pub(crate) fn group_by_file(
    directives: &[DirectiveRecord],
) -> std::collections::HashMap<FileId, Vec<DirectiveRecord>> {
    let mut map: std::collections::HashMap<FileId, Vec<DirectiveRecord>> =
        std::collections::HashMap::new();
    for d in directives {
        map.entry(d.span.file).or_default().push(d.clone());
    }
    tracing::debug!(files = map.len(), "directives grouped by file");
    map
}

impl FrobInputs {
    /// The directives written in `file`, from a one-time grouping instead of a scan of all of them.
    // frob:ticket 01M42301J2JXZBNPKYTAKMV3C3
    pub(crate) fn file_directives(&self, file: FileId) -> &[DirectiveRecord] {
        let grouped = self.by_file.get_or_init(|| group_by_file(&self.directives));
        grouped.get(&file).map_or(&[], Vec::as_slice)
    }

    /// Obligation inputs whose `directives` are only `file`'s, for the per-file rules.
    // frob:ticket 01M42301J2JXZBNPKYTAKMV3C3
    pub(crate) fn obligations_for(&self, file: FileId) -> ObligationInputs<'_> {
        ObligationInputs {
            directives: self.file_directives(file),
            ..self.obligations()
        }
    }

    /// The inputs of `frob-obligations`, borrowed from these.
    pub(crate) fn obligations(&self) -> ObligationInputs<'_> {
        ObligationInputs {
            root: &self.root,
            graph: &self.ack.graph,
            directives: &self.directives,
            lock: &self.ack.lock,
            ledger: self.ledger.as_ref().map(|l| &l.ledger),
            files: &self.ack.files,
            config: &self.invariants,
            today: self.today,
            tool_ids: &self.tool_ids,
            unity: self.unity.as_ref(),
            skip_tools: self.skip_tools,
        }
    }
}

/// Open the repository's ledger.
///
/// `Absent` without a git work tree, ledger ref or tickets and milestones;
/// `Unreadable` when the ledger exists but cannot be read, so its rules fail loudly;
/// `Missing` when `[tickets]` is configured, the repository has commits and the ledger ref does not resolve.
// frob:ticket 01M42MGNE7XHTT1MR5CA6C2R1C
// frob:ticket 01M44VQ57WQW4G5JTZDDYEVJPW
fn open_ledger(
    root: &Path,
    cfg: LedgerConfig,
    clock: Arc<dyn gob_time::Clock>,
    configured: bool,
) -> LedgerOpen {
    let repo = match gob_git::Repo::discover_shared(root) {
        Ok(r) if r.work_dir().is_some() => r,
        Ok(_) | Err(_) => {
            tracing::info!(root = %root.display(), "no git work tree: ledger rules are skipped");
            return LedgerOpen::Absent;
        }
    };
    let ledger = Ledger::open(repo, cfg, clock);
    let tip = ledger
        .ledger_ref()
        .and_then(|name| ledger.repo().rev_parse(&name).map_err(Into::into));
    let tip = match tip {
        Ok(oid) => oid.to_string(),
        Err(err) => {
            // A repository without commits is a fresh `git init`: nothing to resolve yet.
            let has_commits = ledger.repo().head().is_ok_and(|h| h.oid.is_some());
            if configured && has_commits {
                let why = missing_ledger_why(&err, &ledger.config().ref_name);
                tracing::warn!(%why, "configured ledger ref is absent: reporting one required Unresolved");
                return LedgerOpen::Missing(why);
            }
            tracing::info!(%err, "ledger ref does not resolve: ledger rules are skipped");
            return LedgerOpen::Absent;
        }
    };
    let tickets = match ledger.ticket_ids_at(&tip) {
        Ok(ids) => ids.len(),
        Err(err) => {
            tracing::warn!(%err, "ledger unreadable: ledger rules report required Unresolved");
            return LedgerOpen::Unreadable(err.to_string());
        }
    };
    // frob:ticket 01M4069RJJ4C73Z6GKKSV1E7PS
    // frob:ticket 01M41DQF8CJG567CJ1AWETTCK4
    let milestones = match frob_pm::eval::membership::milestones(&ledger) {
        Ok(m) => m.len(),
        Err(err) => {
            tracing::warn!(%err, "milestones unreadable: ledger rules report required Unresolved");
            return LedgerOpen::Unreadable(format!("milestones unreadable: {err}"));
        }
    };
    let state = LedgerState {
        ledger,
        tip,
        tickets,
        milestones,
    };
    if state.is_populated() {
        tracing::info!(tickets, milestones, tip = %state.tip, "ledger present");
        LedgerOpen::Present(Box::new(state))
    } else {
        tracing::info!(tip = %state.tip, "ledger holds no tickets or milestones: ledger rules are skipped");
        LedgerOpen::Absent
    }
}

/// The one-sentence reason a configured ledger ref is absent, naming the ref the ledger really uses (the ticket branch in orphan mode, not `fallback`, the configured `ref`) and the verb that creates or adopts it.
// frob:ticket 01M9735G5QBY1BTE8EF6E1EX9D
fn missing_ledger_why(err: &frob_ledger::LedgerError, fallback: &str) -> String {
    let (name, cause) = match err {
        frob_ledger::LedgerError::RefMissing { ref_name } => (ref_name.as_str(), String::new()),
        other => (fallback, format!(" ({other})")),
    };
    format!(
        "ledger ref `{name}` is absent from this repository{cause}; run `frob init` (or `frob ticket branch init`) to adopt it from origin or create it, or `git fetch origin {name}:{name}`, or under goway send it with the checkout, then rerun frob check"
    )
}

/// What [`open_ledger`] found.
// frob:ticket 01M44VQ57WQW4G5JTZDDYEVJPW
enum LedgerOpen {
    /// No ledger to judge; ledger rules are skipped.
    Absent,
    /// A ledger holding tickets or milestones.
    Present(Box<LedgerState>),
    /// The ledger exists but could not be read.
    Unreadable(String),
    /// The configured ledger ref is absent from a repository with commits.
    Missing(String),
}

impl LedgerOpen {
    /// The ledger, why it is unreadable, and why its configured ref is missing; at most one is set.
    fn split(self) -> (Option<LedgerState>, Option<String>, Option<String>) {
        match self {
            Self::Absent => (None, None, None),
            Self::Present(state) => (Some(*state), None, None),
            Self::Unreadable(why) => (None, Some(why), None),
            Self::Missing(why) => (None, None, Some(why)),
        }
    }
}

/// Bump when the scan's output for a given text changes; part of the scan cache key.
const SCAN_VERSION: u32 = 2;

/// One scanned file.
struct Scanned {
    directives: Vec<DirectiveRecord>,
    findings: Vec<Finding>,
}

// frob:ticket 01M41ZSWGC86TY3K0NSA8AMNGF
/// What [`scan_one`] did for one file.
struct ScanOutcome {
    /// The file's directives and findings, `None` when it has neither.
    scanned: Option<Scanned>,
    /// True when the file was read and scanned, false when its records came from the cache.
    fresh: bool,
}

// frob:ticket 01M41ZSWGC86TY3K0NSA8AMNGF
// frob:ticket 01M1QDTYRJ3P3GT8828GCNECVB
// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// Scan `entry` for directives, serving unchanged files from the artifact cache.
///
/// Every file is cached by content digest, engine and grammar (files with no
/// grammar are scanned by text and keyed `lexical`): a file without the marker or with a clean scan stores its (possibly
/// empty) directive records and is not read next time. A file whose scan
/// raised findings is rescanned each run, as findings are not serialized.
fn scan_one(
    core: &gob_check::Core,
    cache: &Cache,
    entry: &FileEntry,
    file: FileId,
    scanner: &Scanner,
    roles: &Roles,
) -> Option<ScanOutcome> {
    if !roles.role(&entry.path).scans_directives() {
        return None;
    }
    // No grammar: the file is still scanned, lexically (see `Scanner::scan_unparsed_in`).
    let lang = Language::detect(&entry.path);
    let identity = lang.map_or_else(|| "lexical".to_owned(), grammar_identity);
    let key = ArtifactKey {
        content_digest: entry.digest.to_string(),
        producer_identity: format!(
            "frob-check/scan/v{SCAN_VERSION}/{WIRE_VERSION}/{EXTRACTOR_VERSION}/{}/{}",
            cache.engine(),
            identity
        ),
    };
    if let Some(bytes) = cache.get_artifact(&key)
        && let Some(directives) = decode_records(&bytes, file)
    {
        tracing::debug!(
            path = %entry.path,
            directives = directives.len(),
            "directive scan served from cache"
        );
        let found = (!directives.is_empty()).then_some(Scanned {
            directives,
            findings: Vec::new(),
        });
        return Some(ScanOutcome {
            scanned: found,
            fresh: false,
        });
    }
    let fresh = |scanned| {
        Some(ScanOutcome {
            scanned,
            fresh: true,
        })
    };
    let Ok(text) = core.text(&entry.path) else {
        return fresh(None);
    };
    let (directives, findings) = if text.contains(DIRECTIVE_MARKER) {
        let symbols = extract_file(entry, &text);
        let result = if let Some(lang) = lang {
            scanner.scan_in(file, lang, &text, &symbols)
        } else {
            tracing::debug!(path = %entry.path, "no grammar; scanning directives lexically");
            scanner.scan_unparsed_in(file, &text, &symbols)
        };
        (result.directives, result.findings)
    } else {
        (Vec::new(), Vec::new())
    };
    let cacheable = findings.is_empty().then(|| encode_records(&directives));
    put_scan(cache, &key, cacheable.flatten());
    if directives.is_empty() && findings.is_empty() {
        return fresh(None);
    }
    fresh(Some(Scanned {
        directives,
        findings,
    }))
}

// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// Store the encoded directives of a clean scan under `key`; nothing when there are none to store.
fn put_scan(cache: &Cache, key: &ArtifactKey, bytes: Option<Vec<u8>>) {
    if let Some(bytes) = bytes {
        cache.put_artifact(key, &bytes);
    }
}

// frob:ticket 01M4FD0TNGWDEYHP9FHH0RPXYR
/// The `frob:doc` and `frob:describes` directives among `directives`, in the shape `frob-ack` evaluates.
fn doc_directives(directives: &[DirectiveRecord], files: &FileInterner) -> Vec<DocDirective> {
    let mut out = Vec::new();
    for d in directives {
        let Some(path) = files.path(d.span.file) else {
            continue;
        };
        let Some((symbol, target)) = doc_pair(&d.namespace, &d.verb, &d.args, &d.bound, path)
        else {
            continue;
        };
        out.push(DocDirective {
            file: path.to_owned(),
            span: d.span,
            symbol,
            target,
        });
    }
    out
}

/// The walked text of every file a `frob:tests` target resolves to (all candidates when ambiguous), for `TEST001`.
fn tests_target_sources(
    core: &gob_check::Core,
    directives: &[DirectiveRecord],
    graph: &gob_symbols::SymbolGraph,
) -> std::collections::BTreeMap<String, String> {
    let mut paths = BTreeSet::new();
    for rec in directives
        .iter()
        .filter(|r| r.namespace == "frob" && r.verb == "tests")
    {
        let Some(target) = rec.args.positional.first() else {
            continue;
        };
        match graph.resolve(&target.value) {
            Ok(found) => {
                paths.insert(found.symref.path().to_owned());
            }
            Err(gob_symbols::ResolveError::Ambiguous(candidates)) => {
                paths.extend(
                    candidates
                        .iter()
                        .filter_map(|c| graph.get(c))
                        .map(|c| c.symref.path().to_owned()),
                );
            }
            Err(error) => {
                tracing::debug!(%error, target = %target.value, "frob:tests target does not resolve; no file attributed");
            }
        }
    }
    let out: std::collections::BTreeMap<String, String> = paths
        .into_iter()
        .filter_map(|p| core.text(&p).ok().map(|t| (p, t)))
        .collect();
    tracing::debug!(files = out.len(), "TEST001 sources read through the core");
    out
}

/// True when `<root>/frob.toml` has a `[tickets]` table (an unreadable file counts as absent).
fn tickets_configured(root: &Path) -> bool {
    gob_fs::read_repo_file_capped(root, "frob.toml", gob_fs::MAX_CONFIG_BYTES)
        .ok()
        .flatten()
        .and_then(|t| t.parse::<toml::Table>().ok())
        .is_some_and(|t| t.get("tickets").is_some_and(toml::Value::is_table))
}

/// Per file path, its unsettled ticket references joined by newlines (`REF001`'s per-file side input).
fn unsettled_by_path(
    directives: &[DirectiveRecord],
    files: &FileInterner,
    ledger: Option<&LedgerState>,
) -> std::collections::BTreeMap<String, String> {
    let mut out: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    for (file, id) in frob_obligations::unsettled_ticket_refs(directives, ledger.map(|l| &l.ledger))
    {
        if let Some(path) = files.path(file) {
            out.entry(path.to_owned()).or_default().push(id);
        }
    }
    out.into_iter()
        .map(|(p, ids)| (p, ids.join("\n")))
        .collect()
}

/// The directive scan: roles, ledger config, directives, scan findings, the lock and the doc pairs.
struct ScanStage {
    ledger_cfg: LedgerConfig,
    roles: Roles,
    directives: Vec<DirectiveRecord>,
    findings: Vec<Finding>,
    lock: LockFile,
    docs: Vec<DocDirective>,
}

/// The opened ledger and the clock it was opened with.
struct LedgerStage {
    clock: Arc<dyn gob_time::Clock>,
    configured: bool,
    ledger: Option<LedgerState>,
    ledger_error: Option<String>,
    ledger_missing: Option<String>,
}

/// Build the symbol graph for the walk in `cx`, recording its cache counters and timing.
// frob:ticket 01M9KJCTHFDMDFEDKJ7CAMNK7S
fn graph_stage(
    cx: &mut CollectCx<'_>,
    opts: &CheckOptions,
) -> (gob_symbols::SymbolGraph, gob_symbols::BuildStats) {
    let core = cx.core;
    let started = Instant::now();
    // The type checker is a tool stage: `--skip-tools` and an absent trust source start nothing.
    let gate = if opts.skip_tools {
        None
    } else {
        opts.tool_trust.as_deref()
    };
    // frob:ticket 01M4X64AXQH3HTB6Z9ZGCPFTAD
    let facts = crate::typefacts::type_facts(
        &core.root,
        cx.table,
        &core.entries,
        PRODUCT,
        &|p| core.text(p),
        gate,
    );
    let (graph, built) = build_graph_with_stats_typed(&core.root, &core.entries, cx.cache, facts);
    cx.stats.graph_cached = built.cached;
    cx.stats.graph_extracted = built.extracted;
    let out = stage_done(cx.timing, "graph", started, (graph, built));
    error_flow_stage(cx);
    out
}

// frob:ticket 01M6Q7V69XRNRTPER59N8GZ2CF
// frob:ticket 01MBA8SZSTJNVBDGK96YY36KJ5
/// Link the Rust error-flow facts of the walk (`workspace_rust_error_facts`), recording the stage timing.
fn error_flow_stage(cx: &mut CollectCx<'_>) {
    let started = Instant::now();
    // Only the count is logged and nothing reads the facts, so the link (about a quarter of a warm run)
    // is done only when someone is listening at debug level.
    if tracing::enabled!(tracing::Level::DEBUG) {
        let facts = rust_error_facts(cx.core);
        tracing::debug!(functions = facts.len(), "rust error-flow facts linked");
    }
    stage_done(cx.timing, "error-flow", started, ());
}

// frob:ticket 01M6Q7V69XRNRTPER59N8GZ2CF
/// The linked error-flow facts of every walked Rust file.
fn rust_error_facts(core: &gob_check::Core) -> Vec<gob_symbols::FnErrorFacts> {
    let texts = rust_texts(core);
    let files: Vec<(&gob_walk::FileEntry, &str)> =
        texts.iter().map(|(e, t)| (*e, t.as_str())).collect();
    gob_symbols::workspace_rust_error_facts(&files)
}

// frob:ticket 01M6Q7V69XRNRTPER59N8GZ2CF
/// Every walked `.rs` entry with its text; unreadable files are logged and left out.
fn rust_texts(core: &gob_check::Core) -> Vec<(&gob_walk::FileEntry, String)> {
    core.entries
        .iter()
        .filter(|e| {
            std::path::Path::new(&e.path)
                .extension()
                .is_some_and(|x| x == "rs")
        })
        .filter_map(|e| match core.text(&e.path) {
            Ok(t) => Some((e, t)),
            Err(err) => {
                tracing::warn!(path = %e.path, %err, "file unreadable for error-flow facts");
                None
            }
        })
        .collect()
}

/// Record the stage `name` as finished since `started` and hand `out` through unchanged.
fn stage_done<T>(timing: &mut gob_check::Timing, name: &str, started: Instant, out: T) -> T {
    timing.push(name, started.elapsed(), true);
    out
}

/// The roles for ledger dir `dir`, or roles that classify nothing as ledger when `dir` holds source code.
///
/// A ledger holds markdown, TOML and YAML; a `[tickets] dir` such as `src` or `crates` that
/// contains code in any other language would exempt that code from directive scanning, so it is
/// refused with a warning and every file keeps being scanned.
// frob:ticket 01M936JEWGNZMAR0Y3W3BCBQF3
fn ledger_roles<'a>(dir: &str, paths: impl Iterator<Item = &'a str>) -> Roles {
    let roles = Roles::new(dir);
    let swallowed = paths
        .filter(|p| !roles.role(p).scans_directives())
        .find(|p| {
            Language::detect(p)
                .is_some_and(|l| !matches!(l, Language::Markdown | Language::Toml | Language::Yaml))
        });
    match swallowed {
        Some(path) => {
            tracing::warn!(
                dir,
                path,
                "[tickets] dir holds source code; no file is classified as ledger"
            );
            Roles::new("")
        }
        None => roles,
    }
}

/// Scan every file's directives (cache-aware), then load the lock and the doc pairs.
fn scan_stage(cx: &mut CollectCx<'_>, opts: &CheckOptions) -> Result<ScanStage, CheckError> {
    let core = cx.core;
    let started = Instant::now();
    let scanner = Scanner::new(&ScanConfig::default());
    // frob:ticket 01M43KP0RXKB1DJA8KGJTV288R
    let ledger_cfg = opts.ledger.clone().unwrap_or_else(|| {
        frob_evidence::workspace::ledger_config(&core.root).unwrap_or_else(|err| {
            tracing::warn!(%err, "ledger config unreadable; using defaults");
            LedgerConfig::default()
        })
    });
    let roles = ledger_roles(
        &ledger_cfg.dir,
        core.entries.iter().map(|e| e.path.as_str()),
    );
    let outcomes: Vec<ScanOutcome> = core
        .entries
        .par_iter()
        .filter_map(|e| scan_one(core, cx.cache, e, core.index.ids[&e.path], &scanner, &roles))
        .collect();
    let mut directives = Vec::new();
    let mut findings = Vec::new();
    for o in &outcomes {
        if o.fresh {
            cx.stats.directives_scanned += 1;
        } else {
            cx.stats.directives_cached += 1;
        }
    }
    for s in outcomes.into_iter().filter_map(|o| o.scanned) {
        directives.extend(s.directives);
        findings.extend(s.findings);
    }
    tracing::info!(
        scanned = cx.stats.directives_scanned,
        cached = cx.stats.directives_cached,
        "directive scan done"
    );
    let lock = LockFile::load(&core.root.join(file_name(PRODUCT)))?;
    let docs = doc_directives(&directives, &core.files);
    Ok(stage_done(
        cx.timing,
        "directives",
        started,
        ScanStage {
            ledger_cfg,
            roles,
            directives,
            findings,
            lock,
            docs,
        },
    ))
}

/// Open the ledger under `ledger_cfg` with the run's clock, recording the stage timing.
fn ledger_stage(
    cx: &mut CollectCx<'_>,
    opts: &CheckOptions,
    ledger_cfg: LedgerConfig,
) -> LedgerStage {
    let root = &cx.core.root;
    let started = Instant::now();
    let clock = opts
        .clock
        .clone()
        .unwrap_or_else(|| Arc::new(gob_time::SystemClock::pin()));
    let configured = tickets_configured(root);
    let (ledger, ledger_error, ledger_missing) =
        open_ledger(root, ledger_cfg, clock.clone(), configured).split();
    stage_done(
        cx.timing,
        "ledger",
        started,
        LedgerStage {
            clock,
            configured,
            ledger,
            ledger_error,
            ledger_missing,
        },
    )
}

/// Collect frob's inputs of one run on top of the walk in `cx`.
///
/// Stage times go to `cx.timing`; graph cache counters to `cx.stats`.
pub(crate) fn collect(
    cx: &mut CollectCx<'_>,
    opts: &CheckOptions,
) -> Result<Collected<Frob>, CheckError> {
    let (graph, built) = graph_stage(cx, opts);
    let mut scan = scan_stage(cx, opts)?;
    let ledger = ledger_stage(cx, opts, std::mem::take(&mut scan.ledger_cfg));
    let baselines = load_baselines(&cx.core.root, &cx.table.base)?;
    let mut collected = assemble(cx.core, opts, (graph, built), scan, ledger, baselines)?;
    collected.inputs.hand_moves = find_hand_moves(&collected.inputs, &cx.table.base);
    Ok(collected)
}

/// Walked source files in a language COV001 judges or reports Unresolved for.
// frob:ticket 01M561ZF9TSJF59M2CAXW3KTP0
fn count_test_capable(entries: &[gob_walk::FileEntry]) -> usize {
    entries
        .iter()
        .filter(|e| {
            matches!(
                Language::detect(&e.path),
                Some(
                    Language::Rust
                        | Language::Python
                        | Language::CSharp
                        | Language::TypeScript
                        | Language::Tsx
                )
            )
        })
        .count()
}

/// Hand-made moves since `base_ref` that left pins behind (`REFAC001`).
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
fn find_hand_moves(inputs: &FrobInputs, base_ref: &str) -> Vec<gob_rules::HandMove> {
    use crate::hand_moves::{PinSources, detect, directive_tokens};
    let files = &inputs.ack.files;
    let path_of = |d: &DirectiveRecord| files.path(d.span.file);
    let mut lock_keys: Vec<&str> = inputs.ack.lock.entries.keys().map(String::as_str).collect();
    lock_keys.extend(
        inputs
            .ack
            .lock
            .entries
            .values()
            .flat_map(|e| e.targets.iter().map(|t| t.target.as_str())),
    );
    let sources = PinSources {
        lock_keys,
        directives: directive_tokens(&inputs.directives, &path_of),
    };
    detect(&inputs.root, base_ref, &sources)
}

/// The head and base-ref baselines BASE001 and BASE002 read; an absent file is `None`.
///
/// A head baseline of another format version, with a top-level table that is not a tool, with a
/// rule under two tools, or with a frob table for a rule frob does not have is an error and stops
/// the run (config-consolidation.md 4.3); a file that merely fails to parse is skipped as before.
// frob:ticket 01M7KME88Y8N7JD506Y0WRG2MX
// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
fn load_baselines(
    root: &std::path::Path,
    base_ref: &str,
) -> Result<(Option<gob_rules::Baseline>, Option<gob_rules::Baseline>), CheckError> {
    use gob_rules::BaselineError as E;
    let head = if root.join(gob_rules::BASELINE_FILE).is_file() {
        match gob_rules::Baseline::load(root) {
            Ok(b) => Some(b),
            Err(
                err @ (E::Version(_) | E::BadTool(_) | E::DuplicateRule(_) | E::UnknownRule { .. }),
            ) => return Err(baseline_config_error(&err)),
            Err(err) => {
                tracing::warn!(%err, "head baseline unreadable; BASE rules skip it");
                None
            }
        }
    } else {
        None
    };
    if let Some(head) = &head {
        head.check_known("frob", |id| {
            gob_rules::Registry::global().by_id(id).is_some()
        })
        .map_err(|e| baseline_config_error(&e))?;
    }
    if head.is_none() {
        return Ok((None, None));
    }
    let base = gob_git::Repo::discover_shared(root)
        .ok()
        .and_then(|repo| {
            repo.read_blob_at_capped(base_ref, gob_rules::BASELINE_FILE, gob_fs::MAX_CONFIG_BYTES)
                .inspect_err(|err| tracing::debug!(%err, base_ref, "no baseline at the base ref"))
                .ok()
                .flatten()
        })
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|text| {
            gob_rules::Baseline::parse(&text)
                .inspect_err(|err| tracing::warn!(%err, "base baseline unreadable; BASE001 silent"))
                .ok()
        });
    tracing::debug!(base_present = base.is_some(), "baselines loaded");
    Ok((head, base))
}

/// The run-stopping error for an unusable baseline.
fn baseline_config_error(err: &gob_rules::BaselineError) -> CheckError {
    CheckError::Config(gob_config::ConfigError::Invalid {
        table: "baseline".to_owned(),
        message: err.to_string(),
    })
}

/// Join the stage outputs into the collected shared state and per-run inputs.
fn assemble(
    core: &gob_check::Core,
    opts: &CheckOptions,
    (graph, built): (gob_symbols::SymbolGraph, gob_symbols::BuildStats),
    scan: ScanStage,
    stage: LedgerStage,
    (baseline_head, baseline_base): (Option<gob_rules::Baseline>, Option<gob_rules::Baseline>),
) -> Result<Collected<Frob>, CheckError> {
    let (root, entries, files) = (&core.root, &core.entries, &core.files);
    let ScanStage {
        roles,
        directives,
        findings: scan_findings,
        lock,
        docs,
        ..
    } = scan;
    let LedgerStage {
        clock,
        configured,
        ledger,
        ledger_error,
        ledger_missing,
    } = stage;
    let invariants = InvariantsConfig::load(root)?;

    let obligation_paths: BTreeSet<String> = graph
        .records()
        .filter(|r| matches!(r.symref.target(), Target::File))
        .map(|r| r.symref.path().to_owned())
        .chain(
            directives
                .iter()
                .filter_map(|d| files.path(d.span.file).map(str::to_owned)),
        )
        .collect();
    tracing::info!(
        files = entries.len(),
        symbols = graph.node_count(),
        directives = directives.len(),
        "inputs collected"
    );
    let test_sources = tests_target_sources(core, &directives, &graph);
    let ref_unsettled = unsettled_by_path(&directives, files, ledger.as_ref());
    let shared = FrobShared {
        ref_unsettled,
        ledger_tip: ledger.as_ref().map_or_else(String::new, |l| l.tip.clone()),
        obligation_paths,
        has_ledger: ledger.is_some(),
        unreadable: built.unreadable,
        malformed_projects: built.malformed_projects,
        roles,
        file_info: graph
            .files()
            .map(|(p, i)| (p.to_owned(), i.clone()))
            .collect(),
    };
    let (drift, now) = Inputs::drift_view(root);
    Ok(Collected {
        shared,
        inputs: FrobInputs {
            root: root.clone(),
            ack: Inputs {
                standings: Inputs::standings_view(root, &lock),
                drift,
                now,
                graph,
                lock,
                docs,
                files: files.clone(),
                moved: frob_ack::MovedMap::load(root),
                root: root.clone(),
            },
            directives,
            ledger,
            ledger_error,
            ledger_missing,
            test_capable_files: count_test_capable(&core.entries),
            invariants,
            tickets_configured: configured,
            changelog_exempt: opts.changelog_exempt,
            skip_tools: opts.skip_tools,
            unity: frob_obligations::enabled_pack(root),
            tool_ids: frob_obligations::tool_bound_ids(root),
            today: clock.today(),
            lease: opts.lease.clone(),
            doctor: std::sync::OnceLock::new(),
            milestone_eval: std::sync::OnceLock::new(),
            design_graph: std::sync::OnceLock::new(),
            test_sources,
            baseline_head,
            baseline_base,
            hand_moves: Vec::new(),
            by_file: std::sync::OnceLock::new(),
        },
        findings: scan_findings,
    })
}

#[cfg(test)]
mod group_tests {
    use super::*;

    fn scan(files: &mut FileInterner, path: &str, text: &str) -> Vec<DirectiveRecord> {
        let id = files.intern(path);
        let symbols = gob_symbols::FileSymbols {
            path: path.to_owned(),
            ..Default::default()
        };
        Scanner::new(&ScanConfig::default())
            .scan_in(id, Language::Rust, text, &symbols)
            .directives
    }

    // Pins ~AKMV3C3: a per-file check reads only its own file's directives, so the cold
    // file-rules stage is not O(files x directives).
    // frob:tests crates/frob-check/src/snapshot.rs::group_by_file
    #[test]
    fn group_by_file_gives_each_file_only_its_own_directives_in_order() {
        let mut files = FileInterner::new();
        let mut all = scan(
            &mut files,
            "a.rs",
            "// frob:todo T-0001
// frob:todo T-0002
",
        );
        all.extend(scan(
            &mut files,
            "b.rs",
            "// frob:todo T-0003
",
        ));
        assert!(
            all.len() >= 2,
            "fixture must yield directives: {}",
            all.len()
        );
        let grouped = group_by_file(&all);
        let total: usize = grouped.values().map(Vec::len).sum();
        assert_eq!(total, all.len(), "no directive is dropped or duplicated");
        for (file, records) in &grouped {
            assert!(records.iter().all(|d| d.span.file == *file));
            let expected: Vec<_> = all.iter().filter(|d| d.span.file == *file).collect();
            assert_eq!(records.iter().collect::<Vec<_>>(), expected, "source order");
        }
        assert!(grouped.len() >= 2 || all.iter().all(|d| d.span.file == all[0].span.file));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M936JEWGNZMAR0Y3W3BCBQF3
    // frob:tests crates/frob-check/src/snapshot.rs::ledger_roles
    #[test]
    fn a_ledger_dir_holding_source_code_is_not_trusted_as_ledger() {
        let roles = ledger_roles("src", ["src/lib.rs", "docs/a.md"].into_iter());
        assert!(roles.role("src/lib.rs").scans_directives());
    }

    // frob:ticket 01M9735G5QBY1BTE8EF6E1EX9D
    // frob:tests crates/frob-check/src/snapshot.rs::missing_ledger_why
    #[test]
    fn a_missing_ticket_branch_names_itself_and_the_init_remedy() {
        let err = frob_ledger::LedgerError::RefMissing {
            ref_name: "refs/heads/frob-tickets".to_owned(),
        };
        let why = missing_ledger_why(&err, "refs/heads/main");
        assert!(why.contains("`refs/heads/frob-tickets`"), "{why}");
        assert!(!why.contains("refs/heads/main"), "{why}");
        assert!(why.contains("frob init"), "{why}");
        assert_eq!(why.matches("E-LEDGER-REF-MISSING").count(), 0, "{why}");
    }

    // frob:ticket 01M936JEWGNZMAR0Y3W3BCBQF3
    // frob:tests crates/frob-check/src/snapshot.rs::ledger_roles
    #[test]
    fn a_ledger_dir_of_tickets_stays_ledger() {
        let roles = ledger_roles("tickets", ["tickets/A/ticket.md", "src/lib.rs"].into_iter());
        assert!(!roles.role("tickets/A/ticket.md").scans_directives());
    }
}
