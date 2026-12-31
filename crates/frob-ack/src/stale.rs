//! `frob stale`: every stale lock row and unacked tutorial topic in one read-only list, each
//! with the exact `frob ack` command to run (drift-lock-v2.md section 4.1).

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB

use std::collections::BTreeMap;
use std::path::Path;

use gob_cli::clap::ArgMatches;
use gob_cli::{Cli, CliError, Command, Context, Outcome, Payload};
use gob_git::Repo;
use gob_lock::LockFile;
use gob_rules::{RuleDecl, RuleDef, Severity};
use gob_symbols::Symref;
use schemars::JsonSchema;
use serde::Serialize;

use crate::cmd::root_of;
use crate::error::AckError;
use crate::eval::{ack_command, drifted_facets};
use crate::inputs::{Inputs, PRODUCT};
use crate::pins::{PinState, pins};
use crate::rules::drift001::Drift001;
use crate::rules::drift003::Drift003;
use crate::rules::drift005::Drift005;

/// How many first-parent commits `--diff` walks back to find the commit that recorded a row.
const DIFF_WALK: usize = 400;

/// The classes of stale items.
const CLASSES: [&str; 3] = ["doc-code", "code", "tutorial"];

/// The schema id of `frob stale --json` data.
pub const SCHEMA_ID: &str = "frob.stale/1";

/// One stale lock row or unacked topic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct StaleItem {
    /// The anchor: a symref, or the path of a tutorial topic. Also the `--diff` argument.
    pub id: String,
    /// `doc-code` (a `frob:doc` binding), `code` (a signature with no binding) or `tutorial`.
    pub class: String,
    /// `drift` (the row no longer matches) or `missing` (there is no row).
    pub kind: String,
    /// The rule that reports it: DRIFT001, DRIFT003 or DRIFT005.
    pub rule: String,
    /// The facets that changed (`sig`, `body`, `doc`, `attr`, `target`; `file` for a topic).
    pub stale_facets: Vec<String>,
    /// Which side moved: `code`, `doc` or `both`.
    pub side: String,
    /// Days since the row was recorded (`null` for a missing row).
    pub age_days: Option<i64>,
    /// The severity the row has now: the reporting rule's own, or the DRIFT008 age-ladder rung when the class has one and the row has reached it (`error` or `unresolved`).
    pub severity: String,
    /// The command that clears it once the change is read.
    pub ack_command: String,
    /// The command that regenerates a derived file (always `null`: derived files are GEN001's).
    pub regen_command: Option<String>,
    /// The ledger ticket on the row (`null`: rows carry none yet).
    pub ticket: Option<String>,
}

/// One `CODE message` line of the text view (the shape the CLI lists under `issues`).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct StaleIssue {
    /// The rule id.
    pub code: String,
    /// The anchor, what changed and the fix.
    pub message: String,
}

/// Output of `stale`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct StaleData {
    /// The schema id, [`SCHEMA_ID`].
    pub schema: String,
    /// False when anything is stale (exit 1).
    pub ok: bool,
    /// Number of stale items.
    pub count: usize,
    /// The stale items, oldest first, missing rows last.
    pub stale: Vec<StaleItem>,
    // frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
    /// Per class with a stale item: the digest `frob ack --class C --reviewed-set D` must be given, over the sorted `(id, current digest)` list of that class.
    pub set_digests: BTreeMap<String, String>,
    /// The same items as `CODE message` lines.
    pub issues: Vec<StaleIssue>,
    /// With `--diff`: the unified diff of the anchor's file from the ack commit to the work tree.
    pub diff: Option<String>,
}

fn days_between(then: &str, now: &str) -> Option<i64> {
    let (a, b) = (
        then.parse::<jiff::Timestamp>().ok()?,
        now.parse::<jiff::Timestamp>().ok()?,
    );
    Some((b.as_second() - a.as_second()).div_euclid(86_400))
}

