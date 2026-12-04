//! Gathering the human review lock's inputs (crunk.md 4.1): which screen states need a review,
//! the digest of every input each depends on, the recorded `[[review]]` entries and the
//! introducing commit's signature. The judgment itself is `crunk_rules::review::judge`.

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crunk_rules::review::{AckSignature, ReviewFacts, Subject, judge};
use crunk_spec::DesignSpec;
use crunk_spec::table::{Provenance, ReviewRequirement, ScreenConfig};
use crunk_tokens::TokenSet;
use gob_exec::{Limits, Outcome, Program, Runner, Spec};
use gob_lock::{LockFile, ReviewEntry, ReviewVerdict};

/// The lock file this product keeps its reviews in.
pub fn lock_path(root: &Path) -> PathBuf {
    root.join(gob_lock::file_name(crate::PRODUCT))
}

/// Where the signature vouching for a recorded review comes from.
pub trait SignatureSource {
    /// The signature of the last commit that changed `entry` (the whole `[[review]]` row for
    /// `subject`), or `Unsigned` when the working copy differs from what is committed.
    fn signature(&self, subject: &str, entry: &ReviewEntry) -> AckSignature;
}

/// [`SignatureSource`] over the history of `crunk.lock`.
#[derive(Debug, Clone)]
pub struct GitSignatures {
    root: PathBuf,
    /// The parsed `crunk.lock` per commit hash (a commit never changes), shared by clones, so one
    /// commit is read once however many subjects ask.
    locks: Arc<Mutex<HashMap<String, Option<Arc<LockFile>>>>>,
}

impl GitSignatures {
    /// Signatures read from the git repository at `root`.
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            locks: Arc::default(),
        }
    }

    /// Run `git args` in the repository; stdout on a clean exit, else why it failed.
    fn git(&self, args: Vec<String>) -> Result<String, String> {
        let spec = Spec {
            program: Program::Git,
            args,
            cwd: Some(self.root.clone()),
            env: Vec::new(),
            timeout: Duration::from_secs(30),
            capture: true,
        };
        match Runner::new(Limits { jobs: 1 }).run(&spec) {
            Ok(out) if out.status == Outcome::Exited(0) => Ok(out.stdout_raw),
            Ok(out) => {
                tracing::warn!(status = ?out.status, "git for ack signature failed");
                Err("the ack is not committed yet, or git could not read the history".to_owned())
            }
            Err(err) => {
                tracing::warn!(%err, "git for ack signature did not run");
                Err(format!("git did not run: {err}"))
            }
        }
    }

    /// The `crunk.lock` committed in `commit` when it parses, read from git once per commit.
    fn lock_at(&self, commit: &str) -> Option<Arc<LockFile>> {
        let cached = self
            .locks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(commit)
            .cloned();
        if let Some(hit) = cached {
            return hit;
        }
        let name = gob_lock::file_name(crate::PRODUCT);
        // A failed git run is not memoized: it may be transient, a parsed commit never changes.
        let text = self
            .git(vec!["show".to_owned(), format!("{commit}:{name}")])
            .ok()?;
        let parsed = LockFile::parse(&text, Path::new(&name)).ok().map(Arc::new);
        self.locks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(commit.to_owned(), parsed.clone());
        parsed
    }

    /// The `subject` row of `crunk.lock` as committed in `commit`, if it parses and has one.
    fn entry_at(&self, commit: &str, subject: &str) -> Option<ReviewEntry> {
        self.lock_at(commit)?.reviews.get(subject).cloned()
    }
}

