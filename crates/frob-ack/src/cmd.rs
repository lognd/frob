//! The `ack`, `graph why` and `graph list` verbs.

use std::collections::BTreeMap;
use std::path::PathBuf;

use gob_cli::clap::ArgMatches;
use gob_cli::{Cli, CliError, Command, Context, Outcome, Payload};
use gob_git::Repo;
use gob_symbols::{SymbolRecord, Symref};
use gob_walk::ContentSource;
use schemars::JsonSchema;
use serde::Serialize;

use crate::ack::{AckOptions, ack_with, plan_ack_with, revoke_with};
use crate::error::AckError;
use crate::eval::{Raw, raw_all};
use crate::inputs::{Inputs, section_digest};

/// Adds the frob-ack verbs to a product root.
pub fn register(cli: Cli) -> Cli {
    crate::stale::register(cli)
        .register::<Ack>()
        .register::<GraphWhy>()
        .register::<GraphAffects>()
}

/// The work tree root containing `ctx.cwd`, else `ctx.cwd`.
pub(crate) fn root_of(ctx: &Context) -> PathBuf {
    Repo::discover(&ctx.cwd)
        .ok()
        .and_then(|r| r.work_dir().map(std::path::Path::to_path_buf))
        .unwrap_or_else(|| ctx.cwd.clone())
}

/// Output of `ack`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AckData {
    /// Symrefs whose lock entry was added or changed.
    pub acked: Vec<String>,
    /// The commit that recorded the lock, when one was made.
    pub commit: Option<String>,
    /// The branch committed on.
    pub branch: Option<String>,
    /// The lock file, repo-relative.
    pub lock_file: String,
    /// True when nothing was written because of `--dry-run`.
    pub dry_run: bool,
    // frob:ticket 01MA5DE7VZ6XPRTG5Q2SYJ016Y
    /// The reviewer principal recorded on the rows (`agent:NAME`); absent for a self-ack.
    pub reviewer: Option<String>,
    /// The digest of the review packet: what the rows record.
    pub review_digest: Option<String>,
    /// The packet a reviewer reads, present on `--dry-run` when rows would be written.
    pub review_packet: Option<String>,
    /// Working-tree `[drift.*]` tier downgrades that were ignored in favour of the base ref's.
    pub downgrades: Vec<String>,
    // frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
    /// The row `--revoke` revoked; absent for an ack.
    pub revoked: Option<String>,
}

/// Acknowledge symbols: record their digests in frob.lock and commit it on the current branch.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ack",
    next = "check",
    topic = "ratchet",
    example = "ack <symref> --reason \"<why>\"",
    product = "frob",
    dry_run,
    exits(ok, usage, refused, internal)
)]
pub struct Ack {
    targets: Vec<String>,
    all: bool,
    reason: Option<String>,
    review: bool,
    reviewer: Option<String>,
    verdict: Option<PathBuf>,
    base_ref: Option<String>,
    ticket: Option<String>,
    revoke: Option<String>,
    class: Option<String>,
    reviewed_set: Option<String>,
    until: Option<String>,
}

