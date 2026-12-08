//! DK001 to DK004 over one Dockerfile.

// frob:ticket 01M3Z7157776CWEKRPG8886VJ4

use gob_rules::{Severity, UnresolvedReason};

use crate::CiConfig;
use crate::docker::{Heredoc, Instruction, Stage, is_internal, split_ref, stages};
use crate::finding::fire;
use crate::shell::{Env, parse_script};
use grimble_verdict::Verdict;

/// Rule id: the image runs as root.
pub const DK001: &str = "DK001";
/// Rule id: a base image is not pinned by digest.
pub const DK002: &str = "DK002";
/// Rule id: a base image has no tag or the `latest` tag.
pub const DK003: &str = "DK003";
/// Rule id: a download is piped into a shell.
pub const DK004: &str = "DK004";

/// Findings of DK001 to DK004 for the Dockerfile `path`; the count is the subjects examined per rule.
pub(crate) fn check(path: &str, text: &str, cfg: &CiConfig) -> Vec<Verdict> {
    let all = stages(text);
    tracing::debug!(path, stages = all.len(), "checking Dockerfile");
    let mut out = Vec::new();
    root_user(path, &all, &mut out);
    for (i, stage) in all.iter().enumerate() {
        base_image(path, stage, &all[..i], cfg, &mut out);
        for (n, ins) in stage.body.iter().filter(|i| i.keyword == "RUN").enumerate() {
            pipe_to_shell(path, (i, n), ins, cfg, &mut out);
        }
    }
    out
}

/// The user in effect at the end of stage `idx` (`None` when no USER was ever set).
fn effective_user(all: &[Stage], idx: usize, depth: usize) -> Option<String> {
    let stage = &all[idx];
    if let Some(u) = stage.body.iter().rev().find(|i| i.keyword == "USER") {
        return Some(u.args.split_whitespace().next().unwrap_or("").to_owned());
    }
    let base = stage.image.to_ascii_lowercase();
    if depth < all.len()
        && let Some(j) = all[..idx]
            .iter()
            .position(|s| s.name.as_deref() == Some(&base))
    {
        return effective_user(all, j, depth + 1);
    }
    None
}

/// DK001 on the final stage.
fn root_user(path: &str, all: &[Stage], out: &mut Vec<Verdict>) {
    let Some(last) = all.last() else { return };
    if last.image.eq_ignore_ascii_case("scratch") {
        tracing::debug!(path, "DK001 skips a scratch final stage");
        return;
    }
    let user = effective_user(all, all.len() - 1, 0);
    let name = user.as_deref().map(|u| u.split(':').next().unwrap_or(u));
    let root = matches!(name, None | Some("root" | "0"));
    if root {
        let why = if user.is_none() {
            "never sets USER"
        } else {
            "ends as root"
        };
        out.push(fire(
            DK001,
            Severity::Error,
            (path, last.from_range),
            format!("the final stage {why}, so the container runs as root; add `USER <non-root>` (for example `RUN useradd -r app` then `USER app`) before the entrypoint"),
            format!("{path}:final-stage"),
        ));
    }
}

