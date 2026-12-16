//! `grimble vet --hook`: vet one install-shaped shell command before it runs.
//!
//! Not a tree scan. The command (`cargo add serde`, `cargo install ripgrep@14.0.0`) is parsed into
//! the crates it would pull in, and each is checked against the allowlist and the offline advisory
//! snapshot before any lockfile exists. Pure over text, like the rest of the crate.

// frob:ticket 01M5A63SWXWW1XVF33Q1AB6CHH

use gob_version::parse_semver;

use crate::advisory::Snapshot;
use crate::typosquat::lookalike;
use crate::vet::{Allowlist, Finding, Rule, Severity, VetReport};

/// One crate an install-shaped command would fetch from a registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallRequest {
    /// Crate name.
    pub name: String,
    /// Pinned version (`name@1.2.3` or `--version 1.2.3`); `None` means "latest".
    pub version: Option<String>,
}

/// Flags of `cargo add` / `cargo install` that consume the next token as their value.
const VALUE_FLAGS: [&str; 23] = [
    "-F",
    "--features",
    "--git",
    "--path",
    "--registry",
    "--rename",
    "--root",
    "--bin",
    "--example",
    "--branch",
    "--tag",
    "--rev",
    "--target",
    "--manifest-path",
    "-p",
    "--package",
    "--index",
    "--config",
    "--profile",
    "--target-dir",
    "-j",
    "--jobs",
    "-Z",
];

