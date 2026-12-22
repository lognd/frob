//! `frob self update`: replace the installed frob (and, on consent, grimble and crunk) with a newer
//! release from GitHub (docs/design/frob/update.md).
//!
//! The decision of what is newer is offline ([`identity`]); release facts come through the
//! [`source::ReleaseSource`] trait so tests never touch the network; the download is verified,
//! unpacked and swapped in by [`install`]. This file ties them to the verb: the arguments, the
//! consent policy for siblings, the output rows and the exit codes.

pub mod identity;
pub mod install;
pub mod source;

use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use gob_exec::{Limits, Program, Runner, find_sibling};
use gob_path::Shown;
use schemars::JsonSchema;
use serde::Serialize;

use self::identity::{Build, Channel, Verdict, Version, Why, decide, same_commit};
use self::install::{InstallError, Managed, managed_by};
use self::source::{
    Catalog, GithubSource, PRODUCTS, Pick, Product, ReleaseSource, SourceError, dev_release,
    latest_stable, pinned_stable,
};
use crate::pretty::PrettyExt;

/// What happened to one tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    /// A newer build was installed.
    Updated,
    /// `--dry-run`: a newer build would be installed.
    WouldUpdate,
    /// A newer build exists and was not installed (`--check`, or no consent was given).
    Available,
    /// A newer build exists and the user declined it at the prompt.
    Declined,
    /// Nothing to do: the installed build is as new as the channel, or newer.
    Current,
    /// The order could not be decided, or the channel has nothing for this platform.
    Unknown,
    /// The install is owned by a package manager, which must update it.
    Managed,
    /// The install was attempted and failed; the previous build is still in place.
    Failed,
}

/// One tool's row of the report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ToolRow {
    /// `frob`, `grimble` or `crunk`.
    pub tool: String,
    /// Where it is installed.
    pub path: Option<String>,
    /// The installed build (`0.533.4` or `0.533.4-dev+abc123456`).
    pub installed: String,
    /// The release on offer (`0.533.5` or `dev 0123456789ab`), when there is one.
    pub offered: Option<String>,
    /// What happened.
    pub action: Action,
    /// Stable machine-readable reason (`newer-release`, `up-to-date`, `dev-ahead-of-stable`, ...).
    pub reason: String,
    /// What to do next, or what went wrong.
    pub note: Option<String>,
    /// Hex sha256 of the archive that was installed.
    pub sha256: Option<String>,
    /// Which published values the archive was verified against.
    pub verified: Vec<String>,
}

/// Output of `frob self update`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UpdateData {
    /// `stable`, `nightly` or `pinned`.
    pub channel: String,
    /// `install`, `check` or `dry-run`.
    pub mode: String,
    /// True when some tool has a newer build that was not installed (exit code 1).
    pub available: bool,
    /// True when some tool was replaced.
    pub updated: bool,
    /// One row per tool, frob first.
    pub tools: Vec<ToolRow>,
}

/// An installed sibling.
#[derive(Debug, Clone)]
pub struct Installed {
    /// Which product.
    pub product: Product,
    /// Where it lives.
    pub path: PathBuf,
    /// Its build, from `--version`.
    pub build: Build,
    /// The package manager that owns it, if any.
    pub managed: Option<Managed>,
}

/// The local facts an update works from.
#[derive(Debug, Clone)]
pub struct Env {
    /// The running frob executable (the file that is replaced).
    pub exe: PathBuf,
    /// The running frob's build.
    pub build: Build,
    /// The package manager that owns the running frob, if any.
    pub managed: Option<Managed>,
    /// The release target triple.
    pub target: String,
    /// True when the swap must rename the running file aside.
    pub windows: bool,
    /// grimble and crunk, when found.
    pub siblings: Vec<Installed>,
}

/// What to do about the options given.
#[derive(Debug, Clone)]
#[allow(clippy::struct_excessive_bools)] // independent command-line switches
pub struct Options {
    /// Which stream to follow.
    pub channel: Channel,
    /// Report only; exit 1 when an update exists.
    pub check: bool,
    /// Show what would be installed; change nothing.
    pub dry_run: bool,
    /// Accept every sibling update without asking.
    pub yes: bool,
    /// A person can be asked (terminal, not `--json`, no `--no-prompt`).
    pub interactive: bool,
    /// Ignore a fresh cache.
    pub refresh: bool,
}

