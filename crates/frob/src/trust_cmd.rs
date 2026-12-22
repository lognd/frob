//! `frob pack trust`: the interactive trust review (security.md 2.3).
//!
//! The pack review takes no arguments and no flags: there is no `--yes`, no `--all` and no scope flag,
//! so nothing can pre-decide the answer. It refuses (exit 3) unless stdin and stdout are terminals and
//! no agent marker is set, and the refusal never names a pack or prints a command line a script
//! could act on; the envelope carries `requires_human = true`.
//!
//! `frob pack trust --tools` grants the `[[check.tool]]` programs the work tree's `frob.toml` declares
//! (security.md 2.4): it lists every stage and program it would grant, then asks (`--yes` skips only
//! that question). It passes the same terminal gate, so a script or agent cannot grant.

// frob:ticket 01M3ZX7VDVTM9DJCW5228YRZ8Z

use crate::pretty::PrettyExt;
use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::Path;

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;
use gob_git::Repo;
use gob_trust::prompt::{Delta, EffectLine, Presence, ReviewFacts, presence};
use gob_trust::{MachineKey, RepoIdentity, TrustStore, Verdict, default_store_path};
use schemars::JsonSchema;
use serde::Serialize;

/// Refusal code when the review cannot run in this session.
const CODE_NEEDS_HUMAN: &str = "E-TRUST-NEEDS-HUMAN";

/// Output of `frob pack trust`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct TrustData {
    /// Packs the person approved in this session.
    pub approved: Vec<String>,
    /// Packs the person denied in this session.
    pub denied: Vec<String>,
    /// Tool programs granted by `--tools`, as `stage: program digest`.
    pub tools_granted: Vec<String>,
}

/// The flags of `trust`: only `--tools` (and `--yes` with it) exist.
#[derive(Debug, Clone, Default, gob_cli::clap::Args)]
#[command(about = None, long_about = None)]
struct TrustArgs {
    #[arg(
        long,
        help = "Grant the [[check.tool]] programs frob.toml declares, after listing them"
    )]
    tools: bool,
    #[arg(
        long,
        requires = "tools",
        help = "With --tools, skip the confirmation question"
    )]
    yes: bool,
}

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Review untrusted packs interactively; needs a terminal and a person.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "pack trust",
    next = "check",
    topic = "menu",
    example = "pack trust",
    product = "frob",
    exits(ok, refused, usage, internal)
)]
pub struct Trust {
    tools: bool,
    yes: bool,
}

/// One tool program a grant would cover.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolGrant {
    /// The stage that launches it.
    pub stage: String,
    /// The declared stage the grant is bound to (a `setup` line is a stage of its own).
    pub declared: gob_check::ToolStage,
    /// The resolved program and its digest.
    pub pack: gob_exec::ProcessPack,
}

/// Programs that run whatever they are told, so a grant for them is only as safe as the stage's arguments.
const INTERPRETERS: [&str; 10] = [
    "sh", "bash", "zsh", "dash", "python", "python3", "node", "perl", "ruby", "pwsh",
];

/// The (stage, program) pairs `stages` launch that `granted` does not already cover, once each, plus a note per program that did not resolve or that is an interpreter.
///
/// A grant is bound to the declaring stage, so the same program under another stage is listed again.
// frob:ticket 01M8MR4Y16VVTPVP024B0231VX
#[must_use]
pub fn plan_tools(
    root: &Path,
    stages: &[gob_check::ToolStage],
    search: &std::ffi::OsStr,
    granted: impl Fn(&gob_check::ToolStage, &gob_exec::ProcessPack) -> bool,
) -> (Vec<ToolGrant>, Vec<String>) {
    let (mut plan, mut notes) = (Vec::<ToolGrant>::new(), Vec::new());
    for stage in stages {
        for program in frob_check::tool_trust::stage_programs(stage) {
            match gob_exec::resolve_pack(&program, root, search) {
                Ok(pack) if granted(stage, &pack) => {}
                Ok(pack)
                    if plan.iter().any(|g| {
                        g.pack.digest == pack.digest
                            && g.pack.name == pack.name
                            && g.declared.fingerprint() == stage.fingerprint()
                    }) => {}
                Ok(pack) => {
                    if INTERPRETERS.contains(&pack.name.as_str()) {
                        notes.push(format!(
                            "{}: `{}` is an interpreter; the grant covers only this stage's exact arguments, review them",
                            stage.name, pack.name
                        ));
                    }
                    plan.push(ToolGrant {
                        stage: stage.name.clone(),
                        declared: stage.clone(),
                        pack,
                    });
                }
                Err(e) => notes.push(format!("{}: `{program}` not granted: {e}", stage.name)),
            }
        }
    }
    (plan, notes)
}

