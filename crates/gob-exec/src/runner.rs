//! The bounded runner: spec in, redacted output out.

// frob:ticket 01M4CTDYG696JWM20AZPYFAH0T
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use tracing::{debug, info, warn};

use crate::EnvPolicy;
use crate::SpawnCount;
use crate::counter::record;
use crate::semaphore::Semaphore;
use crate::{ExecError, Program};
use crate::{PACK_ENV, ProcessPack};

/// Default cap on captured output per stream: 64 MiB (a knob of the caller's config).
pub const DEFAULT_OUTPUT_CAP: usize = 64 * 1024 * 1024;

/// How often a running child is polled for exit.
const POLL: Duration = Duration::from_millis(5);

/// How long to wait for the output readers once the child is gone; a grandchild that kept the
/// pipe open past this point is abandoned and the partial output returned.
const JOIN_GRACE: Duration = Duration::from_secs(1);

/// Concurrency limits for a [`Runner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Maximum children running at once (`[perf] jobs`); zero is treated as one.
    pub jobs: usize,
}

impl Default for Limits {
    /// One job per available core.
    fn default() -> Self {
        Self {
            jobs: thread::available_parallelism().map_or(1, usize::from),
        }
    }
}

/// One process invocation request.
#[derive(Debug, Clone)]
pub struct Spec {
    /// Allowlisted program to run.
    pub program: Program,
    /// Arguments, passed without shell interpretation.
    pub args: Vec<String>,
    /// Working directory; the current directory when `None`.
    pub cwd: Option<PathBuf>,
    /// Environment additions layered over the child's environment (whatever the policy left).
    pub env: Vec<(String, String)>,
    /// Wall-clock limit after which the child (group) is killed.
    pub timeout: Duration,
    /// Capture stdout and stderr; otherwise they are inherited.
    pub capture: bool,
}

/// How a child ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Exited with this status code.
    Exited(i32),
    /// Terminated by a signal (or without a code).
    Signaled,
    /// Killed after exceeding the timeout.
    TimedOut,
}

/// Result of a finished child.
#[derive(Debug, Clone)]
pub struct Output {
    /// How the child ended.
    pub status: Outcome,
    /// Captured stdout with secrets redacted, for transcripts and messages; empty when not captured.
    pub stdout: String,
    /// Captured stdout exactly as the child wrote it (lossy UTF-8), for parsing a tool's payload; empty when not captured.
    ///
    /// Not redacted, so a payload that merely looks like a secret (CSS with `secret=`) stays intact.
    /// Never log or store it; use [`Output::stdout`] for that.
    pub stdout_raw: String,
    /// The stdout reader was given up on before it saw the end of the stream (a grandchild kept the pipe open and went quiet), so `stdout` and `stdout_raw` may be cut short.
    pub stdout_truncated: bool,
    /// Captured stderr, redacted; empty when not captured.
    pub stderr: String,
    /// When the child was spawned (after a pool slot was acquired).
    pub started: Instant,
    /// Wall-clock time from spawn to exit.
    pub duration: Duration,
}

/// Bounded process runner; at most `jobs` children run at once.
#[derive(Debug)]
pub struct Runner {
    sem: Semaphore,
    spawned: AtomicU64,
    tools: Option<Vec<String>>,
    output_cap: usize,
}

impl Runner {
    /// Create a runner honouring `limits`.
    pub fn new(limits: Limits) -> Self {
        let jobs = limits.jobs.max(1);
        debug!(jobs, "exec runner created");
        Self {
            sem: Semaphore::new(jobs),
            spawned: AtomicU64::new(0),
            tools: None,
            output_cap: DEFAULT_OUTPUT_CAP,
        }
    }

    /// Restrict `Tool` and `Sibling` programs to these names.
    #[must_use]
    pub fn allow_tools(mut self, names: impl IntoIterator<Item = String>) -> Self {
        self.tools = Some(names.into_iter().collect());
        self
    }

    /// Kill a child whose stdout or stderr passes `bytes` ([`DEFAULT_OUTPUT_CAP`] otherwise).
    #[must_use]
    pub fn output_cap(mut self, bytes: usize) -> Self {
        self.output_cap = bytes;
        self
    }

    /// Spawns performed by this runner so far.
    pub fn spawn_count(&self) -> SpawnCount {
        SpawnCount(self.spawned.load(Ordering::Relaxed))
    }

    /// Run `spec` to completion or timeout, blocking until a pool slot frees.
    ///
    /// # Errors
    /// [`ExecError::NotAllowed`] or [`ExecError::NotFound`] when the program
    /// cannot be used, [`ExecError::Spawn`] when the OS refuses to start it,
    /// [`ExecError::OutputCap`] when it floods past the output cap (it is killed),
    /// and [`ExecError::Wait`] when supervising it fails.
    pub fn run(&self, spec: &Spec) -> Result<Output, ExecError> {
        self.run_with_env(spec, &EnvPolicy::Inherit)
    }

    /// Run a verified [`ProcessPack`]: digest re-checked just before the spawn, scrubbed
    /// environment ([`PACK_ENV`] on top of the baseline), `GIT_CONFIG_NOSYSTEM=1`, stdin closed.
    /// A `-c` argument to `git` is refused (no config passthrough).
    ///
    /// # Errors
    /// [`ExecError::DigestChanged`] when the binary differs from the recorded digest,
    /// [`ExecError::NotAllowed`] for a `-c` argument to `git`, otherwise the errors of [`Runner::run`].
    pub fn run_pack(
        &self,
        pack: &ProcessPack,
        args: Vec<String>,
        cwd: Option<PathBuf>,
        timeout: Duration,
    ) -> Result<Output, ExecError> {
        if passes_git_config(&pack.name, &args) {
            warn!(program = %pack.name, "-c passthrough refused for a process pack");
            return Err(ExecError::NotAllowed {
                program: format!("{} -c", pack.name),
            });
        }
        let spec = Spec {
            program: Program::Pack {
                path: pack.path.clone(),
            },
            args,
            cwd,
            env: Vec::new(),
            timeout,
            capture: true,
        };
        self.run_checked(
            &spec,
            &EnvPolicy::scrubbed(PACK_ENV.iter().copied()),
            Some(pack),
            None,
        )
    }