impl Options {
    /// The channel word of the report.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    fn channel_word(&self) -> &'static str {
        match self.channel {
            Channel::Stable => "stable",
            Channel::Nightly => "nightly",
            Channel::Pinned(_) => "pinned",
        }
    }

    /// The mode word of the report.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    fn mode_word(&self) -> &'static str {
        if self.check {
            "check"
        } else if self.dry_run {
            "dry-run"
        } else {
            "install"
        }
    }
}

/// Asks whether a sibling should be updated.
pub trait Prompter {
    /// True when the answer to `question` is yes.
    fn confirm(&mut self, question: &str) -> bool;
}

/// A [`Prompter`] over a reader and a writer (the terminal in the verb, buffers in tests).
pub struct ReadPrompter<R, W> {
    input: R,
    out: W,
}

impl<R: BufRead, W: Write> ReadPrompter<R, W> {
    /// A prompter reading answers from `input` and writing questions to `out`.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    pub const fn new(input: R, out: W) -> Self {
        Self { input, out }
    }
}

impl<R: BufRead, W: Write> Prompter for ReadPrompter<R, W> {
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    fn confirm(&mut self, question: &str) -> bool {
        if self
            .out
            .write_all(format!("{question} [y/N] ").as_bytes())
            .and_then(|()| self.out.flush())
            .is_err()
        {
            return false;
        }
        let mut line = String::new();
        if self.input.read_line(&mut line).unwrap_or(0) == 0 {
            return false;
        }
        matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
    }
}

/// A writer that sends each write to the logging layer as one warning, so a question reaches the
/// terminal at the default verbosity without a direct stderr handle.
pub struct LogOut;

impl Write for LogOut {
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        tracing::warn!("{}", String::from_utf8_lossy(buf).trim_end());
        Ok(buf.len())
    }

    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Why an update stopped before or while installing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UpdateError {
    /// Release facts or files could not be had.
    #[error(transparent)]
    Source(#[from] SourceError),
    /// The download could not be installed.
    #[error(transparent)]
    Install(#[from] InstallError),
    /// The channel has no archive for this platform.
    #[error(
        "the {0} release has no archive for {1}; see https://github.com/lognd/frob/releases, or build from source"
    )]
    NoRelease(String, String),
    /// This platform has no published release at all.
    #[error(
        "no release is published for this platform; build from source with `cargo install frob-cli --locked`"
    )]
    Unsupported,
    /// `--version` is not a version.
    #[error(
        "`{0}` is not a version; pass it as X.Y.Z, for example `frob self update --version 0.533.4`"
    )]
    BadVersion(String),
}

/// What [`execute`] does next for one tool with a newer build available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Download and install it.
    Install,
    /// Report it and stop.
    Skip(Action, Option<&'static str>),
}

/// The consent policy for a sibling: `--check` and `--dry-run` only report, `--yes` installs, a person
/// is asked, and anything else (no terminal, `--json`, `--no-prompt`) reports without installing.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn consent(opts: &Options, prompt: &mut dyn Prompter, question: &str) -> Step {
    if opts.check {
        Step::Skip(Action::Available, None)
    } else if opts.dry_run {
        Step::Skip(Action::WouldUpdate, None)
    } else if opts.yes {
        Step::Install
    } else if opts.interactive {
        if prompt.confirm(question) {
            Step::Install
        } else {
            Step::Skip(Action::Declined, None)
        }
    } else {
        Step::Skip(
            Action::Available,
            Some("not installed without consent; rerun with --yes, or on a terminal to be asked"),
        )
    }
}

/// The step for frob itself: updating it is what the command was asked for.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
const fn own_step(opts: &Options) -> Step {
    if opts.check {
        Step::Skip(Action::Available, None)
    } else if opts.dry_run {
        Step::Skip(Action::WouldUpdate, None)
    } else {
        Step::Install
    }
}

/// What the channel offers one tool.
struct Assessment {
    /// What to do about the installed build.
    verdict: Verdict,
    /// The archive to install when the verdict installs.
    pick: Option<Pick>,
    /// Label of the release on offer.
    offered: Option<String>,
}

