//! Per-file extraction and the parallel, cached graph build.

// frob:ticket 01M3Z713F6VY15YSMS15033RN1

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use gob_cache::{ArtifactKey, Cache};
use gob_languages::{ParseLimits, UnresolvedReason};
use gob_walk::{ContentSource, FileEntry};
use rayon::prelude::*;

use crate::adapter::{Adapter, Fidelity, FileInput, Folded, ParseStatus};
use crate::crates::CrateDeps;
use crate::dotnet::MalformedProject;
use crate::fold::{base_file, opaque_file};
use crate::graph::{InputsHasher, LinkCache, SymbolGraph};
use crate::model::FileSymbols;
use crate::registry::adapter_for_entry;
use crate::types::TypeFacts;

// frob:ticket 01M9BHWD69Z3PTGCX962WXJF1E
// frob:ticket 01M9BFKSHJDYGD554H60WQ2V2F
// frob:ticket 01M9BFRZJEESEY3SMD525JP5VE
// frob:ticket 01M44YQSZ3YEXRDW9RKER9HRA2
// frob:ticket 01M43ARXMH7RJ63G8096KKJF80
// frob:ticket 01M47QKSBYX7YFQHV3VVGKB025
// frob:ticket 01M43ARY26XF7A4MSRAZ8V73JM
// frob:ticket 01M43ARXVD5PXP6ZBVFC2F4ZMQ
// frob:ticket 01M47QKT10CG0RSF784EEYTQ0J
// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
// frob:ticket 01M9NWWRCHV3TJEW7XZDB3YMDQ
// frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
// frob:ticket 01M9P4T3XJNKETCRSZ34WM44TW
// frob:ticket 01M9P4T4E34GNJCHY345WVGGZ7
// frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR
/// Bump when extraction output changes for the same input; part of the
/// cache key.
pub const EXTRACTOR_VERSION: u32 = 51;

/// Files read per filter pipeline (building one loads the index and attributes).
const READ_CHUNK: usize = 256;

/// Why a walked file was never read; the gate reads it as a required Unresolved (never a clean pass).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SkipKind {
    /// The content is not valid UTF-8.
    Encoding,
    /// The operating system refused the read.
    Permission,
    /// Any other read failure.
    Io,
    /// The file is over `[check] size_cap`.
    Size,
}

impl SkipKind {
    /// The stable report spelling (`encoding`, `permission`, `io`, `size`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Encoding => "encoding",
            Self::Permission => "permission",
            Self::Io => "io",
            Self::Size => "size",
        }
    }

    /// The kind of a read failure `err`.
    pub fn of_io(err: &std::io::Error) -> Self {
        match err.kind() {
            std::io::ErrorKind::InvalidData => Self::Encoding,
            std::io::ErrorKind::PermissionDenied => Self::Permission,
            _ => Self::Io,
        }
    }
}

/// A walked file the analysis could not read, with the reason (never silently dropped).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedFile {
    /// Path relative to the root, forward-slash separated.
    pub path: String,
    /// The class of failure.
    pub kind: SkipKind,
    /// The error text (decode error, OS error, or size against the cap).
    pub detail: String,
}

// frob:ticket 01M42M1KK02KFZG39CXKAD47SZ
/// Counters from one [`build_graph_with_stats`] run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BuildStats {
    /// Files extracted from source (cache misses).
    pub extracted: usize,
    /// Files served from the cache.
    pub cached: usize,
    /// Files that could not be read (the length of `unreadable`).
    pub skipped: usize,
    /// The unreadable files with their reasons, sorted by path.
    pub unreadable: Vec<SkippedFile>,
    /// Files no adapter claims, folded as one opaque unit each (G19).
    pub opaque: usize,
    // frob:ticket 01M44YQW33GJMXQ8PQBECEBCQ1
    /// Malformed `.csproj` and `.sln` files: their projects are Unresolved, never skipped.
    pub malformed_projects: Vec<MalformedProject>,
}

fn input_of<'a>(entry: &'a FileEntry, digest: &'a str, text_len: usize) -> FileInput<'a> {
    FileInput {
        path: &entry.path,
        digest,
        size: u32::try_from(text_len).unwrap_or(u32::MAX),
    }
}

// frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
/// Folds one file's `text` into its term, scope graph and compatibility view.
///
/// The same path, digest and text fold once per process (see `fold_memo`); later calls get a copy.
///
/// Adapter-less files fold to one opaque unit at F0; `text` is not read for them.
///
/// # Errors
///
/// [`crate::FoldError`] only when an adapter builds an ill-formed term (a bug).
pub fn fold_file(entry: &FileEntry, text: &str) -> Result<Folded, crate::FoldError> {
    let digest = entry.digest.to_string();
    let Some(adapter) = adapter_for_entry(&entry.path, &entry.language) else {
        let size = u32::try_from(entry.size).unwrap_or(u32::MAX);
        let input = FileInput {
            path: &entry.path,
            digest: &digest,
            size,
        };
        tracing::debug!(path = %entry.path, "no adapter for language");
        return opaque_fold(&input);
    };
    let input = input_of(entry, &digest, text.len());
    let key = (
        entry.path.clone(),
        digest.clone(),
        blake3::hash(text.as_bytes()).to_hex().to_string(),
        format!("{:?}", entry.language),
    );
    crate::fold_memo::shared().get_or_fold(key, text.len(), || {
        let tree = adapter.parse(text, &ParseLimits::default());
        adapter.fold(&tree, &input)
    })
}

// frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
/// Error-flow facts for every Rust `fn ... -> Result<T, E>` in `files` (entry plus its text),
/// resolving `E` and `Result` aliases across all the files; non-Rust entries are ignored.
pub fn workspace_rust_error_facts(files: &[(&FileEntry, &str)]) -> Vec<crate::FnErrorFacts> {
    use rayon::prelude::*;
    let adapter = crate::RustAdapter;
    // Parse and fold each file on its own (they share nothing); `collect` keeps the input order,
    // so the linked result is identical to the sequential loop.
    let folded: Vec<_> = files
        .par_iter()
        .filter_map(|(entry, text)| {
            match adapter_for_entry(&entry.path, &entry.language) {
                Some(a) if a.language() == adapter.language() => {}
                _ => return None,
            }
            let digest = entry.digest.to_string();
            let input = input_of(entry, &digest, text.len());
            let tree = adapter.parse(text, &ParseLimits::default());
            match adapter.fold(&tree, &input) {
                Ok(f) => Some((tree, f.file)),
                Err(err) => {
                    tracing::error!(path = %entry.path, %err, "adapter bug: fold failed");
                    None
                }
            }
        })
        .collect();
    tracing::debug!(files = folded.len(), "linking rust error facts");
    let refs: Vec<_> = folded.iter().map(|(t, f)| (t, f)).collect();
    crate::rust::rust_error_facts_linked(&refs)
}

// frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5
/// Error-flow facts for every function of the C and C++ files in `files` (entry plus its text);
/// other entries are ignored and a file that does not fold is logged and left out.
pub fn workspace_c_error_facts(files: &[(&FileEntry, &str)]) -> Vec<crate::UnitErrorFacts> {
    let mut out = Vec::new();
    for (entry, text) in files {
        let cpp = crate::is_cpp_path(&entry.path);
        if !cpp && !crate::is_c_path(&entry.path) {
            continue;
        }
        let digest = entry.digest.to_string();
        let input = input_of(entry, &digest, text.len());
        match crate::c_error_facts(cpp, text, &input) {
            Ok(v) => out.extend(v),
            Err(err) => {
                tracing::error!(path = %entry.path, %err, "adapter bug: c error facts failed");
            }
        }
    }
    out
}

