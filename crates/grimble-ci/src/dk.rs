//! DK001 to DK004 over one Dockerfile.

// frob:ticket 01M3Z7157776CWEKRPG8886VJ4

use gob_rules::{Severity, UnresolvedReason};

use crate::CiConfig;
use crate::docker::{Instruction, Stage, is_internal, split_ref, stages};
use crate::finding::fire;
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

/// The shell text of a `RUN`: the shell form as written (heredoc lines become `;`-separated
/// commands), or the script of an exec form `["sh", "-c", "..."]`; other exec forms run no shell.
fn run_script(args: &str) -> Option<String> {
    if !args.starts_with('[') {
        return Some(args.replace('\n', ";"));
    }
    let words: Vec<String> = serde_json::from_str(args).ok()?;
    match words.as_slice() {
        [shell, flag, script, ..] if is_shell(shell) && flag.ends_with('c') => {
            Some(script.replace('\n', ";"))
        }
        _ => None,
    }
}

/// DK004 on one `RUN`; `(stage, run)` are its stage and its position among the stage's `RUN`s, so
/// the anchor survives edits that move the line.
fn pipe_to_shell(
    path: &str,
    at: (usize, usize),
    ins: &Instruction,
    cfg: &CiConfig,
    out: &mut Vec<Verdict>,
) {
    let Some(script) = run_script(&ins.args) else {
        return;
    };
    let Some(url) = piped_download(&script) else {
        return;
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

/// The first word of `cmd` after `sudo`/`env` (by name or path), their flags and `VAR=` prefixes.
fn command_word(cmd: &str) -> &str {
    let mut words = cmd.split_whitespace();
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

/// True for a shell (or script interpreter) a download is piped into.
fn is_shell(word: &str) -> bool {
    let word = word.trim_matches(['"', '\'', ')', '`']);
    let base = word.rsplit('/').next().unwrap_or(word);
    matches!(
        base,
        "sh" | "bash" | "zsh" | "dash" | "ash" | "python" | "python3" | "perl" | "ruby" | "node"
    )
}

/// True when `left` (one command's text before a pipe) runs `curl`/`wget`, either directly or as the
/// start of a quoted script such as `sh -c "curl ... `.
fn is_download(left: &str) -> bool {
    let quoted = left.rsplit(['"', '\'']).next().unwrap_or("");
    [left, quoted]
        .iter()
        .any(|c| matches!(command_word(c), "curl" | "wget"))
}

/// The URL (or the word `?`) of a download piped into, or substituted into, a shell.
fn piped_download(args: &str) -> Option<String> {
    let flat = args.replace("||", "\u{1}");
    let segs: Vec<&str> = flat.split('|').collect();
    for pair in segs.windows(2) {
        let left = pair[0].rsplit(['&', ';']).next().unwrap_or("");
        if is_download(left) && is_shell(command_word(pair[1].trim_start_matches(['&', ';']))) {
            return Some(first_url(left));
        }
    }
    for marker in ["$(curl", "$(wget", "<(curl", "<(wget", "`curl", "`wget"] {
        if let Some(at) = args.find(marker) {
            let before = &args[..at];
            let shellish = before.split_whitespace().any(is_shell);
            if shellish {
                return Some(first_url(&args[at..]));
            }
        }
    }
    None
}

/// The first `http(s)://` word of `s`, else `?`.
fn first_url(s: &str) -> String {
    s.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ')' | '`'))
        .find(|w| w.starts_with("http://") || w.starts_with("https://") || w.starts_with("ftp://"))
        .unwrap_or("?")
        .to_owned()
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