/// Fill in a missing commit time of `build` from its sha, or for a stable build from its release tag.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn ensure_time(catalog: &mut Catalog<'_>, build: &mut Build) {
    if build.commit_time.is_some() {
        return;
    }
    let key = if build.sha.is_empty() {
        (!build.dev).then(|| format!("frob-v{}", build.base))
    } else {
        Some(build.sha.clone())
    };
    if let Some(k) = key {
        build.commit_time = catalog.commit_time(&k).ok();
    }
}

/// What the channel offers `product` given its installed `build`.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn assess(
    catalog: &mut Catalog<'_>,
    env: &Env,
    opts: &Options,
    product: Product,
    build: &mut Build,
) -> Result<Assessment, UpdateError> {
    let releases = catalog.releases(opts.refresh)?.to_vec();
    let none = || Assessment {
        verdict: Verdict::Unknown(Why::NoRelease),
        pick: None,
        offered: None,
    };
    let (stem, target) = (product.stem, env.target.as_str());
    Ok(match &opts.channel {
        Channel::Stable => match latest_stable(&releases, stem, target) {
            None => none(),
            Some((v, pick)) => Assessment {
                verdict: decide(build, &opts.channel, Some(&v), None),
                offered: Some(v.to_string()),
                pick: Some(pick),
            },
        },
        Channel::Pinned(want) => match pinned_stable(&releases, want, stem, target) {
            None => none(),
            Some(pick) => Assessment {
                verdict: decide(build, &opts.channel, None, None),
                offered: Some(want.to_string()),
                pick: Some(pick),
            },
        },
        Channel::Nightly => match dev_release(&releases, stem, target) {
            None => none(),
            Some((mut dev, pick)) => {
                if !same_commit(&build.sha, &dev.sha) {
                    ensure_time(catalog, build);
                    dev.commit_time = catalog.commit_time(&dev.sha).ok();
                }
                Assessment {
                    verdict: decide(build, &opts.channel, None, Some(&dev)),
                    offered: Some(pick.label.clone()),
                    pick: Some(pick),
                }
            }
        },
    })
}

/// Download, verify, unpack and swap in `pick` over the executable at `path`.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn install_one(
    source: &dyn ReleaseSource,
    env: &Env,
    product: Product,
    path: &Path,
    pick: &Pick,
    check: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<install::Verified, UpdateError> {
    const NO_SIZE_LIMIT: u64 = 512 * 1024 * 1024;
    const CHECKSUM_LIMIT: u64 = 64 * 1024;
    let limit = if pick.asset.size > 0 {
        pick.asset.size + 1
    } else {
        NO_SIZE_LIMIT
    };
    let archive = source.download(&pick.asset.url, limit)?;
    let checksum_text = match &pick.checksum {
        Some(c) => {
            Some(String::from_utf8_lossy(&source.download(&c.url, CHECKSUM_LIMIT)?).into_owned())
        }
        None => None,
    };
    let verified = install::verify(&archive, &pick.asset, checksum_text.as_deref())?;
    let ext = source::archive_ext(&env.target);
    let binary = install::extract(
        &archive,
        ext,
        &install::exe_name(product.command, env.windows),
    )?;
    install::swap(path, &binary, env.windows, check)?;
    Ok(verified)
}

/// The row for a tool before any install is attempted.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn base_row(product: Product, path: &Path, build: &Build, a: &Assessment) -> ToolRow {
    ToolRow {
        tool: product.command.to_owned(),
        path: Some(Shown::of(path).to_string()),
        installed: build.label(),
        offered: a.offered.clone(),
        action: Action::Current,
        reason: a.verdict.reason().to_owned(),
        note: None,
        sha256: None,
        verified: Vec::new(),
    }
}

