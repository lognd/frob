//! Typed `may` grant arguments and how an observed call argument is judged against them.
//!
//! A grant such as `may fs.read("config/**")` narrows an atom to the arguments it lists. Each
//! atom that takes arguments has one [`ArgKind`]: a filesystem path pattern, a network host
//! pattern, an environment variable name or a binary name. [`validate`] rejects a grant argument
//! that is malformed for its kind (MDL008) and [`judge`] compares one statically observed call
//! argument with one grant argument. The verdict is three-valued: [`Judgement::Unknown`] means
//! the observed value cannot be compared soundly (a glob metacharacter in a path, a host with no
//! known port against a port-scoped grant), and callers must treat it as unresolved, never clean.
//!
//! [`judge`] compares paths lexically: `.` and empty segments drop, `..` pops a segment, and a
//! path that climbs above its start never matches. It reads nothing from disk, so it cannot see
//! symbolic links. [`judge_resolved`] is the link-aware form: it resolves the observed path (and
//! the literal prefix of an absolute grant) against a root, following every link component by
//! component, and fails closed with a [`ResolveError`] when the path cannot be resolved soundly.
//! Hosts compare case-insensitively on labels; a `*.` prefix matches subdomains
//! only, never the apex, and an exact host matches only itself. `port="*"` is every port.

// frob:ticket 01M5XNNH61Z437EDDB05X9CAQE
// frob:ticket 01M61Y35DTKGERGNVE1SPT1F4A
// frob:ticket 01M61Y35AKW4QDRE70W6HFQAJ5

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

/// What an atom's `may` arguments mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgKind {
    /// A filesystem path glob (`config/**`, `/etc/hosts`).
    Path,
    /// A network host pattern with an optional port (`api.example.com:443`, `*.example.com`).
    Host,
    /// An environment variable name.
    EnvName,
    /// The binary a process spawn runs, as written at the call.
    Binary,
    /// A pack-declared name: one token with no whitespace, compared exactly (`args = "name"`).
    Name,
    /// A pack-declared free string compared exactly (`args = "string"`).
    Text,
    /// A database table pattern with an optional SQL engine (`db.query(table="users")`), lowered
    /// to `table` or `engine:table` (see [`TABLE_SLOTS`]).
    Table,
}

impl ArgKind {
    /// A short noun phrase for diagnostics ("a path pattern").
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            ArgKind::Path => "a path pattern",
            ArgKind::Host => "a host pattern",
            ArgKind::EnvName => "an environment variable name",
            ArgKind::Binary => "a binary name",
            ArgKind::Name => "a name",
            ArgKind::Text => "a string",
            ArgKind::Table => "a table pattern",
        }
    }

    /// The kind a pack atom's `args = "..."` value declares: `Ok(None)` for `none`, an error
    /// naming the accepted values for anything unknown (packs-and-plugins.md 2.2).
    ///
    /// # Errors
    /// The message for an `args` value that is not `none`, `path`, `host`, `name` or `string`.
    pub fn from_pack_args(value: &str) -> Result<Option<ArgKind>, String> {
        match value {
            "none" => Ok(None),
            "path" => Ok(Some(ArgKind::Path)),
            "host" => Ok(Some(ArgKind::Host)),
            "name" => Ok(Some(ArgKind::Name)),
            "string" => Ok(Some(ArgKind::Text)),
            other => Err(format!(
                "`args = \"{other}\"` is not one of none, path, host, name, string"
            )),
        }
    }
}

/// The argument kind of a canonical, aliased or parent atom name, or `None` when the atom takes
/// no arguments (a grant argument on it is a malformed grant). The kind is pack data: the
/// `arg_kind` of the core-effects atom row.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
#[must_use]
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
pub fn arg_kind(atom: &str) -> Option<ArgKind> {
    // frob:ticket 01M5XNNHV9M8HCP76TD867GGVJ
    let kind = gob_ir::core_pack::meta(atom)?.arg_kind?;
    let parsed = declared_arg_kind(kind);
    if parsed.is_none() {
        tracing::warn!(atom, kind, "core pack declares an unknown arg_kind");
    }
    parsed
}

/// The [`ArgKind`] a core-pack `arg_kind` column value names, or `None` for an unknown value.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn declared_arg_kind(kind: &str) -> Option<ArgKind> {
    match kind {
        "path" => Some(ArgKind::Path),
        "host" => Some(ArgKind::Host),
        "env_name" => Some(ArgKind::EnvName),
        "binary" => Some(ArgKind::Binary),
        "table" => Some(ArgKind::Table),
        _ => None,
    }
}

/// The grant argument that would allow the statically observed `observed`, normalised so it
/// parses back through [`validate`]: a host loses its scheme, user and path (an explicit non-TLS
/// default port stays), a table drops an unknown engine and widens a statement naming no table to
/// every table, anything else is kept as written. `None` when no valid argument exists.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
#[must_use]
pub fn suggest_arg(kind: ArgKind, observed: &str) -> Option<String> {
    let arg = match kind {
        ArgKind::Table => suggest_table(observed),
        ArgKind::Host => {
            let o = observed_host(observed)?;
            match o.port {
                Some(443) | None => o.host,
                // port 0 asks the OS for any free port, so only `host="*"` can grant it
                Some(0) if o.host.contains(':') => format!("[{}]:*", o.host),
                Some(0) => format!("{}:*", o.host),
                Some(p) if o.host.contains(':') => format!("[{}]:{p}", o.host),
                Some(p) => format!("{}:{p}", o.host),
            }
        }
        _ => observed.to_owned(),
    };
    validate(kind, &arg).ok().map(|()| arg)
}

/// Outcome of comparing one observed argument with one grant argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judgement {
    /// The observed argument is inside the grant argument.
    Match,
    /// It provably is not.
    NoMatch,
    /// It cannot be decided statically.
    Unknown,
}

/// Checks one grant argument against its atom's kind; `Err` carries the reason.
///
/// # Errors
/// A message naming what is wrong with `arg` for `kind`.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
pub fn validate(kind: ArgKind, arg: &str) -> Result<(), String> {
    if arg.is_empty() {
        return Err("the argument is empty".into());
    }
    if arg.contains('\0') {
        return Err("the argument contains a NUL byte".into());
    }
    match kind {
        ArgKind::Path => validate_path(arg),
        ArgKind::Host => validate_host(arg),
        ArgKind::EnvName => {
            if arg.contains('=') || arg.chars().any(char::is_whitespace) {
                Err("an environment variable name has no `=` or whitespace".into())
            } else {
                Ok(())
            }
        }
        ArgKind::Binary => {
            if arg.chars().any(char::is_whitespace) {
                Err("a binary name has no whitespace; name the program, not a command line".into())
            } else {
                Ok(())
            }
        }
        ArgKind::Name => {
            if arg.chars().any(char::is_whitespace) {
                Err("a name has no whitespace".into())
            } else {
                Ok(())
            }
        }
        ArgKind::Text => Ok(()),
        ArgKind::Table => validate_table(arg),
    }
}

/// Compares the observed argument `observed` with the grant argument `grant` of `kind`.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
#[must_use]
pub fn judge(kind: ArgKind, grant: &str, observed: &str) -> Judgement {
    let verdict = match kind {
        ArgKind::Path => judge_path(grant, observed),
        ArgKind::Host => judge_host(grant, observed),
        ArgKind::Table => judge_table(grant, observed),
        ArgKind::EnvName | ArgKind::Binary | ArgKind::Name | ArgKind::Text => {
            if grant == observed {
                Judgement::Match
            } else {
                Judgement::NoMatch
            }
        }
    };
    tracing::trace!(?kind, grant, observed, ?verdict, "grant argument judged");
    verdict
}

// ---------------------------------------------------------------------------------- paths

/// Most symbolic links followed while resolving one path before it counts as a loop.
const MAX_LINK_HOPS: usize = 40;