impl SignatureSource for GitSignatures {
    fn signature(&self, subject: &str, entry: &ReviewEntry) -> AckSignature {
        let name = gob_lock::file_name(crate::PRODUCT);
        let log = match self.git(vec![
            "log".to_owned(),
            "--first-parent".to_owned(),
            "--reverse".to_owned(),
            "--format=%H%x1f%G?%x1f%GF%x1f%GK".to_owned(),
            "--".to_owned(),
            name,
        ]) {
            Ok(log) => log,
            Err(why) => return AckSignature::Unsigned(why),
        };
        // Walk oldest to newest; the last commit that changed the row is the one that vouches
        // for its verdict and reviewer, not the first commit that introduced the digest.
        let mut previous: Option<ReviewEntry> = None;
        let mut vouching: Option<AckSignature> = None;
        for line in log.lines() {
            let (commit, sig) = line.split_once('\u{1f}').unwrap_or((line, "N"));
            let at = self.entry_at(commit, subject);
            if at != previous {
                tracing::debug!(commit, subject, "review row changed in commit");
                vouching = Some(parse_signature(sig));
                previous = at;
            }
        }
        match (vouching, previous) {
            (Some(sig), Some(committed)) if committed == *entry => sig,
            (Some(_), _) => {
                tracing::warn!(subject, "working review row differs from the committed one");
                AckSignature::Unsigned(
                    "the review entry was edited after its last commit".to_owned(),
                )
            }
            (None, _) => AckSignature::Unsigned("the ack is not committed yet".to_owned()),
        }
    }
}

/// Read one `%G?%x1f%GF%x1f%GK` line: good (`G`) or good-with-unknown-validity (`U`) is a signature.
pub fn parse_signature(line: &str) -> AckSignature {
    let mut parts = line.split('\u{1f}');
    let status = parts.next().unwrap_or("N");
    let fingerprint = parts.next().unwrap_or("");
    let key = parts.next().unwrap_or("");
    match status {
        "G" | "U" => AckSignature::Good(
            if fingerprint.is_empty() {
                key
            } else {
                fingerprint
            }
            .to_owned(),
        ),
        "N" => AckSignature::Unsigned("the commit is not signed".to_owned()),
        other => {
            AckSignature::Unsigned(format!("the commit signature is not good (status {other})"))
        }
    }
}

/// 32 hex chars of the blake3 of `bytes`.
fn hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex()[..32].to_owned()
}

/// True when `screen` needs a recorded human review.
pub fn needs_review(screen: &ScreenConfig) -> bool {
    match screen.review {
        Some(ReviewRequirement::Human) => true,
        Some(ReviewRequirement::Skip) => false,
        None => screen.provenance == Some(Provenance::Agent),
    }
}

/// Every file under `root/rel` (a file itself, or a directory walked in name order).
#[allow(
    clippy::disallowed_methods,
    reason = "screen sources are declared by the spec and may lie outside the walk"
)]
fn source_files(root: &Path, rel: &str) -> Vec<PathBuf> {
    /// Deepest directory nesting walked; real sources are shallow, a deeper tree is hostile.
    const MAX_DEPTH: usize = 32;
    fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        if depth > MAX_DEPTH {
            tracing::warn!(dir = ?dir, "review: directory nesting past the cap; not walked");
            return;
        }
        let Ok(read) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<(PathBuf, Option<std::fs::FileType>)> = read
            .filter_map(Result::ok)
            .map(|e| (e.path(), e.file_type().ok()))
            .collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        for (p, kind) in entries {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            // `DirEntry::file_type` does not follow links: a link (or junction) is never walked
            // or hashed, so a loop cannot recurse and a link out of the root cannot be read.
            let Some(kind) = kind else { continue };
            if kind.is_symlink() {
                tracing::debug!(path = ?p, "review: symbolic link skipped");
            } else if kind.is_dir() {
                // frob:ticket 01M5MDT81QR8F0E67N61AYZDN2
                if gob_walk::is_generated_dir(&p) {
                    tracing::debug!(dir = ?p, "review: generated report directory skipped");
                    continue;
                }
                walk(&p, depth + 1, out);
            } else if kind.is_file() {
                out.push(p);
            }
        }
    }
    let path = root.join(rel);
    let mut out = Vec::new();
    match std::fs::symlink_metadata(&path) {
        Ok(m) if m.is_dir() => walk(&path, 0, &mut out),
        Ok(m) if m.is_file() => out.push(path),
        _ => {}
    }
    out
}

/// The most bytes of one reviewed file that are read.
const MAX_REVIEW_FILE_BYTES: u64 = 16 * 1024 * 1024;

