//! Name-based call reach, a supplement to `SymbolGraph::affects`.
//!
//! `gob-symbols` records calls per crate and does not see inside macro
//! invocations, so `assert_eq!(double(2), 4)` and a call from one workspace
//! crate into another leave no edge. This module scans function bodies for
//! `name(` and links the caller to every function of that name, but only when
//! exactly one function in the repository has the name: a unique name is an
//! unambiguous callee, while `new` or `run` would drag in the world. Ambiguous
//! names fall back to the graph's own (per-crate) edges alone.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use gob_ir::engine::EngineVocab;
use gob_symbols::{
    CsharpDynamicCall, SymbolGraph, SymbolKind, SymbolRecord, Symref, csharp_dynamic_calls,
    extract_file,
};

/// The one C# attribute scan, owned by gob-symbols and re-exported for existing callers.
pub use gob_symbols::{leading_attribute_specs, leading_attributes};
use gob_walk::{Digest, FileEntry, LanguageHint};

/// Lazily read file text, shared by the attribute scan and the body scan.
#[derive(Debug)]
pub struct Sources {
    root: PathBuf,
    cache: HashMap<String, Option<String>>,
}

impl Sources {
    /// Sources under the work tree `root`.
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            cache: HashMap::new(),
        }
    }

    // frob:ticket 01M44YQXBGJW1VKDF64YJ5RTJ6
    /// The text of repo-relative `path`, read once, as git would store it when the work tree file has CRLF ends.
    ///
    /// Symbol spans are measured on the git-normalized text (a CRLF checkout of an LF blob parses as LF),
    /// so a raw CRLF read would drift one byte per line and every attribute scan after the first method
    /// would read the wrong place. Only a file holding a `\r` pays for the git read.
    pub fn get(&mut self, path: &str) -> Option<&str> {
        let root = &self.root;
        self.cache
            .entry(path.to_owned())
            .or_insert_with(|| read_one(root, path, None))
            .as_deref()
    }

    // frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
    /// Reads every not yet cached `paths` in parallel, so later [`Self::get`] and [`Self::peek`] calls hit the cache.
    ///
    /// Each file reads exactly as [`Self::get`] reads it; a chunk of files shares one git reader, so a CRLF
    /// checkout opens the repository once per chunk instead of once per file.
    pub fn preload<'a>(&mut self, paths: impl IntoIterator<Item = &'a str>) {
        use rayon::prelude::*;
        let mut want: Vec<&str> = paths
            .into_iter()
            .filter(|p| !self.cache.contains_key(*p))
            .collect();
        want.sort_unstable();
        want.dedup();
        let root = &self.root;
        let read: Vec<(String, Option<String>)> = want
            .par_chunks(PRELOAD_CHUNK)
            .flat_map_iter(|chunk| {
                let source = gob_walk::ContentSource::locate(root);
                source.with_reader(|reader| {
                    chunk
                        .iter()
                        .map(|p| ((*p).to_owned(), read_one(root, p, Some(&mut *reader))))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        self.cache.extend(read);
    }

    // frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
    /// The cached text of `path` without reading: `None` when it was never loaded or cannot be read.
    #[must_use]
    pub fn peek(&self, path: &str) -> Option<&str> {
        self.cache.get(path).and_then(Option::as_deref)
    }
}

/// Files per shared git reader of [`Sources::preload`].
const PRELOAD_CHUNK: usize = 64;

// frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
/// The git-normalized text of `path` under `root`, through `reader` when a file with a `\r` needs git's view.
fn read_one(
    root: &Path,
    path: &str,
    reader: Option<&mut gob_walk::ContentReader<'_, '_>>,
) -> Option<String> {
    let raw = std::fs::read_to_string(root.join(path)).ok()?;
    if !raw.contains('\r') {
        return Some(raw);
    }
    match reader {
        Some(r) => r.read_text(path).ok().or(Some(raw)),
        None => gob_walk::ContentSource::locate(root)
            .with_reader(|r| r.read_text(path))
            .ok()
            .or(Some(raw)),
    }
}

/// Identifiers directly followed by `(` in `body` (calls and method calls, not macros or `fn`/`def` names).
pub fn called_names(body: &str) -> BTreeSet<String> {
    let bytes = body.as_bytes();
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'_' || b.is_ascii_alphabetic() {
            let start = i;
            while i < bytes.len() && (bytes[i] == b'_' || bytes[i].is_ascii_alphanumeric()) {
                i += 1;
            }
            let name = &body[start..i];
            let mut j = i;
            while j < bytes.len() && bytes[j] == b' ' {
                j += 1;
            }
            let before = body[..start].trim_end();
            // frob:ticket 01M43A5MA7GRAACT7E0M525Y1M
            let after_fn = ["fn", "def"].iter().any(|kw| {
                before.strip_suffix(kw).is_some_and(|head| {
                    !head.ends_with(|c: char| c == '_' || c.is_ascii_alphanumeric())
                })
            });
            if bytes.get(j) == Some(&b'(') && !after_fn {
                out.insert(name.to_owned());
            }
        } else {
            i += 1;
        }
    }
    out
}

// frob:ticket 01M9AEK3FSD5DK067ZDN67GMZQ
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Every function that transitively calls (by unique name) one of `seeds`.
pub fn name_callers(
    graph: &SymbolGraph,
    sources: &mut Sources,
    seeds: &BTreeSet<Symref>,
) -> BTreeSet<Symref> {
    let funcs = function_records(graph);
    let count = name_counts(&funcs);
    let callers = callers_by_name(&funcs, sources);
    let found = reach_by_name(seeds, &count, &callers);
    tracing::debug!(
        seeds = seeds.len(),
        found = found.len(),
        "name-based reach computed"
    );
    found
}

/// The function and method records of `graph`.
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
fn function_records(graph: &SymbolGraph) -> Vec<&SymbolRecord> {
    graph
        .records()
        .filter(|r| matches!(r.kind, SymbolKind::Function | SymbolKind::Method))
        .collect()
}

/// Every function reached from `seeds` by following `callers` through names `count` holds once.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn reach_by_name(
    seeds: &BTreeSet<Symref>,
    count: &HashMap<&str, usize>,
    callers: &HashMap<String, Vec<Symref>>,
) -> BTreeSet<Symref> {
    gob_ir::reach::reachable(seeds.iter().cloned(), |s, out| {
        if let Some(name) = s.name()
            && count.get(name).copied() == Some(1)
        {
            out.extend(callers.get(name).into_iter().flatten().cloned());
        }
    })
    .into_iter()
    .collect()
}

/// How many of `funcs` carry each name.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn name_counts<'g>(funcs: &[&'g SymbolRecord]) -> HashMap<&'g str, usize> {
    let mut count: HashMap<&str, usize> = HashMap::new();
    for &r in funcs {
        if let Some(n) = r.symref.name() {
            *count.entry(n).or_default() += 1;
        }
    }
    count
}

