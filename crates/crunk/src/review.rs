//! `review` and `ack`: the human review queue and its person-only acknowledgement (crunk.md 4.1).
//!
//! `review` lists every screen state that needs a human review with where it stands and which
//! inputs changed since the last ack. `ack` records the current content digest into `crunk.lock`
//! as a `[[review]]` entry; it needs a terminal (a person at the keyboard) unless the caller
//! passes `--non-interactive`, which is recorded in the entry so a reviewer can see it.

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4

// frob:ticket 01MA2TPWZ5E56T41SRHCF7Q9A1

use std::io::IsTerminal;
use std::path::Path;

use crunk_check::review::{self as gather, AckRefusal, AckRequest, GitSignatures};
use crunk_rules::review::{ReviewFacts, ReviewStatus, Subject};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use schemars::JsonSchema;
use serde::Serialize;

use crate::PRODUCT;

/// One screen state's review standing.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct SubjectRow {
    /// The lock key, `screen/<id>/<state>`.
    pub subject: String,
    /// The screen id.
    pub screen: String,
    /// `current`, `missing`, `stale`, `unlisted`, `unsigned` or `rejected`.
    pub status: String,
    /// Input names that changed since the last ack (stale only).
    pub changed: Vec<String>,
    /// The sentence that explains the standing; empty when current.
    pub detail: String,
}

/// Output of `review`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ReviewData {
    /// Every subject that needs a human review.
    pub subjects: Vec<SubjectRow>,
    /// How many are not current.
    pub pending: usize,
}

/// Output of `ack`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AckData {
    /// The subjects recorded.
    pub acked: Vec<String>,
    /// `approved` or `rejected`.
    pub verdict: String,
    /// Who the entries name.
    pub reviewer: String,
    /// True when recorded without a terminal.
    pub non_interactive: bool,
}

fn refusal(code: &str, message: &str) -> Refusal {
    Refusal::new(code, RefusalClass::GuardNeedsAction, message)
}

fn word(status: &ReviewStatus) -> &'static str {
    match status {
        ReviewStatus::Current => "current",
        ReviewStatus::Missing => "missing",
        ReviewStatus::Stale(_) => "stale",
        ReviewStatus::Unlisted(_) => "unlisted",
        ReviewStatus::Unsigned(_) => "unsigned",
        ReviewStatus::Rejected(_) => "rejected",
    }
}

/// The loaded spec and its reviewable subjects, or a refusal.
fn load(root: &Path) -> Result<(crunk_spec::DesignSpec, Vec<Subject>), CliError> {
    let spec = crunk_spec::load_spec(root).map_err(|e| {
        refusal(
            "E-SPEC",
            &format!("crunk.toml is not a valid design spec: {e}"),
        )
        .with_remedy("fix crunk.toml as described, then rerun")
    })?;
    let subjects = gather::subjects(&spec).map_err(|why| refusal("E-REVIEW-TOKENS", &why))?;
    Ok((spec, subjects))
}

fn rows(facts: &ReviewFacts) -> Vec<SubjectRow> {
    facts
        .findings
        .iter()
        .map(|f| SubjectRow {
            subject: f.subject.clone(),
            screen: f.screen.clone(),
            status: word(&f.status).to_owned(),
            changed: match &f.status {
                ReviewStatus::Stale(c) => c.clone(),
                _ => Vec::new(),
            },
            detail: if f.status == ReviewStatus::Current {
                String::new()
            } else {
                f.message.clone()
            },
        })
        .collect()
}

/// List the screen states that need a human review and what changed since the last ack.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "review",
    next = "approve <subject>",
    topic = "menu",
    example = "review",
    product = "crunk",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct Review;

impl Command for Review {
    type Data = ReviewData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd
    }

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    fn run(&self, ctx: &Context) -> Outcome<ReviewData> {
        let root = gob_product::workspace::locate_root(PRODUCT, &ctx.cwd);
        let (spec, _) = load(&root)?;
        let facts = gather::gather(&spec, &GitSignatures::new(&root));
        if let Some(why) = &facts.unreadable {
            return Err(refusal("E-REVIEW-LOCK", why).into());
        }
        let subjects = rows(&facts);
        let pending = subjects.iter().filter(|s| s.status != "current").count();
        tracing::info!(subjects = subjects.len(), pending, "review queue built");
        let mut lines: Vec<String> = subjects
            .iter()
            .map(|s| format!("{:<9} {}  {}", s.status, s.subject, s.changed.join(", ")))
            .collect();
        if lines.is_empty() {
            lines.push("no screen needs a human review".to_owned());
        }
        Ok(Payload::new(ReviewData { subjects, pending }).with_rendered(lines))
    }
}

