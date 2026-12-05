//! Process liveness probe shared by the land lock and the check lock.
//!
//! A probe that errs must err toward "alive": a falsely-alive pid only makes a lock wait, a
//! falsely-dead one steals a live holder's lock. Pid reuse is not guarded: the lock records the
//! holder's start time but no platform exposes a process start time without `unsafe` FFI.

/// True when process `pid` exists (Linux `/proc`, other unix `kill(pid, 0)`, Windows `tasklist`).
// frob:ticket 01M8M95C441MQ0A72AN3J8J4GK
#[must_use]
pub fn pid_alive(pid: u32) -> bool {
    let alive = probe(pid);
    tracing::trace!(pid, alive, "probed process liveness");
    alive
}

#[cfg(target_os = "linux")]
fn probe(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(all(unix, not(target_os = "linux")))]
fn probe(pid: u32) -> bool {
    use nix::errno::Errno;
    use nix::sys::signal::kill;
    use nix::unistd::Pid;
    let Ok(raw) = i32::try_from(pid) else {
        return false;
    };
    match kill(Pid::from_raw(raw), None) {
        // EPERM: the process exists but belongs to someone else.
        Ok(()) | Err(Errno::EPERM) => true,
        Err(Errno::ESRCH) => false,
        Err(_) => true,
    }
}

#[cfg(not(unix))]
fn probe(pid: u32) -> bool {
    use std::process::{Command, Stdio};
    let program = match std::env::var_os("SystemRoot") {
        Some(root) => {
            let mut p = std::path::PathBuf::from(root);
            p.push("System32");
            p.push("tasklist.exe");
            p.into_os_string()
        }
        None => std::ffi::OsString::from("tasklist"),
    };
    let spawned = Command::new(program)
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    match spawned {
        Ok(child) => match wait_bounded(child, TASKLIST_TIMEOUT) {
            Some(stdout) => tasklist_lists(&stdout, pid),
            None => true,
        },
        Err(_) => true,
    }
}

/// The longest the `tasklist` probe may run before it counts as "alive".
#[cfg(not(unix))]
const TASKLIST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// Stdout of a child that exited successfully within `limit`; `None` when it failed or was killed for overrunning.
#[cfg(not(unix))]
// frob:ticket 01M91ZM0YXWH26XYVQ06D8A937
fn wait_bounded(mut child: std::process::Child, limit: std::time::Duration) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut pipe = child.stdout.take()?;
    // The reader thread ends when the child exits or is killed and the pipe closes.
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        pipe.read_to_end(&mut buf).ok().map(|_| buf)
    });
    let deadline = std::time::Instant::now() + limit;
    let ok = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            _ => {
                tracing::warn!("tasklist probe timed out or failed; treating the pid as alive");
                if child.kill().is_err() {
                    tracing::debug!("tasklist already gone when killed");
                }
                if child.wait().is_err() {
                    tracing::debug!("tasklist not reaped");
                }
                break false;
            }
        }
    };
    let stdout = reader.join().ok().flatten();
    if ok { stdout } else { None }
}

/// True when `tasklist /NH /FO CSV` output has a row whose second field is `pid`.
#[cfg(any(not(unix), test))]
fn tasklist_lists(stdout: &[u8], pid: u32) -> bool {
    let want = pid.to_string();
    String::from_utf8_lossy(stdout).lines().any(|line| {
        line.split("\",\"")
            .nth(1)
            .is_some_and(|field| field.trim_matches('"') == want)
    })
}

#[cfg(test)]
mod tests {
    use super::{pid_alive, tasklist_lists};

    // frob:tests crates/gob-exec/src/liveness.rs::pid_alive
    #[test]
    fn current_process_is_alive() {
        assert!(pid_alive(std::process::id()));
    }

    // frob:tests crates/gob-exec/src/liveness.rs::tasklist_lists
    #[test]
    fn tasklist_rows_are_matched_by_pid_field() {
        let row = b"\"cargo.exe\",\"4242\",\"Console\",\"1\",\"10,000 K\"\r\n";
        assert!(tasklist_lists(row, 4242));
        assert!(!tasklist_lists(row, 424));
        let none = b"INFO: No tasks are running which match the specified criteria.\r\n";
        assert!(!tasklist_lists(none, 4242));
    }

    // frob:tests crates/gob-exec/src/liveness.rs::pid_alive
    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn exited_child_pid_is_dead() {
        let program = if cfg!(windows) { "cmd" } else { "true" };
        let args: &[&str] = if cfg!(windows) { &["/C", "exit"] } else { &[] };
        let mut child = std::process::Command::new(program)
            .args(args)
            .spawn()
            .expect("spawn");
        let pid = child.id();
        child.wait().expect("wait");
        assert!(!pid_alive(pid), "reaped pid {pid} must read dead");
    }
}
