//! Reading and validating `changelog.d/<ulid>.<type>.md` fragments.

use gob_path::Shown;
use std::fs;
use std::path::Path;

use crate::config::ProductTags;
use crate::error::FragmentError;
use crate::pathtext::name_text;

/// Products a fragment may name, in rendering order; unprefixed fragments belong to the first.
pub const PRODUCTS: [&str; 4] = ["frob", "gob", "grimble", "crunk"];

pub use frob_lease::FragmentKind as Kind;

/// Whether a ticket of type `ticket_type` must be given an explicit changelog sentence.
///
/// bug, security and incident titles describe the problem, not the change, so defaulting the
/// sentence from the title would read as a new defect; every other type keeps the title default.
#[must_use]
// frob:ticket 01M41JTGCWXZWWSPXYM9QNMT4D
pub fn sentence_required(ticket_type: &str) -> bool {
    matches!(ticket_type, "bug" | "security" | "incident")
}

/// A validated fragment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fragment {
    /// File name inside changelog.d.
    pub file: String,
    /// The ticket ULID (upper case).
    pub ulid: String,
    /// The ticket handle the resolver returned, with `~`.
    pub handle: String,
    /// Fragment type.
    pub kind: Kind,
    /// Product the entry belongs to: a configured product or one of [`PRODUCTS`].
    pub product: String,
    /// The entry text as one line.
    pub text: String,
}

/// The most a fragment file is read: a fragment is one or two sentences.
const MAX_FRAGMENT_BYTES: u64 = 64 * 1024;

/// Maps a ticket ULID to its display handle; `None` when the ledger has no such ticket.
pub trait TicketResolver {
    /// The `~HANDLE` of the ticket, or `None` when it does not exist.
    fn handle(&self, ulid: &str) -> Option<String>;
}

impl<F: Fn(&str) -> Option<String>> TicketResolver for F {
    fn handle(&self, ulid: &str) -> Option<String> {
        self(ulid)
    }
}

// frob:ticket 01M9BV3411DHTHVDDC2X7M780D
/// The product names a fragment prefix may carry in one repository.
#[derive(Debug, Clone, Default)]
pub(crate) struct Prefixes {
    /// The repository's `[release] products`; empty when its config cannot be read.
    configured: Vec<String>,
}

// frob:ticket 01M9BV3411DHTHVDDC2X7M780D
impl Prefixes {
    /// The prefixes of the repository at `root`: its configured products, or none when the config is unusable.
    pub(crate) fn load(root: &Path) -> Self {
        let configured = ProductTags::load(root)
            .map(|t| t.products().to_vec())
            .unwrap_or_default();
        Self { configured }
    }

    /// The prefixes of the repository whose `changelog.d` is `dir`.
    fn of_dir(dir: &Path) -> Self {
        Self::load(dir.parent().unwrap_or(dir))
    }

    /// Every accepted prefix: the configured products, then the built-in [`PRODUCTS`] not among them.
    fn accepted(&self) -> impl Iterator<Item = &str> {
        let extra = PRODUCTS
            .iter()
            .copied()
            .filter(|p| !self.configured.iter().any(|c| c == p));
        self.configured.iter().map(String::as_str).chain(extra)
    }

    /// The product an unprefixed fragment belongs to: the first configured one, else the first built-in.
    fn default_product(&self) -> &str {
        self.accepted().next().unwrap_or(PRODUCTS[0])
    }

    /// The products named in the error message: this repository's own, else the built-in list.
    fn listed(&self) -> Vec<String> {
        if self.configured.is_empty() {
            PRODUCTS.iter().map(|p| (*p).to_owned()).collect()
        } else {
            self.configured.clone()
        }
    }
}

/// Split a body into its product and one-line text.
///
/// A leading `word:` naming a product is the prefix. A word within edit distance 2 of a
/// product (but not equal) is a probable typo and is refused with a did-you-mean; any other
/// word and colon (for example `Note:`) is ordinary text and files under the first product.
// frob:ticket 01M9BV3411DHTHVDDC2X7M780D
fn split_product(
    file: &str,
    body: &str,
    prefixes: &Prefixes,
) -> Result<(String, String), FragmentError> {
    let first = body.trim_start();
    if let Some((head, rest)) = first.split_once(':')
        && !head.is_empty()
        && head.bytes().all(|b| b.is_ascii_alphabetic())
    {
        let word = head.to_ascii_lowercase();
        if let Some(p) = prefixes.accepted().find(|p| p.eq_ignore_ascii_case(&word)) {
            return Ok((p.to_owned(), join_lines(rest)));
        }
        if let Some(p) = prefixes
            .accepted()
            .find(|p| edit_distance(&p.to_ascii_lowercase(), &word) <= 2)
        {
            return Err(FragmentError::UnknownProduct {
                file: file.to_owned(),
                got: head.to_owned(),
                suggestion: p.to_owned(),
                products: prefixes.listed(),
            });
        }
    }
    Ok((prefixes.default_product().to_owned(), join_lines(first)))
}

