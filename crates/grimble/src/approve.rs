//! The `approve` verb: an independent approval of pending capability grants.
//!
//! `approve grants` is what `ack --grants` was: a person who is an `[evidence]` attester, or a
//! separate reviewer agent quoting the digest of what it read, records the new or widened `may`
//! grants in `grimble.grants.toml`. `ack` stays "I looked" (the self tier); this verb is the
//! independent one (verb-cohesion D3).

// frob:ticket 01MA2PVJQ172TPRGR2VZ4M0SSZ

use gob_cli::clap::{ArgMatches, builder::PossibleValuesParser};
use gob_cli::{CliError, Command, Context, Outcome, Payload};

use crate::ack::{AckData, ack_grants_with};
use crate::agent_review::{AgentReview, Judged};
use crate::workspace::locate_root;
use gob_cli::Presence;

/// Approve the pending capability grants as an attester or a separate reviewer agent.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "approve",
    product = "grimble",
    dry_run,
    exits(ok, usage, refused, internal)
)]
pub struct Approve {
    subject: String,
    reason: Option<String>,
    reviewer_agent: Option<String>,
    reviewed_digest: Option<String>,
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
        value_parser = PossibleValuesParser::new(["grants"]),
        help = "What to approve: `grants` approves every new or widened `may` grant in grimble.grants.toml"
    )]
    subject: String,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Why the grants are approved (required)"
    )]
    reason: Option<String>,
    #[arg(
        long = "reviewer-agent",
        value_name = "NAME",
        help = "Approve as this reviewer agent: it must be listed under [evidence] reviewer_agents, must not be an author of the grants, and quotes --reviewed-digest"
    )]
    reviewer_agent: Option<String>,
    #[arg(
        long = "reviewed-digest",
        value_name = "HEX",
        requires = "reviewer_agent",
        help = "The digest `grimble approve grants --dry-run` printed for the grants the reviewer agent read"
    )]
    reviewed_digest: Option<String>,
    // frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
    #[arg(
        long,
        help = "Have the [review] runner of the base ref's frob.toml review the grants; a row is written only on an approving verdict"
    )]
    review: bool,
    #[arg(
        long,
        value_name = "NAME",
        help = "The listed reviewer the verdict is from (default: [review] reviewer)"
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
            reviewer_agent: a.reviewer_agent,
            reviewed_digest: a.reviewed_digest,
            review: a.review,
            reviewer: a.reviewer,
            verdict: a.verdict,
        })
    }

    // frob:ticket 01MA2PVJQ172TPRGR2VZ4M0SSZ
    fn run(&self, ctx: &Context) -> Outcome<AckData> {
        let reason = self.reason.as_deref().map_or("", str::trim);
        if reason.is_empty() {
            return Err(CliError::Usage(
                "--reason is required: say why the grants are approved".to_owned(),
            ));
        }
        tracing::info!(subject = %self.subject, "approve");
        let root = locate_root(&ctx.cwd);
        let agent = self.reviewer_agent.as_ref().map(|name| AgentReview {
            name: name.clone(),
            digest: self.reviewed_digest.clone(),
        });
        let judged = (self.review || self.verdict.is_some()).then(|| Judged {
            review: self.review,
            reviewer: self.reviewer.clone(),
            verdict_file: self.verdict.clone(),
        });
        let data = ack_grants_with(
            &root,
            &Presence::detect(),
            agent.as_ref(),
            judged.as_ref(),
            reason,
            &ctx.clock.now().precise(),
            ctx.dry_run,
        )?;
        let already = data.grants.is_empty();
        Ok(Payload::new(data).with_already(already))
    }
}
