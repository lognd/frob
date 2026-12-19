//! The `approve` verb: an independent approval of pending capability grants.
//!
//! `approve grants` is what `ack --grants` was: a person who is an `[evidence]` attester, or a
//! separate listed reviewer whose verdict is judged (`--review`, `--verdict`), records the new or widened `may`
//! grants in `grimble.grants.toml`. `ack` stays "I looked" (the self tier); this verb is the
//! independent one (verb-cohesion D3). `approve flows` records the class `flow` approval of every
//! new or widened flow (language-v2 L9) on the same review path.

// frob:ticket 01MA2PVJQ172TPRGR2VZ4M0SSZ

use gob_cli::clap::{ArgMatches, builder::PossibleValuesParser};
use gob_cli::{CliError, Command, Context, Outcome, Payload};

use crate::ack::{AckData, Judged, ack_grants};
use crate::approve_flows::approve_flows;
use crate::workspace::locate_root;
use gob_cli::Presence;

/// Approve the pending capability grants as an attester or a separate reviewer agent.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "approve",
    next = "status",
    topic = "capabilities",
    example = "approve <subject> --reason \"<why>\"",
    product = "grimble",
    dry_run,
    exits(ok, usage, refused, internal)
)]
pub struct Approve {
    subject: String,
    reason: Option<String>,
    review: bool,
    reviewer: Option<String>,
    verdict: Option<std::path::PathBuf>,
}

/// `Approve` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ApproveArgs {
    #[arg(
        value_name = "SUBJECT",
        value_parser = PossibleValuesParser::new(["grants", "flows"]),
        help = "What to approve: `grants` approves every new or widened `may` grant and CAP accept in grimble.grants.toml; `flows` every new or widened flow in grimble.lock"
    )]
    subject: String,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Why the grants are approved (required)"
    )]
    reason: Option<String>,
    // frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
    #[arg(
        long,
        help = "Have the [review] runner of the base ref's frob.toml review the grants; a row is written only on an approving verdict"
    )]
    review: bool,
    #[arg(
        long,
        value_name = "NAME",
        help = "The listed reviewer the verdict is from (default: [review] reviewer); a grant-high item (tier dual) needs a second run by another listed reviewer whose model of record differs"
    )]
    reviewer: Option<String>,
    #[arg(
        long,
        value_name = "FILE",
        help = "A verdict document from an external reviewer, judged like the runner's"
    )]
    verdict: Option<std::path::PathBuf>,
}

impl Command for Approve {
    type Data = AckData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<ApproveArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ApproveArgs>(m)?;
        Ok(Self {
            subject: a.subject,
            reason: a.reason,
            review: a.review,
            reviewer: a.reviewer,
            verdict: a.verdict,
        })
    }

    // frob:ticket 01MA2PVJQ172TPRGR2VZ4M0SSZ
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    fn run(&self, ctx: &Context) -> Outcome<AckData> {
        let reason = self.reason.as_deref().map_or("", str::trim);
        if reason.is_empty() {
            return Err(CliError::Usage(format!(
                "--reason is required: say why the {} are approved",
                self.subject
            )));
        }
        tracing::info!(subject = %self.subject, "approve");
        let root = locate_root(&ctx.cwd);
        let judged = (self.review || self.verdict.is_some()).then(|| Judged {
            review: self.review,
            reviewer: self.reviewer.clone(),
            verdict_file: self.verdict.clone(),
        });
        let at = ctx.clock.now().precise();
        let presence = Presence::detect();
        let data = if self.subject == "flows" {
            approve_flows(&root, &presence, judged.as_ref(), reason, &at, ctx.dry_run)?
        } else {
            ack_grants(&root, &presence, judged.as_ref(), reason, &at, ctx.dry_run)?
        };
        let already = data.grants.is_empty() && data.acked.is_empty();
        Ok(Payload::new(data).with_already(already))
    }
}