/// Assess every tool, ask consent for siblings, and install what is wanted and allowed.
///
/// # Errors
///
/// An [`UpdateError`] when frob itself cannot be assessed or installed (nothing is changed then);
/// a sibling that fails to install is a row with [`Action::Failed`], never an error.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
pub fn execute(
    env: &Env,
    opts: &Options,
    catalog: &mut Catalog<'_>,
    source: &dyn ReleaseSource,
    prompt: &mut dyn Prompter,
    check: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<UpdateData, UpdateError> {
    if let Some(m) = env.managed {
        return Err(managed_error(m).into());
    }
    let mut rows = Vec::new();
    let mut build = env.build.clone();
    let own = PRODUCTS[0];
    let a = assess(catalog, env, opts, own, &mut build)?;
    if matches!(a.verdict, Verdict::Unknown(Why::NoRelease)) {
        return Err(UpdateError::NoRelease(
            opts.channel_word().to_owned(),
            env.target.clone(),
        ));
    }
    let mut row = base_row(own, &env.exe, &build, &a);
    settle(&mut row, &a, own_step(opts), |pick| {
        install_one(source, env, own, &env.exe, pick, check)
    });
    rows.push(row);
    for s in &env.siblings {
        let mut build = s.build.clone();
        let a = assess(catalog, env, opts, s.product, &mut build)?;
        let mut row = base_row(s.product, &s.path, &build, &a);
        if let Some(m) = s.managed {
            row.action = Action::Managed;
            row.note = Some(format!(
                "installed by {}; update it with `{}`",
                m.name(),
                m.remedy()
            ));
        } else if a.verdict.installs() {
            let question = format!(
                "Update {} {} to {}?",
                s.product.command,
                build.label(),
                a.offered.as_deref().unwrap_or("the new release")
            );
            let step = consent(opts, prompt, &question);
            settle(&mut row, &a, step, |pick| {
                install_one(source, env, s.product, &s.path, pick, check)
            });
        } else {
            row.action = if matches!(a.verdict, Verdict::Unknown(_)) {
                Action::Unknown
            } else {
                Action::Current
            };
        }
        rows.push(row);
    }
    Ok(UpdateData {
        channel: opts.channel_word().to_owned(),
        mode: opts.mode_word().to_owned(),
        available: rows
            .iter()
            .any(|r| matches!(r.action, Action::Available | Action::WouldUpdate)),
        updated: rows.iter().any(|r| r.action == Action::Updated),
        tools: rows,
    })
}

/// Apply `step` to `row`: install through `go` for [`Step::Install`], else record the skip.
///
/// For frob itself a failed install is returned to the caller through the row's [`Action::Failed`]
/// and its note; [`execute`]'s caller turns that into a refusal.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn settle(
    row: &mut ToolRow,
    a: &Assessment,
    step: Step,
    go: impl FnOnce(&Pick) -> Result<install::Verified, UpdateError>,
) {
    let Some(pick) = a.pick.as_ref().filter(|_| a.verdict.installs()) else {
        row.action = if matches!(a.verdict, Verdict::Unknown(_)) {
            Action::Unknown
        } else {
            Action::Current
        };
        return;
    };
    match step {
        Step::Skip(action, note) => {
            row.action = action;
            row.note = note.map(str::to_owned);
        }
        Step::Install => match go(pick) {
            Ok(v) => {
                row.action = Action::Updated;
                row.sha256 = Some(v.sha256);
                row.verified = v.checked_against.iter().map(|s| (*s).to_owned()).collect();
            }
            Err(e) => {
                row.action = Action::Failed;
                row.note = Some(e.to_string());
            }
        },
    }
}

/// The refusal text for an install owned by a package manager.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn managed_error(m: Managed) -> InstallError {
    InstallError::Managed(format!(
        "this frob was installed by {}; update it the same way with `{}`",
        m.name(),
        m.remedy()
    ))
}

