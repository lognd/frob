//! The tables the batch capability scanner ([`crate::batch_uses`]) reads: cmd.exe's internal
//! commands, the external programs it maps (to an atom, or to no effect) and the stand-in paths
//! of its special forms.
//!
//! A use path is `bat.` plus the lowercase command name (`bat.del`, `bat.xcopy`) or a fixed
//! stand-in (`bat.native-program`, `bat.%var%`, `bat.>`, `bat.reg-write`). The per-atom arrays
//! below are the capability vocabulary (`crate::capvocab` registers them for the `batch`
//! language); a command named in them, in [`NO_EFFECT`] or [`NATIVE_PROGRAMS`], `set`, `call`,
//! `start`, `path`, `reg` and `net` (each handled by the scanner itself) is one the scanner
//! knows. A command it does not know is reported as an unbounded effect, never dropped.
//!
//! The registry has no atom of its own: `reg query` reads it like a file and `reg add` writes it,
//! as the PowerShell scanner reads `HKLM:` paths through the item cmdlets.

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF

/// Starts another program, script, service or scheduled task, or acts on another process.
pub(crate) const PROCESS_SPAWN: &[&str] = &[
    "bat.native-program",
    "bat.start",
    "bat.for-command",
    "bat.net-service",
    "bat.cmd",
    "bat.powershell",
    "bat.pwsh",
    "bat.bash",
    "bat.sh",
    "bat.cscript",
    "bat.wscript",
    "bat.mshta",
    "bat.rundll32",
    "bat.regsvr32",
    "bat.runas",
    "bat.schtasks",
    "bat.sc",
    "bat.taskkill",
    "bat.shutdown",
    "bat.msiexec",
];

/// Opens an outbound connection or sends a request.
pub(crate) const NET_CONNECT: &[&str] = &[
    "bat.curl",
    "bat.wget",
    "bat.ping",
    "bat.nslookup",
    "bat.tracert",
    "bat.pathping",
    "bat.ipconfig",
    "bat.ssh",
    "bat.scp",
    "bat.sftp",
    "bat.ftp",
    "bat.tftp",
    "bat.telnet",
    "bat.bitsadmin",
    "bat.certutil",
    "bat.net-connect",
];

/// Reads file content, listings or metadata (and the registry).
pub(crate) const FS_READ: &[&str] = &[
    "bat.type",
    "bat.dir",
    "bat.more",
    "bat.find",
    "bat.findstr",
    "bat.fc",
    "bat.comp",
    "bat.tree",
    "bat.where",
    "bat.sort",
    "bat.<",
    "bat.if-exist",
    "bat.for-file",
    "bat.for-walk",
    "bat.for-glob",
    "bat.reg-read",
];

/// Creates, modifies, renames or removes files and directories (and the registry or system
/// configuration).
pub(crate) const FS_WRITE: &[&str] = &[
    "bat.copy",
    "bat.xcopy",
    "bat.robocopy",
    "bat.move",
    "bat.del",
    "bat.erase",
    "bat.ren",
    "bat.rename",
    "bat.rd",
    "bat.rmdir",
    "bat.md",
    "bat.mkdir",
    "bat.mklink",
    "bat.attrib",
    "bat.icacls",
    "bat.cacls",
    "bat.takeown",
    "bat.replace",
    "bat.expand",
    "bat.extrac32",
    "bat.compact",
    "bat.cipher",
    "bat.tar",
    "bat.assoc",
    "bat.ftype",
    "bat.certutil",
    "bat.msiexec",
    "bat.>",
    "bat.reg-write",
    "bat.net-config",
];

/// Reads environment variables.
pub(crate) const ENV_READ: &[&str] = &["bat.%var%"];

/// Sets environment variables or changes the working directory.
pub(crate) const ENV_WRITE: &[&str] = &[
    "bat.set",
    "bat.setx",
    "bat.path",
    "bat.cd",
    "bat.chdir",
    "bat.pushd",
    "bat.popd",
];

/// Commands the scanner knows to have none of the detected effects (output, flow, waiting).
pub(crate) const NO_EFFECT: &[&str] = &[
    "echo", "rem", "setlocal", "endlocal", "pause", "cls", "title", "color", "ver", "vol",
    "prompt", "shift", "exit", "goto", "break", "verify", "timeout", "choice", "tasklist",
    "whoami", "hostname", "chcp", "date", "time",
];

/// cmd.exe's internal commands: matched by bare name only, never through a path.
pub(crate) const INTERNAL: &[&str] = &[
    "assoc", "break", "call", "cd", "chdir", "cls", "color", "copy", "date", "del", "dir", "echo",
    "endlocal", "erase", "exit", "ftype", "goto", "md", "mkdir", "mklink", "move", "path", "pause",
    "popd", "prompt", "pushd", "rd", "rem", "ren", "rename", "rmdir", "set", "setlocal", "shift",
    "start", "time", "title", "type", "ver", "verify", "vol",
];

