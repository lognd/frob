//! The persistent history cache (T1 of docs/design/shared/smell-litmus-research.md, section 3.0 "Cache").
//!
//! One file per configuration, `<dir>/<digest>.bin`, holds the transactions of the window as bitsets over a unit
//! table, the anchor they were read at, and the bookkeeping an incremental update needs to stay byte-identical
//! to a cold read. A hit at the same anchor skips git entirely; a newer anchor on a linear range with no renames,
//! no shared ticket and no shared cherry-pick reads only the new commits; everything else rebuilds cold. A file
//! that is damaged or written by another format is reported with a coded note and rebuilt, never trusted.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::history::{Grouped, group};
use crate::{
    GitError, GitOpts, HistoryOpts, HistoryWindow, Oid, PathChange, RawCommit, Repo, Transaction,
    TxKey, follow_renames, parse_log, resolve,
};

/// Note code: the cache file failed its checksum or is malformed; it was rebuilt.
pub const CODE_CORRUPT: &str = "W-HISTORY-CACHE-CORRUPT";
/// Note code: the cache file is from another format version; it was rebuilt.
pub const CODE_VERSION: &str = "W-HISTORY-CACHE-VERSION";
/// Note code: the cache file could not be written; the result is right but the next run is cold.
pub const CODE_WRITE: &str = "W-HISTORY-CACHE-WRITE";
/// Note code: the cache was valid but could not be extended from its anchor; the window was rebuilt.
pub const CODE_REBUILT: &str = "I-HISTORY-CACHE-REBUILT";

/// The on-disk format version; bump it on any layout change.
const FORMAT: u32 = 2;
const MAGIC: &[u8; 4] = b"FRBH";

/// Where the cache lives and what the caller's unit mapping is.
#[derive(Debug, Clone, Copy)]
pub struct HistoryCache<'a> {
    /// The directory holding `<digest>.bin` (`.frob/cache/history`).
    pub dir: &'a Path,
    /// A digest of everything the caller's `unit_of` depends on (the `owns` globs), as stable text.
    pub unit_digest: &'a str,
}

/// How a cached read was served.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheSource {
    /// No usable cache: the window was read from git.
    Cold,
    /// The cache was at the anchor; git was not walked.
    Warm,
    /// The cache was extended with the commits after its anchor.
    Incremental,
}

/// A coded message about the cache; `W-` codes are warnings, `I-` codes are information.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheNote {
    /// Stable code (`W-HISTORY-CACHE-*`, `I-HISTORY-CACHE-*`).
    pub code: &'static str,
    /// What happened, for a human.
    pub detail: String,
}

/// A window read through the cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedWindow {
    /// The window, identical to an uncached read.
    pub window: HistoryWindow,
    /// How it was served.
    pub source: CacheSource,
    /// Coded notes, empty on a clean hit or a first cold read.
    pub notes: Vec<CacheNote>,
}

/// One cached transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CachedTx {
    key: TxKey,
    words: Vec<u64>,
    fix: bool,
    conventional: bool,
    depth: u32,
}

/// The cache file's content.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    anchor: String,
    read: u32,
    reach: u32,
    units: Vec<String>,
    txs: Vec<CachedTx>,
    tickets: BTreeSet<String>,
    picks: BTreeSet<u64>,
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The file name digest: format, tool version, the caller's unit digest and every knob of the window.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn config_digest(cache: &HistoryCache<'_>, opts: &HistoryOpts) -> String {
    let text = format!(
        "{FORMAT}|{}|{}|{}|{}|{}|{:?}|{:?}|{:?}",
        env!("CARGO_PKG_VERSION"),
        cache.unit_digest,
        opts.window,
        opts.max_files,
        opts.max_units,
        opts.exclude,
        opts.skip_subjects,
        opts.fix_scopes_ignored,
    );
    format!("{:016x}", fnv(text.as_bytes()))
}

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn put_len(out: &mut Vec<u8>, n: usize) {
    put_u32(out, u32::try_from(n).unwrap_or(u32::MAX));
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    put_len(out, s.len());
    out.extend_from_slice(s.as_bytes());
}

fn encode_tx(out: &mut Vec<u8>, tx: &CachedTx) {
    let (tag, text) = match &tx.key {
        TxKey::Ticket(t) => (0u8, t),
        TxKey::Commit(c) => (1u8, c),
    };
    out.push(tag);
    put_str(out, text);
    out.push(u8::from(tx.fix) | (u8::from(tx.conventional) << 1));
    put_u32(out, tx.depth);
    put_len(out, tx.words.len());
    for w in &tx.words {
        out.extend_from_slice(&w.to_le_bytes());
    }
}

