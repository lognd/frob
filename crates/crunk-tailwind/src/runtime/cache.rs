//! The result cache: one entry per (Tailwind version, config content) holding every candidate
//! resolved so far, merged on write.
//!
//! A project with hundreds of distinct classes would otherwise spread across hundreds of keys;
//! one universe per config generation keeps a warm run a single read and a single write. The key
//! hashes the config and CSS entry **and the relative files they pull in** (`@import`, `@config`,
//! `import ... from "./x"`, `require("./x")`, to a bounded depth), so regenerating a theme JSON
//! that the config imports invalidates the entry.

// frob:ticket 01M43ARYX61ESX3S9XG1WS0DQ4

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use gob_cache::{ArtifactKey, Cache};
use gob_walk::Digest;
use serde::{Deserialize, Serialize};

use super::model::{ClassResult, TailwindVersion};

/// Producer identity of the universe entries; bump to invalidate every stored entry.
pub const PRODUCER: &str = "crunk-tailwind-runtime/universe-1";

/// How many levels of relative imports the source closure follows.
const MAX_DEPTH: usize = 6;

/// Most bytes read from one source file, for its scan and for the key; a larger file is cut here
/// and its full length joins the key, so growing it still changes the entry.
const MAX_SOURCE_BYTES: u64 = 8 * 1024 * 1024;

/// Extensions tried for an extension-less relative import.
const EXTENSIONS: [&str; 7] = ["", ".ts", ".js", ".mjs", ".cjs", ".json", ".css"];

/// Every candidate resolved so far for one config generation.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Universe {
    /// Results by candidate.
    pub classes: BTreeMap<String, ClassResult>,
}

/// The key of the universe for `version` and the content of `sources` (and what they import).
// frob:ticket 01M9G9P6J49EHY2QJ4SH74WQJJ
pub(crate) fn universe_key(version: TailwindVersion, sources: &[PathBuf]) -> ArtifactKey {
    universe_key_for(super::HELPER_SOURCE, version, sources)
}

/// The key of the universe as produced by the helper program `helper`.
///
/// The helper's own text joins the key: a rebuild that changes what the helper reports (the crate
/// version string is unchanged between local builds) must not be served the old build's results.
/// Hashing the helper is a few kilobytes, where hashing the whole executable would read tens of
/// megabytes on every run.
// frob:ticket 01M9G9P6J49EHY2QJ4SH74WQJJ
fn universe_key_for(helper: &str, version: TailwindVersion, sources: &[PathBuf]) -> ArtifactKey {
    let mut material = Vec::new();
    material.extend_from_slice(PRODUCER.as_bytes());
    material.extend_from_slice(env!("CARGO_PKG_VERSION").as_bytes());
    material.extend_from_slice(Digest::of(helper.as_bytes()).to_string().as_bytes());
    material.extend_from_slice(&version.major().to_le_bytes());
    for path in source_closure(sources) {
        let name = path.to_string_lossy();
        // Length-prefixed fields, so a file boundary cannot be shifted to forge another key.
        material.extend_from_slice(&u64::try_from(name.len()).unwrap_or(u64::MAX).to_le_bytes());
        material.extend_from_slice(name.as_bytes());
        match read_bounded(&path) {
            Ok((bytes, full_len)) => {
                material.extend_from_slice(&full_len.to_le_bytes());
                material.extend_from_slice(&bytes);
            }
            Err(e) => {
                tracing::debug!(path = %path.display(), error = %e, "unreadable cache source hashes as empty");
                material.extend_from_slice(&0_u64.to_le_bytes());
            }
        }
    }
    ArtifactKey {
        content_digest: Digest::of(&material).to_string(),
        producer_identity: PRODUCER.to_owned(),
    }
}