/// Fails unless `path` is a regular, non-link file.
fn require_regular_file(path: &Path) -> std::io::Result<()> {
    if std::fs::symlink_metadata(path)?.is_file() {
        return Ok(());
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "not a regular file",
    ))
}

/// The bytes of the file at `path`, failing when it is larger than [`MAX_REVIEW_FILE_BYTES`].
#[allow(
    clippy::disallowed_methods,
    reason = "screen sources are spec-declared paths outside the walk, read with a cap"
)]
fn read_capped(path: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_REVIEW_FILE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_REVIEW_FILE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "larger than the review read cap",
        ));
    }
    Ok(bytes)
}

/// The bytes of the regular, non-link file at `path`, at most [`MAX_REVIEW_FILE_BYTES`].
fn read_review_bytes(path: &Path) -> std::io::Result<Vec<u8>> {
    require_regular_file(path)?;
    read_capped(path)
}

/// The digest input for a file: its bytes, or a marker naming why it could not be read, so an
/// unreadable file changes the review key instead of hashing as empty.
fn digest_input(path: &Path) -> Result<Vec<u8>, Vec<u8>> {
    read_review_bytes(path).map_err(|err| format!("unreadable:{:?}", err.kind()).into_bytes())
}

/// Whether `c` continues a custom-property identifier.
fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

/// The distinct `names` that `text` mentions as a whole identifier (not followed by an identifier
/// character), found in one pass over the text rather than one scan per name.
fn mentioned_names<'a>(text: &str, names: &[&'a str]) -> BTreeSet<&'a str> {
    let (plain, exotic): (Vec<&str>, Vec<&str>) = names
        .iter()
        .copied()
        .partition(|n| n.chars().all(is_ident_char));
    let lengths: BTreeSet<usize> = plain.iter().map(|n| n.len()).collect();
    let mut suffixes: BTreeSet<&str> = BTreeSet::new();
    for run in text.split(|c: char| !is_ident_char(c)) {
        for &len in lengths.range(..=run.len()) {
            suffixes.insert(&run[run.len() - len..]);
        }
    }
    let mut found: BTreeSet<&str> = plain.into_iter().filter(|n| suffixes.contains(n)).collect();
    found.extend(exotic.into_iter().filter(|name| {
        text.match_indices(name).any(|(i, _)| {
            !text[i + name.len()..]
                .chars()
                .next()
                .is_some_and(is_ident_char)
        })
    }));
    found
}

/// Platform ids a screen applies to, as input digests (`applies_to` ids and `tag:` entries).
fn platform_inputs(
    spec: &DesignSpec,
    screen: &ScreenConfig,
    inputs: &mut BTreeMap<String, String>,
) {
    for (id, platform) in &spec.platforms {
        let applies = screen.applies_to.as_ref().is_none_or(|list| {
            list.iter().any(|e| {
                e == id
                    || e.strip_prefix("tag:")
                        .is_some_and(|t| platform.tags.iter().any(|pt| pt == t))
            })
        });
        if applies {
            let json = serde_json::to_vec(platform).unwrap_or_default();
            inputs.insert(format!("spec:platform/{id}"), hex(&json));
        }
    }
}