/// Serialise `entry` under `digest`, ending with a checksum of everything before it.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn encode(digest: &str, entry: &Entry) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    put_u32(&mut out, FORMAT);
    put_str(&mut out, digest);
    put_str(&mut out, &entry.anchor);
    put_u32(&mut out, entry.read);
    put_u32(&mut out, entry.reach);
    put_len(&mut out, entry.units.len());
    entry.units.iter().for_each(|u| put_str(&mut out, u));
    put_len(&mut out, entry.txs.len());
    entry.txs.iter().for_each(|t| encode_tx(&mut out, t));
    put_len(&mut out, entry.tickets.len());
    entry.tickets.iter().for_each(|t| put_str(&mut out, t));
    put_len(&mut out, entry.picks.len());
    for p in &entry.picks {
        out.extend_from_slice(&p.to_le_bytes());
    }
    let sum = fnv(&out);
    out.extend_from_slice(&sum.to_le_bytes());
    out
}

/// A bounds-checked cursor over the file body.
struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], String> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.bytes.len());
        let end = end.ok_or_else(|| "truncated".to_owned())?;
        let s = &self.bytes[self.at..end];
        self.at = end;
        Ok(s)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn u32(&mut self) -> Result<u32, String> {
        let b: [u8; 4] = self.take(4)?.try_into().map_err(|_| "truncated")?;
        Ok(u32::from_le_bytes(b))
    }

    fn u64(&mut self) -> Result<u64, String> {
        let b: [u8; 8] = self.take(8)?.try_into().map_err(|_| "truncated")?;
        Ok(u64::from_le_bytes(b))
    }

    /// A count that cannot exceed what the remaining bytes could hold at `min` bytes each.
    fn count(&mut self, min: usize) -> Result<usize, String> {
        let n = self.u32()? as usize;
        if n.saturating_mul(min) > self.bytes.len() - self.at {
            return Err(format!("count {n} exceeds the file"));
        }
        Ok(n)
    }

    fn string(&mut self) -> Result<String, String> {
        let n = self.count(1)?;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| "text is not UTF-8".to_owned())
    }
}

fn decode_tx(c: &mut Cursor<'_>, unit_count: usize) -> Result<CachedTx, String> {
    let tag = c.u8()?;
    let text = c.string()?;
    let key = match tag {
        0 => TxKey::Ticket(text),
        1 => TxKey::Commit(text),
        t => return Err(format!("unknown key tag {t}")),
    };
    let flags = c.u8()?;
    let depth = c.u32()?;
    let n = c.count(8)?;
    let words = (0..n).map(|_| c.u64()).collect::<Result<Vec<_>, _>>()?;
    if words.len() > unit_count.div_ceil(64) {
        return Err("bitset wider than the unit table".to_owned());
    }
    Ok(CachedTx {
        key,
        words,
        fix: flags & 1 != 0,
        conventional: flags & 2 != 0,
        depth,
    })
}

/// Parse a cache file; the error says what is wrong.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn decode(bytes: &[u8], digest: &str) -> Result<Entry, (&'static str, String)> {
    let corrupt = |m: String| (CODE_CORRUPT, m);
    let body_len = bytes
        .len()
        .checked_sub(8)
        .ok_or_else(|| corrupt("shorter than a checksum".to_owned()))?;
    let (body, tail) = bytes.split_at(body_len);
    if !body.starts_with(MAGIC) {
        return Err(corrupt("not a history cache".to_owned()));
    }
    if fnv(body).to_le_bytes() != tail {
        return Err(corrupt("checksum mismatch".to_owned()));
    }
    let mut c = Cursor {
        bytes: body,
        at: MAGIC.len(),
    };
    let version = c.u32().map_err(corrupt)?;
    if version != FORMAT {
        return Err((
            CODE_VERSION,
            format!("format {version}, this build reads {FORMAT}"),
        ));
    }
    decode_entry(&mut c, digest).map_err(corrupt)
}

