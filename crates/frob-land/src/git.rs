//! The few git operations `land` needs that `gob-git` does not offer, spawned through `gob-exec`.
//!
//! `gob-git` has no ref update, worktree removal or branch deletion, so these
//! run `git` through the repository's own runner (the spawn counter sees them).

use gob_path::Shown;
use std::path::Path;
use std::time::Duration;

use gob_exec::{Outcome, Program, Spec};
use gob_git::Repo;

use crate::error::LandError;

/// Wall-clock limit of one git spawn.
const TIMEOUT: Duration = Duration::from_secs(120);

/// The exit code and combined output of a finished git process.
#[derive(Debug, Clone)]
pub(crate) struct GitRun {
    /// Process exit code.
    pub code: i32,
    /// Stdout followed by stderr; for messages. A parser reads [`GitRun::stdout`] so a stderr warning cannot corrupt it.
    pub text: String,
    /// Stdout alone (trimmed), the text structured output is parsed from.
    pub stdout: String,
}

impl GitRun {
    /// True when git exited zero.
    pub(crate) fn ok(&self) -> bool {
        self.code == 0
    }
}

/// Attempts a git command gets while another process holds a git lock file.
const LOCK_ATTEMPTS: u32 = 8;
/// First backoff ceiling after a lock collision; doubles per attempt up to [`LOCK_BACKOFF_MAX`].
const LOCK_BACKOFF_BASE: Duration = Duration::from_millis(100);
/// Largest backoff ceiling after a lock collision.
const LOCK_BACKOFF_MAX: Duration = Duration::from_secs(2);

/// True when git's output says it could not take `index.lock` (or another `.lock`) because it exists,
/// or (Windows) could not open a `.git` file a concurrent writer was mid-rename on ("Permission denied").
fn is_lock_collision(text: &str) -> bool {
    (text.contains(".lock")
        && (text.contains("File exists") || text.contains("another git process")))
        || (text.contains("unable to access") && text.contains("Permission denied"))
}

/// Run `git <args>` in `cwd` through `repo`'s runner, retrying with backoff while a concurrent writer holds a git lock (frob:ticket 01M4DYPDCTK6KR5DXFQW7NXA6R).
pub(crate) fn git(repo: &Repo, cwd: &Path, args: &[&str]) -> Result<GitRun, LandError> {
    git_with_backoff(
        repo,
        cwd,
        args,
        LOCK_BACKOFF_BASE,
        LOCK_BACKOFF_MAX,
        &std::thread::sleep,
    )
}

/// [`git`] with an explicit backoff and an injected `pause`, so a test need not wait seconds.
fn git_with_backoff(
    repo: &Repo,
    cwd: &Path,
    args: &[&str],
    base: Duration,
    max: Duration,
    pause_for: &dyn Fn(Duration),
) -> Result<GitRun, LandError> {
    let mut run = spawn(repo, cwd, Program::Git, args)?;
    for attempt in 1..LOCK_ATTEMPTS {
        if run.ok() || !is_lock_collision(&run.text) {
            return Ok(run);
        }
        // Half the ceiling fixed, half jittered, so racing processes spread out.
        let pause = gob_time::equal_jitter(
            gob_time::backoff_ceiling(base, max, attempt),
            attempt,
            "git-lock",
        );
        tracing::warn!(attempt, ?pause, args = %args.join(" "), "git lock held by another process; backing off");
        pause_for(pause);
        run = spawn(repo, cwd, Program::Git, args)?;
    }
    if !run.ok() && is_lock_collision(&run.text) {
        tracing::warn!(args = %args.join(" "), "git lock still held after the retry budget");
    }
    Ok(run)
}

/// Git's refusal text made readable for a message: tabs (the file list's indent) become spaces, and a
/// "local changes would be overwritten" refusal gets the likely cause, since `git status` can look clean.
// frob:ticket 01M9GMH1NEJ3Z422JSAZCZ7T0Q
pub(crate) fn explain_refusal(text: &str) -> String {
    let flat = text.replace('\t', "    ");
    if flat.contains("would be overwritten") {
        format!(
            "{flat}\n(the files listed differ in the base checkout's working tree; if `git status` shows nothing, the cause is line endings: core.autocrlf or .gitattributes converts them differently from the hardened git frob runs)"
        )
    } else {
        flat
    }
}

/// Run `cargo <args>` in `cwd` through `repo`'s runner (frob:ticket 01M418TM2GZ24YPQE7ECTKE1J4).
pub(crate) fn cargo(repo: &Repo, cwd: &Path, args: &[&str]) -> Result<GitRun, LandError> {
    spawn(repo, cwd, Program::Cargo, args)
}