/// Why a path could not be resolved against the file system; callers treat it as unresolved.
#[derive(Debug, thiserror::Error)]
pub enum ResolveError {
    /// More than `MAX_LINK_HOPS` links were followed, so the path is (or may be) a loop.
    #[error("symbolic link loop while resolving {0:?}")]
    Loop(PathBuf),
    /// The real location is not valid Unicode, so it cannot be compared with a text grant.
    #[error("real location {0:?} is not valid unicode")]
    NotUnicode(PathBuf),
    /// A component could not be inspected (permissions, I/O), so its target is unknown.
    #[error("cannot inspect {path:?}: {source}")]
    Io {
        /// The component that failed.
        path: PathBuf,
        /// The underlying error.
        source: std::io::Error,
    },
}

/// One owned path component awaiting resolution.
enum Tok {
    Root,
    /// A Windows drive or UNC prefix, which names a different tree.
    Prefix(OsString),
    Parent,
    Name(OsString),
}

/// The components of `p` as owned tokens, last first, so a stack pop yields the next one.
fn toks_rev(p: &Path) -> Vec<Tok> {
    let mut v: Vec<Tok> = p
        .components()
        .filter_map(|c| match c {
            Component::Prefix(p) => Some(Tok::Prefix(p.as_os_str().to_owned())),
            Component::RootDir => Some(Tok::Root),
            Component::ParentDir => Some(Tok::Parent),
            Component::Normal(n) => Some(Tok::Name(n.to_owned())),
            Component::CurDir => None,
        })
        .collect();
    v.reverse();
    v
}

/// Resolves `path` (relative to `base`, which must already be resolved) through every symbolic
/// link, applying `..` after link expansion; components that do not exist are kept lexically.
///
/// # Errors
/// [`ResolveError::Loop`] past `MAX_LINK_HOPS` links; [`ResolveError::Io`] when a component
/// cannot be inspected for any reason other than not existing.
pub fn resolve_real(base: &Path, path: &Path) -> Result<PathBuf, ResolveError> {
    let mut cur = base.to_path_buf();
    let mut todo = toks_rev(path);
    let mut hops = 0usize;
    let mut missing = false;
    while let Some(tok) = todo.pop() {
        match tok {
            Tok::Prefix(p) => {
                cur = PathBuf::from(p);
                missing = false;
            }
            Tok::Root => {
                // keep the drive or share the path named (or the base's), so two drives stay distinct
                let mut root = match cur.components().next() {
                    Some(Component::Prefix(p)) => PathBuf::from(p.as_os_str()),
                    _ => PathBuf::new(),
                };
                root.push("/");
                cur = root;
                missing = false;
            }
            Tok::Parent => {
                cur.pop();
            }
            Tok::Name(name) => {
                let next = cur.join(&name);
                if missing {
                    cur = next;
                    continue;
                }
                match probe(&next)? {
                    Probe::Link(target) => {
                        hops += 1;
                        if hops > MAX_LINK_HOPS {
                            tracing::warn!(path = ?path, "symlink loop; failing closed");
                            return Err(ResolveError::Loop(path.to_path_buf()));
                        }
                        tracing::debug!(link = ?next, target = ?target, "following symlink");
                        // a relative target resolves from the link's directory, which is `cur`
                        todo.extend(toks_rev(&target));
                    }
                    Probe::Plain => cur = next,
                    Probe::Missing => {
                        missing = true;
                        cur = next;
                    }
                }
            }
        }
    }
    Ok(cur)
}

/// What one path component turned out to be on disk.
enum Probe {
    /// A symbolic link to this target.
    Link(PathBuf),
    /// An existing non-link entry.
    Plain,
    /// Nothing there.
    Missing,
}

/// Read the target of the link at `next`.
fn link_target(next: &Path) -> Result<Probe, ResolveError> {
    std::fs::read_link(next)
        .map(Probe::Link)
        .map_err(|source| ResolveError::Io {
            path: next.to_path_buf(),
            source,
        })
}

