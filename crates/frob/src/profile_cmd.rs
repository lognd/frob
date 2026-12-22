//! `frob profile show` and `frob profile set newcomer|experienced`: the local reader profile (`docs/design/shared/documentation.md section 11.4.1`).
//!
//! The profile lives in `.frob/profile.toml`, a local and disposable store. It changes
//! presentation only, never what a check decides and never a gate.

// frob:ticket 01M3ZX87FNRDNXXC2VTYPHN173

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use frob_ledger::index::ListFilter;
use frob_ledger::model::{Category, Outcome as TicketOutcome};
use frob_ledger::{Ledger, event::EventBody};
use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::workspace::Located;

/// Closed tickets by this actor after which the one-time note suggests switching.
pub const SUGGEST_AFTER: usize = 3;

/// How many of the most recently finished tickets the closed count looks at (it is a lower bound).
const RECENT_DONE: usize = 256;

/// The stored form of `.frob/profile.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Stored {
    /// The chosen profile; absent until the person picks one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    profile: Option<String>,
    /// True once the switch suggestion has been shown.
    #[serde(default)]
    suggested: bool,
}

/// Output of `frob profile show` and `frob profile set`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ProfileData {
    /// The effective profile: `newcomer` or `experienced`.
    pub profile: String,
    /// True when the person chose it (it is recorded in `profile.toml`), false for the default.
    pub chosen: bool,
    /// Tickets this actor has closed as done in this repository, when it was counted.
    pub closed_by_actor: Option<usize>,
    /// True when this run showed the one-time suggestion to switch.
    pub suggested: bool,
}

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Show the reader profile.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "profile show",
    next = "next",
    topic = "first",
    example = "profile show",
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct ProfileVerb;

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Set the reader profile to `newcomer` or `experienced`.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "profile set",
    next = "profile show",
    topic = "first",
    example = "profile set newcomer",
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct ProfileSet {
    set: String,
}

fn store_path(root: &Path) -> PathBuf {
    root.join(".frob").join("profile.toml")
}

fn load(path: &Path) -> Stored {
    // A missing or unreadable store is the default: the store is disposable.
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| toml::from_str(&t).ok())
        .unwrap_or_default()
}

/// The profile recorded in `.frob/profile.toml` under `root`, if the person chose one.
pub(crate) fn chosen_profile(root: &Path) -> Option<String> {
    load(&store_path(root)).profile
}

fn save(path: &Path, stored: &Stored) -> Result<(), CliError> {
    gob_fs::ensure_parent(path).map_err(CliError::internal)?;
    let text = toml::to_string(stored).map_err(CliError::internal)?;
    std::fs::write(path, text).map_err(CliError::internal)
}

// frob:ticket 01M4MMGDBXRGC9X90CZPPSKN6Z
/// Distinct tickets `actor` moved to done with the outcome done among the [`RECENT_DONE`] most recently
/// finished tickets, counted up to `limit` and no further: a lower bound, which is all the nudge needs,
/// and a cost that does not grow with the ledger.
///
/// Events are read in bulk chunks (`events_many`: one sync and one tree walk per chunk): reading
/// them ticket by ticket re-synced the ledger for each of about 900 done tickets and took seconds.
fn closed_by(
    ledger: &Ledger,
    actor: &str,
    limit: usize,
) -> Result<usize, frob_ledger::LedgerError> {
    const CHUNK: usize = 64;
    let filter = ListFilter {
        category: Some(Category::Done),
        ..ListFilter::default()
    };
    let mut done = ledger.list(&filter)?;
    done.sort_by_key(|s| std::cmp::Reverse(s.updated));
    let ids: Vec<_> = done.into_iter().take(RECENT_DONE).map(|s| s.id).collect();
    let mut mine = BTreeSet::new();
    for chunk in ids.chunks(CHUNK) {
        let want: BTreeSet<_> = chunk.iter().copied().collect();
        for (id, events) in ledger.events_many(&want)? {
            let closed = events.iter().any(|e| {
                e.actor == actor
                    && matches!(
                        &e.body,
                        EventBody::Transition(t)
                            if t.to == Category::Done && t.outcome == Some(TicketOutcome::Done)
                    )
            });
            if closed {
                mine.insert(id);
            }
        }
        if mine.len() >= limit {
            break;
        }
    }
    Ok(mine.len().min(limit))
}

/// `profile show` takes no flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ProfileShowArgs {}

/// `ProfileSet` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ProfileSetArgs {
    #[arg(
        value_name = "PROFILE",
        value_parser = ["newcomer", "experienced"],
        help = "The profile to record"
    )]
    profile: String,
}

impl Command for ProfileVerb {
    type Data = ProfileData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<ProfileShowArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        gob_cli::parse::<ProfileShowArgs>(m)?;
        Ok(Self)
    }

    fn run(&self, ctx: &Context) -> Outcome<ProfileData> {
        run_profile(ctx, None)
    }
}