/// The flags of `ack`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct AckArgs {
    #[arg(
        num_args = 0..,
        value_name = "SYMREF|PATH",
        help = "Symbols to acknowledge; a path means every symbol in the file; `adopt:ADOPT003` dismisses an adoption gap (needs --reason; `frob next --all` lists the gaps)"
    )]
    targets: Vec<String>,
    #[arg(long, help = "Re-ack every acked symbol and every frob:doc binding")]
    all: bool,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Why the current state is acknowledged"
    )]
    reason: Option<String>,
    // frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
    #[arg(
        long,
        help = "Have the [review] runner of the base ref's frob.toml review it; a row is written only on an approving verdict"
    )]
    review: bool,
    #[arg(
        long,
        value_name = "NAME",
        help = "The listed reviewer the verdict is from (default: [review] reviewer); a row at tier dual needs a second run by another listed reviewer whose model of record differs"
    )]
    reviewer: Option<String>,
    #[arg(
        long,
        value_name = "FILE",
        help = "A verdict document from an external reviewer, judged like the runner's"
    )]
    verdict: Option<PathBuf>,
    #[arg(
        long,
        value_name = "REF",
        help = "The ref whose frob.toml floors the drift tiers (default: [check] base)"
    )]
    base_ref: Option<String>,
    // frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
    #[arg(
        long,
        value_name = "ID",
        help = "The ledger ticket this ack answers, recorded on each row written; DRIFT007 fires when it is missing or (at tier review or above) closed"
    )]
    ticket: Option<String>,
    #[arg(
        long,
        value_name = "KEY",
        conflicts_with_all = ["targets", "all", "review", "verdict", "ticket"],
        help = "Revoke the approval on lock row KEY (needs --reason); DRIFT005 reports it until a reviewer or a higher tier re-acks"
    )]
    revoke: Option<String>,
    #[arg(
        long,
        value_name = "CLASS",
        requires = "reviewed_set",
        help = "Batch: the class (doc-code, code or tutorial) whose whole stale set `--reviewed-set` acks"
    )]
    class: Option<String>,
    #[arg(
        long,
        value_name = "DIGEST",
        requires = "class",
        conflicts_with_all = ["targets", "all", "revoke"],
        help = "Batch: ack every stale row of --class in one commit; DIGEST is data.set_digests.<class> from `frob stale --class C --json`, so the set acked is the set read (refused when the set moved)"
    )]
    reviewed_set: Option<String>,
    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    #[arg(
        long,
        value_name = "YYYY-MM-DD",
        help = "With `adopt:ADOPT...`: the dismissal lapses after this day (default: until the gap's inputs change)"
    )]
    until: Option<String>,
}

/// True when any of `targets` names an adoption gap (`adopt:ADOPT003`).
// frob:ticket 01MAHAT23FWEHQSAM27D8BPH8R
fn has_adopt_target(targets: &[String]) -> bool {
    targets.iter().any(|t| crate::adopt::is_adopt_target(t))
}

/// Whether a dismissal is recorded as an agent's: the audience is an agent, a marker is set, or stdin is not a terminal.
/// A piped stdout alone does not make an agent, so a person capturing the envelope stays `human:`.
// frob:ticket 01MAHG901705520QX5MK0JM4X3
fn dismissal_is_agent(audience: gob_rules::Audience, presence: &gob_cli::Presence) -> bool {
    audience == gob_rules::Audience::Agent
        || !presence.stdin_tty
        || !presence.agent_markers.is_empty()
}

impl Ack {
    /// `frob ack adopt:ADOPTnnn ...`: records the adoption dismissals and reports them.
    // frob:ticket 01MAHAT23FWEHQSAM27D8BPH8R
    // frob:ticket 01MAHG901705520QX5MK0JM4X3
    fn dismiss_gaps(&self, root: &std::path::Path, ctx: &Context) -> Outcome<AckData> {
        let agent = dismissal_is_agent(ctx.audience, &gob_cli::Presence::detect());
        let out = crate::adopt::dismiss(
            root,
            &self.targets,
            self.reason.as_deref(),
            self.until.as_deref(),
            ctx.clock.now(),
            agent,
            ctx.dry_run,
        )?;
        Ok(Payload::new(AckData {
            acked: out.acked,
            commit: out.commit,
            branch: out.branch,
            lock_file: out.lock_file,
            dry_run: ctx.dry_run,
            reviewer: None,
            review_digest: None,
            review_packet: None,
            downgrades: Vec::new(),
            revoked: None,
        }))
    }
}