/// For each name called in the body of one of `funcs`, the functions whose bodies call it
/// (a function calling its own name is not listed).
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn callers_by_name(funcs: &[&SymbolRecord], sources: &mut Sources) -> HashMap<String, Vec<Symref>> {
    let mut callers: HashMap<String, Vec<Symref>> = HashMap::new();
    for r in funcs {
        let Some(text) = sources.get(r.symref.path()) else {
            continue;
        };
        let range = usize::try_from(u32::from(r.span.start())).unwrap_or(usize::MAX)
            ..usize::try_from(u32::from(r.span.end())).unwrap_or(usize::MAX);
        let Some(body) = text.get(range) else {
            continue;
        };
        for name in called_names(body) {
            if r.symref.name() != Some(name.as_str()) {
                callers.entry(name).or_default().push(r.symref.clone());
            }
        }
    }
    callers
}

/// The base type names in a type header (`class A<T> : B, I where T : C`), last `.` segment, no generics.
fn header_bases(header: &str) -> Vec<String> {
    let header = header.split(" where ").next().unwrap_or(header);
    // Skip the `class Name<T>(primary)` part: the base list starts at the first top-level ':'.
    let mut depth = 0usize;
    let mut colon = None;
    for (i, c) in header.char_indices() {
        match c {
            '<' | '(' => depth += 1,
            '>' | ')' => depth = depth.saturating_sub(1),
            ':' if depth == 0 => {
                colon = Some(i);
                break;
            }
            _ => {}
        }
    }
    let Some(colon) = colon else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut cur = String::new();
    for c in header[colon + 1..].chars().chain(std::iter::once(',')) {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                let name = cur.trim().rsplit('.').next().unwrap_or_default().trim();
                if !name.is_empty() {
                    out.push(name.to_owned());
                }
                cur.clear();
            }
            _ if depth == 0 => cur.push(c),
            _ => {}
        }
    }
    out
}