/// Inspect `next` without following it, reading the target when it is a link.
fn probe(next: &Path) -> Result<Probe, ResolveError> {
    let kind = match std::fs::symlink_metadata(next) {
        Ok(m) => Ok(Some(m.file_type().is_symlink())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(ResolveError::Io {
            path: next.to_path_buf(),
            source,
        }),
    }?;
    match kind {
        Some(true) => link_target(next),
        Some(false) => Ok(Probe::Plain),
        None => Ok(Probe::Missing),
    }
}

/// `p` as text, or [`ResolveError::NotUnicode`] so a lossy name can never match a grant.
fn text_of(p: &Path) -> Result<&str, ResolveError> {
    gob_path::exact_text(p).ok_or_else(|| ResolveError::NotUnicode(p.to_path_buf()))
}

/// The grant with its leading glob-free segments resolved through links (absolute grants only;
/// a relative grant is rooted at the resolved root by the caller).
fn resolve_grant(grant: &str) -> Result<String, ResolveError> {
    let segs: Vec<&str> = grant.split('/').collect();
    let lit = segs.iter().take_while(|s| !s.contains(['*', '?'])).count();
    let prefix = segs[..lit].join("/");
    let rest = segs[lit..].join("/");
    let real = resolve_real(
        Path::new("/"),
        Path::new(if prefix.is_empty() { "/" } else { &prefix }),
    )?;
    let mut out = text_of(&real)?.to_owned();
    if !rest.is_empty() {
        if !out.ends_with('/') {
            out.push('/');
        }
        out.push_str(&rest);
    }
    Ok(out)
}

/// Link-aware [`judge`] for a path grant: `observed` and an absolute `grant`'s literal prefix are
/// resolved through symbolic links first. A relative observed path and a relative grant are both
/// taken from `root`. An observed path whose real location leaves `root` never matches a
/// relative grant. Other kinds delegate to [`judge`].
///
/// # Errors
/// A [`ResolveError`] when a link loop or an uninspectable component makes the real location
/// unknowable; callers must treat that as unresolved, never as a match.
pub fn judge_resolved(
    kind: ArgKind,
    grant: &str,
    observed: &str,
    root: &Path,
) -> Result<Judgement, ResolveError> {
    if kind != ArgKind::Path || observed.contains(['*', '?', '[', '{', '}', '$', '~']) {
        return Ok(judge(kind, grant, observed));
    }
    let real_root = resolve_real(Path::new("/"), root)?;
    let real = resolve_real(&real_root, Path::new(observed))?;
    let verdict = if grant.starts_with('/') {
        let g = resolve_grant(grant)?;
        judge_path(&g, text_of(&real)?)
    } else {
        match real.strip_prefix(&real_root) {
            Ok(inside) => judge_path(grant, text_of(inside)?),
            Err(_) => Judgement::NoMatch,
        }
    };
    tracing::trace!(grant, observed, real = ?real, ?verdict, "grant path judged by real location");
    Ok(verdict)
}

/// A lexically normalized path: whether it is absolute and its segments. `climbs` is set when a
/// relative path pops above its start (`../x`).
struct Norm {
    absolute: bool,
    segs: Vec<String>,
    climbs: bool,
}

fn normalize(p: &str) -> Norm {
    let absolute = p.starts_with('/');
    let mut segs: Vec<String> = Vec::new();
    let mut climbs = false;
    for s in p.split('/') {
        match s {
            "" | "." => {}
            ".." => {
                if segs.pop().is_none() && !absolute {
                    climbs = true;
                }
            }
            other => segs.push(other.to_owned()),
        }
    }
    Norm {
        absolute,
        segs,
        climbs,
    }
}

fn validate_path(arg: &str) -> Result<(), String> {
    if arg.split('/').any(|s| s == "..") {
        return Err("a path pattern has no `..` segment; write the normalized path".into());
    }
    if arg.contains(['[', ']', '{', '}']) {
        return Err("a path pattern supports only `*`, `?` and `**`".into());
    }
    if arg.split('/').any(|s| s.contains("**") && s != "**") {
        return Err("`**` must be a whole path segment".into());
    }
    Ok(())
}

/// Segment-wise glob where a `**` segment matches zero or more segments.
///
/// Iterative with one backtrack point (the latest `**`), `O(pattern * path)` segment matches; each
/// segment is `gob_walk::wildcard_match` (this grammar has no classes or braces, `validate` rejects them).
// frob:ticket 01M97P02CD0NJPZ753SK5S56JA
fn glob_match(pat: &[String], segs: &[String]) -> bool {
    let seg_ok = gob_walk::wildcard_match;
    let (mut p, mut i) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    while i < segs.len() {
        match pat.get(p) {
            Some(g) if g == "**" => {
                star = Some((p, i));
                p += 1;
            }
            Some(g) if seg_ok(g, &segs[i]) => {
                p += 1;
                i += 1;
            }
            _ => {
                let Some((sp, si)) = star else {
                    return false;
                };
                p = sp + 1;
                i = si + 1;
                star = Some((sp, si + 1));
            }
        }
    }
    pat[p..].iter().all(|g| g == "**")
}

fn judge_path(grant: &str, observed: &str) -> Judgement {
    if observed.contains(['*', '?', '[', '{', '}', '$', '~']) {
        return Judgement::Unknown;
    }
    let (g, o) = (normalize(grant), normalize(observed));
    if o.climbs || g.absolute != o.absolute {
        return Judgement::NoMatch;
    }
    if glob_match(&g.segs, &o.segs) {
        Judgement::Match
    } else {
        Judgement::NoMatch
    }
}

// ---------------------------------------------------------------------------------- hosts

/// The widest host grant: every host and port. It is a greppable word on purpose and the checker
/// requires `until=` and `because=` beside it, so the broadest grant never has the shortest spelling.
pub const ANY_HOST: &str = "*";

/// Public suffixes where unrelated tenants share one registrable domain: `*.github.io` would
/// grant every site published there, so a wildcard over one of these (or a bare TLD) is refused.
const SHARED_TENANT_SUFFIXES: [&str; 22] = [
    "github.io",
    "githubusercontent.com",
    "amazonaws.com",
    "cloudfront.net",
    "azurewebsites.net",
    "azureedge.net",
    "blob.core.windows.net",
    "herokuapp.com",
    "vercel.app",
    "netlify.app",
    "pages.dev",
    "workers.dev",
    "appspot.com",
    "web.app",
    "firebaseapp.com",
    "blogspot.com",
    "ngrok.io",
    "ngrok-free.app",
    "trycloudflare.com",
    "gitlab.io",
    "fly.dev",
    "onrender.com",
];

/// A host (lowercase, no trailing dot, IPv6 unbracketed) and its port, if stated.
struct HostPort {
    host: String,
    port: Option<u16>,
}

fn split_port(s: &str) -> Option<(String, Option<u16>)> {
    if let Some(rest) = s.strip_prefix('[') {
        let (inner, after) = rest.split_once(']')?;
        let port = match after.strip_prefix(':') {
            Some(p) => Some(p.parse::<u16>().ok()?),
            None if after.is_empty() => None,
            None => return None,
        };
        return Some((inner.to_owned(), port));
    }
    match s.rsplit_once(':') {
        Some((h, p)) if !h.contains(':') => Some((h.to_owned(), Some(p.parse::<u16>().ok()?))),
        // a bare IPv6 address has several colons and no port
        _ => Some((s.to_owned(), None)),
    }
}

fn clean_host(h: &str) -> Option<String> {
    // exactly one trailing dot (the absolute-name form) is dropped; `a..` is not a host
    let h = h.strip_suffix('.').unwrap_or(h).to_ascii_lowercase();
    let ok = !h.is_empty()
        && !h.ends_with('.')
        && !h.starts_with('.')
        && !h.contains("..")
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'));
    ok.then_some(h)
}

fn validate_host(arg: &str) -> Result<(), String> {
    if arg.contains("://") || arg.contains('/') || arg.contains('@') {
        return Err("a host pattern is `host[:port]`, with no scheme, path or user".into());
    }
    if arg.chars().any(char::is_whitespace) {
        return Err("a host pattern has no whitespace".into());
    }
    // frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
    // `host="*"` is every port of that host; it is the only place a `*` may follow the host
    let (arg, any_port) = match arg.strip_suffix(":*") {
        Some(rest) => (rest, true),
        None => (arg, false),
    };
    let Some((host, port)) = split_port(arg) else {
        return Err("the port must be a number in 1..65535, or `*`".into());
    };
    if port == Some(0) {
        return Err("the port must be a number in 1..65535".into());
    }
    if any_port && port.is_some() {
        return Err("a host takes one port: a number or `*`".into());
    }
    if arg != arg.to_ascii_lowercase() {
        return Err("write the host in lowercase".into());
    }
    if host == ANY_HOST {
        return if port.is_none() && !any_port {
            Ok(())
        } else {
            Err(format!(
                "the open host `*` takes no port; write `{}` and name no port",
                sl("host", "\"*\"")
            ))
        };
    }
    if host.ends_with('.') {
        return Err("write the host without a trailing dot".into());
    }
    let body = host.strip_prefix("*.").unwrap_or(&host);
    if body.contains('*') || body.is_empty() || clean_host(body).is_none() {
        return Err(
            "a host pattern allows a `*.` prefix only, then letters, digits, `-`, `.`".into(),
        );
    }
    if body.split('.').any(str::is_empty) {
        return Err("a host has no empty label (`a..b`, a leading dot)".into());
    }
    if body != host {
        if !body.contains('.') {
            return Err(format!(
                "`*.{body}` grants every host under a top-level domain; a wildcard needs two literal labels"
            ));
        }
        if SHARED_TENANT_SUFFIXES.contains(&body) {
            return Err(format!(
                "`*.{body}` covers unrelated tenants of a shared hosting suffix; name the host"
            ));
        }
    }
    Ok(())
}

/// Parses an observed `scheme://user@host:port/path`, `//host/path`, `host:port` or `host`.
fn observed_host(s: &str) -> Option<HostPort> {
    if s.contains(['\\', '%', '*', '{', '}']) || s.chars().any(char::is_whitespace) {
        return None;
    }
    // frob:ticket 01M9P03QYDMMHG35W3KSBFJ39G
    // a protocol-relative `//host/path` names its host with no scheme
    let (scheme, rest) = match s.split_once("://") {
        Some((sc, r)) => (Some(sc.to_ascii_lowercase()), r),
        None => (None, s.strip_prefix("//").unwrap_or(s)),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    // the host is what follows the LAST `@`: `https://api.example.com@evil.com/` is evil.com
    let hostport = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let (host, port) = split_port(hostport)?;
    let host = clean_host(&host)?;
    let port = port.or(match scheme.as_deref() {
        Some("http" | "ws") => Some(80),
        Some("https" | "wss") => Some(443),
        _ => None,
    });
    Some(HostPort { host, port })
}

/// Ends an observed host text whose tail is not statically known (`"https://evil.example" + path`):
/// the text before it is the part of the host the call certainly starts with.
pub const OPEN_HOST_END: char = '\u{2026}';

/// True when `host` is one `grant_host` (a literal or a `*.` pattern) can name.
// frob:ticket 01M9NKG5TNHV5VEX858FDKYKRP
fn host_in(grant_host: &str, host: &str) -> bool {
    match grant_host.strip_prefix("*.") {
        Some(suffix) => host
            .strip_suffix(suffix)
            .is_some_and(|pre| pre.len() > 1 && pre.ends_with('.')),
        None => grant_host == host,
    }
}

/// Judges a host whose tail is open (`fixed` is the text the URL certainly starts with, after any
/// scheme). A literal host the fixed text cannot grow into is `NoMatch` (decided: the call goes
/// outside the grant whatever the rest is); anything the rest could still make granted stays `Unknown`.
// frob:ticket 01M9NKG5TNHV5VEX858FDKYKRP
fn judge_open_host(grant: &str, fixed: &str) -> Judgement {
    let fixed = fixed
        .strip_prefix("//")
        .unwrap_or(fixed)
        .to_ascii_lowercase();
    // userinfo, escapes, brackets or wildcards in the fixed text make the host unreadable
    if fixed.contains(['@', '\\', '%', '*', '{', '}', '['])
        || fixed.chars().any(char::is_whitespace)
    {
        return Judgement::Unknown;
    }
    let grant = grant.strip_suffix(":*").unwrap_or(grant);
    let Some((gh, _)) = split_port(grant) else {
        return Judgement::NoMatch;
    };
    if gh == ANY_HOST {
        return Judgement::Match;
    }
    match fixed.split_once(':') {
        // the host is complete, only the port is open
        Some((host, _)) => match clean_host(host) {
            Some(h) if !host_in(&gh, &h) => Judgement::NoMatch,
            _ => Judgement::Unknown,
        },
        None if gh.starts_with("*.") => Judgement::Unknown,
        None if gh.starts_with(fixed.as_str()) => Judgement::Unknown,
        None => Judgement::NoMatch,
    }
}

fn judge_host(grant: &str, observed: &str) -> Judgement {
    if let Some(fixed) = observed.strip_suffix(OPEN_HOST_END) {
        let fixed = fixed.split_once("://").map_or(fixed, |(_, rest)| rest);
        return judge_open_host(grant, fixed);
    }
    let Some(o) = observed_host(observed) else {
        return Judgement::Unknown;
    };
    // frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
    let (grant, any_port) = match grant.strip_suffix(":*") {
        Some(rest) => (rest, true),
        None => (grant, false),
    };
    let Some((gh, gp)) = split_port(grant) else {
        return Judgement::NoMatch;
    };
    if gh == ANY_HOST {
        return Judgement::Match;
    }
    let host_ok = match gh.strip_prefix("*.") {
        Some(suffix) => o
            .host
            .strip_suffix(suffix)
            .is_some_and(|pre| pre.len() > 1 && pre.ends_with('.')),
        None => gh == o.host,
    };
    if !host_ok {
        return Judgement::NoMatch;
    }
    if any_port {
        // the host is decided; every port, stated or not, is inside `host="*"`
        return Judgement::Match;
    }
    // omission never means every port: a grant with no port is the default TLS port, 443
    match (gp.unwrap_or(443), o.port) {
        (g, Some(p)) if g == p => Judgement::Match,
        (_, Some(_)) => Judgement::NoMatch,
        (_, None) => Judgement::Unknown,
    }
}

// ------------------------------------------------------------------------- named host slots

/// One value of a named grant slot as written: `"text"` or `443`. The wildcard is the string
/// `"*"` (`port="*"`, `host="*"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotArg {
    /// A quoted string.
    Str(String),
    /// A port number.
    Port(u16),
}

fn sl(name: &str, value: &str) -> String {
    crate::lex::slot_text(name, value)
}

/// The slot names a net grant takes.
pub const HOST_SLOTS: [&str; 2] = ["host", "port"];

/// Lowers the named slots of a net grant (`host="api.example.com", port=443`) to the canonical
/// `host[:port]` patterns [`validate`] and [`judge`] read. Each slot may repeat: the values of one
/// slot are alternatives, and the slots multiply (`host="a", host="b", port=80` is `a:80` or
/// `b:80`). A host with no `port` is the default TLS port 443, as a positional host is.
///
/// # Errors
/// A message when a slot name is unknown, a value has the wrong type, `host="*"` is combined with a
/// port, a host is not a plain ASCII name, IP or `*.` pattern, or a port is out of range.
// frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
pub fn lower_slots(slots: &[(String, SlotArg)]) -> Result<Vec<String>, String> {
    if slots
        .iter()
        .any(|(name, _)| TABLE_SLOTS.contains(&name.as_str()))
    {
        return lower_table_slots(slots);
    }
    // a one-slot atom (path, env name, program) names its single slot once, any number of times
    if let Some((first, _)) = slots.first()
        && let Some(_) = SINGLE_SLOTS.iter().find(|n| **n == first)
    {
        let mut out = Vec::new();
        for (name, v) in slots {
            if name != first {
                return Err(format!(
                    "`{name}` cannot join `{first}` in one grant; `{first}` is the atom's only slot"
                ));
            }
            match v {
                SlotArg::Str(t) => out.push(t.clone()),
                SlotArg::Port(_) => return Err(format!("`{first}` takes a quoted string")),
            }
        }
        return Ok(out);
    }
    lower_host_slots(slots)
}

/// The slot name of each one-slot atom kind: a path (`fs`), an environment name (`env`), a program
/// (`process.spawn`). The net kind has two, `host` and `port` ([`HOST_SLOTS`]).
pub const SINGLE_SLOTS: [&str; 3] = ["path", "name", "program"];

impl ArgKind {
    /// The slot names an atom of this kind accepts in a named grant (LANGUAGE.md 7.1).
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    #[must_use]
    pub fn slot_names(self) -> &'static [&'static str] {
        match self {
            ArgKind::Host => &HOST_SLOTS,
            ArgKind::Table => &TABLE_SLOTS,
            ArgKind::Path => &["path"],
            ArgKind::EnvName | ArgKind::Name => &["name"],
            ArgKind::Binary => &["program"],
            ArgKind::Text => &[],
        }
    }
}