impl Command for Ack {
    type Data = AckData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<AckArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<AckArgs>(m)?;
        Ok(Self {
            targets: a.targets,
            all: a.all,
            reason: a.reason,
            review: a.review,
            reviewer: a.reviewer,
            verdict: a.verdict,
            base_ref: a.base_ref,
            ticket: a.ticket,
            revoke: a.revoke,
            class: a.class,
            reviewed_set: a.reviewed_set,
            until: a.until,
        })
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
    // frob:ticket 01MAHCT7DW41TZ6TQED734A3N3
    fn run(&self, ctx: &Context) -> Outcome<AckData> {
        let root = root_of(ctx);
        let adopting = has_adopt_target(&self.targets);
        if self.until.is_some() && !adopting {
            return Err(CliError::Usage(
                "`--until` applies to adoption dismissals only: `frob ack adopt:ADOPT003 --reason \"...\" --until 2027-01-31`"
                    .to_owned(),
            ));
        }
        if adopting {
            return self.dismiss_gaps(&root, ctx);
        }
        let mut opts = AckOptions {
            review: self.review,
            reviewer: self.reviewer.clone(),
            verdict_file: self.verdict.clone(),
            base_ref: self.base_ref.clone(),
            enforce: false,
            ticket: self.ticket.clone(),
            batch: None,
        };
        if let Some(key) = &self.revoke {
            let out = revoke_with(
                &root,
                key,
                self.reason.as_deref().unwrap_or_default(),
                ctx.clock.now(),
                &opts,
                ctx.dry_run,
            )?;
            let already = out.acked.is_empty();
            return Ok(Payload::new(AckData {
                revoked: out.acked.first().cloned(),
                acked: Vec::new(),
                commit: out.commit,
                branch: out.branch,
                lock_file: out.lock_file,
                dry_run: ctx.dry_run,
                reviewer: None,
                review_digest: None,
                review_packet: None,
                downgrades: out.downgrades,
            })
            .with_already(already));
        }
        let targets = match (&self.class, &self.reviewed_set) {
            (Some(class), Some(digest)) => {
                let targets = crate::stale::batch_targets(&root, class, digest)?;
                opts.batch = Some(crate::stale::batch_id(digest));
                targets
            }
            _ => self.targets.clone(),
        };
        let data = if ctx.dry_run {
            let p = plan_ack_with(
                &root,
                &targets,
                self.all,
                self.reason.as_deref(),
                ctx.clock.now(),
                &opts,
            )?;
            AckData {
                acked: p.plan.acked,
                commit: None,
                branch: None,
                lock_file: crate::inputs::PRODUCT.to_owned() + ".lock",
                dry_run: true,
                reviewer: p.reviewer,
                review_digest: p.digest,
                review_packet: p.packet,
                downgrades: p.downgrades,
                revoked: None,
            }
        } else {
            let out = ack_with(
                &root,
                &targets,
                self.all,
                self.reason.as_deref(),
                ctx.clock.now(),
                &opts,
            )?;
            AckData {
                acked: out.acked,
                commit: out.commit,
                branch: out.branch,
                lock_file: out.lock_file,
                dry_run: false,
                reviewer: out.reviewer,
                review_digest: out.digest,
                review_packet: None,
                downgrades: out.downgrades,
                revoked: None,
            }
        };
        let already = data.acked.is_empty();
        Ok(Payload::new(data).with_already(already))
    }
}

/// The one positional the `graph` query verbs share.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct SymbolArg {
    #[arg(
        required = true,
        value_name = "SYMREF",
        help = "Symref, path or unique name suffix"
    )]
    symbol: String,
}

/// Resolves a symbol or a whole-file path for the query verbs.
fn resolve_one<'g>(inputs: &'g Inputs, input: &str) -> Result<&'g SymbolRecord, AckError> {
    if !input.contains("::")
        && !input.contains('#')
        && let Some(r) = inputs.graph.get(&Symref::file(input))
    {
        return Ok(r);
    }
    inputs
        .graph
        .resolve(input)
        .map_err(|source| AckError::Resolve {
            input: input.to_owned(),
            source,
        })
}