// frob:ticket 01MAF11S3E56MZAKYKVPR1TEYN
/// Error-flow facts for every `def` of the Python files in `files`, never Exact: Python can always raise
/// something the body does not show (`TypeError`, `KeyboardInterrupt`, a descriptor), so `hi` is open.
/// Other entries are ignored and a file that does not fold is logged and left out.
pub fn workspace_python_error_facts(files: &[(&FileEntry, &str)]) -> Vec<crate::UnitErrorFacts> {
    let mut out = Vec::new();
    for (entry, text) in files {
        if !crate::is_python_path(&entry.path) {
            continue;
        }
        let digest = entry.digest.to_string();
        let input = input_of(entry, &digest, text.len());
        match crate::python_error_facts(text, &input) {
            Ok(v) => out.extend(v.into_iter().map(|mut u| {
                open_dynamic(&mut u.facts, "py:dynamic:implicit-errors");
                u
            })),
            Err(err) => {
                tracing::error!(path = %entry.path, %err, "adapter bug: python error facts failed");
            }
        }
    }
    out
}

// frob:ticket 01MAF11S3E56MZAKYKVPR1TEYN
/// Error-flow facts for every throwing unit of the TypeScript and JavaScript files in `files`: a
/// `throw new E(..)` is a raise fact, anything else a thrower may raise stays open; never Exact.
pub fn workspace_typescript_error_facts(
    files: &[(&FileEntry, &str)],
) -> Vec<crate::UnitErrorFacts> {
    let mut out = Vec::new();
    for (entry, text) in files {
        if !crate::is_typescript_path(&entry.path) {
            continue;
        }
        let digest = entry.digest.to_string();
        let input = input_of(entry, &digest, text.len());
        match crate::typescript_error_facts(text, &input) {
            Ok(v) => out.extend(v),
            Err(err) => {
                tracing::error!(path = %entry.path, %err, "adapter bug: typescript error facts failed");
            }
        }
    }
    out
}

// frob:ticket 01MAF11S3E56MZAKYKVPR1TEYN
/// Opens `hi` of `facts` (an Exact answer becomes Bounds) and records why; Unknown stays Unknown.
fn open_dynamic(facts: &mut gob_ir::error_flow::ErrorFacts, reason: &str) {
    use gob_ir::Answer;
    let taken = std::mem::replace(&mut facts.errors, Answer::Unknown);
    facts.errors = match taken {
        Answer::Exact(lo) => Answer::Bounds {
            hi: gob_ir::error_flow::ErrorSet {
                members: lo.members.clone(),
                open: true,
            },
            lo,
        },
        Answer::Bounds { lo, mut hi } => {
            hi.open = true;
            Answer::Bounds { lo, hi }
        }
        other => other,
    };
    facts.reasons.push(reason.to_owned());
}

fn opaque_fold(input: &FileInput<'_>) -> Result<Folded, crate::FoldError> {
    let ext = Path::new(input.path)
        .extension()
        .and_then(gob_path::exact_text)
        .unwrap_or("")
        .to_ascii_lowercase();
    opaque_file(input, &ext)
}

/// Extracts symbols, imports, call sites and references from one file's `text`.
///
/// A file whose language has no adapter yields one opaque unit at F0
/// (`parse_status` is `NotParsed`); an unparsable file yields no symbols with
/// `degraded` set and `parse_status` `Failed`.
pub fn extract_file(entry: &FileEntry, text: &str) -> FileSymbols {
    extract_cacheable(entry, text).0
}

// frob:ticket 01M4D6NHS19AGZS6NV6B077GY9
/// Like [`extract_file`], also saying whether the result is a pure function of the content.
///
/// A parse that timed out depends on machine load and a fold error is an adapter bug that a
/// fix must be able to clear, so neither may be remembered; every other result, degraded
/// (too large, no grammar) or not, may.
fn extract_cacheable(entry: &FileEntry, text: &str) -> (FileSymbols, bool) {
    match fold_file(entry, text) {
        Ok(f) => {
            let file = f.file;
            let cacheable = !matches!(
                &file.parse_status,
                ParseStatus::Failed { reason } if *reason == UnresolvedReason::TimedOut.to_string()
            );
            (file, cacheable)
        }
        Err(err) => {
            tracing::error!(path = %entry.path, %err, "adapter bug: fold failed");
            let digest = entry.digest.to_string();
            let mut out = base_file(&input_of(entry, &digest, text.len()), "");
            out.degraded = true;
            out.fidelity = Fidelity::F0;
            out.parse_status = ParseStatus::Failed {
                reason: err.to_string(),
            };
            (out, false)
        }
    }
}