fn decode_entry(c: &mut Cursor<'_>, digest: &str) -> Result<Entry, String> {
    if c.string()? != digest {
        return Err("written for another configuration".to_owned());
    }
    let anchor = c.string()?;
    let (read, reach) = (c.u32()?, c.u32()?);
    let n = c.count(4)?;
    let units = (0..n).map(|_| c.string()).collect::<Result<Vec<_>, _>>()?;
    let n = c.count(10)?;
    let txs = (0..n)
        .map(|_| decode_tx(c, units.len()))
        .collect::<Result<Vec<_>, _>>()?;
    let n = c.count(4)?;
    let tickets = (0..n).map(|_| c.string()).collect::<Result<_, _>>()?;
    let n = c.count(8)?;
    let picks = (0..n).map(|_| c.u64()).collect::<Result<_, _>>()?;
    if c.at != c.bytes.len() {
        return Err("trailing bytes".to_owned());
    }
    Ok(Entry {
        anchor,
        read,
        reach,
        units,
        txs,
        tickets,
        picks,
    })
}

fn to_cached(tx: &Transaction, depth: usize, units: &mut Vec<String>) -> CachedTx {
    let mut words: Vec<u64> = Vec::new();
    for u in &tx.units {
        let bit = units.iter().position(|x| x == u).unwrap_or_else(|| {
            units.push(u.clone());
            units.len() - 1
        });
        if words.len() <= bit / 64 {
            words.resize(bit / 64 + 1, 0);
        }
        words[bit / 64] |= 1 << (bit % 64);
    }
    CachedTx {
        key: tx.key.clone(),
        words,
        fix: tx.fix,
        conventional: tx.conventional,
        depth: u32::try_from(depth).unwrap_or(u32::MAX),
    }
}

fn from_cached(tx: &CachedTx, units: &[String]) -> Transaction {
    let set = tx
        .words
        .iter()
        .enumerate()
        .flat_map(|(w, word)| {
            (0..64usize)
                .filter(move |b| (*word >> *b) & 1 == 1)
                .map(move |b| w * 64 + b)
        })
        .filter_map(|bit| units.get(bit).cloned())
        .collect();
    Transaction {
        key: tx.key.clone(),
        units: set,
        fix: tx.fix,
        conventional: tx.conventional,
    }
}

/// Build an entry at `anchor` from `read` commits grouped into `g`, keeping the unit table of `old` first.
fn entry_from(anchor: &str, read: usize, g: &Grouped, mut units: Vec<String>) -> Entry {
    let txs = g
        .txs
        .iter()
        .zip(&g.depths)
        .map(|(t, d)| to_cached(t, *d, &mut units))
        .collect();
    Entry {
        anchor: anchor.to_owned(),
        read: u32::try_from(read).unwrap_or(u32::MAX),
        reach: u32::try_from(g.reach).unwrap_or(u32::MAX),
        units,
        txs,
        tickets: g.tickets.clone(),
        picks: g.picks.clone(),
    }
}

/// Why `new` cannot extend `old`, or the new commits.
enum Extend {
    Commits(Vec<RawCommit>),
    Rebuild(String),
}

impl Repo {
    /// [`Repo::history_window`] served from the persistent cache in `cache`.
    ///
    /// The result equals an uncached read byte for byte. A cache that is damaged or of another format version is
    /// named in the returned notes and rebuilt; a cache that cannot be extended from its anchor is rebuilt with
    /// an information note; a write failure is a warning note and never an error.
    ///
    /// # Errors
    /// [`GitError`] when a revision does not resolve or git fails.
    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    pub fn history_window_cached(
        &self,
        cwd: &Path,
        base: Option<&str>,
        opts: &HistoryOpts,
        unit_of: &dyn Fn(&str) -> Option<String>,
        cache: &HistoryCache<'_>,
    ) -> Result<CachedWindow, GitError> {
        let head = self.rev_parse("HEAD")?;
        let anchor = match base {
            Some(b) => self.merge_base("HEAD", b)?.unwrap_or(head),
            None => head,
        };
        let digest = config_digest(cache, opts);
        let path: PathBuf = cache.dir.join(format!("{digest}.bin"));
        let mut notes = Vec::new();
        let old = load(&path, &digest, &mut notes);
        let (entry, source) = match old {
            Some(e) if e.anchor == anchor => (e, CacheSource::Warm),
            Some(e) => match self.extend(cwd, &e, anchor, opts, unit_of) {
                Ok(next) => (next, CacheSource::Incremental),
                Err(why) => {
                    notes.push(CacheNote {
                        code: CODE_REBUILT,
                        detail: why,
                    });
                    (
                        self.cold_entry(cwd, anchor, opts, unit_of)?,
                        CacheSource::Cold,
                    )
                }
            },
            None => (
                self.cold_entry(cwd, anchor, opts, unit_of)?,
                CacheSource::Cold,
            ),
        };
        if source != CacheSource::Warm {
            store(&path, &digest, &entry, &mut notes);
        }
        let txs = entry
            .txs
            .iter()
            .map(|t| from_cached(t, &entry.units))
            .collect();
        let window = resolve(self.gix.is_shallow(), anchor, txs, opts);
        Ok(CachedWindow {
            window,
            source,
            notes,
        })
    }