/// The `frob:doc` bindings and unbound signatures whose row no longer matches.
fn symbol_items(inputs: &Inputs, now: &str) -> Vec<StaleItem> {
    let mut facets: BTreeMap<String, Vec<&'static str>> = BTreeMap::new();
    let mut covered = std::collections::HashSet::new();
    for d in &inputs.docs {
        let key = d.symbol.to_string();
        covered.insert(key.clone());
        if let Some(entry) = inputs.lock.entries.get(&key) {
            let found = drifted_facets(inputs, d, entry);
            if !found.is_empty() {
                let list = facets.entry(key).or_default();
                for (facet, _) in found {
                    if !list.contains(&facet) {
                        list.push(facet);
                    }
                }
            }
        }
    }
    let mut out: Vec<StaleItem> = facets
        .into_iter()
        .map(|(key, list)| {
            let doc_moved = list.contains(&"target");
            let code_moved = list.iter().any(|f| *f != "target");
            let side = match (code_moved, doc_moved) {
                (true, true) => "both",
                (true, false) => "code",
                _ => "doc",
            };
            let age = inputs
                .lock
                .entries
                .get(&key)
                .and_then(|e| days_between(&e.acked_at, now));
            item(&key, "doc-code", "drift", Drift001::DEF, list, side, age)
        })
        .collect();
    for (key, entry) in &inputs.lock.entries {
        if covered.contains(key) {
            continue;
        }
        let moved = Symref::parse(key)
            .ok()
            .and_then(|s| inputs.graph.get(&s))
            .is_some_and(|r| r.digests.sig.to_string() != entry.sig);
        if moved {
            let age = days_between(&entry.acked_at, now);
            out.push(item(
                key,
                "code",
                "drift",
                Drift003::DEF,
                vec!["sig"],
                "code",
                age,
            ));
        }
    }
    out
}

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB
/// The lowercase word `frob stale --json` prints for a rule severity.
const fn severity_word(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Unresolved => "unresolved",
    }
}

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB
fn item(
    id: &str,
    class: &str,
    kind: &str,
    rule: &'static RuleDef,
    facets: Vec<&str>,
    side: &str,
    age_days: Option<i64>,
) -> StaleItem {
    StaleItem {
        id: id.to_owned(),
        class: class.to_owned(),
        kind: kind.to_owned(),
        rule: rule.id.to_owned(),
        stale_facets: facets.into_iter().map(str::to_owned).collect(),
        side: side.to_owned(),
        age_days,
        severity: severity_word(rule.severity).to_owned(),
        ack_command: ack_command(id),
        regen_command: None,
        ticket: None,
    }
}

// frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
/// The digest of a stale set: blake3 over the sorted `(id, current facet digests)` lines, so the
/// digest changes when any listed anchor is edited again or the set gains or loses a row.
pub(crate) fn set_digest(inputs: &Inputs, items: &[&StaleItem]) -> String {
    let bindings = crate::ack::bindings_by_symbol(inputs);
    let mut ids: Vec<&StaleItem> = items.to_vec();
    ids.sort_by(|a, b| a.id.cmp(&b.id));
    let mut h = blake3::Hasher::new();
    for i in ids {
        let now = Symref::parse(&i.id)
            .ok()
            .and_then(|s| inputs.graph.get(&s))
            .map_or_else(
                || "(gone)".to_owned(),
                |rec| {
                    let cur = crate::ack::current_of(inputs, &bindings, rec);
                    crate::review::packet(&i.id, &cur, None, "", None).fingerprint
                },
            );
        h.update(i.id.as_bytes());
        h.update(b"\0");
        h.update(now.as_bytes());
        h.update(b"\n");
    }
    h.finalize().to_hex().to_string()
}

fn by_class(items: &[StaleItem]) -> BTreeMap<String, Vec<&StaleItem>> {
    let mut m: BTreeMap<String, Vec<&StaleItem>> = BTreeMap::new();
    for i in items {
        m.entry(i.class.clone()).or_default().push(i);
    }
    m
}

// frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
/// The id every row of one batch ack records: the first 16 characters of the reviewed-set digest,
/// so the rows name the exact set that was read.
// frob:ticket 01MAHCT7DW41TZ6TQED734A3N3
pub(crate) fn batch_id(digest: &str) -> String {
    digest.chars().take(16).collect()
}

// frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
/// The anchors `frob ack --class CLASS --reviewed-set DIGEST` acks: every stale item of the class,
/// provided `digest` is the set digest `frob stale --json` printed for it. A set that moved since
/// it was read (a row added, cleared or edited again) is refused, so the set acked is the set read.
///
/// # Errors
///
/// [`AckError::Usage`] for an unknown class, an empty set or a digest that no longer matches.
pub(crate) fn batch_targets(
    root: &Path,
    class: &str,
    digest: &str,
) -> Result<Vec<String>, AckError> {
    if !CLASSES.contains(&class) {
        return Err(AckError::Usage(format!(
            "unknown class `{class}`; classes are doc-code, code and tutorial"
        )));
    }
    let inputs = Inputs::collect(root)?;
    let items = stale_items(&inputs, "");
    let set: Vec<&StaleItem> = items.iter().filter(|i| i.class == class).collect();
    if set.is_empty() {
        return Err(AckError::Usage(format!(
            "no stale {class} row to ack; `frob stale --class {class}` lists none"
        )));
    }
    let now = set_digest(&inputs, &set);
    if now != digest {
        let ids: Vec<&str> = set.iter().map(|i| i.id.as_str()).collect();
        tracing::info!(class, given = digest, now = %now, "reviewed-set mismatch");
        return Err(AckError::Usage(format!(
            "--reviewed-set {digest} is not the digest of the stale {class} set now ({n} rows: {ids}); the set changed or was not the one read. Re-read `frob stale --class {class} --json` (data.set_digests.{class} is {now}), review it, then re-run",
            n = set.len(),
            ids = ids.join(", ")
        )));
    }
    Ok(set.iter().map(|i| i.id.clone()).collect())
}

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0
/// Every stale item of `inputs` at time `now` (RFC 3339), oldest first and missing rows last.
pub fn stale_items(inputs: &Inputs, now: &str) -> Vec<StaleItem> {
    if inputs.lock.is_stale() {
        return Vec::new();
    }
    let mut out = symbol_items(inputs, now);
    for p in pins(&inputs.graph, &inputs.lock) {
        match p.state {
            PinState::Live => {}
            PinState::Missing => out.push(item(
                &p.path,
                "tutorial",
                "missing",
                Drift005::DEF,
                vec![],
                "doc",
                None,
            )),
            PinState::Stale { acked_at, .. } => {
                let age = days_between(&acked_at, now);
                out.push(item(
                    &p.path,
                    "tutorial",
                    "drift",
                    Drift001::DEF,
                    vec!["file"],
                    "doc",
                    age,
                ));
            }
        }
    }
    for i in &mut out {
        if let Some(st) = crate::age::standing(inputs, i, now) {
            severity_word(st.severity).clone_into(&mut i.severity);
        }
    }
    out.sort_by(|a, b| (b.age_days, &a.id).cmp(&(a.age_days, &b.id)));
    out
}

fn line_of(i: &StaleItem) -> String {
    let age = i
        .age_days
        .map_or_else(|| "-".to_owned(), |d| format!("{d}d"));
    let what = if i.kind == "missing" {
        "no lock row".to_owned()
    } else {
        format!("{} changed", i.stale_facets.join(", "))
    };
    format!(
        "{} {} ({}, {age}): {what}; fix: {}; diff: frob stale --diff {}",
        i.class, i.id, i.side, i.ack_command, i.id
    )
}

fn diff_path(id: &str) -> &str {
    id.split_once("::").map_or(id, |(path, _)| path)
}

