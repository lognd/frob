//! Repository packs, tier 1 (atoms, callee vocabularies and detector rows): `packs/NAME.toml` for each `local/NAME` in `[packs] enabled`.
//!
//! The minimal slice of the pack loader (packs-and-plugins.md 3.3): the file is parsed for its `[pack]`
//! version, its `[[atom]]` names, its `[[vocab]]` classes and its `[[detector]]` rows (kinds
//! `callee`, `none` and `impossible`; other kinds are logged and left as no detector), and handed to the model rules as a
//! [`PackPin`]. The lock, the other tiers, templates and external packs stay with the full
//! loader. Built-in `grimble/...` packs have no file here and stay unloaded (their atoms are compiled into the registry).

// frob:ticket 01M4FGXVQTN5NJ0JBGWAMVHK82
// frob:ticket 01M4HEMAM737MTY3385G7VKXQ4
// frob:ticket 01M61Y35AKW4QDRE70W6HFQAJ5
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
// frob:ticket 01MAPS0K92B0JKHPTZDZ0NBWHP

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use grimble_capabilities::pack_rules::PackIssue;
use grimble_model::args::ArgKind;
use grimble_model::{PackDetector, PackDetectorKind, PackPin};
use serde::Deserialize;

use crate::config::{PacksTable, blake3_tagged};

/// Directory of repository packs, relative to the repository root.
pub const PACKS_DIR: &str = "packs";

/// The most bytes a pack file may hold; a pack is hand-written data, so a larger file is refused rather than read.
pub const MAX_PACK_BYTES: u64 = 4 * 1024 * 1024;

/// Read the pack file at `path`: a regular file (never a symlink, which could point outside the repository) of at most `cap` bytes.
///
/// # Errors
///
/// An I/O error for a missing, linked, non-regular, oversized or non-UTF-8 file.
fn read_pack(path: &Path, cap: u64) -> std::io::Result<String> {
    if std::fs::symlink_metadata(path)?.is_symlink() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "a pack file may not be a symbolic link",
        ));
    }
    gob_fs::read_regular_capped(path, cap)?.ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "the pack file disappeared")
    })
}

/// What loading the enabled packs produced.
#[derive(Debug, Default)]
pub struct LoadedPacks {
    /// Loaded packs by id, for the model rules.
    pub pins: BTreeMap<String, PackPin>,
    /// Why an enabled pack could not be loaded, by id.
    pub problems: BTreeMap<String, String>,
    /// Enabled ids this build cannot load (external packs, unknown namespaces).
    pub unsupported: Vec<String>,
    /// Provenance by id, `repo:packs/NAME`.
    pub sources: BTreeMap<String, String>,
    /// Enabled ids whose file could not be read (PACK006), in load order.
    pub unavailable: Vec<String>,
    /// Packs read but malformed, as PACK005 issues, in load order.
    pub issues: Vec<PackIssue>,
}

#[derive(Deserialize)]
struct PackFile {
    pack: PackHeader,
    #[serde(default)]
    atom: Vec<AtomRow>,
    #[serde(default)]
    vocab: Vec<VocabRow>,
    #[serde(default)]
    detector: Vec<DetectorRow>,
}

#[derive(Deserialize)]
struct PackHeader {
    version: String,
}

#[derive(Deserialize)]
struct AtomRow {
    name: String,
    /// `none` (the default), `path`, `host`, `name` or `string`: what `may ATOM(\"..\")` constrains.
    #[serde(default)]
    args: Option<String>,
}

#[derive(Deserialize)]
struct VocabRow {
    lang: String,
    class: String,
    #[serde(default)]
    names: Vec<String>,
}

#[derive(Deserialize)]
struct DetectorRow {
    atom: Option<String>,
    #[serde(default)]
    atoms: Option<AtomsSel>,
    lang: Option<String>,
    #[serde(default)]
    langs: Vec<String>,
    kind: String,
    /// The vocabulary class of a `callee` row; defaults to the atom's own name.
    vocab: Option<String>,
    /// The GRL pattern of an `attribute` or `pattern` row.
    #[serde(default)]
    pattern: Option<String>,
    /// The module names of an `import` (or `query`) row.
    #[serde(default)]
    names: Vec<String>,
}

