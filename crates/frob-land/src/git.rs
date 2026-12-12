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

/// Run `git <args>` in `cwd` through `repo`'s runner, retrying with backoff while a concurrent writer holds a git lock (frob:ticket 01M4DYPDCTK6KR5DXFQW7NXA6R).
// frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
pub(crate) fn git(repo: &Repo, cwd: &Path, args: &[&str]) -> Result<GitRun, LandError> {
    tracing::info!(args = %args.join(" "), cwd = %Shown::of(cwd), "land spawn");
    let opts = gob_git::GitOpts::with_timeout(TIMEOUT);
    let out = repo
        .git(cwd, args, &opts)
        .map_err(|e| LandError::Config(e.to_string()))?;
    Ok(GitRun {
        code: out.code,
        text: out.text.trim().to_owned(),
        stdout: out.stdout.trim().to_owned(),
    })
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
    let policy = cargo_env();
    let spec = Spec {
        program,
        args: args.iter().map(|s| (*s).to_owned()).collect(),
        cwd: Some(cwd.to_path_buf()),
        env: Vec::new(),
        timeout: TIMEOUT,
        capture: true,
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

    // frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
    // frob:tests crates/frob-land/src/git.rs::git
    #[test]
    fn land_git_reports_the_exit_code_and_stdout_of_a_run() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        let run = git(&repo, dir.path(), &["rev-parse", "--git-dir"]).expect("git");
        assert!(run.ok() && run.stdout.contains(".git"), "{}", run.text);
        let bad = git(&repo, dir.path(), &["rev-parse", "--verify", "nope"]).expect("git");
        assert!(!bad.ok());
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
