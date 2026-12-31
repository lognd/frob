//! Accounting rules of frob: the COV, DOC, REF and INV subsets, the to-do rules
//! and exception handling (design: `docs/design/shared/rules.md section 2 and 4`, `rules.md`
//! sections 1, 2 and 6, `docs/design/shared/code-model.md section 6`).
//!
//! # Rules
//!
//! | Rule | Severity | Scope | Fires when |
//! |---|---|---|---|
//! | `COV001` | Warn | repo | a public function or method has no test reaching it |
//! | `COV003` | Error | alias | never emitted, see below |
//! | `COV004` | Error | repo | lcov coverage of a scope is under a `[[coverage.threshold]]` of [`CoverageConfig`] |
//! | `COV005` | Error | repo | a scope holds fewer unit test functions than a `[[testing.threshold]]` of [`TestingConfig`] |
//! | `TODO001` | Error | file | a comment carries a bare upper-case work marker |
//! | `TODO002` | Warn | repo | a `frob:todo` names a done or dropped ticket |
//! | `DOC001` | Warn | file | a public Rust item has no doc comment, or a public Python unit no docstring |
//! | `DOC002` | Error | file | a markdown link points at a missing path or heading |
//! | `DOC003` | Warn | repo | a document under `docs/` has no valid status header |
//! | `DOC006` | Warn | repo | a prose citation `x.md section N` or `x.md` plus an anchor names a missing file, section or anchor |
//! | `DOC007` | Error | repo | a `docs/` page that no link chain from the docs index or a root page reaches |
//! | `REF001` | Error | file | a `frob:ticket` names no ticket of the ledger |
//! | `INV001` | Warn | repo | `invariants/<slug>.md` has no `frob:invariant <slug>` in code |
//! | `INV002` | Error | repo | an import matches `forbid_imports` of [`InvariantsConfig`] |
//! | `EXC001` | Error | repo | an accept or defer carries a rejected reason |
//! | `EXC003` | Error | repo | a defer names a done or dropped ticket |
//! | `EXC005` | Warn | repo | an accept is unattested or its symbol changed since `frob ack` |
//! | `EXC007` | Error | repo | a defer names a ticket that does not exist |
//! | `MIR001` | Advisory | repo | no successful mirror run for N hours, or a recorded per-scope reason ([`mir001`]) |
//! | `EXC014` | Error | repo | a defer's `until` day has passed (the finding stands again) |
//! | `EXC016` | Error | repo | an accept names a rule at an Unresolved finding (it does not park it) |
//! | `EXC017` | Warn | repo | a native suppression of a tool-bound rule has no frob exception |
//!
//! The EXC numbers 001 to 007 follow the milestone-1 ticket (D36), not the stale and
//! reattest numbering of the exceptions design table; 014, 016 and 017 follow the table.
//!
//! # Per-file versus repo-level
//!
//! [`evaluate_file`] runs the per-file rules (`TODO001`, `DOC001`, `DOC002`,
//! `REF001`, `TICK006`) over one file's text; their result depends on that file alone
//! except where noted, so `frob check` may cache it by file digest.
//! `REF001` reads the ledger and `DOC002` reads the link targets on disk, so
//! those two must also fold their side inputs into the key: the file's
//! unsettled ticket references ([`unsettled_ticket_refs`]) and the target
//! digests. [`evaluate_repo`] runs the repo-level rules (`COV001`, `TODO002`,
//! `INV001`, `INV002`) over the whole graph; [`apply_exceptions`] then
//! suppresses findings and raises the `EXC*` findings. [`evaluate`] does all
//! three. Files evaluated are the graph's file nodes (Rust and markdown) plus
//! any file holding a directive (TOML among them).
//!
//! # COV003 and TEST001
//!
//! A `frob:tests` directive naming a missing test is one problem and gets one
//! finding. The owner is `frob-tests`, as `TEST001`
//! ([`frob_tests::test001`]). `COV003` stays declared as an alias
//! ([`COV003_ALIAS_OF`]) so references to the id resolve, but this crate never
//! emits it: the registry has no duplicate finding for one cause.
//!
//! # Exceptions
//!
//! `frob:accept <RULE> because="..."` and `frob:defer <RULE> because="..."
//! ticket=<ulid>` suppress findings of that rule whose span lies inside the
//! bound symbol (the whole file when bound to the file). A suppressed finding
//! is returned in [`Evaluation::suppressed`] with its [`gob_rules::Exception`],
//! never dropped. An exception stays in force even when it is itself flagged
//! (`EXC001`, `EXC003`, `EXC005`, `EXC007`), so the gate fails on the
//! exception, once. A defer whose `until` day (UTC, [`ObligationInputs::today`])
//! has passed stops suppressing and raises `EXC014`; `until` values holding a
//! `:` are metric targets and are not evaluated here. An accept never parks an
//! Unresolved finding: it raises `EXC016` and the finding stands.