/// Record every grant in `plan` in `store` for `identity`; the ids written.
///
/// # Errors
/// An internal [`CliError`] when the store cannot be written.
pub fn grant_tools(
    store: &mut TrustStore,
    identity: &RepoIdentity,
    plan: &[ToolGrant],
    who: &str,
    now: u64,
) -> Result<Vec<String>, CliError> {
    plan.iter()
        .map(|g| {
            let subject = frob_check::tool_trust::tool_subject(&g.declared, &g.pack);
            tracing::info!(stage = %g.stage, subject, "tool program granted");
            store
                .grant(identity.clone(), &subject, who, now, false)
                .map_err(CliError::internal)
        })
        .collect()
}

/// The lines naming each program a grant would let run.
fn grant_listing(plan: &[ToolGrant]) -> String {
    plan.iter()
        .map(|g| {
            format!(
                "  stage `{}`: {} {} ({})",
                g.stage,
                gob_path::Shown::of(&g.pack.path).as_str(),
                g.pack.digest,
                g.pack.name
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// One `stage: name digest` row per granted program.
fn granted_rows(plan: &[ToolGrant]) -> Vec<String> {
    plan.iter()
        .map(|g| format!("{}: {} {}", g.stage, g.pack.name, g.pack.digest))
        .collect()
}

/// What `frob pack trust --tools` found: the store to write, the plan and its notes.
struct ToolSession {
    store: TrustStore,
    identity: RepoIdentity,
    now: u64,
    plan: Vec<ToolGrant>,
    notes: Vec<String>,
}

/// An outcome that grants and denies nothing.
fn nothing_granted(rows: Vec<String>, denied: Vec<String>) -> Payload<TrustData> {
    Payload::new(TrustData {
        approved: Vec::new(),
        denied,
        tools_granted: Vec::new(),
    })
    .with_pretty(rows)
}

/// Refuse an identity with no root commit: a grant keyed to it would bind to no repository.
fn require_root_commit(identity: &RepoIdentity) -> Result<(), CliError> {
    if identity.root_commit.is_empty() {
        return Err(CliError::Usage(
            "cannot read the repository's root commit; a grant would not be bound to this repository".to_owned(),
        ));
    }
    Ok(())
}

/// Discover the repository, open the trust store and plan the grants still awaited.
fn open_tool_session(ctx: &Context) -> Result<ToolSession, CliError> {
    let (repo, root) = crate::workspace::Located::discover(&ctx.cwd).into_repo()?;
    let mut stages = frob_check::tool_trust::stages_in_work_tree(&root)
        .map_err(|e| CliError::Usage(format!("frob.toml: {e}")))?;
    stages.extend(
        frob_check::tool_trust::setup_stages_in_work_tree(&root)
            .map_err(|e| CliError::Usage(format!("frob.toml: {e}")))?,
    );
    let identity = identity_of(&repo, &root);
    require_root_commit(&identity)?;
    let key = MachineKey::load_or_create().map_err(CliError::internal)?;
    let store_path = default_store_path().map_err(CliError::internal)?;
    let store = TrustStore::open(&store_path, key).map_err(CliError::internal)?;
    let now = u64::try_from(gob_time::Clock::now(&gob_time::SystemClock).unix()).unwrap_or(0);
    let search = std::env::var_os("PATH").unwrap_or_default();
    let (plan, notes) = plan_tools(&root, &stages, &search, |s, p| {
        let subject = frob_check::tool_trust::tool_subject(s, p);
        matches!(store.consult(&identity, &subject, now), Verdict::Trusted(_))
    });
    Ok(ToolSession {
        store,
        identity,
        now,
        plan,
        notes,
    })
}

/// Show the plan and ask once; true when the person (or `--yes`) agrees.
fn approve_plan(plan: &[ToolGrant], yes: bool) -> Result<bool, CliError> {
    // frob:defer LOG001 because="the grant listing is the command's primary output, shown before the question" ticket=01M79PWQP03T5YH7QVM72KW077
    let mut out = std::io::stdout().lock();
    let listing = grant_listing(plan);
    std::io::Write::write_all(
        &mut out,
        format!("frob.toml declares these programs; granting lets them run in this repository:\n{listing}\n").as_bytes(),
    )
    .map_err(CliError::internal)?;
    Ok(yes || confirm(&mut std::io::stdin().lock(), &mut out).map_err(CliError::internal)?)
}

/// Record the session's plan in the store.
fn record_grants(session: &mut ToolSession) -> Result<(), CliError> {
    let who = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "user".to_owned());
    grant_tools(
        &mut session.store,
        &session.identity,
        &session.plan,
        &who,
        session.now,
    )
    .map(drop)
}

/// The report of a session whose plan was granted.
fn granted_payload(session: ToolSession) -> Payload<TrustData> {
    let granted = granted_rows(&session.plan);
    let mut rows = session.notes;
    rows.extend(granted.iter().map(|g| format!("granted {g}")));
    Payload::new(TrustData {
        approved: Vec::new(),
        denied: Vec::new(),
        tools_granted: granted,
    })
    .with_pretty(rows)
}

/// `frob pack trust --tools`: list, confirm, grant.
fn run_tools(yes: bool, ctx: &Context) -> Outcome<TrustData> {
    let mut session = open_tool_session(ctx)?;
    if session.plan.is_empty() {
        let mut rows = session.notes;
        rows.push("no tool program awaits a grant".to_owned());
        return Ok(nothing_granted(rows, Vec::new()));
    }
    if !approve_plan(&session.plan, yes)? {
        tracing::info!("tool grant declined");
        let denied = session.plan.iter().map(|g| g.pack.name.clone()).collect();
        return Ok(nothing_granted(vec!["nothing granted".to_owned()], denied));
    }
    record_grants(&mut session)?;
    Ok(granted_payload(session))
}

/// Ask once; true only for an explicit `y`/`yes`.
fn confirm(
    input: &mut impl std::io::BufRead,
    out: &mut impl std::io::Write,
) -> std::io::Result<bool> {
    out.write_all(b"Grant these? [y/N] ")?;
    out.flush()?;
    let mut line = String::new();
    input.read_line(&mut line)?;
    Ok(matches!(
        line.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

/// The refusal for a session without a person, deliberately free of pack names and commands.
fn needs_human(why: Presence) -> Refusal {
    let message = match why {
        Presence::Agent => {
            "trust is a review a person performs at a terminal; stop and tell the user a pack is untrusted"
        }
        _ => "trust is a review a person performs at a terminal",
    };
    Refusal::new(CODE_NEEDS_HUMAN, RefusalClass::GuardNeedsAction, message)
        .with_command(RemedyCommand::new("frob", "pack trust"))
        .requiring_human()
}

/// Run the review gate for the given session facts; `Ok` only when a person may be present.
///
/// # Errors
/// `E-TRUST-NEEDS-HUMAN` (exit 3, `requires_human`) off a terminal or under an agent marker.
pub fn gate(
    stdin_tty: bool,
    stdout_tty: bool,
    env: impl Fn(&str) -> Option<String>,
) -> Result<(), Refusal> {
    match presence(stdin_tty, stdout_tty, env) {
        Presence::Human => Ok(()),
        other => {
            tracing::warn!(?other, "trust refused: no person at a terminal");
            Err(needs_human(other))
        }
    }
}

/// The pack lock at the repository root (the file `frob check --trust-from` reads).
const LOCK_FILE: &str = "frob.packs.lock";

/// Shown where the host cannot derive a fact (the author of the last commit touching a pack).
const UNKNOWN: &str = "unknown";

/// The lock fields the review needs; the rest of the lock is ignored.
#[derive(Debug, serde::Deserialize)]
struct LockDoc {
    #[serde(default)]
    pack: Vec<LockEntry>,
}

/// One pinned pack as the lock records it.
#[derive(Debug, serde::Deserialize)]
struct LockEntry {
    name: String,
    tree: String,
    #[serde(default)]
    effects: BTreeMap<String, Vec<String>>,
}

/// The review facts for every pack in `lock_text` that `is_trusted` does not vouch for (by tree digest).
///
/// A pack never trusted before has no prior effect set, so every effect it requests is a widening.
///
/// # Errors
/// The TOML error text when `lock_text` is not a pack lock.
fn awaiting_review(
    lock_text: &str,
    is_trusted: impl Fn(&str) -> bool,
) -> Result<Vec<ReviewFacts>, String> {
    let doc: LockDoc = toml::from_str(lock_text).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for entry in doc.pack {
        if is_trusted(&entry.tree) {
            tracing::debug!(pack = %entry.name, "pack already trusted; not pending");
            continue;
        }
        let subprocess = entry.effects.contains_key("subprocess");
        let effects = entry
            .effects
            .iter()
            .flat_map(|(family, items)| {
                items.iter().map(move |i| EffectLine {
                    effect: format!("{family} {i}"),
                    delta: Delta::Added,
                })
            })
            .collect();
        tracing::info!(pack = %entry.name, "pack awaits review");
        out.push(ReviewFacts {
            pack: entry.name,
            tree_digest: entry.tree,
            effects,
            binaries: Vec::new(),
            on_protected_branch: false,
            reproduced: false,
            signed: false,
            last_author: UNKNOWN.to_owned(),
            subprocess,
        });
    }
    Ok(out)
}

/// The id of the repository's first root commit, or empty when it cannot be read.
fn root_commit(root: &Path) -> String {
    let spec = gob_git::git_spec(
        root,
        ["rev-list", "--max-parents=0", "HEAD"],
        std::time::Duration::from_secs(10),
    );
    gob_exec::Runner::new(gob_exec::Limits { jobs: 1 })
        .run(&spec)
        .ok()
        .and_then(|o| o.stdout.lines().min().map(str::to_owned))
        .unwrap_or_default()
}

/// The identity of the repository rooted at `root`, as the trust store keys its grants.
fn identity_of(repo: &Repo, root: &Path) -> RepoIdentity {
    RepoIdentity {
        root: gob_fs::canonical(root).unwrap_or_else(|_| root.to_path_buf()),
        root_commit: root_commit(root),
        remote_url: Repo::remote_url(repo, "origin").unwrap_or_default(),
    }
}

/// The text of the repository's pack lock, or `None` when it has none.
///
/// # Errors
/// An internal [`CliError`] when the lock exists but cannot be read.
fn read_lock(root: &Path) -> Result<Option<String>, CliError> {
    match std::fs::read_to_string(root.join(LOCK_FILE)) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            tracing::info!(lock = LOCK_FILE, "no pack lock; nothing awaits review");
            Ok(None)
        }
        Err(e) => Err(CliError::internal(e)),
    }
}

/// The packs awaiting review: those in the repository's pack lock with no live trust-store grant.
///
/// A missing lock means no pack awaits review.
///
/// # Errors
/// An internal [`CliError`] when the lock, the machine key or the trust store cannot be read.
fn pending(cwd: &Path, clock: &dyn gob_time::Clock) -> Result<Vec<ReviewFacts>, CliError> {
    let (repo, root) = crate::workspace::Located::discover(cwd).into_repo()?;
    match read_lock(&root)? {
        Some(text) => ungranted(&text, &repo, &root, clock),
        None => Ok(Vec::new()),
    }
}

/// The packs in `text` (the lock) that the machine's trust store holds no live grant for.
///
/// # Errors
/// An internal [`CliError`] when the machine key, the trust store or the lock text cannot be read.
fn ungranted(
    text: &str,
    repo: &Repo,
    root: &Path,
    clock: &dyn gob_time::Clock,
) -> Result<Vec<ReviewFacts>, CliError> {
    let key = MachineKey::load_or_create().map_err(CliError::internal)?;
    let store_path = default_store_path().map_err(CliError::internal)?;
    let store = TrustStore::open(&store_path, key).map_err(CliError::internal)?;
    let identity = identity_of(repo, root);
    let now = u64::try_from(clock.now().unix()).unwrap_or(0);
    awaiting_review(text, |tree| {
        matches!(store.consult(&identity, tree, now), Verdict::Trusted(_))
    })
    .map_err(|why| CliError::internal(std::io::Error::other(format!("{LOCK_FILE}: {why}"))))
}

impl Command for Trust {
    type Data = TrustData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<TrustArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<TrustArgs>(m)?;
        Ok(Self {
            tools: a.tools,
            yes: a.yes,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<TrustData> {
        gate(
            std::io::stdin().is_terminal(),
            std::io::stdout().is_terminal(),
            |k| ctx.env.get(k),
        )?;
        if self.tools {
            return run_tools(self.yes, ctx);
        }
        let (mut approved, mut denied) = (Vec::new(), Vec::new());
        for facts in pending(&ctx.cwd, &gob_time::SystemClock)? {
            let decision = gob_trust::prompt::review(
                &facts,
                &mut std::io::stdin().lock(),
                // frob:defer LOG001 because="the interactive trust review is the command's primary output" ticket=01M79PWQP03T5YH7QVM72KW077
                &mut std::io::stdout().lock(),
            )
            .map_err(CliError::internal)?;
            match decision {
                gob_trust::prompt::Decision::Approve => approved.push(facts.pack),
                gob_trust::prompt::Decision::Deny => denied.push(facts.pack),
            }
        }
        tracing::info!(
            approved = approved.len(),
            denied = denied.len(),
            "trust session done"
        );
        let rows = if approved.is_empty() && denied.is_empty() {
            vec!["no pack awaits review".to_owned()]
        } else {
            Vec::new()
        };
        Ok(Payload::new(TrustData {
            approved,
            denied,
            tools_granted: Vec::new(),
        })
        .with_pretty(rows))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCK: &str = r#"
lock_version = 1
digest_scheme = 1

[[pack]]
name = "alpha"
version = "1.0.0"
tree = "blake3:aa"
[pack.effects]
subprocess = ["git"]

[[pack]]
name = "beta"
version = "1.0.0"
tree = "blake3:bb"
"#;

    // frob:tests awaiting_review
    #[test]
    fn untrusted_packs_are_pending_with_widening_effects() {
        let got = awaiting_review(LOCK, |_| false).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].pack, "alpha");
        assert!(got[0].subprocess && got[0].widens());
        assert_eq!(got[0].effects[0].effect, "subprocess git");
        assert!(!got[1].subprocess && got[1].effects.is_empty());
    }

    // frob:tests awaiting_review
    #[test]
    fn trusted_trees_are_not_pending() {
        let got = awaiting_review(LOCK, |t| t == "blake3:aa").unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].pack, "beta");
    }

    // frob:tests awaiting_review
    #[test]
    fn malformed_lock_is_an_error() {
        assert!(awaiting_review("pack = 3", |_| false).is_err());
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob/src/trust_cmd.rs::grant_tools
    #[test]
    fn the_tools_grant_lists_what_is_ungranted_and_the_store_then_trusts_it() {
        use gob_check::ToolTrust;
        let exe = std::env::current_exe().expect("exe");
        let name = gob_path::exact_text(exe.file_stem().expect("stem"))
            .expect("name")
            .to_owned();
        let search = exe.parent().expect("dir").as_os_str().to_owned();
        let stages = frob_check::tool_trust::stages_from_toml(&format!(
            "[[check.tool]]\nname = \"t\"\ncommand = \"{name}\"\nargs = []\n"
        ));
        assert_eq!(stages.len(), 1);
        let tmp = tempfile::tempdir().expect("tempdir");
        let key = MachineKey::load_or_create_at(&tmp.path().join("key")).expect("key");
        let mut store = TrustStore::open(&tmp.path().join("store"), key).expect("store");
        let identity = RepoIdentity {
            root: tmp.path().to_path_buf(),
            root_commit: "c0".to_owned(),
            remote_url: String::new(),
        };
        let (plan, notes) = plan_tools(tmp.path(), &stages, &search, |_, _| false);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].stage, "t");
        let ids = grant_tools(&mut store, &identity, &plan, "me", 100).expect("grant");
        assert_eq!(ids.len(), 1);
        let trust = frob_check::tool_trust::FrobToolTrust::from_store(Some(store), identity, 100);
        assert!(trust.is_trusted(&stages[0], &plan[0].pack));
        let (again, _) = plan_tools(tmp.path(), &stages, &search, |s, p| trust.is_trusted(s, p));
        assert!(again.is_empty(), "a granted program is not listed again");
        // frob:ticket 01M8MR4Y16VVTPVP024B0231VX
        // a second stage running the same program with other args is not covered by the grant
        let mut other = stages[0].clone();
        other.name = "u".to_owned();
        other.args = vec!["--other".to_owned()];
        let both = [stages[0].clone(), other];
        let (rest, _) = plan_tools(tmp.path(), &both, &search, |s, p| trust.is_trusted(s, p));
        assert_eq!(rest.len(), 1, "{rest:?}");
        assert_eq!(rest[0].stage, "u");
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob/src/trust_cmd.rs::confirm
    #[test]
    fn only_an_explicit_yes_confirms() {
        let ask = |a: &str| confirm(&mut a.as_bytes(), &mut Vec::new()).expect("io");
        assert!(ask("y\n") && ask("YES\n"));
        assert!(!ask("\n") && !ask("no\n") && !ask(""));
    }

    // frob:ticket 01M8NH6KVT0QEB6AA2J2QE5WBW
    // frob:tests crates/frob/src/trust_cmd.rs::require_root_commit
    #[test]
    fn an_empty_root_commit_is_refused() {
        let mut identity = RepoIdentity {
            root: std::path::PathBuf::from("."),
            root_commit: String::new(),
            remote_url: String::new(),
        };
        assert!(require_root_commit(&identity).is_err());
        identity.root_commit = "c0".to_owned();
        assert!(require_root_commit(&identity).is_ok());
    }
}