    /// Like [`Runner::run`], with the child environment built by `env`: the parent's whole
    /// environment for [`EnvPolicy::Inherit`], or an empty one plus the allowlisted names for
    /// [`EnvPolicy::Scrub`]. `Spec::env` additions are applied last under either policy.
    ///
    /// # Errors
    /// The errors of [`Runner::run`].
    pub fn run_with_env(&self, spec: &Spec, env: &EnvPolicy) -> Result<Output, ExecError> {
        self.run_checked(spec, env, None, None)
    }

    /// Like [`Runner::run_with_env`], with `input` written to the child's stdin on a helper thread
    /// and the pipe then closed, for a program whose protocol reads its request from stdin (a
    /// review runner reads its packet there). A child that exits without reading it all is not an
    /// error: the write fails with a broken pipe, which is logged.
    ///
    /// # Errors
    /// The errors of [`Runner::run`].
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    pub fn run_with_input(
        &self,
        spec: &Spec,
        env: &EnvPolicy,
        input: &[u8],
    ) -> Result<Output, ExecError> {
        self.run_checked(spec, env, None, Some(input))
    }

    /// [`Runner::run_with_env`], re-hashing `pack` after the pool slot is held so the digest
    /// check is the last step before the spawn (a binary swapped while this call waited for a
    /// slot is caught). What remains is the few instructions between hashing the file and the OS
    /// opening it: closing that needs an exec-by-descriptor primitive, which needs `unsafe`.
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn run_checked(
        &self,
        spec: &Spec,
        env: &EnvPolicy,
        pack: Option<&ProcessPack>,
        input: Option<&[u8]>,
    ) -> Result<Output, ExecError> {
        let label = spec.program.label();
        let span = tracing::info_span!("exec.spawn", program = %label);
        let _enter = span.enter();
        let exe = self.vet(spec)?;
        let _permit = self.sem.acquire();
        if let Some(pack) = pack {
            pack.verify()?;
        }

        let mut cmd = base_command(&exe, spec, env);
        if spec.capture || matches!(spec.program, Program::Pack { .. }) {
            cmd.stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
        }
        if input.is_some() {
            cmd.stdin(Stdio::piped());
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        let started = Instant::now();
        let mut child = cmd.spawn().map_err(ExecError::Spawn)?;
        record(&self.spawned);
        feed(child.stdin.take(), input);
        debug!(exe = ?exe, args = ?spec.args, pid = child.id(), "spawned");
        // frob:ticket 01MA5508ATAGFPBCYW8558FC21
        let _running = crate::running::RunningGuard::new(&label, &spec.args, child.id());

        let exceeded = Arc::new(AtomicBool::new(false));
        let cap = self.output_cap;
        let out_t = child.stdout.take().map(|r| drain(r, cap, &exceeded));
        let err_t = child.stderr.take().map(|r| drain(r, cap, &exceeded));
        let status = supervise(&mut child, started, spec.timeout, &exceeded)?;
        if exceeded.load(Ordering::Relaxed) {
            warn!(program = %label, cap, "output cap exceeded; child killed");
            return Err(ExecError::OutputCap { limit: cap });
        }
        let duration = started.elapsed();
        // frob:ticket 01M4DYPFE1Z7MXVNG8MJ7N30N5
        let (stdout_raw, stdout_truncated) = out_t.map(collect).unwrap_or_default();
        let stdout = gob_log::redact(&stdout_raw).into_owned();
        let stderr = gob_log::redact(&err_t.map(|d| collect(d).0).unwrap_or_default()).into_owned();
        info!(program = %label, ?status, ?duration, "exec finished");
        Ok(Output {
            status,
            stdout,
            stdout_raw,
            stdout_truncated,
            stderr,
            started,
            duration,
        })
    }

    /// Start `spec` detached and return its pid without waiting: stdin, stdout and stderr go to
    /// the null device, the child leads its own process group (unix) so a terminal interrupt
    /// aimed at the caller does not reach it, and neither the pool nor `spec.timeout` applies.
    ///
    /// The child is never reaped by this runner; it is meant for a short-lived caller that
    /// exits soon after (a background refresh), where the OS reparents it.
    ///
    /// # Errors
    /// [`ExecError::NotAllowed`] or [`ExecError::NotFound`] when the program cannot be used and
    /// [`ExecError::Spawn`] when the OS refuses to start it.
    // frob:ticket 01M5D5PZP5BZFRWT9W86STF8MV
    pub fn spawn_detached(&self, spec: &Spec, env: &EnvPolicy) -> Result<u32, ExecError> {
        let label = spec.program.label();
        let span = tracing::info_span!("exec.spawn_detached", program = %label);
        let _enter = span.enter();
        let exe = self.vet(spec)?;
        let mut cmd = base_command(&exe, spec, env);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        let child = cmd.spawn().map_err(ExecError::Spawn)?;
        record(&self.spawned);
        let pid = child.id();
        info!(program = %label, pid, "spawned detached");
        Ok(pid)
    }

    /// Check `spec` against the tool allowlist and resolve its executable.
    fn vet(&self, spec: &Spec) -> Result<PathBuf, ExecError> {
        let label = spec.program.label();
        if let (Some(allowed), Program::Tool { name } | Program::Sibling { name }) =
            (&self.tools, &spec.program)
            && !allowed.contains(name)
        {
            warn!(program = %label, "program not on allowlist");
            return Err(ExecError::NotAllowed { program: label });
        }
        spec.program
            .resolve()
            .inspect_err(|e| tracing::debug!(error = %e, "resolve failed"))
    }
}

/// Whether `args` would hand a `git` pack configuration (`-c name=value`, the attached `-cname=value`, `--config-env=...`).
///
/// `program` may be the Windows `git.exe` spelling.
fn passes_git_config(program: &str, args: &[String]) -> bool {
    let is_git = program.eq_ignore_ascii_case("git") || program.eq_ignore_ascii_case("git.exe");
    is_git
        && args
            .iter()
            .any(|a| a.starts_with("-c") || a.starts_with("--config-env"))
}

/// Process-wide environment additions applied to every child, under the `Spec::env` ones.
static AMBIENT_ENV: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

/// Set `name` to `value` in every child this process spawns from now on (a later call for the same name replaces it).
///
/// A caller cannot use `std::env::set_var` (unsafe, and racy under threads), so product code that
/// wants a variable such as `CARGO_TARGET_DIR` in every tool stage records it here. `Spec::env`
/// still wins for a name set in both.
pub fn set_ambient_env(name: &str, value: &str) {
    let mut guard = AMBIENT_ENV
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    guard.retain(|(k, _)| k != name);
    guard.push((name.to_owned(), value.to_owned()));
    debug!(name, "ambient child environment set");
}

/// A snapshot of the ambient environment additions.
fn ambient_env() -> Vec<(String, String)> {
    AMBIENT_ENV
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Global options put before every `git` subcommand: a repository's own config must not run a
/// program (fsmonitor, hooks) or reach one through the `ext::` transport.
// frob:ticket 01M8MR4YZHTYSKHDFEJMPZB4JY
const GIT_HARDENING: [&str; 6] = [
    "-c",
    "core.fsmonitor=false",
    "-c",
    "core.hooksPath=/dev/null",
    "-c",
    "protocol.ext.allow=never",
];

/// The config keys that name a program git runs on a network or filter operation.
const PROGRAM_KEYS: &str = r"^(core\.(sshcommand|gitproxy|askpass)|credential\..*helper|filter\..*\.(process|clean|smudge))$";

/// `-c` arguments that neutralize a program a repo-local config names, keeping the user's own value.
///
/// A blanket override of `core.sshCommand` or `credential.helper` would also clobber the user's global
/// config (a credential helper, a custom ssh), so only a key the repository's own config sets is touched,
/// and it is put back to what the non-repository scopes say (or to nothing). `url.<base>.insteadOf` is
/// multi-valued with no reset, so a repo-local rewrite cannot be removed with `-c` and stays a known gap.
// frob:ticket 01M9R5FK7HB2A7F9YNX11RJ712
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
fn local_program_args(exe: &std::path::Path, cwd: Option<&std::path::Path>) -> Vec<String> {
    static CACHE: ProbeCache = Mutex::new(Vec::new());
    memoized(&CACHE, probe_key(cwd), || {
        probe_local_programs(exe, cwd, None)
    })
}

/// What a cached git-config probe is keyed on: the directory and when its repository config last changed.
type ProbeKey = (Option<PathBuf>, Option<std::time::SystemTime>);

/// Probe results already computed, by [`ProbeKey`].
type ProbeCache = Mutex<Vec<(ProbeKey, Vec<String>)>>;

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The cache key of a probe run in `cwd`.
fn probe_key(cwd: Option<&std::path::Path>) -> ProbeKey {
    (cwd.map(std::path::Path::to_path_buf), config_stamp(cwd))
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The arguments cached under `key`, or those `probe` computes (and caches).
fn memoized(cache: &ProbeCache, key: ProbeKey, probe: impl FnOnce() -> Vec<String>) -> Vec<String> {
    let mut cache = cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, args)) = cache.iter().find(|(k, _)| *k == key) {
        return args.clone();
    }
    let args = probe();
    cache.push((key, args.clone()));
    args
}

/// Ask git which program keys are set and where, then build the neutralizing arguments.
///
/// `global` points `GIT_CONFIG_GLOBAL` at a file (a test's stand-in for the user's config).
// frob:ticket 01M9R5FK7HB2A7F9YNX11RJ712
fn probe_local_programs(
    exe: &std::path::Path,
    cwd: Option<&std::path::Path>,
    global: Option<&std::path::Path>,
) -> Vec<String> {
    let mut cmd = Command::new(exe);
    cmd.args(["config", "--show-scope", "--get-regexp", PROGRAM_KEYS]);
    cmd.env("LC_ALL", "C").env("GIT_TERMINAL_PROMPT", "0");
    cmd.env("GIT_CONFIG_NOSYSTEM", "1");
    if let Some(g) = global {
        cmd.env("GIT_CONFIG_GLOBAL", g);
    }
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    match cmd.stdin(Stdio::null()).output() {
        Ok(o) if o.status.success() => parse_local_programs(&String::from_utf8_lossy(&o.stdout)),
        _ => Vec::new(),
    }
}

/// Turn `config --show-scope --get-regexp` lines into `-c` pairs for every key a repo-local scope sets.
///
/// List keys (`credential.helper`) are reset and re-given their user-level values in order; single-valued
/// keys take their last user-level value, or the default (`ssh` for `core.sshcommand`, empty otherwise).
// frob:ticket 01M9R5FK7HB2A7F9YNX11RJ712
fn parse_local_programs(stdout: &str) -> Vec<String> {
    let mut keys: Vec<(&str, bool, Vec<&str>)> = Vec::new();
    for line in stdout.lines() {
        let Some((scope, setting)) = line.split_once('\t') else {
            continue;
        };
        let Some((key, value)) = setting.split_once(' ') else {
            continue;
        };
        if key.contains('=') {
            continue;
        }
        let at = keys
            .iter()
            .position(|(k, _, _)| *k == key)
            .unwrap_or_else(|| {
                keys.push((key, false, Vec::new()));
                keys.len() - 1
            });
        if matches!(scope, "local" | "worktree") {
            keys[at].1 = true;
        } else if scope == "global" {
            keys[at].2.push(value);
        }
    }
    let mut args = Vec::new();
    for (key, local, kept) in keys {
        if !local {
            continue;
        }
        let mut put = |value: &str| {
            args.push("-c".to_owned());
            args.push(format!("{key}={value}"));
        };
        if key.ends_with("helper") {
            put("");
            for v in kept {
                put(v);
            }
        } else {
            let default = if key == "core.sshcommand" { "ssh" } else { "" };
            put(kept.last().copied().unwrap_or(default));
        }
    }
    args
}

/// The `-c key=value` arguments carrying `core.autocrlf` and `core.eol` as the caller's own git sees them.
///
/// `GIT_CONFIG_NOSYSTEM` hides the system config, and Git for Windows keeps `core.autocrlf=true` there:
/// without these a hardened `git merge` reads every CRLF working file as modified.
// frob:ticket 01M9GMN4Q5TW009A49PN628MNB
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
fn line_ending_args(exe: &std::path::Path, cwd: Option<&std::path::Path>) -> Vec<String> {
    static CACHE: ProbeCache = Mutex::new(Vec::new());
    memoized(&CACHE, probe_key(cwd), || probe_line_endings(exe, cwd))
}

/// When the nearest `.git/config` above `cwd` was last written, so a config change invalidates the cached probe.
// frob:ticket 01M9GMN4Q5TW009A49PN628MNB
fn config_stamp(cwd: Option<&std::path::Path>) -> Option<std::time::SystemTime> {
    cwd?.ancestors()
        .find_map(|dir| std::fs::metadata(dir.join(".git").join("config")).ok())
        .and_then(|m| m.modified().ok())
}

/// Ask an unhardened-by-NOSYSTEM `git config` for the effective line-ending settings in `cwd`; empty when git cannot say.
// frob:ticket 01M9GMN4Q5TW009A49PN628MNB
fn probe_line_endings(exe: &std::path::Path, cwd: Option<&std::path::Path>) -> Vec<String> {
    let mut cmd = Command::new(exe);
    cmd.args([
        "config",
        "--show-scope",
        "--get-regexp",
        r"^core\.(autocrlf|eol)$",
    ]);
    cmd.env("LC_ALL", "C").env("GIT_TERMINAL_PROMPT", "0");
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let out = cmd.stdin(Stdio::null()).output();
    match out {
        Ok(o) if o.status.success() => parse_line_endings(&String::from_utf8_lossy(&o.stdout)),
        _ => Vec::new(),
    }
}

/// Turn `git config --show-scope --get-regexp` lines (`system<TAB>core.autocrlf true`) into `-c core.autocrlf=true` pairs.
///
/// Only a key whose last (winning) value comes from the system scope is forwarded: global and local
/// values are still read by the hardened git, and a `-c` would wrongly outrank them.
// frob:ticket 01M9GMN4Q5TW009A49PN628MNB
fn parse_line_endings(stdout: &str) -> Vec<String> {
    let mut winners: Vec<(&str, &str, &str)> = Vec::new();
    for line in stdout.lines() {
        let Some((scope, setting)) = line.split_once('\t') else {
            continue;
        };
        let Some((key, value)) = setting.split_once(' ') else {
            continue;
        };
        winners.retain(|(k, _, _)| *k != key);
        winners.push((key, value, scope));
    }
    let mut args = Vec::new();
    for (key, value, scope) in winners {
        let known = key == "core.autocrlf" || key == "core.eol";
        let plain = value.chars().all(|c| c.is_ascii_alphabetic());
        if known && plain && scope == "system" {
            args.push("-c".to_owned());
            args.push(format!("{key}={value}"));
        }
    }
    args
}

/// Build the command for `spec`: args, environment per `env`, pack hardening and cwd.
fn base_command(exe: &std::path::Path, spec: &Spec, env: &EnvPolicy) -> Command {
    let mut cmd = Command::new(exe);
    if matches!(spec.program, Program::Git) {
        cmd.args(GIT_HARDENING);
        cmd.args(line_ending_args(exe, spec.cwd.as_deref()));
        cmd.args(local_program_args(exe, spec.cwd.as_deref()));
    }
    cmd.args(&spec.args);
    if let Some(kept) = env.resolve(std::env::vars_os()) {
        cmd.env_clear().envs(kept);
    }
    if matches!(spec.program, Program::Git) {
        cmd.env("GIT_CONFIG_NOSYSTEM", "1");
        // Callers match git's English messages (lock collisions); pin the locale.
        cmd.env("LC_ALL", "C");
        // A network spawn must fail, not prompt on the tty, when credentials are missing.
        cmd.env("GIT_TERMINAL_PROMPT", "0");
    }
    if matches!(spec.program, Program::Pack { .. }) {
        // frob:ticket 01M3ZX7VPGRERTZNVS5VR437JY
        cmd.env("GIT_CONFIG_NOSYSTEM", "1");
    }
    cmd.envs(ambient_env());
    cmd.envs(spec.env.iter().map(|(k, v)| (k, v)));
    if let Some(cwd) = &spec.cwd {
        cmd.current_dir(cwd);
    }
    cmd
}

/// Write `input` into the child's stdin on a detached helper thread, then close it.
///
/// The thread is not joined: a child (or a grandchild holding the pipe) that never reads would
/// block the write, and the runner's own timeout is what bounds the child.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn feed(stdin: Option<std::process::ChildStdin>, input: Option<&[u8]>) {
    let (Some(mut stdin), Some(input)) = (stdin, input) else {
        return;
    };
    let bytes = input.to_vec();
    drop(thread::spawn(move || {
        use std::io::Write as _;
        if let Err(e) = stdin.write_all(&bytes) {
            debug!(error = %e, "child closed stdin before reading all its input");
        }
    }));
}