/// Split a shell line into simple commands at `&&`, `||`, `;`, `|`, `&`, newlines, subshell
/// parentheses and backquotes.
fn simple_commands(line: &str) -> Vec<&str> {
    line.split(['&', '|', ';', '\n', '(', ')', '`'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

/// Programs that run the command after them (`sudo cargo add x`).
const WRAPPERS: [&str; 8] = [
    "env", "sudo", "time", "command", "nohup", "exec", "nice", "xargs",
];

/// The name an install the hook cannot read statically is reported under, so it is vetted (and
/// refused) like any crate off the allowlist.
pub const UNRESOLVED_INSTALL: &str = "<unresolved cargo install command>";

/// Shells whose `-c` argument is a script of its own.
const SHELLS: [&str; 5] = ["bash", "sh", "zsh", "dash", "ksh"];

/// How deep `sh -c '..'` scripts nest before the hook stops reading them.
const MAX_NESTING: usize = 4;

/// True for a `NAME=value` word (a leading environment assignment).
fn is_assignment(tok: &str) -> bool {
    tok.split_once('=').is_some_and(|(name, _)| {
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

// frob:ticket 01M93J78JF41D46624QFMR3G8E
/// The tokens of `cmd` past leading `NAME=value` words, wrappers and their flags, the shell
/// braces and quotes.
fn command_tokens(cmd: &str) -> Vec<&str> {
    let mut tokens: Vec<&str> = cmd
        .split_whitespace()
        .map(|t| t.trim_matches(['"', '\'', '{', '}']))
        .filter(|t| !t.is_empty())
        .collect();
    let mut skip = 0;
    let mut wrapper = "";
    while let Some(tok) = tokens.get(skip) {
        if let Some(w) = WRAPPERS.iter().find(|w| *w == tok) {
            wrapper = w;
            skip += 1;
        } else if is_assignment(tok) {
            skip += 1;
        } else if skip > 0 && tok.starts_with('-') {
            skip += 1 + usize::from(wrapper_flag_takes_value(wrapper, tok));
        } else {
            break;
        }
    }
    tokens.drain(..skip.min(tokens.len()));
    tokens
}

// frob:ticket 01M93J78JF41D46624QFMR3G8E
/// True when `flag` of `wrapper` takes the next token as its value (`sudo -u root`, `nice -n 5`).
fn wrapper_flag_takes_value(wrapper: &str, flag: &str) -> bool {
    let valued: &[&str] = match wrapper {
        "sudo" => &[
            "-u", "-g", "-h", "-p", "-C", "-D", "-R", "-T", "-U", "--user", "--group", "--host",
            "--prompt", "--chdir", "--chroot",
        ],
        "env" => &["-u", "-C", "--unset", "--chdir"],
        "nice" => &["-n", "--adjustment"],
        "xargs" => &["-n", "-I", "-L", "-P", "-d", "-E", "-s", "-a", "-J"],
        _ => &[],
    };
    valued.contains(&flag)
}

/// The file name of a program word (`cargo` of `/usr/bin/cargo`).
fn base_name(program: &str) -> &str {
    program.rsplit(['/', '\\']).next().unwrap_or(program)
}

/// The registry crates one simple command installs; empty when it is not `cargo add|install`.
// frob:ticket 01M9R5G30KN973CGFQ0YDS7365
fn parse_simple(cmd: &str, depth: usize) -> Vec<InstallRequest> {
    let all = command_tokens(cmd);
    let script = shell_script(&all).or_else(|| eval_script(&all));
    match script {
        Some(script) if depth < MAX_NESTING => parse_depth(&script, depth + 1),
        Some(_) => Vec::new(),
        None => {
            let mut found = cargo_installs(cmd, &all);
            let fed_by_xargs = cmd.split_whitespace().any(|t| base_name(t) == "xargs");
            if found.is_empty() && fed_by_xargs && is_cargo_install(&all) {
                // the crate names arrive on stdin
                found.push(unresolved());
            }
            found
        }
    }
}

// frob:ticket 01M9R5G30KN973CGFQ0YDS7365
/// The request standing for an install the hook cannot read.
fn unresolved() -> InstallRequest {
    InstallRequest {
        name: UNRESOLVED_INSTALL.to_owned(),
        version: None,
    }
}

// frob:ticket 01M9R5G30KN973CGFQ0YDS7365
/// True when `tokens` are `cargo [flags] add|install ..`.
fn is_cargo_install(tokens: &[&str]) -> bool {
    let mut it = tokens.iter().copied();
    it.next()
        .map(base_name)
        .is_some_and(|t| t == "cargo" || t == "cargo.exe")
        && matches!(cargo_subcommand(&mut it), Some("add" | "install"))
}

// frob:ticket 01M9R5G30KN973CGFQ0YDS7365
/// The script `eval` runs: its arguments, joined.
fn eval_script(tokens: &[&str]) -> Option<String> {
    (tokens.first().map(|t| base_name(t))? == "eval").then(|| tokens[1..].join(" "))
}

// frob:ticket 01M9R5G30KN973CGFQ0YDS7365
/// True when a `cargo` word of `line` has its subcommand built by expansion (`cargo $(echo add)`),
/// or a variable stands where the program goes (`$c add`).
fn builds_install_by_expansion(line: &str) -> bool {
    let words: Vec<&str> = line
        .split_whitespace()
        .map(|t| t.trim_matches(['"', '\'']))
        .collect();
    let expands = |t: &str| t.contains(['$', '`']);
    words.iter().enumerate().any(|(i, w)| {
        let program_by_variable = w.starts_with('$')
            && words
                .get(i + 1)
                .is_some_and(|n| matches!(*n, "add" | "install"));
        let cargo_with_expanded_subcommand = (base_name(w) == "cargo"
            || base_name(w) == "cargo.exe")
            && cargo_subcommand(&mut words[i + 1..].iter().copied()).is_some_and(expands);
        program_by_variable || cargo_with_expanded_subcommand
    })
}

/// The text after the `-c` flag when `tokens` run a shell, else `None`.
fn shell_script(tokens: &[&str]) -> Option<String> {
    let at = shell_c_flag(tokens)?;
    Some(tokens[at + 1..].join(" "))
}

// frob:ticket 01M9R5G30KN973CGFQ0YDS7365
/// The index of the `-c` flag when `tokens` run a shell, else `None`.
fn shell_c_flag(tokens: &[&str]) -> Option<usize> {
    let program = tokens.first().map(|t| base_name(t))?;
    SHELLS.contains(&program).then_some(())?;
    tokens.iter().position(|t| {
        t.starts_with('-')
            && !t.starts_with("--")
            && t[1..].chars().all(|c| c.is_ascii_alphabetic())
            && t.contains('c')
    })
}

// frob:ticket 01M93J785JVMG4DS3TETK77V27
/// The cargo subcommand among `tokens`, past a toolchain override (`+nightly`) and global flags
/// (`--locked`, `-q`, `--config KEY=VALUE`).
fn cargo_subcommand<'a>(tokens: &mut impl Iterator<Item = &'a str>) -> Option<&'a str> {
    while let Some(tok) = tokens.next() {
        if matches!(tok, "--config" | "-Z" | "--color" | "-C") {
            tokens.next();
        } else if !tok.starts_with(['+', '-']) {
            return Some(tok);
        }
    }
    None
}

// frob:ticket 01M93J785JVMG4DS3TETK77V27
/// The registry crates `tokens` install when they are `cargo add|install ..`.
fn cargo_installs(cmd: &str, tokens: &[&str]) -> Vec<InstallRequest> {
    let mut tokens = tokens.iter().copied();
    let is_cargo = tokens
        .next()
        .map(base_name)
        .is_some_and(|t| t == "cargo" || t == "cargo.exe");
    if !is_cargo {
        return Vec::new();
    }
    if !matches!(cargo_subcommand(&mut tokens), Some("add" | "install")) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut version_flag: Option<String> = None;
    let mut non_registry = false;
    while let Some(tok) = tokens.next() {
        if tok == "--version" || tok == "--vers" {
            version_flag = tokens.next().map(str::to_owned);
        } else if let Some(v) = tok.strip_prefix("--version=") {
            version_flag = Some(v.to_owned());
        } else if tok == "--git" || tok == "--path" {
            non_registry = true;
            tokens.next();
        } else if VALUE_FLAGS.contains(&tok) {
            tokens.next();
        } else if tok.starts_with('-') || (tok.contains('=') && !tok.contains('@')) {
            // boolean flag, or `--flag=value`
        } else {
            let (name, version) = match tok.split_once('@') {
                Some((n, v)) => (n, Some(v.to_owned())),
                None => (tok, None),
            };
            out.push(InstallRequest {
                name: name.to_owned(),
                version,
            });
        }
    }
    if non_registry {
        tracing::debug!(cmd, "git/path install has no registry crate to vet");
        return Vec::new();
    }
    if let [only] = out.as_mut_slice() {
        only.version = only.version.take().or(version_flag);
    }
    out
}

/// [`parse_install`] with the nesting of `sh -c` scripts counted.
// frob:ticket 01M9R5G30KN973CGFQ0YDS7365
fn parse_depth(command: &str, depth: usize) -> Vec<InstallRequest> {
    let mut out: Vec<InstallRequest> = simple_commands(command)
        .into_iter()
        .flat_map(|c| parse_simple(c, depth))
        .collect();
    if out.is_empty() && builds_install_by_expansion(command) {
        out.push(unresolved());
    }
    out
}

/// Parse `command` into the registry crates it would install (empty for any other command).
pub fn parse_install(command: &str) -> Vec<InstallRequest> {
    let out = parse_depth(command, 0);
    tracing::debug!(requests = out.len(), "hook command parsed");
    out
}

/// True when any allowlist entry vets `name` at some version (an unpinned install).
fn allows_any_version(allow: &Allowlist, name: &str) -> bool {
    let prefix = format!("{name}@");
    allow
        .allow
        .iter()
        .any(|a| a == name || a.starts_with(&prefix))
}

/// Vet the crates `command` would install; the command may run when the report has no errors.
///
/// A crate off the allowlist is VET001; a pinned version with an advisory is VET002, and an
/// unpinned crate is VET002 only when an advisory against it has no fix. A name one edit from a
/// well-known crate is VET008.
// frob:ticket 01M9YRZMK1KP3DTB1DP3MYG8X2
pub fn vet_command(command: &str, allow: &Allowlist, snapshot: &Snapshot) -> VetReport {
    let requests = parse_install(command);
    let mut findings = Vec::new();
    for r in &requests {
        let shown = r.version.clone().unwrap_or_else(|| "*".to_owned());
        let vetted = match &r.version {
            Some(v) => allow.allows(&r.name, v),
            None => allows_any_version(allow, &r.name),
        };
        if !vetted {
            findings.push(Finding {
                rule: Rule::UnvettedDirect,
                severity: Severity::Error,
                package: r.name.clone(),
                version: shown.clone(),
                message: format!("{} {shown} is not vetted; add it to the allowlist", r.name),
                advisory: None,
                fixed: Vec::new(),
            });
        }
        let trusted: Vec<String> = allow.names().collect();
        if let Some(real) = lookalike(&r.name, &trusted) {
            findings.push(Finding {
                rule: Rule::Typosquat,
                severity: Severity::Error,
                package: r.name.clone(),
                version: shown.clone(),
                message: format!("{} is one edit from the well-known crate {real}", r.name),
                advisory: None,
                fixed: Vec::new(),
            });
        }
        let advisories = match r.version.as_deref().map(|v| v.trim_start_matches('=')) {
            Some(v) if parse_semver(v).is_ok() => snapshot.affecting(&r.name, v),
            Some(_) => Vec::new(),
            None => snapshot.unfixed(&r.name),
        };
        for a in advisories {
            findings.push(Finding {
                rule: Rule::Advisory,
                severity: Severity::Error,
                package: r.name.clone(),
                version: shown.clone(),
                message: format!("{}: {} ({} {shown})", a.id, a.title, r.name),
                advisory: Some(a.id.clone()),
                fixed: a.fixed(),
            });
        }
    }
    findings.sort_by(|a, b| (&a.package, a.rule as u8).cmp(&(&b.package, b.rule as u8)));
    tracing::info!(
        examined = requests.len(),
        findings = findings.len(),
        "hook vet done"
    );
    VetReport {
        examined: requests.len(),
        findings,
    }
}