    /// Read the window at `anchor` from git.
    fn cold_entry(
        &self,
        cwd: &Path,
        anchor: Oid,
        opts: &HistoryOpts,
        unit_of: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Entry, GitError> {
        let text = self.log_text(cwd, &anchor.to_string(), opts.window.saturating_mul(4))?;
        let mut commits = parse_log(&text);
        follow_renames(&mut commits);
        let g = group(&commits, opts, unit_of);
        Ok(entry_from(
            &anchor.to_string(),
            commits.len(),
            &g,
            Vec::new(),
        ))
    }

    /// The commits of `old.anchor..new` when they can be appended exactly, else why not.
    fn new_commits(
        &self,
        cwd: &Path,
        old: &Entry,
        new: Oid,
        cap: usize,
    ) -> Result<Extend, GitError> {
        let run = |args: &[&str]| self.git(cwd, args, &GitOpts::default());
        let (from, to) = (old.anchor.as_str(), new.to_string());
        if !run(&["merge-base", "--is-ancestor", from, &to])?.ok() {
            return Ok(Extend::Rebuild(
                "the cached anchor is not an ancestor of the new one".into(),
            ));
        }
        let range = format!("{from}..{to}");
        let merges = run(&["rev-list", "--merges", "-n1", &range])?;
        if !merges.stdout.trim().is_empty() {
            return Ok(Extend::Rebuild("the new commits include a merge".into()));
        }
        let text = self.log_text(cwd, &range, cap)?;
        let commits = parse_log(&text);
        if commits.len() >= cap {
            return Ok(Extend::Rebuild(
                "the new commits fill the whole read bound".into(),
            ));
        }
        Ok(Extend::Commits(commits))
    }

    /// Extend `old` to `new` when that is provably what a cold read gives, else say why not.
    fn extend(
        &self,
        cwd: &Path,
        old: &Entry,
        new: Oid,
        opts: &HistoryOpts,
        unit_of: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Entry, String> {
        let cap = opts.window.saturating_mul(4);
        let commits = match self.new_commits(cwd, old, new, cap) {
            Ok(Extend::Commits(c)) => c,
            Ok(Extend::Rebuild(why)) => return Err(why),
            Err(e) => return Err(format!("git failed: {e}")),
        };
        let m = commits.len();
        let truncated = old.read as usize + m > cap;
        if truncated && old.reach as usize + m >= cap {
            return Err("the window reaches the edge of the read bound".into());
        }
        let renames = commits
            .iter()
            .flat_map(|c| &c.changes)
            .any(|c| matches!(c, PathChange::Rename { .. }));
        if renames {
            return Err("the new commits rename paths".into());
        }
        let g = group(&commits, opts, unit_of);
        if g.tickets.iter().any(|t| old.tickets.contains(t))
            || g.picks.iter().any(|p| old.picks.contains(p))
        {
            return Err("a new commit shares a ticket or a cherry-pick with the window".into());
        }
        Ok(merge(old, &new.to_string(), m, cap, opts.window, &g))
    }
}

/// `old` with `g` (the `m` new commits) in front, trimmed to `window`.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn merge(old: &Entry, anchor: &str, m: usize, cap: usize, window: usize, g: &Grouped) -> Entry {
    let mut entry = entry_from(anchor, m, g, old.units.clone());
    let shift = u32::try_from(m).unwrap_or(u32::MAX);
    if entry.txs.len() < window {
        let room = window - entry.txs.len();
        entry
            .txs
            .extend(old.txs.iter().take(room).cloned().map(|mut t| {
                t.depth = t.depth.saturating_add(shift);
                t
            }));
        entry.reach = entry.reach.max(old.reach.saturating_add(shift));
    }
    entry.read = u32::try_from((old.read as usize + m).min(cap)).unwrap_or(u32::MAX);
    entry.tickets.extend(old.tickets.iter().cloned());
    entry.picks.extend(old.picks.iter().copied());
    entry
}

/// Read and validate the cache file; a bad file is noted and ignored.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn load(path: &Path, digest: &str, notes: &mut Vec<CacheNote>) -> Option<Entry> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        // a missing file, or a path under a non-directory (Unix says so; Windows says missing),
        // is no cache yet, not a corrupt one; the write then names the real problem
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            return None;
        }
        Err(e) => {
            notes.push(CacheNote {
                code: CODE_CORRUPT,
                detail: format!("{}: unreadable: {e}", gob_path::forward_slashes(path)),
            });
            return None;
        }
    };
    match decode(&bytes, digest) {
        Ok(e) => Some(e),
        Err((code, why)) => {
            notes.push(CacheNote {
                code,
                detail: format!(
                    "{}: {why}; rebuilding from git",
                    gob_path::forward_slashes(path)
                ),
            });
            None
        }
    }
}