/// Exact non-secret names a candidate's cargo needs besides the baseline (TLS, proxies, Windows MSVC discovery).
const CARGO_ENV: &[&str] = &[
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "NO_PROXY",
    "SCCACHE_DIR",
    "LOCALAPPDATA",
    "APPDATA",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "PROGRAMDATA",
    "COMSPEC",
    "WINDIR",
    "NUMBER_OF_PROCESSORS",
];

/// Name prefixes of the build configuration the caller's cargo runs under (profile, target dir, flags).
const CARGO_ENV_PREFIXES: &[&str] = &["CARGO_", "RUST", "VSCMD_", "VCINSTALL", "WINDOWSSDK"];

/// The scrubbed environment a candidate's cargo gets: the caller's build configuration but no
/// secret-shaped variable, so a candidate `build.rs` cannot read the caller's tokens.
// frob:ticket 01M96B986ZXAX0252SW8HFPHB0
pub(crate) fn cargo_env() -> gob_exec::EnvPolicy {
    let configured = std::env::vars_os()
        .filter_map(|(k, _)| gob_path::exact_text(&k).map(str::to_owned))
        .filter(|k| {
            let up = k.to_ascii_uppercase();
            CARGO_ENV_PREFIXES.iter().any(|p| up.starts_with(p)) && !gob_exec::is_secret_shaped(k)
        });
    gob_exec::EnvPolicy::scrubbed(CARGO_ENV.iter().map(|s| (*s).to_owned()).chain(configured))
}

fn spawn(repo: &Repo, cwd: &Path, program: Program, args: &[&str]) -> Result<GitRun, LandError> {
    let name = format!("{program:?}");
    let policy = if program == Program::Cargo {
        cargo_env()
    } else {
        gob_exec::EnvPolicy::Inherit
    };
    let spec = if program == Program::Git {
        gob_git::git_spec(cwd, args, TIMEOUT)
    } else {
        Spec {
            program,
            args: args.iter().map(|s| (*s).to_owned()).collect(),
            cwd: Some(cwd.to_path_buf()),
            env: Vec::new(),
            timeout: TIMEOUT,
            capture: true,
        }
    };
    tracing::info!(program = %name, args = %args.join(" "), cwd = %Shown::of(cwd), "land spawn");
    let out = repo
        .runner()
        .run_with_env(&spec, &policy)
        .map_err(|e| LandError::Config(format!("{name} {}: {e}", args.join(" "))))?;
    match out.status {
        Outcome::Exited(code) => Ok(GitRun {
            code,
            text: format!("{}{}", out.stdout, out.stderr).trim().to_owned(),
            stdout: out.stdout.trim().to_owned(),
        }),
        other => Err(LandError::Config(format!(
            "{name} {}: {other:?}: {}",
            args.join(" "),
            out.stderr
        ))),
    }
}