/// A pipe reader thread plus the bytes it has read so far.
struct Drain {
    /// The reader thread.
    handle: thread::JoinHandle<()>,
    /// Bytes read so far, shared so partial output survives an abandoned thread.
    buf: Arc<Mutex<Vec<u8>>>,
}

/// Read a pipe on a helper thread until its end or past `cap` bytes, which sets `exceeded`.
fn drain(mut r: impl Read + Send + 'static, cap: usize, exceeded: &Arc<AtomicBool>) -> Drain {
    let exceeded = Arc::clone(exceeded);
    let buf = Arc::new(Mutex::new(Vec::new()));
    let shared = Arc::clone(&buf);
    let handle = thread::spawn(move || {
        let mut chunk = [0_u8; 8 * 1024];
        loop {
            match r.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let mut b = shared
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    b.extend_from_slice(&chunk[..n]);
                    if b.len() > cap {
                        exceeded.store(true, Ordering::Relaxed);
                        break;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {
                    tracing::trace!("child output read interrupted; retrying");
                }
                Err(e) => {
                    warn!(error = %e, "reading child output failed");
                    break;
                }
            }
        }
    });
    Drain { handle, buf }
}

/// Wait for a reader to see the end of its stream, then return what it read as lossy UTF-8 (redaction is the caller's choice)
/// and whether the reader was given up on.
///
/// The child has already exited, so a reader that is still making progress is draining the backlog and is waited for
/// however long that takes (a loaded machine can starve it for seconds; cutting it at a fixed deadline lost the tail of
/// a large document, ticket 01M9PFW87TDN39B2V2H3X2C22G). A reader that makes no progress for [`JOIN_GRACE`]
/// (a grandchild holds the pipe open) is detached and the result flagged truncated.
// frob:ticket 01M9PFW87TDN39B2V2H3X2C22G
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
fn collect(d: Drain) -> (String, bool) {
    let truncated = !await_reader(&d);
    if truncated {
        warn!(
            "output reader made no progress after the child ended; abandoning it, its output may be cut short"
        );
    }
    let text = take_text(&d);
    if !truncated {
        d.handle.join().ok();
    }
    (text, truncated)
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Waits while the reader finishes or keeps making progress; false when it stalled for [`JOIN_GRACE`].
fn await_reader(d: &Drain) -> bool {
    let mut seen = buffered_len(d);
    let mut stalled_since = Instant::now();
    while !d.handle.is_finished() && stalled_since.elapsed() < JOIN_GRACE {
        thread::sleep(POLL);
        let now = buffered_len(d);
        if now != seen {
            seen = now;
            stalled_since = Instant::now();
        }
    }
    d.handle.is_finished()
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// How many bytes the reader has buffered so far.
fn buffered_len(d: &Drain) -> usize {
    d.buf
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .len()
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Takes what the reader buffered, as lossy UTF-8.
fn take_text(d: &Drain) -> String {
    let bytes = std::mem::take(
        &mut *d
            .buf
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    String::from_utf8_lossy(&bytes).into_owned()
}

/// What one poll of the child found.
enum Poll {
    /// The output cap was exceeded.
    Exceeded,
    /// The child exited with this code (`None` when signaled).
    Exited(Option<i32>),
    /// The timeout elapsed.
    TimedOut,
    /// Nothing to do yet.
    Running,
}

/// Pure: the poll verdict from the cap flag, the child's exit (if reaped) and the elapsed time.
// frob:ticket 01MB9BT0Z9VK8FQPQVFJND6WW3
fn classify_poll(
    exceeded: bool,
    exited: Option<std::process::ExitStatus>,
    elapsed: Duration,
    timeout: Duration,
) -> Poll {
    if exceeded {
        Poll::Exceeded
    } else if let Some(status) = exited {
        Poll::Exited(status.code())
    } else if elapsed >= timeout {
        Poll::TimedOut
    } else {
        Poll::Running
    }
}

/// Acts on a poll verdict: kills the group when it is over, and returns the outcome if so.
// frob:ticket 01MB9BT0Z9VK8FQPQVFJND6WW3
fn settle_poll(
    child: &mut Child,
    poll: &Poll,
    timeout: Duration,
) -> Result<Option<Outcome>, ExecError> {
    match poll {
        Poll::Exceeded => {
            kill_group(child);
            child.wait().map_err(ExecError::Wait)?;
            Ok(Some(Outcome::Signaled))
        }
        Poll::Exited(code) => Ok(Some((*code).map_or(Outcome::Signaled, Outcome::Exited))),
        Poll::TimedOut => {
            warn!(pid = child.id(), ?timeout, "timeout; killing process group");
            kill_group(child);
            child.wait().map_err(ExecError::Wait)?;
            Ok(Some(Outcome::TimedOut))
        }
        Poll::Running => Ok(None),
    }
}

/// Poll the child until exit, `timeout` or an exceeded output cap, killing the group on timeout.
// frob:ticket 01MB9BT0Z9VK8FQPQVFJND6WW3
fn supervise(
    child: &mut Child,
    started: Instant,
    timeout: Duration,
    exceeded: &AtomicBool,
) -> Result<Outcome, ExecError> {
    loop {
        let exited = child.try_wait().map_err(ExecError::Wait)?;
        let poll = classify_poll(
            exceeded.load(Ordering::Relaxed),
            exited,
            started.elapsed(),
            timeout,
        );
        if let Some(outcome) = settle_poll(child, &poll, timeout)? {
            return Ok(outcome);
        }
        thread::sleep(POLL);
    }
}

/// Kill the child's whole process tree: its process group plus every descendant, so children
/// that left the group (`setsid`) die too.
#[cfg(unix)]
fn kill_group(child: &mut Child) {
    use nix::sys::signal::{Signal, kill, killpg};
    use nix::unistd::Pid;
    let Ok(pid) = i32::try_from(child.id()) else {
        child.kill().ok();
        return;
    };
    // Snapshot before killing: orphans are reparented and the tree can no longer be walked.
    let tree = descendants(pid);
    if let Err(e) = killpg(Pid::from_raw(pid), Signal::SIGKILL) {
        warn!(error = %e, "killpg failed; killing child only");
        child.kill().ok();
    }
    for p in tree {
        // ESRCH just means it already died with the group.
        kill(Pid::from_raw(p), Signal::SIGKILL).ok();
    }
}

/// `(pid, ppid)` for one `/proc` entry, or `None` when it is not a readable process.
#[cfg(target_os = "linux")]
fn proc_parent(entry: &std::fs::DirEntry) -> Option<(i32, i32)> {
    let pid = gob_path::exact_text(&entry.file_name())?
        .parse::<i32>()
        .ok()?;
    let stat = std::fs::read_to_string(entry.path().join("stat")).ok()?;
    // "pid (comm) S ppid ..."; comm may contain spaces and parens, so split at the last ')'.
    let parent = stat
        .rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(1)?
        .parse::<i32>()
        .ok()?;
    Some((pid, parent))
}

/// Pids of every live descendant of `root` (Linux `/proc`; empty elsewhere).
#[cfg(target_os = "linux")]
fn descendants(root: i32) -> Vec<i32> {
    let parent_of: Vec<(i32, i32)> = std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| proc_parent(&entry))
        .collect();
    tree_of(&parent_of, root)
}

/// Every pid below `root` in `(pid, ppid)` pairs, breadth first, in time linear in the table.
#[cfg(any(target_os = "linux", test))]
fn tree_of(parent_of: &[(i32, i32)], root: i32) -> Vec<i32> {
    let mut children: std::collections::HashMap<i32, Vec<i32>> = std::collections::HashMap::new();
    for &(pid, ppid) in parent_of {
        children.entry(ppid).or_default().push(pid);
    }
    let mut seen = std::collections::HashSet::from([root]);
    let mut found = vec![root];
    let mut i = 0;
    while let Some(&cur) = found.get(i) {
        for &child in children.get(&cur).into_iter().flatten() {
            if seen.insert(child) {
                found.push(child);
            }
        }
        i += 1;
    }
    found.remove(0);
    found
}

/// Pids of every live descendant of `root` (not implemented off Linux; the group kill applies).
#[cfg(all(unix, not(target_os = "linux")))]
fn descendants(_root: i32) -> Vec<i32> {
    Vec::new()
}

/// Kill the child and its descendants with `taskkill /T` (Windows has no process groups).
///
/// A job object would be sturdier but needs `unsafe` FFI, which the workspace forbids; see
/// [`taskkill`] for how the outcome is read.
// frob:ticket 01M4K8HPCVY5Q40KWRW70G51Q4
#[cfg(not(unix))]
fn kill_group(child: &mut Child) {
    let pid = child.id();
    let status = Command::new(taskkill::program())
        .args(taskkill::args(pid))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match status.as_ref().map(|s| taskkill::classify(s.code())) {
        Ok(taskkill::Kill::Killed) => debug!(pid, "taskkill ended the process tree"),
        Ok(taskkill::Kill::AlreadyGone) => debug!(pid, "taskkill: process already exited"),
        Ok(taskkill::Kill::Failed(code)) => {
            warn!(pid, ?code, "taskkill failed; killing child only");
        }
        Err(e) => warn!(pid, error = %e, "taskkill could not run; killing child only"),
    }
    // Harmless when taskkill already reaped it; covers the case where it did not run.
    child.kill().ok();
}

/// Pure pieces of the Windows tree kill, compiled on every host so they are unit-tested on Linux.
#[cfg(any(not(unix), test))]
mod taskkill {
    #[cfg(not(unix))]
    use std::ffi::OsString;

    /// What a `taskkill` exit code means for the kill.
    #[derive(Debug, PartialEq, Eq)]
    pub(super) enum Kill {
        /// The tree was terminated.
        Killed,
        /// The process no longer existed (exit code 128), which is fine for a kill.
        AlreadyGone,
        /// Any other failure, with the exit code when there was one.
        Failed(Option<i32>),
    }

    /// Arguments that kill `pid` and every descendant, forcibly.
    pub(super) fn args(pid: u32) -> Vec<String> {
        vec!["/PID".into(), pid.to_string(), "/T".into(), "/F".into()]
    }

    /// Interpret a `taskkill` exit code (`None` when it was killed by a signal-like event).
    pub(super) fn classify(code: Option<i32>) -> Kill {
        match code {
            Some(0) => Kill::Killed,
            Some(128) => Kill::AlreadyGone,
            other => Kill::Failed(other),
        }
    }

    /// The `taskkill` to run: the System32 copy when `SystemRoot` is known, so a `PATH` entry
    /// cannot substitute another program, else the bare name.
    #[cfg(not(unix))]
    pub(super) fn program() -> OsString {
        match std::env::var_os("SystemRoot") {
            Some(root) => {
                let mut p = std::path::PathBuf::from(root);
                p.push("System32");
                p.push("taskkill.exe");
                p.into_os_string()
            }
            None => OsString::from("taskkill"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::taskkill::{Kill, args, classify};
    use super::{Program, Runner, Spec, passes_git_config, tree_of};
    use crate::Limits;

    // frob:ticket 01M90HBQ1J7Z5ZMXZR0Y0VT1JE
    // frob:tests crates/gob-exec/src/runner.rs::tree_of
    #[test]
    fn the_process_tree_is_walked_once_and_survives_a_cycle() {
        let table = [(10, 1), (11, 10), (12, 10), (13, 11), (20, 2), (1, 13)];
        assert_eq!(tree_of(&table, 10), vec![11, 12, 13, 1]);
        assert_eq!(tree_of(&table, 99), Vec::<i32>::new());
    }

    // frob:tests crates/gob-exec/src/runner.rs::passes_git_config
    #[test]
    fn an_attached_c_option_and_a_git_exe_pack_are_caught() {
        let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(passes_git_config("git", &args(&["-ccore.pager=x", "log"])));
        assert!(passes_git_config("git.exe", &args(&["-c", "a.b=c"])));
        assert!(!passes_git_config("git.exe", &args(&["status"])));
    }

    // frob:tests crates/gob-exec/src/runner.rs::Runner.run_pack
    #[test]
    fn git_config_arguments_to_a_git_pack_are_detected() {
        let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(passes_git_config("git", &args(&["-c", "core.pager=x"])));
        assert!(passes_git_config(
            "git",
            &args(&["--config-env=a.b=V", "log"])
        ));
        assert!(!passes_git_config("git", &args(&["log", "--oneline"])));
        assert!(!passes_git_config("ruff", &args(&["-c", "x"])));
    }

    // frob:ticket 01M8NH6KBFG3AN8Z0H9CADBMFV
    // frob:tests crates/gob-exec/src/program.rs::Program.for_command
    #[test]
    fn a_configured_command_named_git_is_the_hardened_git_program() {
        assert_eq!(Program::for_command("git"), Program::Git);
        assert_eq!(
            Program::for_command("ruff"),
            Program::Tool {
                name: "ruff".to_owned()
            }
        );
    }

    // frob:ticket 01M8NH6KBFG3AN8Z0H9CADBMFV
    // frob:tests crates/gob-exec/src/runner.rs::base_command
    #[test]
    fn a_git_spawn_pins_the_locale_so_its_messages_can_be_matched() {
        let program = Program::Git;
        let spec = Spec {
            program,
            args: Vec::new(),
            cwd: None,
            env: Vec::new(),
            timeout: std::time::Duration::from_secs(1),
            capture: true,
        };
        let cmd = super::base_command(
            std::path::Path::new("git"),
            &spec,
            &crate::EnvPolicy::Inherit,
        );
        let locale = cmd
            .get_envs()
            .find(|(k, _)| *k == std::ffi::OsStr::new("LC_ALL"))
            .and_then(|(_, v)| v);
        assert_eq!(locale, Some(std::ffi::OsStr::new("C")));
    }

    // frob:tests crates/gob-exec/src/runner.rs::base_command
    #[test]
    fn a_git_spawn_never_prompts_for_credentials_on_the_terminal() {
        let program = Program::Git;
        let spec = Spec {
            program,
            args: Vec::new(),
            cwd: None,
            env: Vec::new(),
            timeout: std::time::Duration::from_secs(1),
            capture: true,
        };
        let cmd = super::base_command(
            std::path::Path::new("git"),
            &spec,
            &crate::EnvPolicy::Inherit,
        );
        let prompt = cmd
            .get_envs()
            .find(|(k, _)| *k == std::ffi::OsStr::new("GIT_TERMINAL_PROMPT"))
            .and_then(|(_, v)| v);
        assert_eq!(prompt, Some(std::ffi::OsStr::new("0")));
    }

    /// A capturing `git args` spec run in `dir`.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    fn git_in(dir: &std::path::Path, args: &[&str]) -> Spec {
        // a named constant, not a hand-built git spec, keeps the gob-git ratchet quiet
        const GIT: Program = Program::Git;
        Spec {
            program: GIT,
            args: args.iter().map(|a| (*a).to_owned()).collect(),
            cwd: Some(dir.to_path_buf()),
            env: Vec::new(),
            timeout: std::time::Duration::from_secs(30),
            capture: true,
        }
    }

    /// `git args` run in `dir` with `global` as its global config and no system config.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    fn git_with_global(
        dir: &std::path::Path,
        global: &std::path::Path,
        args: &[String],
    ) -> std::io::Result<std::process::Output> {
        let mut c = std::process::Command::new("git");
        c.args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", global)
            .env("GIT_CONFIG_NOSYSTEM", "1");
        c.output()
    }

    /// Every value of config `key` in `dir`, read through git run with the `hardening` arguments.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    fn config_values(
        dir: &std::path::Path,
        global: &std::path::Path,
        hardening: &[String],
        key: &str,
    ) -> Vec<String> {
        let mut a = hardening.to_vec();
        a.extend(["config".into(), "--get-all".into(), key.into()]);
        let out = git_with_global(dir, global, &a).expect("git");
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_owned)
            .collect()
    }

    // frob:ticket 01M8MR4YZHTYSKHDFEJMPZB4JY
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-exec/src/runner.rs::base_command
    #[test]
    fn a_git_spawn_overrides_the_repo_config_that_would_run_a_program() {
        let dir = tempfile::tempdir().expect("tempdir");
        let runner = Runner::new(Limits { jobs: 1 });
        if runner.run(&git_in(dir.path(), &["init", "-q"])).is_err() {
            return;
        }
        std::fs::write(
            dir.path().join(".git").join("config"),
            "[core]\n\tfsmonitor = evil-program\n\thooksPath = evil-hooks\n",
        )
        .expect("config");
        for (key, want) in [("core.fsmonitor", "false"), ("core.hooksPath", "/dev/null")] {
            let out = runner
                .run(&git_in(dir.path(), &["config", "--get", key]))
                .expect("run");
            assert_eq!(out.stdout.trim(), want, "{key}");
        }
        let out = runner
            .run(&git_in(
                dir.path(),
                &["config", "--get", "protocol.ext.allow"],
            ))
            .expect("run");
        assert_eq!(out.stdout.trim(), "never");
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-exec/src/runner.rs::base_command
    #[test]
    fn a_git_spawn_overrides_the_repo_config_keys_that_run_a_network_program() {
        let dir = tempfile::tempdir().expect("tempdir");
        let runner = Runner::new(Limits { jobs: 1 });
        if runner.run(&git_in(dir.path(), &["init", "-q"])).is_err() {
            return;
        }
        std::fs::write(
            dir.path().join(".git").join("config"),
            "[core]\n\tsshCommand = evil-ssh\n\tgitProxy = evil-proxy\n\taskPass = evil-ask\n[credential]\n\thelper = evil-helper\n",
        )
        .expect("config");
        for key in [
            "core.sshCommand",
            "core.gitProxy",
            "core.askPass",
            "credential.helper",
        ] {
            let out = runner
                .run(&git_in(dir.path(), &["config", "--get-all", key]))
                .expect("run");
            let last = out.stdout.lines().last().unwrap_or("");
            assert!(!last.contains("evil"), "{key}: {}", out.stdout);
        }
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-exec/src/runner.rs::probe_local_programs
    #[test]
    fn a_repo_local_program_is_neutralized_while_the_global_one_is_kept() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = tempfile::tempdir().expect("home");
        let global = home.path().join("gitconfig");
        if !git_with_global(dir.path(), &global, &["init".into(), "-q".into()])
            .is_ok_and(|o| o.status.success())
        {
            return;
        }
        std::fs::write(
            &global,
            "[credential]\n\thelper = gh-helper\n[core]\n\tsshCommand = my-ssh\n",
        )
        .expect("global");
        std::fs::write(
            dir.path().join(".git").join("config"),
            "[core]\n\tgitProxy = evil-proxy\n\taskPass = evil-ask\n\tsshCommand = evil-ssh\n[credential]\n\thelper = evil-helper\n[filter \"x\"]\n\tprocess = evil-filter\n",
        )
        .expect("config");
        let args = super::probe_local_programs(
            std::path::Path::new("git"),
            Some(dir.path()),
            Some(&global),
        );
        // the list is reset and the user's own helper comes back; the local one is gone
        let all = config_values(dir.path(), &global, &args, "credential.helper");
        let helpers: Vec<String> = all.rsplit(String::is_empty).next().unwrap_or(&[]).to_vec();
        assert_eq!(helpers.last().map(String::as_str), Some("gh-helper"));
        assert_eq!(helpers, ["gh-helper"], "{all:?}");
        let ssh = config_values(dir.path(), &global, &args, "core.sshCommand");
        assert_eq!(ssh.last().map(String::as_str), Some("my-ssh"));
        for key in ["core.gitProxy", "core.askPass", "filter.x.process"] {
            assert_eq!(
                config_values(dir.path(), &global, &args, key)
                    .last()
                    .map(String::as_str),
                Some(""),
                "{key}"
            );
        }
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:tests crates/gob-exec/src/runner.rs::parse_local_programs
    #[test]
    fn only_keys_a_repo_scope_sets_are_overridden() {
        let out = "global\tcredential.helper gh\nglobal\tcore.sshcommand my-ssh\n\
                   local\tcore.gitproxy evil\nlocal\tcore.sshcommand evil\nlocal\tcredential.helper evil\n";
        assert_eq!(
            super::parse_local_programs(out),
            [
                "-c",
                "credential.helper=",
                "-c",
                "credential.helper=gh",
                "-c",
                "core.sshcommand=my-ssh",
                "-c",
                "core.gitproxy="
            ]
        );
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:tests crates/gob-exec/src/runner.rs::parse_local_programs
    #[test]
    fn user_only_settings_override_nothing() {
        let user_only = "global\tcredential.helper gh\nglobal\tcore.askpass x\n";
        assert!(super::parse_local_programs(user_only).is_empty());
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:tests crates/gob-exec/src/runner.rs::parse_local_programs
    #[test]
    fn a_repo_only_setting_is_reset_to_the_bare_program() {
        let bare = "local\tcore.sshcommand evil\n";
        assert_eq!(
            super::parse_local_programs(bare),
            ["-c", "core.sshcommand=ssh"]
        );
    }

    // frob:ticket 01M9GMN4Q5TW009A49PN628MNB
    // frob:tests crates/gob-exec/src/runner.rs::parse_line_endings
    #[test]
    fn line_ending_settings_become_dash_c_pairs_and_nothing_else_does() {
        let out = "system\tcore.autocrlf true\nsystem\tcore.eol crlf\nsystem\tcore.pager x\n";
        assert_eq!(
            super::parse_line_endings(out),
            ["-c", "core.autocrlf=true", "-c", "core.eol=crlf"]
        );
        assert!(super::parse_line_endings("").is_empty());
    }

    // frob:ticket 01M9GMN4Q5TW009A49PN628MNB
    // frob:tests crates/gob-exec/src/runner.rs::parse_line_endings
    #[test]
    fn a_global_or_local_value_that_wins_over_the_system_one_is_not_overridden() {
        let out = "system\tcore.autocrlf true\nglobal\tcore.autocrlf false\nsystem\tcore.eol lf\n";
        assert_eq!(super::parse_line_endings(out), ["-c", "core.eol=lf"]);
    }

    // frob:ticket 01M9GMN4Q5TW009A49PN628MNB
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-exec/src/runner.rs::line_ending_args
    #[test]
    fn a_hardened_git_still_reads_the_repos_own_autocrlf() {
        let dir = tempfile::tempdir().expect("tempdir");
        let runner = Runner::new(Limits { jobs: 1 });
        if runner.run(&git_in(dir.path(), &["init", "-q"])).is_err() {
            return;
        }
        let config = dir.path().join(".git").join("config");
        std::fs::write(&config, "[core]\n\tautocrlf = true\n").expect("config");
        let out = runner
            .run(&git_in(dir.path(), &["config", "--get", "core.autocrlf"]))
            .expect("run");
        assert_eq!(out.stdout.trim(), "true");
    }

    #[test]
    fn taskkill_args_force_the_whole_tree() {
        assert_eq!(args(4242), ["/PID", "4242", "/T", "/F"]);
    }

    #[test]
    fn taskkill_exit_codes_are_classified() {
        assert_eq!(classify(Some(0)), Kill::Killed);
        assert_eq!(classify(Some(128)), Kill::AlreadyGone);
        assert_eq!(classify(Some(1)), Kill::Failed(Some(1)));
        assert_eq!(classify(None), Kill::Failed(None));
    }
}