/// The cache key of a file's symbol view; the path rides in the digest so byte-identical files stay distinct.
pub fn key(entry: &FileEntry, adapter: &dyn Adapter) -> ArtifactKey {
    ArtifactKey {
        content_digest: format!("{}@{}", entry.digest, entry.path),
        producer_identity: adapter.identity(),
    }
}

/// Builds the repository symbol graph for `files` under `root`.
pub fn build_graph(root: &Path, files: &[FileEntry], cache: &Cache) -> SymbolGraph {
    build_graph_with_stats(root, files, cache).0
}

// frob:ticket 01M41ZSWGC86TY3K0NSA8AMNGF
/// Like [`build_graph`], also returning hit/miss counters.
///
/// Per-file artifacts are the serialized [`FileSymbols`] view, keyed by file
/// digest and the adapter identity (name, version, grammar identity). The U term
/// itself is not cached: gob-ir has no serialization yet, so a miss re-folds the
/// file from source.
pub fn build_graph_with_stats(
    root: &Path,
    files: &[FileEntry],
    cache: &Cache,
) -> (SymbolGraph, BuildStats) {
    build_graph_with_stats_typed(root, files, cache, TypeFacts::default())
}

// frob:ticket 01M4CXSWZ95SVDADAB97TYG963
/// Like [`build_graph_with_stats`], weighting Python annotations by checker-derived `facts` (`[types] trust`).
pub fn build_graph_with_stats_typed(
    root: &Path,
    files: &[FileEntry],
    cache: &Cache,
    facts: TypeFacts,
) -> (SymbolGraph, BuildStats) {
    let started = std::time::Instant::now();
    let extracted = AtomicUsize::new(0);
    let cached = AtomicUsize::new(0);
    let unreadable: Mutex<Vec<SkippedFile>> = Mutex::new(Vec::new());
    let opaque = AtomicUsize::new(0);
    // Text is read as git would store it, matching the walk's digests (CRLF checkouts parse as LF).
    let source = ContentSource::locate(root);
    let per_file: Vec<FileSymbols> = files
        .par_chunks(READ_CHUNK)
        .flat_map_iter(|chunk| {
            source.with_reader(|reader| {
                chunk
                    .iter()
                    .filter_map(|entry| {
            let Some(adapter) = adapter_for_entry(&entry.path, &entry.language) else {
                opaque.fetch_add(1, Ordering::Relaxed);
                return Some(extract_file(entry, ""));
            };
            let k = key(entry, adapter);
            if let Some(bytes) = cache.get_artifact(&k) {
                match postcard::from_bytes::<FileSymbols>(&bytes) {
                    Ok(fs) if fs.path == entry.path => {
                        cached.fetch_add(1, Ordering::Relaxed);
                        return Some(fs);
                    }
                    Ok(_) => {
                        tracing::debug!(path = %entry.path, "cached payload is for another path");
                    }
                    Err(err) => {
                        tracing::warn!(path = %entry.path, %err, "cached payload undecodable");
                    }
                }
            }
            let text = match reader.read_text(&entry.path) {
                Ok(t) => t,
                Err(err) => {
                    tracing::warn!(path = %entry.path, %err, "unreadable file; reported as READ001");
                    unreadable
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .push(SkippedFile {
                            path: entry.path.clone(),
                            kind: SkipKind::of_io(&err),
                            detail: err.to_string(),
                        });
                    return None;
                }
            };
            let (fs, cacheable) = extract_cacheable(entry, &text);
            extracted.fetch_add(1, Ordering::Relaxed);
            if !cacheable {
                tracing::debug!(path = %entry.path, "result depends on more than content; not cached");
                return Some(fs);
            }
            match postcard::to_stdvec(&fs) {
                Ok(bytes) => cache.put_artifact(&k, &bytes),
                Err(err) => tracing::warn!(path = %entry.path, %err, "payload not serializable"),
            }
            Some(fs)
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let mut unreadable = unreadable
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    unreadable.sort_by(|a, b| a.path.cmp(&b.path));
    let mut stats = BuildStats {
        extracted: extracted.load(Ordering::Relaxed),
        cached: cached.load(Ordering::Relaxed),
        skipped: unreadable.len(),
        unreadable,
        opaque: opaque.load(Ordering::Relaxed),
        malformed_projects: Vec::new(),
    };
    let per_file_ms = started.elapsed().as_millis();
    tracing::info!(
        extracted = stats.extracted,
        cached = stats.cached,
        skipped = stats.skipped,
        opaque = stats.opaque,
        per_file_ms,
        "symbol extraction done"
    );
    // frob:ticket 01M44YQW33GJMXQ8PQBECEBCQ1
    let mut deps = CrateDeps::new(root);
    let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    stats.malformed_projects = deps.malformed_projects(&paths);
    let link_cache = LinkCache::new(cache, link_inputs(files));
    let graph = SymbolGraph::from_files_with_deps_cached(per_file, &mut deps, facts, &link_cache);
    tracing::info!(
        assemble_ms = started.elapsed().as_millis() - per_file_ms,
        "symbol graph assembled"
    );
    (graph, stats)
}

// frob:ticket 01M4D6NHS19AGZS6NV6B077GY9
/// Digests every walked file (path, content, adapter identity) into the link-cache inputs string.
fn link_inputs(files: &[FileEntry]) -> String {
    let mut inputs = InputsHasher::new();
    for entry in files {
        let identity = adapter_for_entry(&entry.path, &entry.language).map(Adapter::identity);
        inputs.add(
            &entry.path,
            &entry.digest.to_string(),
            identity.as_deref().unwrap_or("opaque"),
        );
    }
    inputs.finish()
}

#[cfg(test)]
mod error_facts_tests {
    use gob_walk::{Digest, LanguageHint};

    use super::*;

    fn entry(path: &str, text: &str) -> FileEntry {
        FileEntry {
            path: path.to_owned(),
            size: text.len() as u64,
            digest: Digest::of(text.as_bytes()),
            language: LanguageHint::from_path(path),
        }
    }

    // frob:ticket 01M68YF34HSMN38Y5MXEDBM1EV
    // frob:tests crates/gob-symbols/src/pipeline.rs::workspace_rust_error_facts
    #[test]
    fn workspace_links_enums_across_rust_files_and_skips_others() {
        let (a, b, c) = (
            "pub enum E { A, B }\n",
            "fn f() -> Result<(), E> { Ok(()) }\n",
            "def g(): pass\n",
        );
        let (ea, eb, ec) = (entry("src/a.rs", a), entry("src/b.rs", b), entry("x.py", c));
        let v = workspace_rust_error_facts(&[(&ea, a), (&eb, b), (&ec, c)]);
        assert_eq!(v.len(), 1, "{v:?}");
        assert!(
            matches!(&v[0].error, gob_ir::error_flow::RustErrorType::ClosedEnum { variants, .. }
            if variants == &["A", "B"])
        );
    }

    // frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
    // frob:tests crates/gob-symbols/src/pipeline.rs::workspace_rust_error_facts
    #[test]
    fn parallel_fold_keeps_the_input_order_and_is_stable() {
        let texts: Vec<String> = (0..40)
            .map(|i| {
                format!("pub enum E{i} {{ A, B }}\nfn f{i}() -> Result<(), E{i}> {{ Ok(()) }}\n")
            })
            .collect();
        let entries: Vec<FileEntry> = texts
            .iter()
            .enumerate()
            .map(|(i, t)| entry(&format!("src/m{i}.rs"), t))
            .collect();
        let files: Vec<(&FileEntry, &str)> = entries
            .iter()
            .zip(&texts)
            .map(|(e, t)| (e, t.as_str()))
            .collect();
        let all = workspace_rust_error_facts(&files);
        assert_eq!(all.len(), 40);
        assert_eq!(all, workspace_rust_error_facts(&files));
        // Folding one file alone gives the same facts as its slot in the whole run.
        for (i, one) in files.iter().enumerate() {
            let alone = workspace_rust_error_facts(std::slice::from_ref(one));
            assert_eq!(alone.len(), 1);
            assert_eq!(alone[0], all[i], "file {i} moved or changed");
        }
    }
}