/// One `frob:doc` directive involving the explained symbol.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BindingView {
    /// `bound` when the symbol carries the directive, `target` when it is the doc section.
    pub role: String,
    /// File holding the directive.
    pub file: String,
    /// 1-based line of the directive.
    pub line: u32,
    /// The bound symbol.
    pub symbol: String,
    /// The named doc section.
    pub target: String,
    /// Whether the named section exists now.
    pub target_exists: bool,
}

/// The recorded ack of the explained symbol.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AckView {
    /// Who acked.
    pub acked_by: String,
    /// When.
    pub acked_at: String,
    /// The reason given.
    pub reason: Option<String>,
    /// Facets whose current digest differs from the recorded one (`sig`, `body`, `doc`, `target`).
    pub changed_facets: Vec<String>,
}

/// One finding about the explained symbol.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct WhyFinding {
    /// The rule id.
    pub rule: String,
    /// The severity.
    pub severity: String,
    /// The message.
    pub message: String,
}

/// Output of `graph why`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct WhyData {
    /// The resolved symref.
    pub symbol: String,
    /// Its kind.
    pub kind: String,
    /// `frob:doc` directives that bind it or name it.
    pub bindings: Vec<BindingView>,
    /// Its lock entry, if acked.
    pub ack: Option<AckView>,
    /// Findings that fire for it.
    pub findings: Vec<WhyFinding>,
}

// frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
/// The line index of `file`'s git-normalized text, or `None` when it cannot be read.
fn line_index_of(root: &std::path::Path, file: &str) -> Option<gob_text::LineIndex> {
    // Offsets are into the git-normalized text (see `inputs::scan_file`).
    let text = ContentSource::locate(root)
        .with_reader(|r| r.read_text(file))
        .ok()?;
    gob_text::LineIndex::new(&text).ok()
}

fn changed_facets(inputs: &Inputs, rec: &SymbolRecord) -> Vec<String> {
    let Some(e) = inputs.lock.entries.get(&rec.symref.to_string()) else {
        return Vec::new();
    };
    let d = &rec.digests;
    let mut out = Vec::new();
    for (name, now, was) in [
        ("sig", d.sig.to_string(), &e.sig),
        ("body", d.body.to_string(), &e.body),
        ("doc", d.doc.to_string(), &e.doc),
        ("attr", d.attr.to_string(), &e.attr),
    ] {
        if &now != was {
            out.push(name.to_owned());
        }
    }
    let target_moved = e.targets.iter().any(|t| {
        Symref::parse(&t.target)
            .ok()
            .and_then(|s| inputs.graph.get(&s))
            .is_some_and(|r| section_digest(&r.digests).to_string() != t.digest)
    });
    if target_moved {
        out.push("target".to_owned());
    }
    out
}

/// Explain the bindings and acks that make a finding fire for a symbol.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "graph why",
    next = "ack <symref>",
    topic = "menu",
    example = "graph why <symref>",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, usage, internal)
)]
pub struct GraphWhy {
    symbol: String,
}

