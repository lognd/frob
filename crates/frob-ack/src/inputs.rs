//! The inputs every rule and verb reads: graph, directives and lock.

use std::path::{Path, PathBuf};

use gob_cache::{ArtifactKey, Cache};
use gob_directives::frob::{Describes, Doc};
use gob_directives::{Binding, Directive, DirectiveRecord, ScanConfig, Scanner};
use gob_languages::{Language, grammar_identity};
use gob_lock::{LockFile, file_name};
use gob_symbols::{
    Digests, EXTRACTOR_VERSION, FacetDigest, SymbolGraph, Symref, build_graph, extract_file,
};
use gob_text::{FileInterner, Span, TextRange, TextSize};
use gob_ticket_standing::Standings;
use gob_walk::{ContentReader, ContentSource, FileEntry, Roles, WalkConfig, walk};
use serde::{Deserialize, Serialize};

use crate::error::AckError;
use crate::tier::{Policy, policy};
use frob_doc::MovedMap;

/// The product this crate acks for; names `frob.lock` and `.frob/`.
pub const PRODUCT: &str = "frob";

/// The verb text that makes a file worth scanning (cheap prefilter).
const DOC_MARKER: &str = "frob:";

/// Bump when the scan or its binding output changes for the same input; part of the cache key.
const SCAN_VERSION: u32 = 4;

/// One cached `frob:doc` directive of a file, free of interner ids.
#[derive(Serialize, Deserialize)]
struct Stored {
    start: u32,
    end: u32,
    symbol: Symref,
    target: Symref,
}

// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// The cached directives under `key`, or `fresh()` stored there.
fn cached_scan(
    cache: &Cache,
    key: &ArtifactKey,
    fresh: impl FnOnce() -> Vec<Stored>,
) -> Vec<Stored> {
    if let Some(hit) = cache
        .get_artifact(key)
        .and_then(|b| serde_json::from_slice::<Vec<Stored>>(&b).ok())
    {
        return hit;
    }
    let found = fresh();
    put_scan(cache, key, serde_json::to_vec(&found));
    found
}

// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// Store the serialized scan under `key`; a scan that cannot be serialized is simply not cached.
fn put_scan(cache: &Cache, key: &ArtifactKey, bytes: Result<Vec<u8>, serde_json::Error>) {
    if let Ok(bytes) = bytes {
        cache.put_artifact(key, &bytes);
    }
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Scans one file for well-formed `frob:doc` directives (uncached).
///
/// Offsets are into the git-normalized text, the same text the symbol graph was built from.
fn scan_file(
    reader: &mut ContentReader<'_, '_>,
    entry: &FileEntry,
    lang: Option<Language>,
    scanner: &Scanner,
) -> Vec<Stored> {
    let Ok(text) = reader.read_text(&entry.path) else {
        tracing::debug!(path = %entry.path, "unreadable file not scanned for frob:doc");
        return Vec::new();
    };
    if !text.contains(DOC_MARKER) {
        return Vec::new();
    }
    scan_directives(entry, &text, lang, scanner)
        .iter()
        .filter_map(|d| stored_doc(d, &entry.path))
        .collect()
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Every well-formed directive in `text`, scanned with the grammar when there is one.
fn scan_directives(
    entry: &FileEntry,
    text: &str,
    lang: Option<Language>,
    scanner: &Scanner,
) -> Vec<DirectiveRecord> {
    let symbols = extract_file(entry, text);
    let mut ids = FileInterner::new();
    let file = ids.intern(&entry.path);
    // No grammar: scan lexically (same split as frob-check's directive scan).
    let result = match lang {
        Some(lang) => scanner.scan_in(file, lang, text, &symbols),
        None => scanner.scan_unparsed_in(file, text, &symbols),
    };
    result.directives
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The stored `frob:doc` pair of one directive, or `None` when it is not a well-formed doc link.
fn stored_doc(d: &DirectiveRecord, path: &str) -> Option<Stored> {
    let (symbol, target) = doc_pair(&d.namespace, &d.verb, &d.args, &d.bound, path)?;
    Some(Stored {
        start: u32::from(d.span.range.start()),
        end: u32::from(d.span.range.end()),
        symbol,
        target,
    })
}

// frob:ticket 01M4FD0TNGWDEYHP9FHH0RPXYR
/// The (code symbol, doc section) pair of a `frob:doc` or `frob:describes` directive at `path`.
///
/// `frob:doc` binds the annotated symbol to the named section; `frob:describes`
/// sits in a doc and binds the named symbol to the enclosing section (the file
/// when above any heading). Malformed arguments yield `None` (PARSE001 reports them).
pub fn doc_pair(
    namespace: &str,
    verb: &str,
    args: &gob_directives::ArgList,
    bound: &Binding,
    path: &str,
) -> Option<(Symref, Symref)> {
    if namespace != "frob" {
        return None;
    }
    let here = match bound {
        Binding::Symbol(s) => s.clone(),
        Binding::File => Symref::file(path),
    };
    let pair = match verb {
        "doc" => Doc::parse_args(args).ok().map(|doc| (here, doc.target.0)),
        "describes" => Describes::parse_args(args).ok().map(|d| (d.symbol.0, here)),
        _ => return None,
    };
    if pair.is_none() {
        tracing::debug!(
            path,
            verb,
            "malformed doc directive skipped (PARSE001 reports it)"
        );
    }
    pair
}

/// One `frob:doc` directive: a symbol bound to a markdown section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocDirective {
    /// Repo-relative file holding the directive.
    pub file: String,
    /// Where the directive text sits.
    pub span: Span,
    /// The symbol it binds to (the file symref for file-level directives).
    pub symbol: Symref,
    /// The `path#slug` section it names.
    pub target: Symref,
}

/// Graph, directives and lock of one repository state.
pub struct Inputs {
    /// The symbol graph.
    pub graph: SymbolGraph,
    /// The current `frob.lock` (empty when absent).
    pub lock: LockFile,
    /// Every well-formed `frob:doc` directive, in file then source order.
    pub docs: Vec<DocDirective>,
    /// Resolves the `FileId`s inside [`DocDirective::span`].
    pub files: FileInterner,
    /// The `docs/MOVED.toml` relocation map (empty when absent); diagnostics name new places from it.
    pub moved: MovedMap,
    /// The drift tiers, reviewer list and ages DRIFT006 judges against (`Err` when they cannot be read).
    pub drift: Result<Policy, String>,
    /// The time ages are measured to (RFC 3339), taken once at collection.
    pub now: String,
    /// The repository root, where the stored verdicts a row names are read from.
    pub root: PathBuf,
    /// The ledger standing of every ticket a lock row names; `None` when no row names one.
    pub standings: Option<Result<Standings, String>>,
}

/// The digest recorded for a markdown section: blake3 over its sig and body digests.
pub fn section_digest(d: &Digests) -> FacetDigest {
    let mut h = blake3::Hasher::new();
    h.update(d.sig.as_bytes());
    h.update(d.body.as_bytes());
    FacetDigest::from_bytes(*h.finalize().as_bytes())
}

impl Inputs {
    /// Builds the inputs for the repository rooted at `root`.
    ///
    /// The symbol cache lives in `<root>/.frob/`; `.frob/` and `target/` are
    /// never walked.
    ///
    /// # Errors
    ///
    /// [`AckError::Walk`] when the walk fails and [`AckError::Lock`] when
    /// `frob.lock` is malformed.
    pub fn collect(root: &Path) -> Result<Self, AckError> {
        let config = WalkConfig {
            exclude: vec!["/.frob/".to_owned(), "/target/".to_owned()],
            ..WalkConfig::default()
        };
        let walked = walk(root, &config)?;
        // frob:ticket 01M4D6NH5VT2E2ZRRVYMD4XAA7
        let cache = Cache::open_shared(root, ".frob");
        let graph = build_graph(root, &walked.files, &cache);
        let scanner = Scanner::new(&ScanConfig::default());
        let mut files = FileInterner::new();
        let mut docs = Vec::new();
        let roles = Roles::new(&gob_config::ledger_dir(root));
        let source = ContentSource::locate(root);
        source.with_reader(|reader| {
            for entry in &walked.files {
                // frob:ticket 01M43KP0RXKB1DJA8KGJTV288R
                if !roles.role(&entry.path).scans_directives() {
                    continue;
                }
                let lang = Language::detect(&entry.path);
                let key = ArtifactKey {
                    content_digest: entry.digest.to_string(),
                    producer_identity: format!(
                        "frob-ack/doc/v{SCAN_VERSION}/{EXTRACTOR_VERSION}/{}",
                        lang.map_or_else(|| "lexical".to_owned(), grammar_identity)
                    ),
                };
                let found = cached_scan(&cache, &key, || scan_file(reader, entry, lang, &scanner));
                let file = files.intern(&entry.path);
                docs.extend(found.into_iter().map(|s| DocDirective {
                    file: entry.path.clone(),
                    span: Span::new(
                        file,
                        TextRange::new(TextSize::new(s.start), TextSize::new(s.end)),
                    ),
                    symbol: s.symbol,
                    target: s.target,
                }));
            }
        });
        let lock = LockFile::load(&root.join(file_name(PRODUCT)))?;
        let (drift, now) = Self::drift_view(root);
        let standings = Self::standings_view(root, &lock);
        tracing::info!(
            symbols = graph.node_count(),
            docs = docs.len(),
            acks = lock.entries.len(),
            "ack inputs collected"
        );
        Ok(Self {
            graph,
            lock,
            docs,
            files,
            moved: MovedMap::load(root),
            // frob:ticket 01MA5F9DRZ7WHKT0JGXXT3AYNF
            drift,
            now,
            root: root.to_path_buf(),
            standings,
        })
    }

    // frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
    /// The ledger standing of every ticket `lock`'s rows name; `None` when none names one, `Err` when no ledger can be read.
    pub fn standings_view(root: &Path, lock: &LockFile) -> Option<Result<Standings, String>> {
        let wanted: std::collections::BTreeSet<String> = lock
            .entries
            .values()
            .filter_map(|e| e.ticket.clone())
            .collect();
        if wanted.is_empty() {
            return None;
        }
        let branch = gob_config::ledger_branch(root);
        Some(gob_ticket_standing::read(root, &branch, &wanted).map_err(|e| e.to_string()))
    }

    /// The drift policy of the repository at `root` and the time ages are measured to; `Err` when the
    /// `[drift.*]` tables cannot be read (DRIFT006 then fires, never passes).
    pub fn drift_view(root: &Path) -> (Result<Policy, String>, String) {
        (
            policy(root, None).map_err(|e| e.to_string()),
            gob_time::Clock::now(&gob_time::SystemClock).to_string(),
        )
    }

    /// Digest of everything the rules read: the repo-rule cache key component.
    ///
    /// `SymbolGraph::graph_digest` covers structure and sig digests only, so
    /// the body and doc facets, the directives and the lock are folded in.
    pub fn digest(&self) -> String {
        let mut h = blake3::Hasher::new();
        h.update(self.graph.graph_digest().as_bytes());
        let mut recs: Vec<_> = self.graph.records().collect();
        recs.sort_by(|a, b| a.symref.cmp(&b.symref));
        for r in recs {
            h.update(r.symref.to_string().as_bytes());
            h.update(r.digests.body.as_bytes());
            h.update(r.digests.doc.as_bytes());
            h.update(r.digests.attr.as_bytes());
            h.update(r.digests.contract.as_bytes());
        }
        for d in &self.docs {
            h.update(format!("{}|{}|{}\n", d.file, d.symbol, d.target).as_bytes());
        }
        // The lock's Debug form is deterministic (sorted maps) and covers header, entries and flows.
        h.update(format!("{:?}", self.lock).as_bytes());
        // DRIFT006 reads the tiers, and the age of a row only when an age is configured.
        h.update(format!("{:?}", self.drift).as_bytes());
        // A row's stored verdict is read by the tier check, so its bytes are part of the key.
        for v in self
            .lock
            .entries
            .values()
            .filter_map(|e| e.verdict.as_deref())
        {
            let doc = std::fs::read(self.root.join(gob_review::verdict_path(v))).ok();
            h.update(v.as_bytes());
            h.update(blake3::hash(&doc.unwrap_or_default()).as_bytes());
        }
        // GEN001 reads the embedded mirrors and their sources from disk.
        h.update(format!("{:?}", crate::mirror::stale_mirrors(&self.root)).as_bytes());
        // DRIFT007 reads ticket standings, which change with the ledger and not with any file here.
        if self.standings.is_some() {
            h.update(
                format!(
                    "{:?}",
                    gob_ticket_standing::tips(&self.root, &gob_config::ledger_branch(&self.root))
                )
                .as_bytes(),
            );
        }
        if self.drift.as_ref().is_ok_and(|p| {
            p.configured.iter().any(|c| {
                p.class(c)
                    .is_some_and(|c| c.error_after_secs.is_some() || c.warn_after_secs.is_some())
            })
        }) {
            h.update(self.now.get(..10).unwrap_or_default().as_bytes());
        }
        h.finalize().to_hex().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-ack/src/inputs.rs::Inputs
    #[test]
    fn frob_doc_in_a_no_grammar_file_is_collected() {
        let dir = tempfile::tempdir().expect("tempdir");
        let p = dir.path();
        std::fs::write(
            p.join("run.zzz"),
            "# frob:doc docs/g.md#intro\nsetting = 1\n",
        )
        .unwrap();
        std::fs::write(p.join("g.md"), "# Intro\n\nhello\n").unwrap();
        let inputs = Inputs::collect(p).expect("collect");
        assert!(
            inputs.docs.iter().any(|d| d.file == "run.zzz"),
            "{:?}",
            inputs.docs
        );
    }
}