/// Approve (or `--reject`) screen states: record a human review into crunk.lock; needs a terminal unless --non-interactive.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "approve",
    next = "review",
    topic = "menu",
    example = "approve <subject> --reason \"<why>\"",
    product = "crunk",
    idempotent = false,
    dry_run,
    exits(ok, refused, usage, internal)
)]
pub struct Approve {
    subjects: Vec<String>,
    all_stale: bool,
    rejected: bool,
    note: Option<String>,
    non_interactive: bool,
}

impl Approve {
    /// True when the caller may record: a terminal on stdin and stdout, or an explicit opt-out.
    fn attended(&self, tty: bool) -> bool {
        tty || self.non_interactive
    }
}

/// `Approve` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ApproveArgs {
    #[arg(
        num_args = 0..,
        value_name = "SUBJECT",
        help = "Subjects (screen/<id>/<state>) or screen ids to record"
    )]
    subjects: Vec<String>,
    #[arg(
        long = "all",
        help = "Also record every subject whose review is missing or stale"
    )]
    all_stale: bool,
    #[arg(
        long,
        help = "Record a rejection instead of an approval; needs --reason"
    )]
    reject: bool,
    #[arg(long, value_name = "TEXT", help = "The reason, stored with the entry")]
    reason: Option<String>,
    #[arg(
        long = "non-interactive",
        help = "Record without a terminal; the entry says so"
    )]
    non_interactive: bool,
}

impl Command for Approve {
    type Data = AckData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<ApproveArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ApproveArgs>(m)?;
        Ok(Self {
            subjects: a.subjects,
            all_stale: a.all_stale,
            rejected: a.reject,
            note: a.reason,
            non_interactive: a.non_interactive,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<AckData> {
        let tty = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
        if !self.attended(tty) {
            tracing::info!("ack refused: no terminal and no --non-interactive");
            return Err(refusal(
                "E-ACK-NO-TTY",
                "crunk approve records a human review and needs a terminal",
            )
            .with_remedy(
                "run it from a terminal, or pass --non-interactive to record it unattended",
            )
            .into());
        }
        let root = gob_product::workspace::locate_root(PRODUCT, &ctx.cwd);
        let (spec, subjects) = load(&root)?;
        let path = gather::lock_path(&root);
        let mut lock = gob_lock::LockFile::load(&path)
            .map_err(|e| refusal("E-REVIEW-LOCK", &e.to_string()))?;
        let req = AckRequest {
            subjects: self.subjects.clone(),
            all_stale: self.all_stale,
            verdict: if self.rejected {
                gob_lock::ReviewVerdict::Rejected
            } else {
                gob_lock::ReviewVerdict::Approved
            },
            reviewer: gather::current_identity(&root),
            at: ctx.clock.now().to_string(),
            note: self.note.clone(),
            non_interactive: self.non_interactive && !tty,
        };
        let acked =
            gather::record(&mut lock, &spec, &subjects, &req).map_err(|e: AckRefusal| {
                let code = match e {
                    AckRefusal::UnknownSubject(_) => "E-ACK-SUBJECT",
                    AckRefusal::NotAReviewer(_) => "E-ACK-REVIEWER",
                    AckRefusal::NoteRequired => "E-ACK-NOTE",
                    AckRefusal::Nothing => "E-ACK-NOTHING",
                };
                refusal(code, &e.to_string())
            })?;
        if !ctx.dry_run {
            lock.save(&path)
                .map_err(|e| refusal("E-REVIEW-LOCK", &e.to_string()))?;
        }
        let lines = acked
            .iter()
            .map(|s| {
                format!(
                    "{} {s}",
                    if ctx.dry_run {
                        "would record"
                    } else {
                        "recorded"
                    }
                )
            })
            .collect();
        Ok(Payload::new(AckData {
            acked,
            verdict: if self.rejected {
                "rejected"
            } else {
                "approved"
            }
            .to_owned(),
            reviewer: req.reviewer,
            non_interactive: req.non_interactive,
        })
        .with_rendered(lines))
    }
}