impl Command for ProfileSet {
    type Data = ProfileData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<ProfileSetArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ProfileSetArgs>(m)?;
        Ok(Self { set: a.profile })
    }

    fn run(&self, ctx: &Context) -> Outcome<ProfileData> {
        run_profile(ctx, Some(&self.set))
    }
}

// frob:ticket 01MAEP3B28C58NTBQXMS10H4E9
/// What `profile show`/`profile set` decided: the profile record to keep and the facts to report.
struct Decision {
    stored: Stored,
    already: bool,
    suggested: bool,
    save: bool,
    note: Option<String>,
}

// frob:ticket 01MAEP3B28C58NTBQXMS10H4E9
/// Decide, without effects, what recording `set` and nudging a newcomer (`closed` tickets) changes.
fn decide(stored: &Stored, set: Option<&String>, closed: Option<usize>) -> Decision {
    let mut next = stored.clone();
    let mut d = Decision {
        stored: stored.clone(),
        already: false,
        suggested: false,
        save: false,
        note: None,
    };
    if let Some(choice) = set {
        d.already = stored.profile.as_deref() == Some(choice.as_str());
        if !d.already {
            next.profile = Some(choice.clone());
            d.save = true;
        }
    }
    if next.profile.is_none() && !next.suggested && closed.is_some_and(|n| n >= SUGGEST_AFTER) {
        d.suggested = true;
        next.suggested = true;
        d.save = true;
        d.note = Some(format!(
            "you have closed at least {} tickets here; `frob profile set experienced` drops the newcomer hints",
            closed.unwrap_or_default()
        ));
    }
    d.stored = next;
    d
}

// frob:ticket 01MAESSC4ZKSVBE332MBTZK6CA
/// Whether a newcomer by default may be nudged: only once, and only with no choice made or being made.
fn wants_closed_count(stored: &Stored, set: Option<&String>) -> bool {
    set.is_none() && stored.profile.is_none() && !stored.suggested
}

// frob:ticket 01MAESSC4ZKSVBE332MBTZK6CA
/// The facts `profile show`/`profile set` report for decision `d`.
fn report(d: &Decision, set: Option<&String>, closed: Option<usize>) -> Payload<ProfileData> {
    if let Some(choice) = set {
        tracing::info!(profile = %choice, already = d.already, "profile set");
    }
    let data = ProfileData {
        profile: d
            .stored
            .profile
            .clone()
            .unwrap_or_else(|| "newcomer".to_owned()),
        chosen: d.stored.profile.is_some(),
        closed_by_actor: closed,
        suggested: d.suggested,
    };
    let payload = Payload::new(data).with_already(d.already);
    match &d.note {
        Some(n) => payload.with_warning(n.clone()),
        None => payload,
    }
}

// frob:ticket 01MAESSC4ZKSVBE332MBTZK6CA
/// Record the decided profile when it changed.
fn persist(path: &Path, d: &Decision) -> Result<(), CliError> {
    d.save.then(|| save(path, &d.stored)).transpose()?;
    Ok(())
}

// frob:ticket 01MAESSC4ZKSVBE332MBTZK6CA
/// Observe the store (and the ledger, for a newcomer) and decide; nothing is written.
fn observe(
    ctx: &Context,
    set: Option<&String>,
) -> Result<(PathBuf, Decision, Option<usize>), CliError> {
    let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
    let path = store_path(&root);
    let stored = load(&path);
    let closed = wants_closed_count(&stored, set)
        .then(|| count_closed(ctx))
        .flatten();
    let d = decide(&stored, set, closed);
    Ok((path, d, closed))
}

// frob:ticket 01MAESSC4ZKSVBE332MBTZK6CA
/// Show the profile, or record `set` first; the one body of `profile show` and `profile set`.
fn run_profile(ctx: &Context, set: Option<&String>) -> Outcome<ProfileData> {
    let (path, d, closed) = observe(ctx, set)?;
    persist(&path, &d)?;
    Ok(report(&d, set, closed))
}

/// Count tickets the running actor closed; `None` when there is no ledger or identity to count with.
fn count_closed(ctx: &Context) -> Option<usize> {
    let ledger = crate::ticket::open(ctx).ok()?;
    let actor = ledger.actor().ok()?;
    match closed_by(&ledger, &actor, SUGGEST_AFTER) {
        Ok(n) => Some(n),
        Err(e) => {
            tracing::debug!(error = %e, "closed tickets not counted");
            None
        }
    }
}

/// Register the profile verb.
pub(crate) fn register(cli: gob_cli::Cli) -> gob_cli::Cli {
    cli.register::<ProfileVerb>().register::<ProfileSet>()
}