/// The reviewable subjects of `spec`: one per state of each screen that needs a review.
///
/// # Errors
/// The token set could not be built (colliding token names); the message says why.
#[allow(
    clippy::disallowed_methods,
    reason = "screen sources and rendered pngs are spec-declared paths outside the walk"
)]
pub fn subjects(spec: &DesignSpec) -> Result<Vec<Subject>, String> {
    let screens: Vec<&ScreenConfig> = spec.screens.values().filter(|s| needs_review(s)).collect();
    if screens.is_empty() {
        return Ok(Vec::new());
    }
    let tokens =
        TokenSet::from_spec(spec).map_err(|e| format!("the token set cannot be built: {e}"))?;
    let fonts = hex(&serde_json::to_vec(&spec.typography).unwrap_or_default());
    let mut out = Vec::new();
    for screen in screens {
        let mut shared: BTreeMap<String, String> = BTreeMap::new();
        shared.insert(
            "spec:screen".to_owned(),
            hex(&serde_json::to_vec(&ScreenHeader::of(screen)).unwrap_or_default()),
        );
        platform_inputs(spec, screen, &mut shared);
        shared.insert("font:typography".to_owned(), fonts.clone());
        let mut text = String::new();
        let declared = screen.sources.as_ref();
        for rel in declared.into_iter().flatten() {
            for file in source_files(&spec.root, rel) {
                let (bytes, readable) = match digest_input(&file) {
                    Ok(bytes) => (bytes, true),
                    Err(marker) => (marker, false),
                };
                let shown =
                    gob_path::forward_slashes(file.strip_prefix(&spec.root).unwrap_or(&file));
                shared.insert(format!("source:{shown}"), hex(&bytes));
                if readable {
                    text.push_str(&String::from_utf8_lossy(&bytes));
                    text.push('\n');
                }
            }
        }
        let names: Vec<&str> = tokens.iter().map(|t| t.name.as_str()).collect();
        let mentioned = mentioned_names(&text, &names);
        for token in tokens.iter() {
            if declared.is_some() && !mentioned.contains(token.name.as_str()) {
                continue;
            }
            let mut canon = format!(
                "{:?}",
                token
                    .value
                    .css()
                    .unwrap_or_else(|| format!("{:?}", token.value))
            );
            for (mode, value) in &token.modes {
                write!(
                    canon,
                    "|{mode}={:?}",
                    value.css().unwrap_or_else(|| format!("{value:?}"))
                )
                .ok();
            }
            shared.insert(format!("token:{}", token.name), hex(canon.as_bytes()));
        }
        for state in &screen.states {
            let mut inputs = shared.clone();
            inputs.insert(
                "spec:state".to_owned(),
                hex(&serde_json::to_vec(state).unwrap_or_default()),
            );
            let render = spec
                .root
                .join(".crunk/render")
                .join(&screen.id)
                .join(format!("{}.png", state.id));
            let absent = std::fs::symlink_metadata(&render)
                .is_err_and(|err| err.kind() == std::io::ErrorKind::NotFound);
            if !absent {
                let (Ok(bytes) | Err(bytes)) = digest_input(&render);
                inputs.insert("render".to_owned(), hex(&bytes));
            }
            out.push(Subject {
                id: format!("screen/{}/{}", screen.id, state.id),
                screen: screen.id.clone(),
                inputs,
            });
        }
    }
    tracing::debug!(subjects = out.len(), "review subjects built");
    Ok(out)
}

/// The screen's own fields minus its states (each state is its own subject).
#[derive(serde::Serialize)]
struct ScreenHeader<'a> {
    id: &'a str,
    entry: &'a str,
    applies_to: &'a Option<Vec<String>>,
}

impl<'a> ScreenHeader<'a> {
    fn of(s: &'a ScreenConfig) -> Self {
        Self {
            id: &s.id,
            entry: &s.entry,
            applies_to: &s.applies_to,
        }
    }
}

/// Judge every reviewable subject of `spec` against `<root>/crunk.lock`.
pub fn gather(spec: &DesignSpec, signatures: &dyn SignatureSource) -> ReviewFacts {
    let subjects = match subjects(spec) {
        Ok(s) => s,
        Err(why) => {
            tracing::warn!(%why, "review subjects cannot be built");
            return ReviewFacts {
                findings: Vec::new(),
                unreadable: Some(why),
            };
        }
    };
    if subjects.is_empty() {
        return ReviewFacts::default();
    }
    let lock = match LockFile::load(&lock_path(&spec.root)) {
        Ok(lock) => lock,
        Err(err) => {
            tracing::warn!(%err, "crunk.lock cannot be read");
            return ReviewFacts {
                findings: Vec::new(),
                unreadable: Some(err.to_string()),
            };
        }
    };
    let findings = subjects
        .iter()
        .map(|subject| {
            let entry = lock.reviews.get(&subject.id);
            let signature = (spec.review.require_signed)
                .then(|| entry.filter(|e| e.digest == subject.digest()))
                .flatten()
                .map(|e| signatures.signature(&subject.id, e));
            judge(subject, entry, &spec.review, signature.as_ref())
        })
        .collect();
    ReviewFacts {
        findings,
        unreadable: None,
    }
}

