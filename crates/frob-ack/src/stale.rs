//! `frob stale`: every stale lock row and unacked tutorial topic in one read-only list, each
//! with the exact `frob ack` command to run (drift-lock-v2.md section 4.1).

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB

use std::collections::BTreeMap;
use std::path::Path;

use gob_cli::clap::ArgMatches;
use gob_cli::{Cli, CliError, Command, Context, Outcome, Payload};
use gob_git::Repo;
use gob_lock::LockFile;
use gob_symbols::Symref;
use schemars::JsonSchema;
use serde::Serialize;

use crate::cmd::root_of;
use crate::error::AckError;
use crate::eval::{ack_command, drifted_facets};
use crate::inputs::{Inputs, PRODUCT};
use crate::pins::{PinState, pins};

/// How many first-parent commits `--diff` walks back to find the commit that recorded a row.
const DIFF_WALK: usize = 400;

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
    /// `error`.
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
            item(&key, "doc-code", "drift", "DRIFT001", list, side, age)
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
                "DRIFT003",
                vec!["sig"],
                "code",
                age,
            ));
        }
    }
    out
}

fn item(
    id: &str,
    class: &str,
    kind: &str,
    rule: &str,
    facets: Vec<&str>,
    side: &str,
    age_days: Option<i64>,
) -> StaleItem {
    StaleItem {
        id: id.to_owned(),
        class: class.to_owned(),
        kind: kind.to_owned(),
        rule: rule.to_owned(),
        stale_facets: facets.into_iter().map(str::to_owned).collect(),
        side: side.to_owned(),
        age_days,
        severity: "error".to_owned(),
        ack_command: ack_command(id),
        regen_command: None,
        ticket: None,
    }
}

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
                "DRIFT005",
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
                    "DRIFT001",
                    vec!["file"],
                    "doc",
                    age,
                ));
            }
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
    let diff = similar::TextDiff::from_lines(&then, &now);
    let body = diff
        .unified_diff()
        .context_radius(3)
        .header(
            &format!("{path} @ {short} (acked)"),
            &format!("{path} (work tree)"),
        )
        .to_string();
    Ok(if body.is_empty() {
        format!(
            "{path} is unchanged since {short}; the stale facet is in a bound section or in the code it names\n"
        )
    } else {
        body
    })
}

/// List every stale link and unacked tutorial topic, with the `frob ack` command to copy.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "stale",
    next = "ack <path> --reason \"<why>\"",
    topic = "menu",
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
        help = "Only this class: doc-code, code or tutorial"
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
                issues: Vec::new(),
                diff: Some(text.clone()),
            };
            return Ok(Payload::new(data).with_rendered(text.lines().map(str::to_owned).collect()));
        }
        let mut stale = stale_items(&inputs, &ctx.clock.now().precise());
        if let Some(class) = &self.class {
            if !["doc-code", "code", "tutorial"].contains(&class.as_str()) {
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
        Ok(Payload::new(StaleData {
            schema: SCHEMA_ID.to_owned(),
            ok: stale.is_empty(),
            count: stale.len(),
            stale,
            issues,
            diff: None,
        }))
    }
}

/// Registers the verb on `cli`.
pub fn register(cli: Cli) -> Cli {
    cli.register::<Stale>()
}