/// Levenshtein distance between two ASCII words.
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            cur.push(
                (prev[j] + usize::from(ca != cb))
                    .min(prev[j + 1] + 1)
                    .min(cur[j] + 1),
            );
        }
        prev = cur;
    }
    prev[b.len()]
}

fn join_lines(s: &str) -> String {
    s.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parse a fragment file name `<ULID>.<type>.md` into its upper-case ULID and type.
///
/// # Errors
///
/// [`FragmentError::BadName`] for a wrong shape or non-ULID stem,
/// [`FragmentError::UnknownType`] for a type outside [`Kind::ALL`].
// frob:ticket 01M9637BCQ9YAV5F0KBHE0BVJK
pub fn parse_name(file: &str) -> Result<(String, Kind), FragmentError> {
    let bad = |why: &str| FragmentError::BadName {
        file: file.to_owned(),
        why: why.to_owned(),
    };
    let parts: Vec<&str> = file.split('.').collect();
    if parts.len() != 3 || parts[2] != "md" {
        return Err(bad(
            "expected exactly three dot-separated parts ending in .md",
        ));
    }
    let ulid = parts[0].to_ascii_uppercase();
    if frob_ledger::id::parse_ulid(&ulid).is_none() {
        return Err(bad("the first part is not a ULID"));
    }
    let Some(kind) = Kind::parse(parts[1]) else {
        return Err(FragmentError::UnknownType {
            file: file.to_owned(),
            got: parts[1].to_owned(),
        });
    };
    Ok((ulid, kind))
}

// frob:ticket 01M9735H9DPGBMP6PNA50GNXD7
/// True when a line is a git conflict marker: seven `<`, `=` or `>` at the start of the line.
fn has_conflict_markers(body: &str) -> bool {
    body.lines().any(|l| {
        ["<<<<<<<", "=======", ">>>>>>>"]
            .iter()
            .any(|m| l.starts_with(m))
    })
}

/// Validate one fragment's name and body.
// frob:ticket 01M9BV3411DHTHVDDC2X7M780D
pub(crate) fn parse_one(
    file: &str,
    body: &str,
    resolver: &dyn TicketResolver,
    prefixes: &Prefixes,
) -> Result<Fragment, FragmentError> {
    let (ulid, kind) = parse_name(file)?;
    let Some(handle) = resolver.handle(&ulid) else {
        return Err(FragmentError::UnknownTicket {
            file: file.to_owned(),
            ulid,
        });
    };
    if let Some(at) = body.bytes().position(|b| !b.is_ascii()) {
        return Err(FragmentError::NonAscii {
            file: file.to_owned(),
            at,
        });
    }
    if has_conflict_markers(body) {
        return Err(FragmentError::ConflictMarkers {
            file: file.to_owned(),
        });
    }
    let (product, text) = split_product(file, body, prefixes)?;
    if text.is_empty() {
        return Err(FragmentError::Empty {
            file: file.to_owned(),
        });
    }
    if text.starts_with('#') || text.contains("<!--") {
        return Err(FragmentError::Markup {
            file: file.to_owned(),
        });
    }
    Ok(Fragment {
        file: file.to_owned(),
        ulid,
        handle,
        kind,
        product,
        text,
    })
}

/// Read and validate one file of `dir` by name.
// frob:ticket 01M9BV3411DHTHVDDC2X7M780D
fn read_one(
    dir: &Path,
    name: &str,
    resolver: &dyn TicketResolver,
    prefixes: &Prefixes,
) -> Result<Fragment, FragmentError> {
    let unreadable = |reason: String| FragmentError::Unreadable {
        file: name.to_owned(),
        reason,
    };
    let path = dir.join(name);
    if fs::symlink_metadata(&path).is_ok_and(|m| m.is_symlink()) {
        return Err(unreadable(
            "a symbolic link is not followed out of changelog.d".to_owned(),
        ));
    }
    match gob_fs::read_regular_capped(&path, MAX_FRAGMENT_BYTES) {
        Ok(Some(body)) => parse_one(name, &body, resolver, prefixes),
        Ok(None) => Err(unreadable("the file vanished while reading".to_owned())),
        Err(e) => Err(unreadable(e.to_string())),
    }
}

/// Names of the fragment files of ticket `ulid` in `dir` (`<ulid>.*.md`, any case), sorted.
///
/// The match is by prefix only, so a file with a bad type or body is still listed: it is the
/// ticket's fragment, just an invalid one. A missing directory is an empty list.
#[must_use]
pub fn files_of(dir: &Path, ulid: &str) -> Vec<String> {
    let prefix = format!("{}.", ulid.to_ascii_lowercase());
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .filter_map(Result::ok)
        .map(|e| name_text(&e.file_name()))
        .filter(|n| {
            n.to_ascii_lowercase().starts_with(&prefix)
                && Path::new(n)
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("md"))
        })
        .collect();
    names.sort();
    names
}