mod collect;
mod comments;
mod config;
mod cov;
mod coverage;
mod doc;
mod doc_citation;
mod doc_orphan;
mod docstatus;
mod exc;
mod host;
mod inv;
mod legacy;
mod mir;
mod native;
mod refs;
pub mod rules;
mod sibling;
mod tick_paths;
pub mod tick_protect;
mod tickets;
mod todo;
mod unit_cases;
mod unity;
mod util;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use frob_ledger::Ledger;
use gob_directives::{DirectiveRecord, Dsl002};
use gob_languages::Language;
use gob_lock::LockFile;
use gob_rules::{Exception, Finding, Rule, RuleDecl, RuleId, RuleMeta};
use gob_symbols::{SymbolGraph, Target};
use gob_text::{FileId, FileInterner};

pub use collect::{CollectError, Collected, collect};
pub use config::{
    CoverageConfig, CoverageThreshold, ForbidImport, InvariantsConfig, TestingConfig,
    UnitCaseMinimum,
};
pub use gob_rules::Resolved;
pub use host::ObligationHost;
pub use legacy::{Doc001, Doc002, Exc014, Exc016, Exc017, Ref001, Tick006, Todo001};
pub use mir::{Mir001Reason, MirrorRunState, ScopeReason, mir001};
pub use native::tool_bound_ids;
pub use refs::unsettled_ticket_refs;
pub use rules::cov001::Cov001;
pub use rules::cov003::Cov003;
pub use rules::cov004::Cov004;
pub use rules::cov005::Cov005;
pub use rules::doc003::Doc003;
pub use rules::doc006::Doc006;
pub use rules::doc007::Doc007;
pub use rules::exc001::Exc001;
pub use rules::exc003::Exc003;
pub use rules::exc005::Exc005;
pub use rules::exc007::Exc007;
pub use rules::inv001::Inv001;
pub use rules::inv002::Inv002;
pub use rules::todo002::Todo002;
pub use sibling::{SiblingException, sibling_exception_findings};
pub use tick_paths::{tick006_ledger_file, tick006_reads_ledger};
pub use unity::{EnabledPack, enabled_pack, never_written_fields};
pub use util::is_frob_owned;

use tickets::Tickets;

/// The rule that owns the finding `COV003` would have produced.
pub const COV003_ALIAS_OF: &str = "TEST001";

/// Everything the rules read, borrowed from the caller's pipeline.
#[derive(Clone, Copy)]
pub struct ObligationInputs<'a> {
    /// Repository root; file text and link targets are read from here.
    pub root: &'a Path,
    /// The symbol graph.
    pub graph: &'a SymbolGraph,
    /// Every well-formed directive of every file.
    pub directives: &'a [DirectiveRecord],
    /// The current `frob.lock`.
    pub lock: &'a LockFile,
    /// The ticket ledger; without one the ticket-dependent rules stay silent.
    pub ledger: Option<&'a Ledger>,
    /// Resolves the `FileId`s inside the directive spans.
    pub files: &'a FileInterner,
    /// The `[invariants]` table.
    pub config: &'a InvariantsConfig,
    /// The UTC day `until=` dates are compared with, read once from the command's clock.
    pub today: gob_time::Day,
    /// Tool ids bound to frob rules by `[[check.tool]]` `id_map`s (see [`tool_bound_ids`]).
    pub tool_ids: &'a BTreeMap<String, RuleId>,
    /// The unity pack and its gate when the root config enables it, read once by the caller.
    pub unity: Option<&'a EnabledPack>,
    /// `--skip-tools`: tool-dependent findings (a missing coverage report) are unresolved, not errors.
    pub skip_tools: bool,
}

/// The outcome of a full evaluation.
#[derive(Debug, Clone)]
pub struct Evaluation {
    /// Findings left standing, including the `EXC*` findings, sorted by file and offset.
    pub findings: Vec<Finding>,
    /// Findings an exception suppressed, each with that exception.
    pub suppressed: Vec<(Finding, Exception)>,
    /// The caller's interner extended with every file a finding points into.
    pub files: FileInterner,
}

/// Lines of `findings` in file then offset order; spanless findings last.
fn sort_findings(findings: &mut [Finding], files: &FileInterner) {
    findings.sort_by_cached_key(|f| {
        (
            f.span.is_none(),
            f.span.and_then(|s| files.path(s.file)).map(str::to_owned),
            f.span.map(|s| u32::from(s.range.start())),
            f.rule.clone(),
        )
    });
}