fn span_range(r: &SymbolRecord) -> std::ops::Range<usize> {
    usize::try_from(u32::from(r.span.start())).unwrap_or(usize::MAX)
        ..usize::try_from(u32::from(r.span.end())).unwrap_or(usize::MAX)
}

/// A C# type as the engine-root scan sees it.
struct TypeInfo {
    bases: Vec<String>,
    attributes: Vec<String>,
}

fn type_info(r: &SymbolRecord, sources: &mut Sources) -> Option<TypeInfo> {
    let text = sources.get(r.symref.path())?;
    let span = text.get(span_range(r))?;
    let (attributes, after) = leading_attributes(span, 0);
    let rest = span.get(after..)?;
    let header = rest.split('{').next().unwrap_or(rest);
    Some(TypeInfo {
        bases: header_bases(header),
        attributes,
    })
}

/// True when `name` derives from an engine base through project-local types.
fn derives_from_engine(
    name: &str,
    local: &HashMap<String, Vec<String>>,
    vocab: &EngineVocab,
    seen: &mut HashSet<String>,
) -> bool {
    if vocab.bases.contains(name) {
        return true;
    }
    if !seen.insert(name.to_owned()) {
        return false;
    }
    local
        .get(name)
        .into_iter()
        .flatten()
        .any(|b| derives_from_engine(b, local, vocab, seen))
}

/// The C# type records of `graph` with their header facts, and the project-local base names by type name.
///
/// The name map merges every part of a `partial` type, so a base declared on one part counts for all.
fn local_types(
    graph: &SymbolGraph,
    sources: &mut Sources,
) -> (HashMap<Symref, TypeInfo>, HashMap<String, Vec<String>>) {
    let mut infos: HashMap<Symref, TypeInfo> = HashMap::new();
    let mut local: HashMap<String, Vec<String>> = HashMap::new();
    for r in graph
        .records()
        .filter(|r| is_cs_record(r) && matches!(r.kind, SymbolKind::Class | SymbolKind::Struct))
    {
        let Some(info) = type_info(r, sources) else {
            continue;
        };
        if let Some(n) = r.symref.name() {
            local
                .entry(n.to_owned())
                .or_default()
                .extend(info.bases.clone());
        }
        infos.insert(r.symref.clone(), info);
    }
    (infos, local)
}

/// True for a record in a `.cs` file.
fn is_cs_record(r: &SymbolRecord) -> bool {
    Path::new(r.symref.path())
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cs"))
}

// frob:ticket 01M44YQY6KR3NCCNGKJ9QK3N9A
/// The C# types deriving from an engine base through project-local bases, partial parts included.
///
/// Nested types do not inherit from their container: only a type's own header counts.
pub fn engine_derived_types(
    graph: &SymbolGraph,
    sources: &mut Sources,
    vocab: &EngineVocab,
) -> BTreeSet<Symref> {
    let (infos, local) = local_types(graph, sources);
    let derived: BTreeSet<Symref> = infos
        .keys()
        .filter(|s| {
            s.name().is_some_and(|n| {
                local
                    .get(n)
                    .into_iter()
                    .flatten()
                    .any(|b| derives_from_engine(b, &local, vocab, &mut HashSet::new()))
            })
        })
        .cloned()
        .collect();
    tracing::debug!(types = derived.len(), "engine-derived types computed");
    derived
}