/// Take the exclusive advisory lock at `lock` (creating it and its parent) until the returned file drops.
pub(crate) fn lock_exclusive(lock: &Path) -> Result<std::fs::File, LandError> {
    gob_fs::ensure_parent(lock)
        .map_err(|e| LandError::io(format!("creating the parent of {}", Shown::of(lock)), e))?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock)
        .map_err(|e| LandError::io(format!("opening {}", Shown::of(lock)), e))?;
    file.lock()
        .map_err(|e| LandError::io(format!("locking {}", Shown::of(lock)), e))?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M4DYPDCTK6KR5DXFQW7NXA6R
    // frob:tests crates/frob-land/src/git.rs::git_with_backoff
    #[test]
    fn a_git_command_waits_out_a_held_index_lock() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        std::fs::write(dir.path().join("f.txt"), "x\n").expect("file");
        let lock = repo.git_dir().join("index.lock");
        std::fs::write(&lock, b"").expect("lock");
        let blocked = spawn(&repo, dir.path(), Program::Git, &["add", "f.txt"]).expect("spawn");
        assert!(
            !blocked.ok() && is_lock_collision(&blocked.text),
            "{}",
            blocked.text
        );
        // The injected pause stands in for the wait: the other process releases the lock "during" it.
        let release_on_pause = |_: Duration| std::fs::remove_file(&lock).expect("release");
        let run = git_with_backoff(
            &repo,
            dir.path(),
            &["add", "f.txt"],
            Duration::from_millis(50),
            Duration::from_millis(400),
            &release_on_pause,
        )
        .expect("git");
        assert!(!lock.exists(), "the pause released the lock");
        assert!(run.ok(), "retried until the lock cleared: {}", run.text);
    }

    // frob:ticket 01M9GMH1NEJ3Z422JSAZCZ7T0Q
    // frob:tests crates/frob-land/src/git.rs::explain_refusal
    #[test]
    fn a_refusal_shows_no_raw_tab_and_names_the_line_ending_cause() {
        let text = "error: Your local changes to the following files would be overwritten by merge:\n\tf.toml\nAborting";
        let out = explain_refusal(text);
        assert!(!out.contains('\t') && out.contains("    f.toml"), "{out}");
        assert!(out.contains("line endings"), "{out}");
        assert_eq!(explain_refusal("fatal: x\ty"), "fatal: x    y");
    }

    // frob:ticket 01M4DYPDCTK6KR5DXFQW7NXA6R
    // frob:tests crates/frob-land/src/git.rs::is_lock_collision
    #[test]
    fn only_lock_collisions_are_retried() {
        assert!(is_lock_collision(
            "fatal: Unable to create '/r/.git/index.lock': File exists."
        ));
        assert!(!is_lock_collision("fatal: not a git repository"));
        assert!(!is_lock_collision(
            "error: Your local changes would be overwritten"
        ));
    }

    /// Marker variable: set, the probe test builds a package through [`cargo`]; unset, it does nothing.
    const PROBE_VAR: &str = "FROB_LAND_CARGO_ENV_PROBE";
    /// Name of the probe test, re-run by the parent test with the profile environment set.
    const PROBE_TEST: &str = "git::tests::land_cargo_probe_child";

    /// Write a package whose build script fails unless the build profile has `OPT_LEVEL` 2.
    fn write_probe_package(p: &Path) {
        write_probe_manifest(p);
        write_probe_build_script(p);
    }

    /// Write the probe's manifest and empty lib so cargo has a crate to build.
    fn write_probe_manifest(p: &Path) {
        let manifest =
            "[package]\nname = \"probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n";
        std::fs::create_dir(p.join("src")).expect("src");
        std::fs::write(p.join("Cargo.toml"), manifest).expect("manifest");
        std::fs::write(p.join("src/lib.rs"), "").expect("lib");
    }

    /// Write the build script that asserts the caller's profile env reached cargo.
    fn write_probe_build_script(p: &Path) {
        let build = "fn main() { assert_eq!(std::env::var(\"OPT_LEVEL\").unwrap(), \"2\"); }\n";
        std::fs::write(p.join("build.rs"), build).expect("build.rs");
    }

    /// Child half: build the probe package through [`cargo`] and assert it succeeded (no-op unless [`PROBE_VAR`] is set).
    #[test]
    fn land_cargo_probe_child() {
        let armed = std::env::var_os(PROBE_VAR).is_some();
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        write_probe_package(dir.path());
        let run = cargo(&repo, dir.path(), &["build", "--offline"]).expect("spawn cargo");
        assert!(
            !armed || run.ok(),
            "CARGO_PROFILE_* did not reach cargo: {}",
            run.text
        );
    }

    // frob:ticket 01M96B986ZXAX0252SW8HFPHB0
    // frob:tests crates/frob-land/src/git.rs::cargo_env
    #[test]
    fn cargo_env_drops_secret_shaped_names_and_keeps_the_path() {
        let parent = [
            ("PATH", "/bin"),
            ("GITHUB_TOKEN", "t"),
            ("CARGO_REGISTRY_TOKEN", "t"),
            ("AWS_SECRET_ACCESS_KEY", "t"),
        ]
        .map(|(k, v)| (k.into(), v.into()));
        let names: Vec<String> = cargo_env()
            .resolve(parent)
            .unwrap_or_default()
            .into_iter()
            .map(|(k, _)| gob_path::exact_text(&k).unwrap_or_default().to_owned())
            .collect();
        assert!(
            names.iter().any(|n| n.eq_ignore_ascii_case("PATH")),
            "{names:?}"
        );
        assert_eq!(names.len(), 1, "{names:?}");
    }

    // frob:ticket 01M5EH4JK63Q7HEJ2PZ3A55YQE
    // frob:tests crates/frob-land/src/git.rs::cargo
    #[test]
    fn land_cargo_inherits_the_callers_profile_env() {
        let exe = std::env::current_exe().expect("current_exe");
        let env = [
            (PROBE_VAR, "1"),
            ("CARGO_INCREMENTAL", "0"),
            ("CARGO_PROFILE_DEV_OPT_LEVEL", "2"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .to_vec();
        let spec = Spec {
            program: Program::Hook { path: exe },
            args: vec!["--exact".to_owned(), PROBE_TEST.to_owned()],
            cwd: None,
            env,
            timeout: Duration::from_secs(300),
            capture: true,
        };
        let out = gob_exec::Runner::new(gob_exec::Limits { jobs: 1 })
            .run(&spec)
            .expect("re-run the test binary");
        assert!(
            matches!(out.status, Outcome::Exited(0)),
            "{}{}",
            out.stdout,
            out.stderr
        );
    }
}