/// DK002 and DK003 Unresolved for a base image that still holds a `$` variable no `ARG` default
/// resolved: its pin and tag are only known at build time.
// frob:ticket 01M99N5QVZZDYNTRSTDR8KF97M
fn unresolved_image(path: &str, stage: &Stage, cfg: &CiConfig, out: &mut Vec<Verdict>) {
    let image = stage.image.as_str();
    let rules: &[(&'static str, &str)] = if cfg.require_digest {
        &[(DK002, "digest"), (DK003, "tag")]
    } else {
        &[(DK003, "tag")]
    };
    for (rule, what) in rules {
        out.push(Verdict::unresolved(
            rule,
            UnresolvedReason::DynamicUnresolvable,
            (path, stage.from_range),
            format!(
                "base image `{image}` holds a variable with no `ARG` default, so its {what} is only known at build time and is unchecked, not clean"
            ),
            format!("{path}:{image}:{what}"),
        ));
    }
}

/// DK002 and DK003 on the base image of `stage`.
// frob:ticket 01M99N5QVZZDYNTRSTDR8KF97M
fn base_image(
    path: &str,
    stage: &Stage,
    earlier: &[Stage],
    cfg: &CiConfig,
    out: &mut Vec<Verdict>,
) {
    let image = stage.image.as_str();
    if image.contains('$') {
        unresolved_image(path, stage, cfg, out);
        return;
    }
    if image.is_empty() || is_internal(image, earlier) {
        return;
    }
    let (_, tag, digest) = split_ref(image);
    if digest.is_none() && cfg.require_digest {
        out.push(fire(
            DK002,
            Severity::Error,
            (path, stage.from_range),
            format!("base image `{image}` is not pinned by digest; resolve it and write `{image}@sha256:<digest>`"),
            format!("{path}:{image}:digest"),
        ));
    }
    if digest.is_none() && matches!(tag, None | Some("latest")) {
        out.push(fire(
            DK003,
            Severity::Error,
            (path, stage.from_range),
            format!(
                "base image `{image}` floats on `latest`; pin a version tag such as `{}:<version>`",
                split_ref(image).0
            ),
            format!("{path}:{image}:tag"),
        ));
    }
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
// frob:ticket 01M9B7VG236N269P3HV9B1JAD6
/// DK004 on one `RUN`; `(stage, run)` are its stage and its position among the stage's `RUN`s, so
/// the anchor survives edits that move the line.
fn pipe_to_shell(
    path: &str,
    at: (usize, usize),
    ins: &Instruction,
    cfg: &CiConfig,
    out: &mut Vec<Verdict>,
) {
    let Some(script) = run_script(ins) else {
        return;
    };
    let url = match piped_download(&script, 0) {
        Ok(Some(url)) => url,
        Ok(None) => return,
        Err(Unparsed) => {
            out.push(unparsed_run(path, at, ins));
            return;
        }
    };
    let host = url_host(&url);
    if cfg
        .allow_pipe_hosts
        .iter()
        .map(|h| h.to_ascii_lowercase())
        .any(|h| host == h || host.ends_with(&format!(".{h}")))
    {
        tracing::debug!(path, host, "DK004 allows this host");
        return;
    }
    out.push(fire(
        DK004,
        Severity::Error,
        (path, ins.range),
        format!("a download from `{host}` is piped straight into a shell; fetch it to a file, verify a checksum, then run it"),
        format!("{path}:{host}:{}:{}", at.0, at.1),
    ));
}

// frob:ticket 01M9B4KDJRMRRA1K79NBSB1TY8
/// The shell text a `RUN` executes: its shell form or the script of an exec form
/// `["sh", "-c", "..."]`; other exec forms run no shell.
fn run_script(ins: &Instruction) -> Option<String> {
    if ins.args.starts_with('[') {
        exec_script(&ins.args)
    } else {
        Some(shell_script(ins))
    }
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// The script of an exec-form `RUN ["sh", "-c", "..."]`.
fn exec_script(args: &str) -> Option<String> {
    let words: Vec<String> = serde_json::from_str(args).ok()?;
    match words.as_slice() {
        [shell, flag, script, ..] if is_shell(shell) && flag.ends_with('c') => Some(script.clone()),
        _ => None,
    }
}

// frob:ticket 01M9B4KDJRMRRA1K79NBSB1TY8
/// The first line of a `RUN` after its leading `--mount=` style flags.
fn after_run_flags(args: &str) -> &str {
    let mut line = args.split('\n').next().unwrap_or("").trim();
    while line.starts_with("--") {
        line = line
            .split_once(char::is_whitespace)
            .map_or("", |(_, r)| r.trim_start());
    }
    line
}

// frob:ticket 01M9B4KDJRMRRA1K79NBSB1TY8
/// The script of a shell-form `RUN`, after its `--mount=` style flags. A heredoc is the script
/// itself when the line holds only heredoc openers (`RUN <<EOF`); after a command (`RUN cat
/// <<EOF`) it is that command's input, so it is re-attached to the line as data.
fn shell_script(ins: &Instruction) -> String {
    let line = after_run_flags(&ins.args);
    if only_heredoc_openers(line) {
        return ins.heredocs.iter().map(|h| h.body.as_str()).collect();
    }
    line_with_heredoc_data(line, &ins.heredocs)
}

// frob:ticket 01M9B4KDJRMRRA1K79NBSB1TY8
/// True when `line` holds nothing but heredoc openers (`<<EOF <<'B'`).
fn only_heredoc_openers(line: &str) -> bool {
    line.starts_with("<<") && line.split_whitespace().all(|w| w.starts_with("<<"))
}

// frob:ticket 01M9B4KDJRMRRA1K79NBSB1TY8
/// `line` followed by each heredoc as that command's input data (body then terminator).
fn line_with_heredoc_data(line: &str, heredocs: &[Heredoc]) -> String {
    let mut script = format!("{line}\n");
    for doc in heredocs {
        script.push_str(&doc.body);
        script.push_str(&doc.word);
        script.push('\n');
    }
    script
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// The first word of `words` after `sudo`/`env`/`exec`/`command` (by name or path), their flags and
/// `VAR=` words.
fn command_word(words: &[String]) -> &str {
    let mut words = words.iter().map(String::as_str);
    while let Some(w) = words.next() {
        let base = w.rsplit('/').next().unwrap_or(w);
        if matches!(base, "sudo" | "env" | "exec" | "command") || w.contains('=') {
            continue;
        }
        if w.starts_with('-') {
            // `sudo -u user` and `-g group` take a value.
            if matches!(w, "-u" | "-g" | "-h" | "-p" | "-C") {
                words.next();
            }
            continue;
        }
        return w;
    }
    ""
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// True for a shell (or script interpreter) a download is piped into.
fn is_shell(word: &str) -> bool {
    let base = word.rsplit('/').next().unwrap_or(word);
    matches!(
        base,
        "sh" | "bash" | "zsh" | "dash" | "ash" | "python" | "python3" | "perl" | "ruby" | "node"
    )
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// True when the command `words` is `curl` or `wget`.
fn is_download(words: &[String]) -> bool {
    matches!(command_word(words), "curl" | "wget")
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// The script a command passes to a real shell with `-c` (`sh -c '...'`, `bash -ec "..."`).
fn dash_c_script(words: &[String]) -> Option<&str> {
    let shell = command_word(words);
    if !matches!(shell, "sh" | "bash" | "zsh" | "dash" | "ash") {
        return None;
    }
    let at = words.iter().position(|w| w == shell)?;
    let rest = &words[at + 1..];
    let flag = rest
        .iter()
        .position(|w| w.starts_with('-') && !w.starts_with("--") && w.ends_with('c'))?;
    rest.get(flag + 1).map(String::as_str)
}

/// The deepest `sh -c "sh -c '...'"` nesting read.
const MAX_SHELL_DEPTH: usize = 4;

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
// frob:ticket 01M9B7VG236N269P3HV9B1JAD6
/// The URL (or the word `?`) of a download whose output a shell reads: the shell is a pipe stage
/// after the download (through `( )` or `{ }` groups too) or holds it in a `$( )`, backtick or
/// `<( )` substitution, in the script or in a script given to `sh -c`.
fn piped_download(script: &str, depth: usize) -> Result<Option<String>, Unparsed> {
    let parsed = parse_script(script, &Env::new());
    if !parsed.parsed {
        return Err(Unparsed);
    }
    for flow in &parsed.flows {
        if !is_shell(command_word(&flow.consumer)) {
            continue;
        }
        if let Some(download) = flow.producers.iter().find(|p| is_download(p)) {
            return Ok(Some(first_url(download)));
        }
    }
    if depth >= MAX_SHELL_DEPTH {
        return Ok(None);
    }
    for inner in parsed.commands.iter().filter_map(|c| dash_c_script(c)) {
        if let Some(url) = piped_download(inner, depth + 1)? {
            return Ok(Some(url));
        }
    }
    Ok(None)
}

/// The shell grammar could not produce a tree for a script (too large or too deeply nested).
#[derive(Debug, Clone, Copy)]
struct Unparsed;

// frob:ticket 01M9B7VG236N269P3HV9B1JAD6
/// DK004 Unresolved for a `RUN` whose script the shell parser could not read.
fn unparsed_run(path: &str, at: (usize, usize), ins: &Instruction) -> Verdict {
    Verdict::unresolved(
        DK004,
        UnresolvedReason::ParseFailed,
        (path, ins.range),
        "DK004 cannot judge this `RUN`: its script is too large or too deeply nested for the shell parser, so a download piped into a shell is unchecked, not clean".to_owned(),
        format!("{path}:parse-failed:{}:{}", at.0, at.1),
    )
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// The first `http(s)://` word of `words`, else `?`.
fn first_url(words: &[String]) -> String {
    words
        .iter()
        .find(|w| w.starts_with("http://") || w.starts_with("https://") || w.starts_with("ftp://"))
        .map_or_else(|| "?".to_owned(), Clone::clone)
}

/// The host of a URL, lower case, as a client reads it: the authority ends at the first `/`, `?`,
/// `#` or backslash, and any `user:password@` before the host is dropped (`?` stays `?`).
fn url_host(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or(rest);
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let host = host_port.split(':').next().unwrap_or(host_port);
    host.to_ascii_lowercase()
}