/// Write the cache file atomically; a failure is a note.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn store(path: &Path, digest: &str, entry: &Entry, notes: &mut Vec<CacheNote>) {
    let result = gob_fs::ensure_parent(path)
        .and_then(|()| gob_fs::write_atomic(path, &encode(digest, entry)));
    if let Err(e) = result {
        notes.push(CacheNote {
            code: CODE_WRITE,
            detail: format!(
                "{}: {e}; the next run reads git again",
                gob_path::forward_slashes(path)
            ),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Entry {
        Entry {
            anchor: "a".repeat(40),
            read: 7,
            reach: 5,
            units: vec!["a".into(), "b".into()],
            txs: vec![CachedTx {
                key: TxKey::Ticket("T".into()),
                words: vec![0b11],
                fix: true,
                conventional: false,
                depth: 3,
            }],
            tickets: ["T".to_owned()].into(),
            picks: [9u64].into(),
        }
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history_cache.rs::decode
    #[test]
    fn an_encoded_entry_decodes_to_itself() {
        let bytes = encode("d", &sample());
        assert_eq!(decode(&bytes, "d").expect("decode"), sample());
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history_cache.rs::decode
    #[test]
    fn a_flipped_byte_a_truncation_and_garbage_are_corrupt() {
        let good = encode("d", &sample());
        let mut flipped = good.clone();
        flipped[12] ^= 0xff;
        for bad in [
            flipped,
            good[..good.len() - 3].to_vec(),
            b"xx".to_vec(),
            Vec::new(),
        ] {
            assert_eq!(decode(&bad, "d").expect_err("corrupt").0, CODE_CORRUPT);
        }
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history_cache.rs::decode
    #[test]
    fn another_format_version_is_named_not_trusted() {
        let mut v = encode("d", &sample());
        v[4..8].copy_from_slice(&99u32.to_le_bytes());
        let n = v.len() - 8;
        let sum = fnv(&v[..n]).to_le_bytes();
        v[n..].copy_from_slice(&sum);
        assert_eq!(decode(&v, "d").expect_err("version").0, CODE_VERSION);
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history_cache.rs::decode
    #[test]
    fn another_configuration_is_not_trusted() {
        let other = encode("e", &sample());
        assert_eq!(decode(&other, "d").expect_err("config").0, CODE_CORRUPT);
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history_cache.rs::decode
    #[test]
    fn a_bitset_naming_a_unit_outside_the_table_is_corrupt() {
        let mut e = sample();
        e.txs[0].words = vec![1, 1];
        assert_eq!(
            decode(&encode("d", &e), "d").expect_err("wide").0,
            CODE_CORRUPT
        );
    }

    // frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
    // frob:tests crates/gob-git/src/history_cache.rs::config_digest
    #[test]
    fn every_knob_and_the_unit_digest_change_the_file_name() {
        let dir = Path::new(".");
        let cache = |d| HistoryCache {
            dir,
            unit_digest: d,
        };
        let base = config_digest(&cache("x"), &HistoryOpts::default());
        assert_ne!(base, config_digest(&cache("y"), &HistoryOpts::default()));
        let wide = HistoryOpts {
            window: 5,
            ..HistoryOpts::default()
        };
        assert_ne!(base, config_digest(&cache("x"), &wide));
        assert_eq!(base, config_digest(&cache("x"), &HistoryOpts::default()));
    }
}