/// The directives written in `path`, in source order.
fn directives_of<'a>(inputs: &ObligationInputs<'a>, path: &str) -> Vec<&'a DirectiveRecord> {
    inputs
        .directives
        .iter()
        .filter(|d| inputs.files.path(d.span.file) == Some(path))
        .collect()
}

/// Per-file rules over `text` with the file's own `directives`.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn file_rules(
    inputs: &ObligationInputs<'_>,
    tickets: &Tickets<'_>,
    file: FileId,
    path: &str,
    text: &str,
    directives: &[&DirectiveRecord],
) -> Vec<Finding> {
    let mut out = directive_rules(tickets, file, path, text, directives);
    out.extend(file_text_rules(inputs, file, path, text));
    out
}

/// The per-file rules about directives and the tickets they cite: todo001, ref001 and dsl002.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn directive_rules(
    tickets: &Tickets<'_>,
    file: FileId,
    path: &str,
    text: &str,
    directives: &[&DirectiveRecord],
) -> Vec<Finding> {
    let mut out = todo::todo001(file, path, text, directives);
    out.extend(refs::ref001(directives, tickets));
    out.extend(refs::dsl002_aliases(directives, tickets));
    out
}

/// The per-file rules about the file's own documentation and ticket paths: doc001, doc002 and tick006.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn file_text_rules(
    inputs: &ObligationInputs<'_>,
    file: FileId,
    path: &str,
    text: &str,
) -> Vec<Finding> {
    let mut out = doc::doc001(inputs.graph, file, path, text);
    out.extend(doc::doc002(inputs.root, file, path, text));
    // frob:ticket 01M3ZX86MA30ABW915Z943BQYB
    out.extend(tick_paths::tick006(file, path, text, inputs.ledger));
    out
}

/// The per-file rule metadata, in evaluation order.
// frob:ticket 01M3ZX86MA30ABW915Z943BQYB
fn file_rule_metas() -> [&'static RuleMeta; 6] {
    [
        Todo001.meta(),
        Doc001.meta(),
        Doc002.meta(),
        Ref001.meta(),
        Tick006.meta(),
        Dsl002.meta(),
    ]
}

// frob:ticket 01M9M2RP2P8YNMTH8Z4PVB66AW
/// Run the subject-status gate of every per-file rule over one file; returns the caveat findings and the rule ids examined.
fn examine_rules(
    file: FileId,
    path: &str,
    head: &[u8],
    text: &str,
    info: &gob_symbols::FileInfo,
    opaque: &mut BTreeMap<&'static str, (&'static RuleMeta, Vec<String>)>,
) -> (Vec<Finding>, Vec<&'static str>) {
    let binary = info.is_opaque() && gob_check::is_binary(path, head);
    let scanned = Language::detect(path).is_some();
    let mut out = Vec::new();
    let mut examined: Vec<&'static str> = Vec::new();
    for meta in file_rule_metas() {
        match gob_check::subject_status_for(info, meta, binary, scanned) {
            gob_check::SubjectStatus::Examine => {
                examined.push(meta.id);
                if let Some(why) = gob_check::hole_caveat(info, meta) {
                    // frob:ticket 01M4GKD8WNG2NW2VAR1MBP382J
                    out.push(match gob_check::locate_hole(path, text) {
                        Some(site) => {
                            gob_check::unresolved_finding_at(meta.id, file, path, &why, &site)
                        }
                        None => gob_check::unresolved_finding(meta, Some(file), path, &why),
                    });
                }
            }
            gob_check::SubjectStatus::NotApplicable(why) => {
                tracing::debug!(path, rule = meta.id, %why, "not applicable");
            }
            gob_check::SubjectStatus::Unresolved(why) => {
                tracing::info!(path, rule = meta.id, %why, "unresolved subject");
                if info.is_opaque() && is_frob_owned(path) {
                    tracing::debug!(path, rule = meta.id, "frob-owned opaque file not reported");
                } else if info.is_opaque() {
                    opaque
                        .entry(meta.id)
                        .or_insert((meta, Vec::new()))
                        .1
                        .push(path.to_owned());
                } else {
                    out.push(gob_check::unresolved_finding(meta, Some(file), path, &why));
                }
            }
        }
    }
    (out, examined)
}