fn lower_host_slots(slots: &[(String, SlotArg)]) -> Result<Vec<String>, String> {
    let mut hosts: Vec<&SlotArg> = Vec::new();
    let mut ports: Vec<&SlotArg> = Vec::new();
    for (name, v) in slots {
        match name.as_str() {
            "host" => hosts.push(v),
            "port" => ports.push(v),
            other => {
                return Err(format!(
                    "`{other}` is not a slot of a net grant; the slots are `host` and `port`"
                ));
            }
        }
    }
    if hosts.is_empty() {
        return Err(format!(
            "a net grant with a `{}` slot also names its `{}` slot",
            sl("port", "N"),
            sl("host", "H")
        ));
    }
    if hosts
        .iter()
        .any(|h| matches!(h, SlotArg::Str(t) if t == ANY_HOST))
    {
        return if hosts.len() == 1 && ports.is_empty() {
            Ok(vec![ANY_HOST.to_owned()])
        } else {
            Err(format!(
                "the open host `{}` stands alone: it takes no other host and no port",
                sl("host", "\"*\"")
            ))
        };
    }
    let mut port_texts: Vec<String> = Vec::new();
    for p in &ports {
        match p {
            SlotArg::Port(n) if *n >= 1 => port_texts.push(n.to_string()),
            SlotArg::Port(_) => return Err("the port must be a number in 1..65535".into()),
            SlotArg::Str(t) if t == ANY_HOST => port_texts.push("*".into()),
            SlotArg::Str(_) => {
                return Err(format!(
                    "`port` takes a number or the string \"*\", not another string: write `{}`",
                    sl("port", "443")
                ));
            }
        }
    }
    if port_texts.iter().any(|p| p == "*") && port_texts.len() > 1 {
        return Err(format!(
            "`{}` already covers every port; drop the other `port` values",
            sl("port", "\"*\"")
        ));
    }
    if port_texts.is_empty() {
        port_texts.push("443".into());
    }
    let mut out: Vec<String> = Vec::new();
    for h in hosts {
        let SlotArg::Str(h) = h else {
            return Err("`host` takes a quoted name".into());
        };
        let base = slot_host(h)?;
        for p in &port_texts {
            let one = if p == "443" {
                base.clone()
            } else {
                format!("{base}:{p}")
            };
            if !out.contains(&one) {
                out.push(one);
            }
        }
    }
    Ok(out)
}

/// A `host` slot value as the host part of a canonical pattern: IPv6 bracketed, and anything that
/// smuggles a scheme, user, port or path refused.
fn slot_host(h: &str) -> Result<String, String> {
    if h.contains(['@', '/', '[', ']', '\\', '%']) || h.contains("://") {
        return Err(format!(
            "`{}` is a bare host name: no scheme, user, path or brackets",
            sl("host", &format!("{h:?}"))
        ));
    }
    if h.matches(':').count() == 1 {
        return Err(format!(
            "`{}` carries a port; name it with the `port` slot instead",
            sl("host", &format!("{h:?}"))
        ));
    }
    if h.contains(':') {
        return if h.parse::<std::net::Ipv6Addr>().is_ok() && h == h.to_ascii_lowercase() {
            Ok(format!("[{h}]"))
        } else {
            Err(format!(
                "`{}` is not a lowercase IPv6 address",
                sl("host", &format!("{h:?}"))
            ))
        };
    }
    if !h.is_ascii() {
        return Err(format!(
            "`{}` is not ASCII; write an internationalised name as its `xn--` form",
            sl("host", &format!("{h:?}"))
        ));
    }
    Ok(h.to_owned())
}