/// The refusal an error becomes: its code, class and message.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn refusal(e: &UpdateError) -> Refusal {
    let (code, class) = match e {
        UpdateError::Source(SourceError::Offline(_)) => {
            ("E-UPDATE-OFFLINE", RefusalClass::GuardRetryByWaiting)
        }
        UpdateError::Source(SourceError::RateLimited(_)) => {
            ("E-UPDATE-RATE-LIMIT", RefusalClass::GuardRetryByWaiting)
        }
        UpdateError::Source(SourceError::NotFound(_)) => {
            ("E-UPDATE-NOT-FOUND", RefusalClass::GuardNeedsAction)
        }
        UpdateError::Source(_) => ("E-UPDATE-SOURCE", RefusalClass::GuardRetryByWaiting),
        UpdateError::Install(InstallError::Managed(_)) => {
            ("E-UPDATE-MANAGED", RefusalClass::GuardNeedsAction)
        }
        UpdateError::Install(
            InstallError::ChecksumMismatch { .. } | InstallError::SizeMismatch { .. },
        ) => ("E-UPDATE-INTEGRITY", RefusalClass::GuardRetryByWaiting),
        UpdateError::Install(InstallError::NoChecksum(_)) => {
            ("E-UPDATE-NO-CHECKSUM", RefusalClass::GuardNeedsAction)
        }
        UpdateError::Install(InstallError::NotWritable(_)) => {
            ("E-UPDATE-NOT-WRITABLE", RefusalClass::GuardNeedsAction)
        }
        UpdateError::Install(_) => ("E-UPDATE-INSTALL", RefusalClass::GuardRetryByWaiting),
        UpdateError::NoRelease(..) | UpdateError::Unsupported => {
            ("E-UPDATE-NO-ASSET", RefusalClass::GuardNeedsAction)
        }
        UpdateError::BadVersion(_) => ("E-UPDATE-VERSION", RefusalClass::UsageError),
    };
    Refusal::new(code, class, e.to_string())
}

/// The lines printed for a report.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn rows_text(data: &UpdateData) -> Vec<String> {
    let mut out = Vec::new();
    for r in &data.tools {
        let offered = r.offered.as_deref().unwrap_or("-");
        let verb = match r.action {
            Action::Updated => "updated",
            Action::WouldUpdate => "would update",
            Action::Available => "update available",
            Action::Declined => "declined",
            Action::Current => "up to date",
            Action::Unknown => "unknown",
            Action::Managed => "managed",
            Action::Failed => "FAILED",
        };
        out.push(format!(
            "{:<8} {} -> {offered}: {verb} ({})",
            r.tool, r.installed, r.reason
        ));
        if let Some(n) = &r.note {
            out.push(format!("         {n}"));
        }
    }
    out
}

/// The arguments of `frob self update`.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
#[allow(clippy::struct_excessive_bools)] // independent command-line switches
struct UpdateArgs {
    #[arg(
        long,
        help = "Report whether an update exists and change nothing; exit 1 when one does"
    )]
    check: bool,
    #[arg(
        long,
        conflicts_with = "pin",
        help = "Follow the rolling dev release instead of the latest stable"
    )]
    nightly: bool,
    #[arg(
        long = "version",
        value_name = "X.Y.Z",
        help = "Install exactly this stable version, up or down"
    )]
    pin: Option<String>,
    #[arg(
        short = 'y',
        long,
        help = "Update grimble and crunk too without asking"
    )]
    yes: bool,
    #[arg(
        long,
        help = "Never ask; report newer sibling tools without installing them"
    )]
    no_prompt: bool,
    #[arg(long, help = "Ask GitHub even when the cached release list is fresh")]
    refresh: bool,
}

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Replace frob, and on consent grimble and crunk, with a newer release.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "self update",
    next = "doctor",
    topic = "menu",
    example = "self update --check",
    product = "frob",
    dry_run,
    exits(ok, negative, refused, usage, internal)
)]
pub struct UpdateVerb {
    args: UpdateArgs,
}

/// The per-user cache file of release facts.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn cache_file(ctx: &Context) -> Option<PathBuf> {
    let state = gob_trust::resolve_cache_dir(|k| ctx.env.get_os(k), "frob").ok()?;
    Some(state.parent()?.join("update-cache.json"))
}

/// The installed grimble and crunk, found beside frob or on `PATH`.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn find_siblings(ctx: &Context) -> Vec<Installed> {
    let runner = Runner::new(Limits { jobs: 1 });
    PRODUCTS[1..]
        .iter()
        .filter_map(|p| {
            let found = find_sibling(p.command).ok()?;
            let line = crate::doctor::probe_with(
                &runner,
                Program::Hook {
                    path: found.path.clone(),
                },
                &ctx.cwd,
                &["--version"],
            )?;
            let build = Build::from_version_output(&line).ok()?;
            let managed = managed_by(&found.path, Path::exists);
            Some(Installed {
                product: *p,
                path: found.path,
                build,
                managed,
            })
        })
        .collect()
}