/// `atoms = "*"` or `atoms = [..]` of a detector row.
#[derive(Deserialize)]
#[serde(untagged)]
enum AtomsSel {
    One(String),
    Many(Vec<String>),
}

/// The argument kind each `[[atom]]` row declares through `args`; an unknown value is an error
/// naming the atom. Atoms with `none` or no `args` are left out (they take no arguments).
fn arg_kinds_of(rows: &[AtomRow]) -> Result<BTreeMap<String, ArgKind>, String> {
    let mut out = BTreeMap::new();
    for row in rows {
        let Some(raw) = row.args.as_deref() else {
            continue;
        };
        match ArgKind::from_pack_args(raw) {
            Ok(Some(kind)) => {
                out.insert(row.name.clone(), kind);
            }
            Ok(None) => {}
            Err(why) => return Err(format!("atom `{}`: {why}", row.name)),
        }
    }
    Ok(out)
}

/// The first `[[atom]]` row that names a core registry atom (or an alias of one), as an error text.
///
/// A pack atom is judged by the pack's own `args` kind, and `own::NAME` skips the core argument
/// check (MDL008), so a pack declaring a core name would loosen the grant `may NAME` refuses.
// frob:ticket 01MAPS0K92B0JKHPTZDZ0NBWHP
fn core_name_clash(rows: &[AtomRow]) -> Option<String> {
    rows.iter()
        .find(|r| gob_ir::registry::atom(&r.name).is_some())
        .map(|r| {
            format!(
                "atom `{}` is a core atom name; a pack atom needs its own name",
                r.name
            )
        })
}

/// Expand the detector rows of a pack file into one [`PackDetector`] per `(atom, language)`.
///
/// `atoms = "*"` is every atom of the pack. A `callee` row's names are the union of the `[[vocab]]`
/// rows of its class and language; an `import` (alias `query`) row carries module `names`, and an
/// `attribute` or `pattern` row a GRL `pattern`, both run by the structural scan of CAP001. A row of
/// any other kind, or a structural row with nothing to match, is skipped (the cell stays Unknown).
fn expand_detectors(file: &PackFile, atoms: &BTreeSet<String>) -> Vec<PackDetector> {
    let mut out = Vec::new();
    for row in &file.detector {
        let kind = match row.kind.as_str() {
            "callee" => PackDetectorKind::Callee,
            "none" => PackDetectorKind::None,
            "impossible" => PackDetectorKind::Impossible,
            "import" | "query" => PackDetectorKind::Import,
            "attribute" => PackDetectorKind::Attribute,
            "pattern" => PackDetectorKind::Pattern,
            other => {
                tracing::warn!(
                    kind = other,
                    "pack detector kind is not executable here; no detector"
                );
                continue;
            }
        };
        let patterns: Vec<String> = match kind {
            PackDetectorKind::Import => row.names.clone(),
            PackDetectorKind::Attribute | PackDetectorKind::Pattern => {
                row.pattern.iter().cloned().collect()
            }
            _ => Vec::new(),
        };
        if kind.is_structural() && patterns.is_empty() {
            tracing::warn!(
                ?kind,
                "structural pack detector row has no pattern or names; skipped"
            );
            continue;
        }
        let names_atoms: Vec<String> = match (&row.atom, &row.atoms) {
            (Some(a), _) => vec![a.clone()],
            (None, Some(AtomsSel::One(s))) if s == "*" => atoms.iter().cloned().collect(),
            (None, Some(AtomsSel::One(s))) => vec![s.clone()],
            (None, Some(AtomsSel::Many(v))) => v.clone(),
            (None, None) => {
                tracing::warn!("pack detector row names no atom; skipped");
                continue;
            }
        };
        let langs: Vec<String> = row
            .lang
            .iter()
            .cloned()
            .chain(row.langs.iter().cloned())
            .collect();
        for atom in names_atoms {
            for lang in &langs {
                let class = row.vocab.as_deref().unwrap_or(&atom);
                let names: BTreeSet<String> = if kind == PackDetectorKind::Callee {
                    file.vocab
                        .iter()
                        .filter(|v| v.class == class && &v.lang == lang)
                        .flat_map(|v| v.names.iter().cloned())
                        .collect()
                } else {
                    BTreeSet::new()
                };
                out.push(PackDetector {
                    atom: atom.clone(),
                    lang: lang.clone(),
                    kind,
                    names,
                    patterns: patterns.clone(),
                });
            }
        }
    }
    out
}

// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16
/// Load every enabled `local/NAME` pack of `table` from `<root>/packs/NAME.toml`.
#[allow(
    clippy::disallowed_methods,
    reason = "pack files live under the packs state dir, outside the walk"
)]
pub fn load(root: &Path, table: &PacksTable) -> LoadedPacks {
    let mut out = LoadedPacks::default();
    for id in &table.enabled {
        if id.starts_with("grimble/") {
            tracing::debug!(%id, "built-in pack has no file to load");
            continue;
        }
        if id == crate::websec_pack::NAME {
            tracing::debug!(%id, "built-in GRL pack runs from the binary; it has no file to load");
            continue;
        }
        let Some(name) = id.strip_prefix("local/") else {
            tracing::debug!(%id, "pack namespace is not loadable by this build");
            out.problems.insert(
                id.clone(),
                "this build loads only `local/NAME` packs (atoms in packs/NAME.toml); a rule pack directory or an external pack is not loaded by `check` (project rules/*.grl need no pack: `check` runs them)".to_owned(),
            );
            out.unsupported.push(id.clone());
            continue;
        };
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        {
            tracing::warn!(%id, "pack name is not a plain name, so no file is read");
            out.problems.insert(
                id.clone(),
                format!("`{id}` is not a valid pack name (letters, digits, `_` and `-` only)"),
            );
            out.unavailable.push(id.clone());
            continue;
        }
        let rel = format!("{PACKS_DIR}/{name}.toml");
        let bytes = match read_pack(&root.join(&rel), MAX_PACK_BYTES) {
            Ok(b) => b,
            Err(err) => {
                tracing::warn!(%id, path = %rel, %err, "enabled pack file cannot be read");
                out.problems
                    .insert(id.clone(), format!("`{rel}` cannot be read ({err})"));
                out.unavailable.push(id.clone());
                continue;
            }
        };
        let parsed = toml::from_str::<PackFile>(&bytes).map_err(|e| e.to_string());
        match parsed {
            Ok(file) => {
                let atoms: BTreeSet<String> = file.atom.iter().map(|a| a.name.clone()).collect();
                let arg_kinds = match core_name_clash(&file.atom)
                    .map_or_else(|| arg_kinds_of(&file.atom), Err)
                {
                    Ok(k) => k,
                    Err(why) => {
                        tracing::warn!(%id, path = %rel, %why, "pack atom declares a bad args kind");
                        out.problems
                            .insert(id.clone(), format!("`{rel}` is malformed ({why})"));
                        out.issues.push(PackIssue::Malformed {
                            pack: id.clone(),
                            detail: why,
                        });
                        continue;
                    }
                };
                let detectors = expand_detectors(&file, &atoms);
                tracing::info!(%id, path = %rel, atoms = atoms.len(), detectors = detectors.len(), version = %file.pack.version, "repository pack loaded");
                out.sources
                    .insert(id.clone(), format!("repo:{PACKS_DIR}/{name}"));
                out.pins.insert(
                    id.clone(),
                    PackPin {
                        version: file.pack.version,
                        digest: Some(blake3_tagged(bytes.as_bytes())),
                        atoms,
                        arg_kinds,
                        detectors,
                    },
                );
            }
            Err(why) => {
                tracing::warn!(%id, path = %rel, %why, "pack file is malformed");
                out.problems
                    .insert(id.clone(), format!("`{rel}` is malformed ({why})"));
                out.issues.push(PackIssue::Malformed {
                    pack: id.clone(),
                    detail: why,
                });
            }
        }
    }
    out
}