/// Read the universe under `key`; a miss or an undecodable entry is an empty universe.
pub(crate) fn load(cache: &Cache, key: &ArtifactKey) -> Universe {
    cache
        .get_artifact(key)
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Store `universe` under `key` (best effort).
pub(crate) fn store(cache: &Cache, key: &ArtifactKey, universe: &Universe) {
    match serde_json::to_vec(universe) {
        Ok(bytes) => cache.put_artifact(key, &bytes),
        Err(e) => tracing::warn!(error = %e, "cannot encode the tailwind cache entry"),
    }
}

/// The first [`MAX_SOURCE_BYTES`] of `path` and the file's full length.
fn read_bounded(path: &Path) -> std::io::Result<(Vec<u8>, u64)> {
    use std::io::Read as _;
    let file = std::fs::File::open(path)?;
    let full_len = file.metadata()?.len();
    let mut bytes = Vec::new();
    file.take(MAX_SOURCE_BYTES).read_to_end(&mut bytes)?;
    Ok((bytes, full_len))
}

/// `sources` plus every existing relative file they reference, transitively, sorted.
fn source_closure(sources: &[PathBuf]) -> BTreeSet<PathBuf> {
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    let mut frontier: Vec<PathBuf> = sources.to_vec();
    for _ in 0..=MAX_DEPTH {
        let mut next = Vec::new();
        for path in frontier {
            if !seen.insert(path.clone()) {
                continue;
            }
            let Ok((bytes, _)) = read_bounded(&path) else {
                continue;
            };
            let text = String::from_utf8_lossy(&bytes);
            let dir = path.parent().unwrap_or(Path::new("."));
            for spec in relative_specifiers(&text) {
                if let Some(found) = resolve_relative(dir, &spec) {
                    next.push(found);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    seen
}

/// Every quoted string in `text` that starts with `./` or `../`.
pub(crate) fn relative_specifiers(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let q = bytes[i];
        if q == b'"' || q == b'\'' || q == b'`' {
            let start = i + 1;
            if let Some(len) = text[start..].find(q as char) {
                let inner = &text[start..start + len];
                if (inner.starts_with("./") || inner.starts_with("../")) && !inner.contains('\n') {
                    out.push(inner.to_owned());
                }
                i = start + len + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn resolve_relative(dir: &Path, spec: &str) -> Option<PathBuf> {
    let base = dir.join(spec);
    let found = EXTENSIONS
        .iter()
        .map(|ext| PathBuf::from(format!("{}{ext}", base.display())))
        .find(|p| p.is_file())?;
    // Canonical, so `./a`, `./x/../a` and a symlink to it are one file and the closure cannot fan out over spellings.
    Some(gob_fs::canonical(&found).unwrap_or(found))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-tailwind/src/runtime/cache.rs::relative_specifiers
    #[test]
    fn relative_specifiers_find_quoted_relative_paths_only() {
        let text = r#"import t from "./tailwind.theme.json"; const x = require('../a/b'); @import "tailwindcss"; "not/relative""#;
        assert_eq!(
            relative_specifiers(text),
            ["./tailwind.theme.json", "../a/b"]
        );
    }

    // frob:tests crates/crunk-tailwind/src/runtime/cache.rs::universe_key
    #[test]
    fn the_key_changes_when_an_imported_file_changes() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("tailwind.config.ts");
        let theme = dir.path().join("theme.json");
        std::fs::write(&config, "import theme from \"./theme.json\";").unwrap();
        std::fs::write(&theme, "{\"a\":1}").unwrap();
        let before = universe_key(TailwindVersion::V4, std::slice::from_ref(&config));
        std::fs::write(&theme, "{\"a\":2}").unwrap();
        let after = universe_key(TailwindVersion::V4, std::slice::from_ref(&config));
        assert_ne!(before, after);
        let other_version = universe_key(TailwindVersion::V3, std::slice::from_ref(&config));
        assert_ne!(after, other_version);
    }

    // frob:tests crates/crunk-tailwind/src/runtime/cache.rs::universe_key_for
    // frob:ticket 01M9G9P6J49EHY2QJ4SH74WQJJ
    #[test]
    fn the_key_changes_when_the_helper_program_changes() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("tailwind.config.ts");
        std::fs::write(&config, "export default {};").unwrap();
        let sources = std::slice::from_ref(&config);
        let old = universe_key_for("helper v1", TailwindVersion::V4, sources);
        assert_eq!(
            old,
            universe_key_for("helper v1", TailwindVersion::V4, sources)
        );
        assert_ne!(
            old,
            universe_key_for("helper v2", TailwindVersion::V4, sources)
        );
    }

    // frob:tests crates/crunk-tailwind/src/runtime/cache.rs::source_closure
    #[test]
    fn spellings_of_one_import_are_one_file_in_the_closure() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        let config = dir.path().join("tailwind.config.ts");
        std::fs::write(
            &config,
            "import a from \"./theme.json\"; import b from \"./sub/../theme.json\";",
        )
        .unwrap();
        std::fs::write(dir.path().join("theme.json"), "{}").unwrap();
        assert_eq!(source_closure(std::slice::from_ref(&config)).len(), 2);
    }

    // frob:tests crates/crunk-tailwind/src/runtime/cache.rs::read_bounded
    #[test]
    fn a_read_returns_the_whole_file_length_with_the_bytes_read() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.json");
        std::fs::write(&file, b"{\"a\":1}").unwrap();
        assert_eq!(read_bounded(&file).unwrap(), (b"{\"a\":1}".to_vec(), 7));
    }
}