/// Validate every fragment of ticket `ulid` in `dir` with the compile's own validator.
///
/// An empty `Ok` means the ticket has no fragment file at all.
///
/// # Errors
/// Every invalid fragment of the ticket, not just the first.
// frob:ticket 01M9BTV9KCE3RB3MKD4CCQEFD7
pub fn validate_ticket(
    dir: &Path,
    ulid: &str,
    resolver: &dyn TicketResolver,
) -> Result<Vec<Fragment>, Vec<FragmentError>> {
    let (mut ok, mut errs) = (Vec::new(), Vec::new());
    let prefixes = Prefixes::of_dir(dir);
    for name in files_of(dir, ulid) {
        match read_one(dir, &name, resolver, &prefixes) {
            Ok(f) => ok.push(f),
            Err(e) => {
                tracing::debug!(error = %e, "invalid fragment");
                errs.push(e);
            }
        }
    }
    if errs.is_empty() { Ok(ok) } else { Err(errs) }
}

/// Read every fragment in `dir`, collecting all problems; the result is sorted by type, then ULID.
///
/// # Errors
/// Every invalid fragment, not just the first.
///
/// A missing directory is an empty set. `.gitkeep` is ignored.
pub fn read_all(
    dir: &Path,
    resolver: &dyn TicketResolver,
) -> Result<Vec<Fragment>, Vec<FragmentError>> {
    let Some(names) = fragment_names(dir) else {
        return Ok(Vec::new());
    };
    let mut ok = read_each(dir, names, resolver)?;
    ok.sort_by(|a, b| (a.kind, &a.ulid).cmp(&(b.kind, &b.ulid)));
    check_single_notice(&ok)?;
    Ok(ok)
}

/// The sorted fragment file names in `dir` (`.gitkeep` ignored); `None` when it is missing.
fn fragment_names(dir: &Path) -> Option<Vec<String>> {
    let Ok(rd) = fs::read_dir(dir) else {
        tracing::debug!(dir = %Shown::of(dir), "no changelog.d directory");
        return None;
    };
    let mut names: Vec<String> = rd
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .map(|e| name_text(&e.file_name()))
        .filter(|n| n != ".gitkeep")
        .collect();
    names.sort();
    Some(names)
}

/// Read every named fragment; every invalid one is reported, not just the first.
// frob:ticket 01M9BTV9KCE3RB3MKD4CCQEFD7
fn read_each(
    dir: &Path,
    names: Vec<String>,
    resolver: &dyn TicketResolver,
) -> Result<Vec<Fragment>, Vec<FragmentError>> {
    let (mut ok, mut errs) = (Vec::new(), Vec::new());
    let prefixes = Prefixes::of_dir(dir);
    for name in names {
        match read_one(dir, &name, resolver, &prefixes) {
            Ok(f) => ok.push(f),
            Err(e) => {
                tracing::debug!(error = %e, "invalid fragment");
                errs.push(e);
            }
        }
    }
    if errs.is_empty() { Ok(ok) } else { Err(errs) }
}

/// At most one lead notice is allowed; every one after the first is an error.
fn check_single_notice(ok: &[Fragment]) -> Result<(), Vec<FragmentError>> {
    let notices: Vec<&str> = ok
        .iter()
        .filter(|f| f.kind == Kind::Notice)
        .map(|f| f.file.as_str())
        .collect();
    if notices.len() > 1 {
        tracing::warn!(count = notices.len(), "more than one lead notice");
        // Every notice after the first is the offender; the first is the one that stays.
        return Err(notices[1..]
            .iter()
            .map(|file| FragmentError::SecondNotice {
                file: (*file).to_owned(),
                first: notices[0].to_owned(),
            })
            .collect());
    }
    Ok(())
}