/// The C# methods the engine calls itself: messages on engine-derived types and attribute entry points.
///
/// A message (`Update`, `OnTriggerEnter`) is a root on a type that derives, through project-local
/// bases, from an engine base, or that carries a type attribute such as `CreateAssetMenu`. A method with
/// a method attribute (`MenuItem`) is a root. The static constructor of a type with a type attribute
/// (`InitializeOnLoad`) is a root.
pub fn engine_roots(
    graph: &SymbolGraph,
    sources: &mut Sources,
    vocab: &EngineVocab,
) -> BTreeSet<Symref> {
    let (infos, local) = local_types(graph, sources);
    let mut roots = BTreeSet::new();
    for r in graph
        .records()
        .filter(|r| is_cs_record(r) && r.kind == SymbolKind::Method)
    {
        let Some(name) = r.symref.name() else {
            continue;
        };
        let parent = r.parent.as_ref().and_then(|p| infos.get(p));
        let engine_type = parent.is_some_and(|t| {
            t.attributes
                .iter()
                .any(|a| vocab.type_attributes.contains(a))
                || t.bases
                    .iter()
                    .any(|b| derives_from_engine(b, &local, vocab, &mut HashSet::new()))
        });
        let mut root = vocab.is_message(name) && engine_type;
        if name == "$cctor" {
            root |= parent.is_some_and(|t| {
                t.attributes
                    .iter()
                    .any(|a| vocab.type_attributes.contains(a))
            });
        }
        if !root && !vocab.method_attributes.is_empty() {
            root = sources
                .get(r.symref.path())
                .and_then(|t| t.get(span_range(r)))
                .is_some_and(|span| {
                    leading_attributes(span, 0)
                        .0
                        .iter()
                        .any(|a| vocab.method_attributes.contains(a))
                });
        }
        if root {
            roots.insert(r.symref.clone());
        }
    }
    tracing::debug!(roots = roots.len(), "engine roots computed");
    roots
}

// frob:ticket 01M5FX89B11DR9HP9QH19GKAYY
/// The dynamic calls the pack vocabulary names in the C# files of `graph`, with the file of each, sorted.
///
/// Each is already an Unresolved call edge in the graph; this names why, so a report can say "the
/// engine resolves a literal method name at run time" instead of an anonymous unresolved call. A file
/// that cannot be read yields nothing, and the empty vocabulary (pack disabled) classifies nothing.
pub fn dynamic_calls(
    graph: &SymbolGraph,
    sources: &mut Sources,
    vocab: &EngineVocab,
) -> Vec<(String, CsharpDynamicCall)> {
    if vocab.is_empty() {
        return Vec::new();
    }
    let paths: BTreeSet<&str> = graph
        .records()
        .filter(|r| is_cs_record(r))
        .map(|r| r.symref.path())
        .collect();
    let mut out = Vec::new();
    for path in paths {
        let Some(text) = sources.get(path) else {
            tracing::debug!(path, "dynamic-call scan skipped an unreadable file");
            continue;
        };
        let entry = FileEntry {
            path: path.to_owned(),
            size: text.len() as u64,
            digest: Digest::of(text.as_bytes()),
            language: LanguageHint::from_path(path),
        };
        let file = extract_file(&entry, text);
        out.extend(
            csharp_dynamic_calls(&file, vocab)
                .into_iter()
                .map(|c| (path.to_owned(), c)),
        );
    }
    tracing::debug!(calls = out.len(), "dynamic calls classified");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_calls_in_macros_and_methods_but_not_definitions_or_macros() {
        let names =
            called_names("fn go() { assert_eq!(double(2), 4); x.triple(); println!(\"hi\"); }");
        assert!(names.contains("double") && names.contains("triple"));
        assert!(!names.contains("assert_eq") && !names.contains("println"));
        assert!(!names.contains("go"), "{names:?}");
    }

    // frob:tests leading_attribute_specs
    // frob:tests leading_attributes
    #[test]
    fn attribute_targets_are_kept_by_the_spec_scan_only() {
        let text = "[field: SerializeField, Foo]\n[NonSerialized] public int X { get; set; }";
        let (specs, end) = leading_attribute_specs(text, 0);
        assert_eq!(
            specs,
            [
                (Some("field".to_owned()), "SerializeField".to_owned()),
                (Some("field".to_owned()), "Foo".to_owned()),
                (None, "NonSerialized".to_owned()),
            ]
        );
        assert_eq!(
            leading_attributes(text, 0).0,
            ["SerializeField", "Foo", "NonSerialized"]
        );
        assert!(text[end..].starts_with("public"));
    }

    // frob:tests engine_roots
    #[test]
    fn header_and_attribute_scans_read_c_sharp_declarations() {
        assert_eq!(
            header_bases("public class A<T> : UnityEngine.MonoBehaviour, IFoo<int> where T : C"),
            ["MonoBehaviour", "IFoo"]
        );
        assert!(header_bases("class Plain").is_empty());
        let (attrs, end) = leading_attributes(
            "[MenuItem(\"A/B\"), Foo.BarAttribute]\n[return: X] static void M() {}",
            0,
        );
        assert_eq!(attrs, ["MenuItem", "Bar", "X"]);
        assert!(end > 0);
    }
}