/// Keep the findings whose rule may examine `path`; add Unresolved ones for the rest.
///
/// The same `subject_status` the `frob check` pipeline applies, for the
/// standalone [`evaluate`] path: `NotApplicable` rules drop their findings, an
/// opaque text file is collected into `opaque` (one aggregated finding per
/// rule), and a partial parse adds a caveat finding.
fn gate_file(
    inputs: &ObligationInputs<'_>,
    file: FileId,
    path: &str,
    head: &[u8],
    text: &str,
    found: Vec<Finding>,
    opaque: &mut BTreeMap<&'static str, (&'static RuleMeta, Vec<String>)>,
) -> Vec<Finding> {
    let Some(info) = inputs.graph.file_info(path) else {
        return found;
    };
    let (mut out, examined) = examine_rules(file, path, head, text, info, opaque);
    out.extend(
        found
            .into_iter()
            .filter(|f| examined.contains(&f.rule.as_str())),
    );
    out
}

/// The per-file rules (`TODO001`, `DOC001`, `DOC002`, `REF001`) over one file.
///
/// `file` is the id of `path` in the caller's interner and `text` its content.
/// Findings are raw: exceptions are applied by [`apply_exceptions`].
pub fn evaluate_file(
    inputs: &ObligationInputs<'_>,
    file: FileId,
    path: &str,
    text: &str,
) -> Vec<Finding> {
    let tickets = Tickets::new(inputs.ledger);
    let directives = directives_of(inputs, path);
    file_rules(inputs, &tickets, file, path, text, &directives)
}

/// Native `TODO001` over one file with no directives: the baseline the GRL benchmark times.
// frob:ticket 01MADZH6318A3GJQQ393GVDBC9
#[must_use]
pub fn evaluate_todo001(file: FileId, path: &str, text: &str) -> Vec<Finding> {
    todo::todo001(file, path, text, &[])
}

/// A host over bare `inputs`, so the declared repo rules run without a product (no ledger facts).
struct Standalone<'a>(&'a ObligationInputs<'a>);

impl ObligationHost for Standalone<'_> {
    fn obligations(&self) -> ObligationInputs<'_> {
        *self.0
    }
}

/// `COV001` and `TODO002`, the declared rules whose findings carry span ranges, run over `inputs`; new files are interned into `files`.
fn evaluate_located_repo(inputs: &ObligationInputs<'_>, files: &mut FileInterner) -> Vec<Finding> {
    let host = Standalone(inputs);
    let mut out: Vec<Finding> = gob_rules::run_repo(&rules::cov001::Cov001, &host)
        .into_iter()
        .map(|e| e.into_located_finding(<rules::cov001::Cov001 as RuleDecl>::DEF, files))
        .collect();
    out.extend(
        gob_rules::run_repo(&rules::todo002::Todo002, &host)
            .into_iter()
            .map(|e| e.into_located_finding(<rules::todo002::Todo002 as RuleDecl>::DEF, files)),
    );
    out
}

/// Every repo-level rule (`COV001`, `COV004`, `COV005`, `DOC003`, `DOC006`, `DOC007`, `TODO002`, `INV001`, `INV002`, `UNITY001`-`UNITY004`); new files are interned into `files`.
///
/// Findings are raw: exceptions are applied by [`apply_exceptions`].
pub fn evaluate_repo(inputs: &ObligationInputs<'_>, files: &mut FileInterner) -> Vec<Finding> {
    let mut out = evaluate_located_repo(inputs, files);
    out.extend(inv::inv001(inputs.graph, inputs.directives, files));
    out.extend(inv::inv002(inputs.root, inputs.graph, inputs.config, files));
    out.extend(coverage::cov004(inputs.root, files, inputs.skip_tools));
    // frob:ticket 01M5HT58NK23KQMMVXD1FZ0R2D
    out.extend(unit_cases::cov005(inputs, files));
    // frob:ticket 01M4H0RKJHHWWT0XC17W5JD1VG
    out.extend(docstatus::doc003(inputs.root, files));
    // frob:ticket 01M4H0RE1Q9A1M47ZT7Q1ZG43K
    out.extend(doc_citation::doc006(
        inputs.root,
        &inputs.config.external_citations,
        files,
    ));
    // frob:ticket 01M67VEKBESFK2C23JMXV82RW9
    out.extend(doc_orphan::doc007(inputs.root, files));
    // frob:ticket 01M44YQZ1A507E2J3JETAWMMAV
    out.extend(unity::unity001(inputs.root, inputs.unity, files));
    out.extend(unity::unity002(inputs.root, inputs.unity, files));
    out.extend(unity::unity003(inputs.root, inputs.unity, files));
    // frob:ticket 01M5FRZGDQ88QYMF8R547WNTP3
    out.extend(unity::unity004(
        inputs.root,
        inputs.graph,
        inputs.unity,
        files,
    ));
    // frob:ticket 01M3Z713C4RW0T6XK1ZB7VH1B4
    // Every exception counts, expired ones included: this result is cached by file digests, which
    // do not change when the day does, and an expired defer already raises EXC014.
    let bound: Vec<_> = exc::collect(inputs.graph, inputs.directives, files)
        .into_iter()
        .map(|b| b.inner)
        .collect();
    out.extend(native::exc017(
        inputs.root,
        inputs.graph,
        files,
        inputs.tool_ids,
        &bound,
    ));
    out
}