/// A grant argument as the language spells it in output: a host pattern as named slots
/// (`host="api.example.com", port=8080`), anything else as the quoted string. Every message that
/// prints a grant argument goes through here so one spelling is shown.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
#[must_use]
pub fn render_arg(kind: ArgKind, arg: &str) -> String {
    if kind == ArgKind::Table {
        return render_table(arg);
    }
    if kind != ArgKind::Host {
        return format!("{arg:?}");
    }
    if arg == ANY_HOST {
        return crate::lex::slot_text("host", "\"*\"");
    }
    let (rest, any_port) = match arg.strip_suffix(":*") {
        Some(r) => (r, true),
        None => (arg, false),
    };
    let Some((host, port)) = split_port(rest) else {
        return format!("{arg:?}");
    };
    let host = crate::lex::slot_text("host", &format!("{host:?}"));
    if any_port {
        format!("{host}, {}", crate::lex::slot_text("port", "\"*\""))
    } else {
        match port {
            Some(p) if p != 443 => {
                format!("{host}, {}", crate::lex::slot_text("port", &p.to_string()))
            }
            _ => host,
        }
    }
}

// ---------------------------------------------------------------------------------- tables

/// The slot names a `db` grant takes: the table pattern and the SQL engine
/// (`may db.query(table="users", engine="postgres")`).
pub const TABLE_SLOTS: [&str; 2] = ["table", "engine"];

/// The engines a `db` grant may name; `*` is every engine.
pub const TABLE_ENGINES: [&str; 4] = ["postgres", "mysql", "sqlite", "*"];

/// The engine an observed `db` use carries when its driver does not fix one: only a grant for
/// every engine decides it.
pub const UNKNOWN_ENGINE: &str = "?";

/// A table argument as `(engine, table)`: `users` is `("*", "users")`, `postgres:public.users` is
/// `("postgres", "public.users")`. An observed use naming no table has an empty table.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn split_table(arg: &str) -> (&str, &str) {
    arg.split_once(':').unwrap_or(("*", arg))
}

/// True when `name` is a table name a grant can state: dot-separated parts of letters, digits,
/// `_` and `$`. A name outside this (a quoted name with spaces or punctuation) is unknown to a
/// table-scoped grant.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
#[must_use]
pub fn is_table_name(name: &str) -> bool {
    !name.is_empty()
        && name.split('.').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
        })
}

// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn validate_table(arg: &str) -> Result<(), String> {
    let (engine, table) = split_table(arg);
    if !TABLE_ENGINES.contains(&engine) {
        return Err(format!(
            "`{}` is not an engine; the engines are `postgres`, `mysql`, `sqlite` and `\"*\"`",
            sl("engine", &format!("{engine:?}"))
        ));
    }
    if table == "*" || is_table_name(&table.replace('*', "x")) {
        Ok(())
    } else {
        Err(
            "a table pattern is `table` or `schema.table`: letters, digits, `_`, `$` and the wildcard `*` in each part"
                .into(),
        )
    }
}

/// `observed` (always `engine:table`, the engine [`UNKNOWN_ENGINE`] when the driver does not fix
/// it) against the grant `grant`. The engine must match unless the grant takes every engine; the
/// table matches part by part (`public.*` matches `public.users`, never `users`), and a lone `*`
/// matches every table and a statement naming none.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn judge_table(grant: &str, observed: &str) -> Judgement {
    let ((ge, gt), (oe, ot)) = (split_table(grant), split_table(observed));
    let engine = match (ge, oe) {
        ("*", _) => Judgement::Match,
        (_, UNKNOWN_ENGINE | "*") => Judgement::Unknown,
        (g, o) if g == o => Judgement::Match,
        _ => Judgement::NoMatch,
    };
    if engine == Judgement::NoMatch || !table_matches(gt, ot) {
        return Judgement::NoMatch;
    }
    engine
}

// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn table_matches(grant: &str, observed: &str) -> bool {
    if grant == "*" {
        return true;
    }
    if !is_table_name(observed) {
        return false;
    }
    let (g, o): (Vec<&str>, Vec<&str>) =
        (grant.split('.').collect(), observed.split('.').collect());
    g.len() == o.len()
        && g.iter()
            .zip(&o)
            .all(|(g, o)| gob_walk::wildcard_match(g, o))
}

/// The grant that allows the observed table use: an unknown engine is dropped (every engine) and a
/// statement naming no table needs every table.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn suggest_table(observed: &str) -> String {
    let (engine, table) = split_table(observed);
    let table = if table.is_empty() { "*" } else { table };
    match engine {
        "*" | UNKNOWN_ENGINE => table.to_owned(),
        e => format!("{e}:{table}"),
    }
}

/// Lowers `table="t"` and `engine="e"` slots to `t` or `e:t` patterns. Each slot may repeat (the
/// values are alternatives and the two slots multiply); a missing slot is every table or engine.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn lower_table_slots(slots: &[(String, SlotArg)]) -> Result<Vec<String>, String> {
    let mut tables: Vec<&str> = Vec::new();
    let mut engines: Vec<&str> = Vec::new();
    for (name, v) in slots {
        let SlotArg::Str(value) = v else {
            return Err(format!("`{name}` takes a quoted string"));
        };
        match name.as_str() {
            "table" if value.contains(':') => {
                return Err(format!(
                    "`{}` names a table, not an engine: name the engine with `engine`",
                    sl("table", &format!("{value:?}"))
                ));
            }
            "table" => tables.push(value),
            "engine" => engines.push(value),
            other => {
                return Err(format!(
                    "`{other}` is not a slot of a db grant; the slots are `table` and `engine`"
                ));
            }
        }
    }
    let tables = if tables.is_empty() { vec!["*"] } else { tables };
    let engines = if engines.is_empty() {
        vec!["*"]
    } else {
        engines
    };
    let mut out: Vec<String> = Vec::new();
    for e in &engines {
        for t in &tables {
            let one = if *e == "*" {
                (*t).to_owned()
            } else {
                format!("{e}:{t}")
            };
            if !out.contains(&one) {
                out.push(one);
            }
        }
    }
    Ok(out)
}