/// Run `<path> --version` and require it to succeed: the self check of a freshly installed binary.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn runs(path: &Path, cwd: &Path) -> Result<(), String> {
    let runner = Runner::new(Limits { jobs: 1 });
    crate::doctor::probe_with(
        &runner,
        Program::Hook {
            path: path.to_path_buf(),
        },
        cwd,
        &["--version"],
    )
    .map(|_| ())
    .ok_or_else(|| "it does not run `--version`".to_owned())
}

impl Command for UpdateVerb {
    type Data = UpdateData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<UpdateArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self {
            args: gob_cli::parse::<UpdateArgs>(m)?,
        })
    }

    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    // frob:ticket 01M9YR4XBVZZV3B24GC30RD5AP
    fn run(&self, ctx: &Context) -> Outcome<UpdateData> {
        let a = &self.args;
        let channel = match (&a.pin, a.nightly) {
            (Some(text), _) => Channel::Pinned(
                Version::parse(text.trim_start_matches('v'))
                    .map_err(|_| refusal(&UpdateError::BadVersion(text.clone())))?,
            ),
            (None, true) => Channel::Nightly,
            (None, false) => Channel::Stable,
        };
        let target = source::host_target().ok_or_else(|| refusal(&UpdateError::Unsupported))?;
        let exe = std::env::current_exe().map_err(CliError::internal)?;
        let build = Build::running().map_err(CliError::internal)?;
        let env = Env {
            managed: managed_by(&exe, Path::exists),
            exe,
            build,
            target: target.to_owned(),
            windows: target.contains("windows"),
            siblings: find_siblings(ctx),
        };
        let interactive = !a.no_prompt
            && !ctx.json
            && !ctx.quiet
            && std::io::stdin().is_terminal()
            && std::io::stdout().is_terminal();
        let opts = Options {
            channel,
            check: a.check,
            dry_run: ctx.dry_run,
            yes: a.yes,
            interactive,
            refresh: a.refresh,
        };
        let token = ["GH_TOKEN", "GITHUB_TOKEN"]
            .iter()
            .find_map(|k| ctx.env.get(k).filter(|v| !v.trim().is_empty()));
        let source = GithubSource::new(token);
        let mut catalog = Catalog::open(&source, cache_file(ctx), ctx.clock.now().unix());
        let mut prompt = ReadPrompter::new(std::io::stdin().lock(), LogOut);
        let cwd = ctx.cwd.clone();
        let data = execute(&env, &opts, &mut catalog, &source, &mut prompt, &|p| {
            runs(p, &cwd)
        })
        .map_err(|e| CliError::from(refusal(&e)))?;
        tracing::info!(
            channel = data.channel,
            mode = data.mode,
            available = data.available,
            updated = data.updated,
            "update"
        );
        let rows = rows_text(&data);
        if let Some(failed) = data.tools.iter().find(|r| r.action == Action::Failed) {
            let why = format!(
                "{} could not be updated: {}",
                failed.tool,
                failed.note.as_deref().unwrap_or("unknown failure")
            );
            return Err(Refusal::new(
                "E-UPDATE-INSTALL",
                RefusalClass::GuardRetryByWaiting,
                format!("{why}\n{}", rows.join("\n")),
            )
            .into());
        }
        if data.available {
            let value = serde_json::to_value(&data).map_err(CliError::internal)?;
            return Err(CliError::Gate {
                message: "an update is available".to_owned(),
                data: value,
                warnings: rows,
            });
        }
        Ok(Payload::new(data).with_pretty(rows))
    }
}

/// Register the update verb.
pub(crate) fn register(cli: gob_cli::Cli) -> gob_cli::Cli {
    cli.register::<UpdateVerb>()
}

/// Remove the backup a previous update left beside the running executable (Windows only).
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
pub fn sweep_previous() {
    for exe in previous_backup_of(cfg!(windows), std::env::current_exe().ok()) {
        install::sweep_old(&exe);
    }
}

/// The executable whose backup should be swept: only on Windows, the only host that keeps one.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub fn previous_backup_of(windows: bool, exe: Option<PathBuf>) -> Vec<PathBuf> {
    exe.filter(|_| windows).into_iter().collect()
}

#[cfg(test)]
mod tests;