/// The commit that recorded the row of `id`: the oldest first-parent commit whose lock row equals today's.
fn ack_commit(repo: &Repo, id: &str, row: &gob_lock::LockEntry) -> Option<String> {
    let lock = gob_lock::file_name(PRODUCT);
    let mut found = None;
    for c in repo.first_parent_commits("HEAD", DIFF_WALK).ok()? {
        let rev = c.id.to_string();
        let same = repo
            .read_blob_at(&rev, &lock)
            .ok()
            .flatten()
            .and_then(|b| LockFile::from_toml(&String::from_utf8_lossy(&b)).ok())
            .is_some_and(|l| l.entries.get(id) == Some(row));
        if !same {
            break;
        }
        found = Some(rev);
    }
    found
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The unified diff of the file behind `id` from the commit that recorded its row to the work tree.
fn diff_of(root: &Path, id: &str, lock: &LockFile) -> Result<String, AckError> {
    let path = diff_path(id);
    let row = lock.entries.get(id).ok_or_else(|| AckError::Resolve {
        input: id.to_owned(),
        source: gob_symbols::ResolveError::NotFound(id.to_owned()),
    })?;
    let now = std::fs::read_to_string(root.join(path)).map_err(|source| AckError::Io {
        path: root.join(path),
        source,
    })?;
    let repo = Repo::discover(root)?;
    let Some(rev) = ack_commit(&repo, id, row) else {
        return Ok(format!(
            "no commit within the last {DIFF_WALK} records this row; row recorded {} by {}\n",
            row.acked_at, row.acked_by
        ));
    };
    let then = repo
        .read_blob_at(&rev, path)?
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let short = rev.get(..10).unwrap_or(&rev);
    Ok(unified_body(path, short, &then, &now))
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The unified diff of `then` against `now` for `path`, or a note that nothing changed since `short`.
fn unified_body(path: &str, short: &str, then: &str, now: &str) -> String {
    let body = similar::TextDiff::from_lines(then, now)
        .unified_diff()
        .context_radius(3)
        .header(
            &format!("{path} @ {short} (acked)"),
            &format!("{path} (work tree)"),
        )
        .to_string();
    if body.is_empty() {
        format!(
            "{path} is unchanged since {short}; the stale facet is in a bound section or in the code it names\n"
        )
    } else {
        body
    }
}

/// List every stale link and unacked tutorial topic, with the `frob ack` command to copy.
// frob:ticket 01MAH8C68DQV874P7SWN517A6N
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "stale",
    next = "ack <path> --reason \"<why>\"",
    topic = "drift",
    example = "stale",
    product = "frob",
    read_only,
    idempotent = true,
    exits(ok, negative, usage, internal)
)]
pub struct Stale {
    class: Option<String>,
    diff: Option<String>,
}

/// The flags of `stale`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct StaleArgs {
    #[arg(
        long,
        value_name = "CLASS",
        help = "Only this class: doc-code, code or tutorial; with --json, data.set_digests.<class> is what `frob ack --class C --reviewed-set D` takes to ack the whole class in one commit"
    )]
    class: Option<String>,
    #[arg(
        long,
        value_name = "ID",
        help = "Print the diff of one listed anchor from the commit that acked it to the work tree"
    )]
    diff: Option<String>,
}

impl Command for Stale {
    type Data = StaleData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<StaleArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<StaleArgs>(m)?;
        Ok(Self {
            class: a.class,
            diff: a.diff,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<StaleData> {
        let root = root_of(ctx);
        let inputs = Inputs::collect(&root)?;
        if let Some(id) = &self.diff {
            let text = diff_of(&root, id, &inputs.lock)?;
            let data = StaleData {
                schema: SCHEMA_ID.to_owned(),
                ok: true,
                count: 0,
                stale: Vec::new(),
                set_digests: BTreeMap::new(),
                issues: Vec::new(),
                diff: Some(text.clone()),
            };
            return Ok(Payload::new(data).with_rendered(text.lines().map(str::to_owned).collect()));
        }
        let mut stale = stale_items(&inputs, &ctx.clock.now().precise());
        if let Some(class) = &self.class {
            if !CLASSES.contains(&class.as_str()) {
                return Err(CliError::Usage(format!(
                    "unknown class `{class}`; classes are doc-code, code and tutorial"
                )));
            }
            stale.retain(|i| &i.class == class);
        }
        let issues = stale
            .iter()
            .map(|i| StaleIssue {
                code: i.rule.clone(),
                message: line_of(i),
            })
            .collect();
        tracing::info!(count = stale.len(), "frob stale");
        let set_digests = by_class(&stale)
            .into_iter()
            .map(|(c, v)| (c, set_digest(&inputs, &v)))
            .collect();
        Ok(Payload::new(StaleData {
            schema: SCHEMA_ID.to_owned(),
            ok: stale.is_empty(),
            count: stale.len(),
            stale,
            set_digests,
            issues,
            diff: None,
        }))
    }
}

/// Registers the verb on `cli`.
pub fn register(cli: Cli) -> Cli {
    cli.register::<Stale>()
}