impl Command for GraphWhy {
    type Data = WhyData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<SymbolArg>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<SymbolArg>(m)?;
        Ok(Self { symbol: a.symbol })
    }

    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    fn run(&self, ctx: &Context) -> Outcome<WhyData> {
        let root = root_of(ctx);
        let inputs = Inputs::collect(&root)?;
        let rec = resolve_one(&inputs, &self.symbol)?;
        let mut lines = gob_text::LineCache::new();
        let bindings = inputs
            .docs
            .iter()
            .filter(|d| d.involves(&rec.symref))
            .map(|d| BindingView {
                role: if d.symbol == rec.symref {
                    "bound"
                } else {
                    "target"
                }
                .to_owned(),
                file: d.file.clone(),
                line: lines.line_in(
                    &d.file,
                    usize::try_from(u32::from(d.span.range.start())).unwrap_or(usize::MAX),
                    || line_index_of(&root, &d.file),
                ),
                symbol: d.symbol.to_string(),
                target: d.target.to_string(),
                target_exists: inputs.graph.get(&d.target).is_some(),
            })
            .collect();
        let ack = inputs
            .lock
            .entries
            .get(&rec.symref.to_string())
            .map(|e| AckView {
                acked_by: e.acked_by.clone(),
                acked_at: e.acked_at.clone(),
                reason: e.reason.clone(),
                changed_facets: changed_facets(&inputs, rec),
            });
        let anchor = rec.symref.to_string();
        let raws: Vec<Raw> = raw_all(&inputs)
            .into_iter()
            .filter(|r| r.anchor == anchor)
            .collect();
        let findings = raws
            .iter()
            .map(|r| WhyFinding {
                rule: r.meta.id.to_owned(),
                severity: format!("{:?}", r.severity),
                message: r.message.clone(),
            })
            .collect();
        tracing::info!(symbol = %anchor, "graph why");
        Ok(Payload::new(WhyData {
            symbol: anchor,
            kind: format!("{:?}", rec.kind),
            bindings,
            ack,
            findings,
        }))
    }
}

/// Output of `graph list`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AffectsData {
    /// The resolved symref.
    pub symbol: String,
    /// Number of affected symbols.
    pub count: usize,
    /// Affected symrefs grouped by file, both sorted.
    pub files: BTreeMap<String, Vec<String>>,
}

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// List the transitive dependents of a symbol, grouped by file.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "graph list",
    next = "graph why <symref>",
    topic = "menu",
    example = "graph list <symref>",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, usage, internal)
)]
pub struct GraphAffects {
    symbol: String,
}

impl Command for GraphAffects {
    type Data = AffectsData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<SymbolArg>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<SymbolArg>(m)?;
        Ok(Self { symbol: a.symbol })
    }

    fn run(&self, ctx: &Context) -> Outcome<AffectsData> {
        let inputs = Inputs::collect(&root_of(ctx))?;
        let rec = resolve_one(&inputs, &self.symbol)?;
        let affected = inputs.graph.affects(&rec.symref);
        let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for s in &affected {
            files
                .entry(s.path().to_owned())
                .or_default()
                .push(s.to_string());
        }
        tracing::info!(symbol = %rec.symref, count = affected.len(), "graph list");
        Ok(Payload::new(AffectsData {
            symbol: rec.symref.to_string(),
            count: affected.len(),
            files,
        }))
    }
}

#[cfg(test)]
mod dismissal_tests {
    use super::dismissal_is_agent;
    use gob_cli::Presence;
    use gob_rules::Audience;

    // frob:ticket 01MAHG901705520QX5MK0JM4X3
    // frob:tests crates/frob-ack/src/cmd.rs::dismissal_is_agent
    #[test]
    fn an_unmarked_non_tty_stdin_dismissal_is_an_agent() {
        let p = Presence::from_parts(false, false, |_| None);
        assert!(dismissal_is_agent(Audience::Human, &p));
    }

    // frob:ticket 01MAHG901705520QX5MK0JM4X3
    // frob:tests crates/frob-ack/src/cmd.rs::dismissal_is_agent
    #[test]
    fn a_marked_or_agent_audience_dismissal_is_an_agent() {
        let marked = Presence::from_parts(true, true, |n| (n == "CLAUDECODE").then(|| "1".into()));
        assert!(dismissal_is_agent(Audience::Human, &marked));
        assert!(dismissal_is_agent(
            Audience::Agent,
            &Presence::interactive()
        ));
    }

    // frob:ticket 01MAHG901705520QX5MK0JM4X3
    // frob:tests crates/frob-ack/src/cmd.rs::dismissal_is_agent
    #[test]
    fn interactive_stdin_with_piped_stdout_is_a_human() {
        let p = Presence::from_parts(true, false, |_| None);
        assert!(!dismissal_is_agent(Audience::Human, &p));
    }
}