/// Who is acking: git's `user.name <user.email>`, else `unknown`.
pub fn current_identity(root: &Path) -> String {
    let get = |key: &str| -> Option<String> {
        let spec = Spec {
            program: Program::Git,
            args: vec!["config".to_owned(), key.to_owned()],
            cwd: Some(root.to_path_buf()),
            env: Vec::new(),
            timeout: Duration::from_secs(10),
            capture: true,
        };
        let out = Runner::new(Limits { jobs: 1 }).run(&spec).ok()?;
        (out.status == Outcome::Exited(0))
            .then(|| out.stdout_raw.trim().to_owned())
            .filter(|s| !s.is_empty())
    };
    match (get("user.name"), get("user.email")) {
        (Some(n), Some(e)) => format!("{n} <{e}>"),
        (None, Some(e)) => e,
        (Some(n), None) => n,
        (None, None) => "unknown".to_owned(),
    }
}

/// What `ack` was asked to record.
#[derive(Debug, Clone)]
pub struct AckRequest {
    /// Subject ids to record; empty with `all_stale` means every subject that is not current.
    pub subjects: Vec<String>,
    /// Ack every subject whose review is missing or stale.
    pub all_stale: bool,
    /// Approved or rejected.
    pub verdict: ReviewVerdict,
    /// The reviewer identity.
    pub reviewer: String,
    /// RFC 3339 UTC time.
    pub at: String,
    /// Optional note.
    pub note: Option<String>,
    /// Recorded without a terminal.
    pub non_interactive: bool,
}

/// Why an ack was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AckRefusal {
    /// A named subject is not a reviewable subject.
    UnknownSubject(String),
    /// The reviewer is not on the `[review] reviewers` allow-list.
    NotAReviewer(String),
    /// A rejection needs a note.
    NoteRequired,
    /// Nothing to record.
    Nothing,
}

impl std::fmt::Display for AckRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownSubject(s) => write!(
                f,
                "`{s}` is not a subject that needs review (see `crunk review`)"
            ),
            Self::NotAReviewer(r) => write!(f, "{r} is not listed in [review] reviewers"),
            Self::NoteRequired => write!(f, "a rejection needs --note"),
            Self::Nothing => write!(f, "no subject is stale or missing; nothing to ack"),
        }
    }
}

/// Record `req` into `lock` for `subjects`; returns the subject ids written.
///
/// # Errors
/// [`AckRefusal`] for an unknown subject, an unlisted reviewer, a rejection without a note, or
/// nothing to record.
pub fn record(
    lock: &mut LockFile,
    spec: &DesignSpec,
    subjects: &[Subject],
    req: &AckRequest,
) -> Result<Vec<String>, AckRefusal> {
    check_request(spec, req)?;
    let chosen = choose_subjects(lock, subjects, req)?;
    let mut written = Vec::new();
    for s in chosen {
        if written.contains(&s.id) {
            continue;
        }
        lock.reviews.insert(
            s.id.clone(),
            ReviewEntry {
                digest: s.digest(),
                verdict: req.verdict,
                reviewer: req.reviewer.clone(),
                at: req.at.clone(),
                note: req.note.clone(),
                render: s.inputs.get("render").cloned(),
                non_interactive: req.non_interactive,
                inputs: s.inputs.clone(),
            },
        );
        tracing::info!(subject = %s.id, verdict = ?req.verdict, non_interactive = req.non_interactive, "review recorded");
        written.push(s.id.clone());
    }
    Ok(written)
}