/// Test-capable source files `COV001` examined in `graph` (its subject count for `must_measure`).
pub fn cov001_subjects(graph: &SymbolGraph) -> usize {
    cov::test_capable_files(graph)
}

/// Suppress the findings of `raw` that an accept or defer covers and add the `EXC*` findings.
///
/// `raw` may hold findings of any product's rules: an exception matches by
/// rule id and span, so `frob check` passes the union of every rule's output.
/// `files` must resolve every span in `raw` and in the directives.
pub fn apply_exceptions(
    inputs: &ObligationInputs<'_>,
    files: &FileInterner,
    raw: Vec<Finding>,
) -> Resolved {
    let tickets = Tickets::new(inputs.ledger);
    let mut resolved = exc::resolve(
        inputs.graph,
        inputs.lock,
        inputs.directives,
        files,
        &tickets,
        inputs.today,
        raw,
    );
    sort_findings(&mut resolved.findings, files);
    resolved
}

/// Run the per-file rules over `paths`, gating each file and folding opaque files into one finding per rule.
fn per_file_findings(
    inputs: &ObligationInputs<'_>,
    tickets: &Tickets<'_>,
    by_path: &HashMap<&str, Vec<&DirectiveRecord>>,
    paths: BTreeSet<&str>,
    files: &mut FileInterner,
) -> Vec<Finding> {
    let mut raw = Vec::new();
    let mut opaque: BTreeMap<&'static str, (&'static RuleMeta, Vec<String>)> = BTreeMap::new();
    // Git-normalized content: the same normal form the cache keys and symbol offsets use.
    let content = gob_walk::ContentSource::locate(inputs.root);
    for path in paths {
        let Ok(bytes) = content.with_reader(|r| r.read(path)) else {
            tracing::warn!(path, "unreadable file skipped by per-file rules");
            continue;
        };
        let Ok(text) = String::from_utf8(bytes.clone()) else {
            tracing::debug!(path, "non-utf8 file skipped by per-file rules");
            continue;
        };
        let file = files.intern(path);
        let directives = by_path.get(path).map_or(&[][..], Vec::as_slice);
        let found = file_rules(inputs, tickets, file, path, &text, directives);
        let head = &bytes[..bytes.len().min(4096)];
        raw.extend(gate_file(
            inputs,
            file,
            path,
            head,
            &text,
            found,
            &mut opaque,
        ));
    }
    for (meta, opaque_files) in opaque.into_values() {
        let names: Vec<&str> = opaque_files.iter().map(String::as_str).collect();
        raw.push(gob_check::opaque_finding(meta, &names));
    }
    raw
}

/// Evaluate every rule of this crate over the repository and apply exceptions.
pub fn evaluate(inputs: &ObligationInputs<'_>) -> Evaluation {
    let mut files = inputs.files.clone();
    let tickets = Tickets::new(inputs.ledger);
    if inputs.ledger.is_none() {
        tracing::info!("no ledger: REF001, TODO002, EXC003 and EXC007 are not evaluated");
    }
    let mut by_path: HashMap<&str, Vec<&DirectiveRecord>> = HashMap::new();
    for d in inputs.directives {
        if let Some(p) = inputs.files.path(d.span.file) {
            by_path.entry(p).or_default().push(d);
        }
    }
    let paths: BTreeSet<&str> = inputs
        .graph
        .records()
        .filter(|r| matches!(r.symref.target(), Target::File))
        .map(|r| r.symref.path())
        .chain(by_path.keys().copied())
        .collect();
    let mut raw = per_file_findings(inputs, &tickets, &by_path, paths, &mut files);
    raw.extend(evaluate_repo(inputs, &mut files));
    let Resolved {
        mut findings,
        suppressed,
    } = exc::resolve(
        inputs.graph,
        inputs.lock,
        inputs.directives,
        &files,
        &tickets,
        inputs.today,
        raw,
    );
    sort_findings(&mut findings, &files);
    tracing::info!(
        findings = findings.len(),
        suppressed = suppressed.len(),
        "obligations evaluated"
    );
    Evaluation {
        findings,
        suppressed,
        files,
    }
}