/// Well-known programs a script runs for their own work (build tools, runtimes, package
/// managers): each run is a spawn of that program, `bat.native-program`.
pub(crate) const NATIVE_PROGRAMS: &[&str] = &[
    "git",
    "npm",
    "npx",
    "yarn",
    "pnpm",
    "node",
    "deno",
    "bun",
    "python",
    "python3",
    "py",
    "pip",
    "pip3",
    "cargo",
    "rustc",
    "rustup",
    "dotnet",
    "msbuild",
    "nuget",
    "java",
    "javac",
    "mvn",
    "gradle",
    "go",
    "make",
    "nmake",
    "cmake",
    "ninja",
    "cl",
    "link",
    "devenv",
    "code",
    "docker",
    "kubectl",
    "terraform",
    "az",
    "gh",
    "perl",
    "ruby",
    "php",
    "choco",
    "winget",
    "scoop",
];

/// Pseudo-variables cmd.exe computes itself; reading one is no environment read.
pub(crate) const DYNAMIC_VARS: &[&str] = &[
    "cd",
    "date",
    "time",
    "random",
    "errorlevel",
    "cmdextversion",
    "cmdcmdline",
    "highestnumanodenumber",
    "__cd__",
    "__appdir__",
];

/// Extensions that make a command word a program or script to run.
pub(crate) const PROGRAM_EXTS: &[&str] = &[
    ".exe", ".com", ".bat", ".cmd", ".ps1", ".vbs", ".js", ".msi", ".py",
];

/// `reg` subcommands that only read.
pub(crate) const REG_READS: &[&str] = &["query", "compare"];

/// `reg` subcommands that write the registry or a hive file.
pub(crate) const REG_WRITES: &[&str] = &[
    "add", "delete", "copy", "save", "restore", "load", "unload", "import", "export", "flags",
];

/// `net` subcommands by the stand-in they map to.
pub(crate) const NET_SUBCOMMANDS: &[(&str, &str)] = &[
    ("use", "bat.net-connect"),
    ("view", "bat.net-connect"),
    ("session", "bat.net-connect"),
    ("sessions", "bat.net-connect"),
    ("file", "bat.net-connect"),
    ("files", "bat.net-connect"),
    ("time", "bat.net-connect"),
    ("start", "bat.net-service"),
    ("stop", "bat.net-service"),
    ("pause", "bat.net-service"),
    ("continue", "bat.net-service"),
    ("user", "bat.net-config"),
    ("users", "bat.net-config"),
    ("localgroup", "bat.net-config"),
    ("group", "bat.net-config"),
    ("accounts", "bat.net-config"),
    ("share", "bat.net-config"),
    ("config", "bat.net-config"),
    ("computer", "bat.net-config"),
    ("statistics", "bat.net-connect"),
    ("help", ""),
    ("helpmsg", ""),
];

/// The `bat.` path of a command the scanner maps by name alone (lowercase, no extension), or
/// `None` when it is unknown or has its own handling.
pub(crate) fn command_path(name: &str) -> Option<String> {
    let path = format!("bat.{name}");
    let effect = [PROCESS_SPAWN, NET_CONNECT, FS_READ, FS_WRITE, ENV_WRITE]
        .into_iter()
        .flatten()
        .any(|p| *p == path);
    (effect || NO_EFFECT.contains(&name)).then_some(path)
}

/// The base name of a command word: directory and a program extension removed, lowercase.
pub(crate) fn base_name(word: &str) -> String {
    let base = word.rsplit(['/', '\\']).next().unwrap_or(word);
    let lower = base.to_ascii_lowercase();
    PROGRAM_EXTS
        .iter()
        .find_map(|e| lower.strip_suffix(e))
        .unwrap_or(&lower)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Commands with their own handling in the scanner; each emits its own use or poison.
    const SPECIAL: &[&str] = &["set", "call", "start", "reg", "net", "net1", "path"];

    /// True when the scanner knows `name` (lowercase, no extension) as a command of any kind.
    fn is_known(name: &str) -> bool {
        command_path(name).is_some() || SPECIAL.contains(&name) || NATIVE_PROGRAMS.contains(&name)
    }

    // frob:tests crates/gob-symbols/src/batch_vocab.rs::command_path
    #[test]
    fn every_internal_command_is_known() {
        for c in INTERNAL {
            assert!(is_known(c), "{c}");
        }
    }

    // frob:tests crates/gob-symbols/src/batch_vocab.rs::command_path
    #[test]
    fn commands_map_by_name_and_unknown_ones_do_not() {
        assert_eq!(command_path("del").as_deref(), Some("bat.del"));
        assert_eq!(command_path("echo").as_deref(), Some("bat.echo"));
        assert_eq!(command_path("frobnicate"), None);
        assert!(is_known("git"));
        let drive = "C:";
        assert_eq!(
            base_name(&format!("{drive}\\Windows\\System32\\XCOPY.EXE")),
            "xcopy"
        );
        assert_eq!(base_name("tools/run.cmd"), "run");
    }

    // frob:tests crates/gob-symbols/src/batch_vocab.rs::NET_SUBCOMMANDS
    #[test]
    fn every_net_stand_in_is_in_the_vocabulary() {
        let all: Vec<&str> = [PROCESS_SPAWN, NET_CONNECT, FS_WRITE]
            .into_iter()
            .flatten()
            .copied()
            .collect();
        for (sub, path) in NET_SUBCOMMANDS {
            assert!(path.is_empty() || all.contains(path), "{sub} -> {path}");
        }
    }
}