/// Refuse a request from an unlisted reviewer or a rejection without a note.
fn check_request(spec: &DesignSpec, req: &AckRequest) -> Result<(), AckRefusal> {
    let listed = spec.review.reviewers.is_empty()
        || spec
            .review
            .reviewers
            .iter()
            .any(|r| req.reviewer == r.id || req.reviewer.contains(&format!("<{}>", r.id)));
    if !listed {
        return Err(AckRefusal::NotAReviewer(req.reviewer.clone()));
    }
    if req.verdict == ReviewVerdict::Rejected && req.note.is_none() {
        return Err(AckRefusal::NoteRequired);
    }
    Ok(())
}

/// The subjects the request names, plus every stale one when `all_stale` is set.
fn choose_subjects<'a>(
    lock: &LockFile,
    subjects: &'a [Subject],
    req: &AckRequest,
) -> Result<Vec<&'a Subject>, AckRefusal> {
    let mut chosen: Vec<&Subject> = Vec::new();
    for id in &req.subjects {
        let exact = subjects.iter().find(|s| &s.id == id);
        let named: Vec<&Subject> = match exact {
            Some(s) => vec![s],
            None => subjects.iter().filter(|s| s.screen == *id).collect(),
        };
        if named.is_empty() {
            return Err(AckRefusal::UnknownSubject(id.clone()));
        }
        chosen.extend(named);
    }
    if req.all_stale {
        chosen.extend(subjects.iter().filter(|s| {
            lock.reviews
                .get(&s.id)
                .is_none_or(|e| e.digest != s.digest())
        }));
    }
    if chosen.is_empty() {
        return Err(AckRefusal::Nothing);
    }
    Ok(chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-check/src/review.rs::GitSignatures.lock_at
    #[test]
    fn a_commit_is_read_from_git_only_once() {
        let sigs = GitSignatures::new(Path::new("no-such-repository-root"));
        assert!(sigs.lock_at("abc123").is_none(), "git cannot read it");
        let seeded = Arc::new(LockFile::default());
        sigs.locks
            .lock()
            .expect("lock")
            .insert("abc123".to_owned(), Some(Arc::clone(&seeded)));
        let again = sigs.lock_at("abc123").expect("served from the memo");
        assert!(Arc::ptr_eq(&again, &seeded));
    }

    // frob:tests crates/crunk-check/src/review.rs::mentioned_names
    #[test]
    fn a_name_counts_only_as_a_whole_identifier() {
        let text = "a{color:var(--c);x:var(--cc-d);y:var(--é)} b{--é2:1}";
        let found = mentioned_names(text, &["--c", "--cc", "--cc-d", "--é", "--e", "--é2"]);
        let expected: BTreeSet<&str> = ["--c", "--cc-d", "--é", "--é2"].into_iter().collect();
        assert_eq!(found, expected);
    }

    // frob:tests crates/crunk-check/src/review.rs::digest_input
    // frob:ticket 01M8NH60JBERPBBR7YD0WK0V19
    #[test]
    fn an_unreadable_file_digests_as_a_marker_not_as_empty() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.css");
        std::fs::write(&file, "a{}").expect("write");
        assert_eq!(digest_input(&file), Ok(b"a{}".to_vec()));
        let Err(marker) = digest_input(dir.path()) else {
            panic!("a directory must not read");
        };
        assert!(!marker.is_empty());
        let Err(missing) = digest_input(&dir.path().join("none")) else {
            panic!("a missing file must not read");
        };
        assert_ne!(marker, missing, "different failures, different markers");
    }

    // frob:tests crates/crunk-check/src/review.rs::source_files
    // frob:ticket 01M8NH60JBERPBBR7YD0WK0V19
    #[cfg(unix)]
    #[test]
    fn the_source_walk_skips_links_and_survives_a_link_loop() {
        let dir = tempfile::tempdir().expect("tempdir");
        let src = dir.path().join("src");
        std::fs::create_dir(&src).expect("mkdir");
        std::fs::write(src.join("a.css"), "a{}").expect("write");
        std::os::unix::fs::symlink(&src, src.join("loop")).expect("loop");
        std::os::unix::fs::symlink(src.join("a.css"), src.join("b.css")).expect("link");
        let found = source_files(dir.path(), "src");
        assert_eq!(found, vec![src.join("a.css")]);
    }
}