/// A table pattern as named slots: `table="users"`, `table="users", engine="postgres"`.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn render_table(arg: &str) -> String {
    let (engine, table) = split_table(arg);
    let any_engine = matches!(engine, "*" | UNKNOWN_ENGINE);
    let mut parts: Vec<String> = Vec::new();
    if table.is_empty() {
        parts.push("no table".to_owned());
    } else if table != "*" || any_engine {
        parts.push(sl("table", &format!("{table:?}")));
    }
    if !any_engine {
        parts.push(sl("engine", &format!("{engine:?}")));
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    // frob:tests crates/grimble-model/src/args.rs::judge_table
    /// A table grant matches part by part, an engine only itself, and an unknown engine only `*`.
    #[test]
    fn table_grants_match_by_part_and_engine() {
        let j = |g: &str, o: &str| judge(ArgKind::Table, g, o);
        assert_eq!(j("users", "sqlite:users"), Judgement::Match);
        assert_eq!(j("users", "sqlite:orders"), Judgement::NoMatch);
        assert_eq!(j("users", "postgres:public.users"), Judgement::NoMatch);
        assert_eq!(j("public.*", "postgres:public.users"), Judgement::Match);
        assert_eq!(j("public.*", "postgres:users"), Judgement::NoMatch);
        assert_eq!(j("user_*", "mysql:user_roles"), Judgement::Match);
        assert_eq!(j("*", "mysql:a.b.c"), Judgement::Match);
        assert_eq!(j("*", "mysql:"), Judgement::Match);
        assert_eq!(j("users", "mysql:"), Judgement::NoMatch);
        assert_eq!(j("postgres:users", "postgres:users"), Judgement::Match);
        assert_eq!(j("postgres:users", "sqlite:users"), Judgement::NoMatch);
        assert_eq!(j("postgres:users", "?:users"), Judgement::Unknown);
        assert_eq!(j("postgres:users", "?:orders"), Judgement::NoMatch);
        assert_eq!(j("users", "?:users"), Judgement::Match);
        assert_eq!(j("users", "?:Users"), Judgement::NoMatch);
        assert_eq!(j("users", "?:we ird"), Judgement::NoMatch);
    }

    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    // frob:tests crates/grimble-model/src/args.rs::lower_table_slots
    /// `table` and `engine` lower to patterns that validate, render back as slots and are suggested.
    #[test]
    fn table_slots_lower_validate_render_and_suggest() {
        let s = |t: &str| SlotArg::Str(t.to_owned());
        let lower = |v: Vec<(&str, SlotArg)>| {
            lower_slots(
                &v.into_iter()
                    .map(|(n, a)| (n.to_owned(), a))
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(lower(vec![("table", s("users"))]).unwrap(), ["users"]);
        assert_eq!(
            lower(vec![("table", s("users")), ("engine", s("postgres"))]).unwrap(),
            ["postgres:users"]
        );
        assert_eq!(lower(vec![("engine", s("sqlite"))]).unwrap(), ["sqlite:*"]);
        assert_eq!(
            lower(vec![("table", s("a")), ("table", s("b"))]).unwrap(),
            ["a", "b"]
        );
        for bad in [
            vec![("table", s("a:b"))],
            vec![("table", s("a")), ("host", s("x.com"))],
            vec![("table", SlotArg::Port(80))],
        ] {
            assert!(lower(bad.clone()).is_err(), "{bad:?}");
        }
        for ok in [
            "users",
            "public.users",
            "public.*",
            "*",
            "postgres:users",
            "sqlite:*",
        ] {
            assert!(validate(ArgKind::Table, ok).is_ok(), "{ok}");
        }
        for bad in ["oracle:users", "a..b", "", "us ers", "users;", ".users"] {
            assert!(validate(ArgKind::Table, bad).is_err(), "{bad}");
        }
        assert_eq!(render_arg(ArgKind::Table, "users"), "table=\"users\"");
        assert_eq!(
            render_arg(ArgKind::Table, "postgres:users"),
            "table=\"users\", engine=\"postgres\""
        );
        assert_eq!(render_arg(ArgKind::Table, "sqlite:*"), "engine=\"sqlite\"");
        assert_eq!(
            suggest_arg(ArgKind::Table, "?:users").as_deref(),
            Some("users")
        );
        assert_eq!(
            suggest_arg(ArgKind::Table, "sqlite:").as_deref(),
            Some("sqlite:*")
        );
        assert_eq!(ArgKind::Table.slot_names(), ["table", "engine"]);
    }

    // frob:tests crates/grimble-model/src/args.rs::judge
    /// Many stars against a long near-miss name settle by one pass, not by exponential backtracking.
    #[test]
    fn a_pattern_of_many_stars_is_decided_without_backtracking_blowup() {
        let j = |g: &str, o: &str| judge(ArgKind::Path, g, o);
        let grant = format!("{}b", "*a".repeat(40));
        assert_eq!(j(&grant, &"a".repeat(80)), Judgement::NoMatch);
        assert_eq!(j(&grant, &format!("{}b", "a".repeat(80))), Judgement::Match);
        let segs = format!("{}x", "**/a/".repeat(40));
        let deep = vec!["a"; 80].join("/");
        assert_eq!(j(&segs, &deep), Judgement::NoMatch);
        assert_eq!(j(&segs, &format!("{deep}/x")), Judgement::Match);
    }

    // frob:tests crates/grimble-model/src/args.rs::judge
    /// `*` and `?` keep their meaning inside one segment after the rewrite.
    #[test]
    fn segment_wildcards_keep_their_meaning() {
        let j = |g, o| judge(ArgKind::Path, g, o);
        assert_eq!(j("d/a?c*.rs", "d/abc.rs"), Judgement::Match);
        assert_eq!(j("d/a?c*.rs", "d/ac.rs"), Judgement::NoMatch);
        assert_eq!(j("d/*x*", "d/x"), Judgement::Match);
        assert_eq!(j("d/**/f", "d/f"), Judgement::Match);
        assert_eq!(j("d/**/f", "d/a/b/f"), Judgement::Match);
        assert_eq!(j("d/**/f", "d/a/b/g"), Judgement::NoMatch);
    }

    // frob:tests crates/grimble-model/src/args.rs::judge
    #[test]
    fn path_glob_matches_inside_and_rejects_outside() {
        let j = |g, o| judge(ArgKind::Path, g, o);
        assert_eq!(j("config/**", "config/app.toml"), Judgement::Match);
        assert_eq!(j("config/**", "./config/a/b"), Judgement::Match);
        let abs = ["", "home/u/.ssh/id_rsa"].join("/");
        assert_eq!(j("config/**", &abs), Judgement::NoMatch);
        assert_eq!(j("config/**", "config/../secret"), Judgement::NoMatch);
        assert_eq!(j("config/*.toml", "config/a/b.toml"), Judgement::NoMatch);
        assert_eq!(j("/etc/hosts", "/etc/./hosts"), Judgement::Match);
        assert_eq!(j("config/**", "../config/x"), Judgement::NoMatch);
        assert_eq!(j("**", "../x"), Judgement::NoMatch);
        assert_eq!(j("config/**", "config/*"), Judgement::Unknown);
    }

    // frob:ticket 01M8NH6S464BB5HKFBRFKEJJS6
    // frob:tests crates/grimble-model/src/args.rs::resolve_real
    /// A drive prefix survives resolution: `C:` and `D:` paths never collapse to one rooted path.
    #[cfg(windows)]
    #[test]
    fn a_drive_prefix_is_kept() {
        let drive = |letter: &str| format!("{letter}:{}", std::path::MAIN_SEPARATOR);
        let missing = Path::new(&drive("C")).join("zz_no_such_dir").join("x");
        let got = resolve_real(Path::new(&drive("D")), &missing).unwrap();
        assert_eq!(
            got.components().next(),
            Path::new(&drive("C")).components().next(),
            "{got:?}"
        );
    }

    /// A fresh scratch directory (resolved) holding `root/` and `outside/`.
    #[cfg(unix)]
    fn scratch(tag: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let base = std::env::temp_dir().join(format!("args-resolve-{}-{tag}", std::process::id()));
        std::fs::remove_dir_all(&base).ok();
        std::fs::create_dir_all(base.join("root/config")).unwrap();
        std::fs::create_dir_all(base.join("outside")).unwrap();
        std::fs::write(base.join("outside/secret"), "x").unwrap();
        let base = resolve_real(Path::new("/"), &base).unwrap();
        (base.join("root"), base.join("outside"))
    }

    // frob:tests crates/grimble-model/src/args.rs::judge_resolved
    #[cfg(unix)]
    #[test]
    fn symlink_out_of_the_grant_is_no_match() {
        use std::os::unix::fs::symlink;
        let (root, outside) = scratch("escape");
        symlink(&outside, root.join("config/out")).unwrap();
        let j = |g, o| judge_resolved(ArgKind::Path, g, o, &root).unwrap();
        // lexically inside, really outside
        assert_eq!(
            judge(ArgKind::Path, "config/**", "config/out/secret"),
            Judgement::Match
        );
        assert_eq!(j("config/**", "config/out/secret"), Judgement::NoMatch);
        // `..` after a link applies to the link target, not the link's directory
        assert_eq!(j("config/**", "config/out/../x"), Judgement::NoMatch);
        assert_eq!(j("config/**", "config/app.toml"), Judgement::Match);
        // an absolute observed path is resolved too
        let abs = root.join("config/out/secret");
        assert_eq!(j("config/**", text_of(&abs).unwrap()), Judgement::NoMatch);
    }

    /// `judge_resolved` for a path grant against `root`.
    #[cfg(unix)]
    fn resolved(root: &Path, g: &str, o: &str) -> Result<Judgement, ResolveError> {
        judge_resolved(ArgKind::Path, g, o, root)
    }

    // frob:tests crates/grimble-model/src/args.rs::judge_resolved
    #[cfg(unix)]
    #[test]
    fn symlink_inside_the_grant_matches_by_real_location() {
        use std::os::unix::fs::symlink;
        let (root, outside) = scratch("inside");
        std::fs::create_dir_all(root.join("data")).unwrap();
        symlink(root.join("config"), root.join("data/alias")).unwrap();
        assert_eq!(
            resolved(&root, "config/**", "data/alias/app.toml").unwrap(),
            Judgement::Match
        );
        assert_eq!(
            resolved(&root, "data/**", "data/alias/app.toml").unwrap(),
            Judgement::NoMatch
        );
        // an absolute grant naming the outside dir through a link in its prefix
        symlink(&outside, root.join("data/o")).unwrap();
        let g = format!("{}/**", text_of(&root.join("data/o")).unwrap());
        let o = outside.join("secret");
        let jr = judge_resolved(ArgKind::Path, &g, text_of(&o).unwrap(), &root).unwrap();
        assert_eq!(jr, Judgement::Match);
    }

    // frob:tests crates/grimble-model/src/args.rs::judge_resolved
    #[cfg(unix)]
    #[test]
    fn dangling_missing_and_loop_paths_fail_closed() {
        use std::os::unix::fs::symlink;
        let (root, outside) = scratch("edge");
        // a dangling link whose target would be outside: follow it, no match
        symlink(outside.join("nope"), root.join("config/dangle")).unwrap();
        assert_eq!(
            resolved(&root, "config/**", "config/dangle").unwrap(),
            Judgement::NoMatch
        );
        // a dangling link to a missing path inside the grant still matches
        symlink(root.join("config/later"), root.join("config/ok")).unwrap();
        assert_eq!(
            resolved(&root, "config/**", "config/ok").unwrap(),
            Judgement::Match
        );
        // a nonexistent target keeps lexical semantics
        assert_eq!(
            resolved(&root, "config/**", "config/new/file").unwrap(),
            Judgement::Match
        );
        assert_eq!(
            resolved(&root, "config/**", "config/new/../../x").unwrap(),
            Judgement::NoMatch
        );
        // a loop is an error, not a verdict
        symlink(root.join("config/b"), root.join("config/a")).unwrap();
        symlink(root.join("config/a"), root.join("config/b")).unwrap();
        assert!(matches!(
            resolved(&root, "config/**", "config/a/x"),
            Err(ResolveError::Loop(_))
        ));
        // glob characters stay Unknown and other kinds delegate
        assert_eq!(
            resolved(&root, "config/**", "config/*").unwrap(),
            Judgement::Unknown
        );
        let h = judge_resolved(ArgKind::Host, "a.com", "https://a.com", &root).unwrap();
        assert_eq!(h, Judgement::Match);
    }

    // frob:ticket 01M9NKG5TNHV5VEX858FDKYKRP
    // frob:tests crates/grimble-model/src/args.rs::judge_open_host
    #[test]
    fn an_open_host_tail_is_denied_only_when_no_granted_host_extends_it() {
        let j = |g: &str, o: &str| judge(ArgKind::Host, g, &format!("{o}{OPEN_HOST_END}"));
        // a literal start no granted host extends: the call leaves the grant whatever follows
        assert_eq!(
            j("api.example.com", "https://evil.example"),
            Judgement::NoMatch
        );
        assert_eq!(j("api.example.com", "//evil"), Judgement::NoMatch);
        assert_eq!(j("api.example.com", "EVIL.example"), Judgement::NoMatch);
        // the host is complete up to the port, which is open
        assert_eq!(
            j("api.example.com", "https://evil.example:"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("api.example.com", "https://api.example.com:"),
            Judgement::Unknown
        );
        // a granted host could still be what the open tail spells
        assert_eq!(j("api.example.com", "https://"), Judgement::Unknown);
        assert_eq!(j("api.example.com", "https://api."), Judgement::Unknown);
        assert_eq!(
            j("api.example.com", "https://api.example.com"),
            Judgement::Unknown
        );
        // a wildcard host can be extended from any start; userinfo hides the host
        assert_eq!(j("*.example.com", "https://anything"), Judgement::Unknown);
        assert_eq!(
            j("api.example.com", "https://api.example.com@evil"),
            Judgement::Unknown
        );
        // the open host covers everything
        assert_eq!(j("*", "https://evil.example"), Judgement::Match);
    }

    // frob:tests crates/grimble-model/src/args.rs::judge
    #[test]
    fn host_judgement_reads_the_real_host() {
        let j = |g, o| judge(ArgKind::Host, g, o);
        assert_eq!(
            j("api.example.com", "https://api.example.com/v1"),
            Judgement::Match
        );
        assert_eq!(
            j("api.example.com", "https://api.example.com@evil.com/"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("api.example.com", "https://API.Example.com./"),
            Judgement::Match
        );
        assert_eq!(
            j("*.example.com", "https://a.example.com"),
            Judgement::Match
        );
        assert_eq!(
            j("*.example.com", "https://example.com"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("*.example.com", "https://evilexample.com"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("example.com:443", "https://example.com"),
            Judgement::Match
        );
        assert_eq!(j("example.com:443", "example.com:8080"), Judgement::NoMatch);
        assert_eq!(j("example.com:443", "example.com"), Judgement::Unknown);
        // no port in the grant means 443 only, never every port
        assert_eq!(j("example.com", "example.com:22"), Judgement::NoMatch);
        assert_eq!(j("example.com", "https://example.com"), Judgement::Match);
        assert_eq!(j("example.com", "example.com"), Judgement::Unknown);
        assert_eq!(j("*", "example.com:22"), Judgement::Match);
        assert_eq!(j("[::1]:80", "[::1]:80"), Judgement::Match);
        assert_eq!(j("example.com", "ex\\@mple.com"), Judgement::Unknown);
        // frob:ticket 01M9P03QYDMMHG35W3KSBFJ39G
        // a protocol-relative URL names its host: a foreign one is a mismatch, the granted one is not
        assert_eq!(j("api.example.com", "//evil.com"), Judgement::NoMatch);
        assert_eq!(j("api.example.com", "//evil.com/x"), Judgement::NoMatch);
        assert_ne!(
            j("api.example.com", "//api.example.com/x"),
            Judgement::NoMatch
        );
    }

    // frob:tests crates/grimble-model/src/args.rs::validate
    #[test]
    fn malformed_grant_arguments_are_rejected() {
        assert!(validate(ArgKind::Path, "config/**").is_ok());
        assert!(validate(ArgKind::Path, "a/../b").is_err());
        assert!(validate(ArgKind::Path, "a/[x]").is_err());
        assert!(validate(ArgKind::Path, "").is_err());
        assert!(validate(ArgKind::Host, "api.example.com:443").is_ok());
        assert!(validate(ArgKind::Host, "*.example.com").is_ok());
        assert!(validate(ArgKind::Host, "*.com").is_err());
        assert!(validate(ArgKind::Host, "*.github.io").is_err());
        assert!(validate(ArgKind::Host, "*").is_ok());
        assert!(validate(ArgKind::Host, "*:80").is_err());
        assert!(validate(ArgKind::Host, "https://example.com").is_err());
        assert!(validate(ArgKind::Host, "example.com:99999").is_err());
        assert!(validate(ArgKind::Host, "Example.com").is_err());
        assert!(validate(ArgKind::Host, "a*.example.com").is_err());
        assert!(validate(ArgKind::EnvName, "HOME").is_ok());
        assert!(validate(ArgKind::EnvName, "A=B").is_err());
        assert!(validate(ArgKind::Binary, "git").is_ok());
        assert!(validate(ArgKind::Binary, "git status").is_err());
    }

    // frob:tests crates/grimble-model/src/args.rs::arg_kind
    #[test]
    fn atoms_map_to_kinds() {
        assert_eq!(ArgKind::from_pack_args("none"), Ok(None));
        assert_eq!(ArgKind::from_pack_args("host"), Ok(Some(ArgKind::Host)));
        assert!(ArgKind::from_pack_args("regex").is_err());
        assert!(validate(ArgKind::Name, "a b").is_err());
        assert!(validate(ArgKind::Text, "a b").is_ok());
        assert_eq!(judge(ArgKind::Name, "x", "x"), Judgement::Match);
        assert_eq!(judge(ArgKind::Text, "x", "y"), Judgement::NoMatch);
        assert_eq!(arg_kind("fs.read"), Some(ArgKind::Path));
        assert_eq!(arg_kind("net.connect"), Some(ArgKind::Host));
        assert_eq!(arg_kind("process.env"), Some(ArgKind::EnvName));
        assert_eq!(arg_kind("exec"), Some(ArgKind::Binary));
        assert_eq!(arg_kind("env.read"), Some(ArgKind::EnvName));
        assert_eq!(arg_kind("process"), Some(ArgKind::Binary));
        assert_eq!(arg_kind("clock"), None);
        assert_eq!(arg_kind("pack.custom"), None);
    }

    // frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
    // frob:tests crates/grimble-model/src/args.rs::judge
    /// An exact host matches only itself; `*.` matches subdomains and never the apex.
    #[test]
    fn exact_subdomain_and_apex_are_three_different_grants() {
        let j = |g: &str, o: &str| judge(ArgKind::Host, g, o);
        assert_eq!(j("example.com", "https://example.com/x"), Judgement::Match);
        assert_eq!(
            j("example.com", "https://a.example.com/x"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("*.example.com", "https://a.example.com/x"),
            Judgement::Match
        );
        assert_eq!(
            j("*.example.com", "https://a.b.example.com/x"),
            Judgement::Match
        );
        assert_eq!(
            j("*.example.com", "https://example.com/x"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("*.example.com", "https://notexample.com/x"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("*.example.com", "https://evil.com/x.example.com"),
            Judgement::NoMatch
        );
    }

    // frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
    // frob:tests crates/grimble-model/src/args.rs::judge
    /// A port is exact unless the grant says `:*`, and `:*` never widens the host.
    #[test]
    fn port_exact_versus_any_port() {
        let j = |g: &str, o: &str| judge(ArgKind::Host, g, o);
        assert_eq!(j("example.com:8080", "example.com:8080"), Judgement::Match);
        assert_eq!(
            j("example.com:8080", "example.com:9090"),
            Judgement::NoMatch
        );
        assert_eq!(j("example.com", "example.com:8080"), Judgement::NoMatch);
        assert_eq!(j("example.com:*", "example.com:8080"), Judgement::Match);
        assert_eq!(j("example.com:*", "example.com:0"), Judgement::Match);
        assert_eq!(j("127.0.0.1:*", "127.0.0.1:0"), Judgement::Match);
        assert_eq!(j("127.0.0.1:*", "10.0.0.1:80"), Judgement::NoMatch);
        assert_eq!(j("[::1]:*", "[::1]:9000"), Judgement::Match);
        assert_eq!(j("example.com:*", "evil.com:80"), Judgement::NoMatch);
        assert_eq!(j("example.com:*", "a.example.com:80"), Judgement::NoMatch);
        assert_eq!(j("*.example.com:*", "a.example.com:80"), Judgement::Match);
        assert_eq!(j("*.example.com:*", "example.com:80"), Judgement::NoMatch);
    }

    // frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
    // frob:tests crates/grimble-model/src/args.rs::judge
    /// Case and one trailing dot normalise; userinfo, at-signs and lookalikes never match.
    #[test]
    fn host_confusion_never_matches_a_narrowed_grant() {
        let j = |g: &str, o: &str| judge(ArgKind::Host, g, o);
        assert_eq!(j("example.com", "https://EXAMPLE.Com/x"), Judgement::Match);
        assert_eq!(j("example.com", "https://example.com./x"), Judgement::Match);
        assert_eq!(
            j("example.com", "https://example.com../x"),
            Judgement::Unknown
        );
        assert_eq!(
            j("example.com", "https://example.com@evil.com/x"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("example.com", "https://user:pw@example.com@evil.com/"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("example.com", "https://evil.com#@example.com/"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("example.com", "https://evil.com\\@example.com/"),
            Judgement::Unknown
        );
        assert_eq!(
            j("example.com", "https://example.com.evil.com/"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("example.com", "https://exampl\u{435}.com/"),
            Judgement::Unknown
        );
        assert_eq!(
            j("*.example.com", "https://a.\u{435}xample.com/"),
            Judgement::Unknown
        );
        assert_eq!(
            j("example.com", "https://example.com%2eevil.com/"),
            Judgement::Unknown
        );
        assert_eq!(
            j("127.0.0.1", "https://127.0.0.1.evil.com/"),
            Judgement::NoMatch
        );
        assert_eq!(
            j("example.com", "https://a..example.com/"),
            Judgement::Unknown
        );
    }

    // frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
    // frob:tests crates/grimble-model/src/args.rs::validate
    /// `*:*` stays refused, the wildcard port needs a host, and a trailing dot is not a grant.
    #[test]
    fn wildcard_port_and_host_hygiene_in_a_grant() {
        let v = |g: &str| validate(ArgKind::Host, g);
        assert!(v("127.0.0.1:*").is_ok());
        assert!(v("*.example.com:*").is_ok());
        assert!(v("*").is_ok());
        assert!(v("*:*").is_err());
        assert!(v("*:443").is_err());
        assert!(v("example.com:8080:*").is_err());
        assert!(v("example.com.").is_err());
        assert!(v("a..example.com").is_err());
        assert!(v("example.com@evil.com").is_err());
        assert!(v("exampl\u{435}.com").is_err());
        assert!(v("*.com:*").is_err());
        assert!(v("Example.com").is_err());
    }

    // frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
    // frob:tests crates/grimble-model/src/args.rs::lower_slots
    /// Named slots lower to the patterns the judge reads, and ambiguous or loose ones are refused.
    #[test]
    fn named_slots_lower_to_canonical_patterns() {
        use SlotArg::{Port, Str};
        let any = || Str("*".to_owned());
        let s = |t: &str| Str(t.to_owned());
        let lower = |v: Vec<(&str, SlotArg)>| {
            lower_slots(
                &v.into_iter()
                    .map(|(n, a)| (n.to_owned(), a))
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            lower(vec![("host", s("example.com"))]).unwrap(),
            ["example.com"]
        );
        assert_eq!(
            lower(vec![("host", s("example.com")), ("port", Port(8080))]).unwrap(),
            ["example.com:8080"]
        );
        assert_eq!(
            lower(vec![("host", s("127.0.0.1")), ("port", any())]).unwrap(),
            ["127.0.0.1:*"]
        );
        assert_eq!(
            lower(vec![
                ("host", s("example.com")),
                ("host", s("*.example.com"))
            ])
            .unwrap(),
            ["example.com", "*.example.com"]
        );
        assert_eq!(
            lower(vec![("host", s("::1")), ("port", any())]).unwrap(),
            ["[::1]:*"]
        );
        assert_eq!(lower(vec![("host", any())]).unwrap(), ["*"]);
        for bad in [
            vec![("host", any()), ("port", Port(80))],
            vec![("host", any()), ("host", s("a.com"))],
            vec![("port", Port(80))],
            vec![("host", s("example.com:80"))],
            vec![("host", s("example.com@evil.com"))],
            vec![("host", s("https://example.com"))],
            vec![("host", s("exampl\u{435}.com"))],
            vec![("host", s("a.com")), ("port", s("80"))],
            vec![("host", s("a.com")), ("port", any()), ("port", Port(80))],
            vec![("bin", s("git"))],
        ] {
            assert!(lower(bad.clone()).is_err(), "{bad:?}");
        }
    }

    // frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
    // frob:tests crates/grimble-model/src/args.rs::render_arg
    #[test]
    fn a_host_pattern_renders_as_named_slots() {
        assert_eq!(
            render_arg(ArgKind::Host, "example.com"),
            "host=\"example.com\""
        );
        assert_eq!(
            render_arg(ArgKind::Host, "example.com:8080"),
            "host=\"example.com\", port=8080"
        );
        assert_eq!(
            render_arg(ArgKind::Host, "127.0.0.1:*"),
            "host=\"127.0.0.1\", port=\"*\""
        );
        assert_eq!(render_arg(ArgKind::Host, "*"), "host=\"*\"");
        assert_eq!(render_arg(ArgKind::Path, "a/**"), "\"a/**\"");
    }
}
