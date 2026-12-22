//! The read-only lease verbs: `lease list [--contention]`; `ticket contention` stays as a hidden alias.

use frob_ledger::TicketId;
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use gob_diagnostics::RemedyCommand;
use gob_path::Shown;
use schemars::JsonSchema;
use serde::Serialize;

use crate::config::overlap_is_lockfiles;
use crate::error::{LeaseError, SAME_TICKET};
use crate::model::Lease;
use crate::open_store_from_file as open_store;
use crate::store::{Contended, CorruptLease, WaiterInfo};

impl From<LeaseError> for CliError {
    fn from(e: LeaseError) -> Self {
        match e.to_refusal() {
            Some(r) => {
                let r = match &e {
                    LeaseError::Held {
                        ticket, overlap, ..
                    } if overlap == SAME_TICKET => r.with_command(
                        RemedyCommand::new("frob", "work")
                            .arg(ticket.to_string())
                            .switch("steal")
                            .flag("reason", "<why>"),
                    ),
                    // frob:ticket 01M418TM2GZ24YPQE7ECTKE1J4
                    LeaseError::Held {
                        ticket, overlap, ..
                    } if overlap_is_lockfiles(overlap) => r.with_remedy(format!(
                        "the overlap is only generated lockfiles: ({overlap}) add them to `[lease] shared_files` in frob.toml, or delete that key to get the default lockfile list, so tickets can run in parallel; or wait until the lease on {ticket} ends"
                    )),
                    LeaseError::Held { ticket, .. } => r.with_command(
                        RemedyCommand::new("frob", "ticket requeue")
                            .arg(ticket.to_string())
                            .flag("reason", "<why>"),
                    ),
                    // frob:ticket 01M4M27EPRF0RAN4YBEA2J8C05
                    LeaseError::ActorMismatch { ticket, holder, .. } => r
                        .with_remedy(format!(
                            "the lease was taken as `{}`; retake it under your current identity with the command below, then release it, or restore the old git user.name",
                            holder.actor
                        ))
                        .with_command(
                            RemedyCommand::new("frob", "work")
                                .arg(ticket.to_string())
                                .switch("steal")
                                .flag("reason", "<why>"),
                        ),
                    LeaseError::Queued { waiter, .. } => r.with_remedy(format!(
                        "ticket {waiter} is queued first for this scope; wait for it, or queue yourself with `--wait <secs>`"
                    )),
                    LeaseError::Format { path, .. } => {
                        r.with_remedy(format!(
                            "move {} aside (rename it to <name>.toml.corrupt) and rerun",
                            Shown::of(path)
                        ))
                    }
                    _ => r,
                };
                r.into()
            }
            None => CliError::internal(e),
        }
    }
}

/// Output of `lease list`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct LeaseListData {
    /// Live leases ordered by ticket.
    pub leases: Vec<Lease>,
    /// Lease files that could not be read; skipped, not deleted.
    pub corrupt: Vec<CorruptLease>,
    /// Queued `work --wait` waiters in FIFO order, each with its age and blockers.
    pub waiters: Vec<WaiterInfo>,
    /// With `--contention`: files declared by two or more live leases, most contended first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<ContendedFile>>,
}

/// List the live scope leases of this clone; `--contention` adds the files claimed by more than one.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "lease list",
    next = "ticket list --doable",
    topic = "tickets",
    example = "lease list --contention",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, refused, internal)
)]
pub struct LeaseList {
    contention: bool,
}

/// The flags of `lease list`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct LeaseListArgs {
    #[arg(
        long,
        help = "Also report files claimed by more than one live lease, ranked by holder count"
    )]
    contention: bool,
}

impl Command for LeaseList {
    type Data = LeaseListData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<LeaseListArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<LeaseListArgs>(m)?;
        Ok(Self {
            contention: a.contention,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<LeaseListData> {
        let (store, _) = open_store(&ctx.cwd, ctx.clock.clone())?;
        let leases = store.list()?;
        let corrupt = store.corrupt_leases()?;
        let waiters = store.waiters()?;
        let files = if self.contention {
            Some(contended_files(&store)?)
        } else {
            None
        };
        let mut payload = Payload::new(LeaseListData {
            leases,
            corrupt,
            waiters,
            files,
        });
        for c in payload.data.corrupt.clone() {
            payload = payload.with_warning(format!(
                "corrupt lease file {} skipped ({}); move it aside (rename it to <name>.toml.corrupt)",
                Shown::of(&c.path),
                c.message
            ));
        }
        Ok(payload)
    }
}

/// Output of the deprecated `ticket contention`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ContentionData {
    /// Files declared by two or more live leases, most contended first.
    pub files: Vec<ContendedFile>,
    /// Queued `work --wait` waiters in FIFO order, each with its age and blockers.
    pub waiters: Vec<WaiterInfo>,
}

/// One contended file as reported.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ContendedFile {
    /// Repository-relative path.
    pub file: String,
    /// How many live leases declare it.
    pub holders: usize,
    /// The tickets holding those leases.
    pub tickets: Vec<TicketId>,
}

impl From<Contended> for ContendedFile {
    fn from(c: Contended) -> Self {
        Self {
            holders: c.tickets.len(),
            file: c.file,
            tickets: c.tickets,
        }
    }
}

/// Deprecated alias of `lease list --contention`, removed in the next minor release.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket contention",
    next = "lease list --contention",
    topic = "tickets",
    example = "ticket contention",
    read_only,
    product = "frob",
    deprecated = "lease list --contention",
    idempotent = true,
    exits(ok, refused, internal)
)]
pub struct Contention;

impl Command for Contention {
    type Data = ContentionData;

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    fn run(&self, ctx: &Context) -> Outcome<ContentionData> {
        let (store, _) = open_store(&ctx.cwd, ctx.clock.clone())?;
        let files = contended_files(&store)?;
        let waiters = store.waiters()?;
        Ok(Payload::new(ContentionData { files, waiters }))
    }
}

/// The files declared by two or more live leases, most contended first.
fn contended_files(store: &crate::LeaseStore) -> Result<Vec<ContendedFile>, LeaseError> {
    Ok(store.contention()?.into_iter().map(Into::into).collect())
}
