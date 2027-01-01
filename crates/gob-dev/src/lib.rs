//! `gob-dev`: the generator behind `cargo dev gen` and its GEN001 check mode.
//!
//! Every generated page is a pure function of an inventory registry
//! (rules, config tables, directives, commands, schemas), so adding a rule or
//! knob needs no edit here. [`generate`] builds the files; [`files::apply`]
//! writes them or, in [`Mode::Check`], diffs them against disk.

#![allow(
    clippy::format_push_string,
    reason = "page renderers build markdown with push_str(&format!(..)) for readability"
)]

pub mod bench_ic;
pub mod changes;
pub mod ci;
pub mod ci_fast;
pub mod ecosystem;
pub mod embedded;
pub mod files;
pub mod genrun;
pub mod isolation;
pub mod new_rule;
pub mod out;
pub mod package_includes;
pub mod pages;
pub mod products;
pub mod profile;
pub mod publish;
pub mod registry;
pub mod render;
pub mod test_size;
pub mod vocab;
pub mod wheel;
pub mod wheel_smoke;

use std::path::{Path, PathBuf};

pub use files::{Applied, FilesError, GenFile, Mode, apply};

/// A family of generated files selectable on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
pub enum Kind {
    /// Rule pages and the rule index.
    Rules,
    /// Per-crate `src/rules/mod.rs` indexes of `#[rule]` rules (D107).
    RulesIndex,
    /// The directive reference.
    Directives,
    /// The config reference.
    Config,
    /// Per-product CLI verb tables.
    Cli,
    /// The languages page: adapter extensions and capability matrices.
    Languages,
    /// JSON schemas.
    Schemas,
    /// Parser test inputs extracted from `test_ok` and `test_err` source comments.
    Inline,
    /// Rust modules compiled from the std GRL rules (`packs/std`).
    StdRules,
    /// The documentation index `docs/README.md`: every document with its status header.
    DocsIndex,
    /// The decision log `docs/decisions/README.md`, rendered from `decisions.toml`.
    Decisions,
    /// The crate map `docs/reference/crates.md`: every workspace crate with its description.
    CrateMap,
    /// Per-crate mirrors (`crates/<crate>/embedded`) of the repository files a crate embeds, so its packaged tarball builds.
    Embedded,
    /// The reserved-word list in the grimble LANGUAGE.md, spliced between its `gen:keywords` markers.
    Keywords,
    /// Plan tables spliced into design pages between `gen:plan` markers.
    PlanBlocks,
    /// The vocabulary cheat sheet `docs/reference/vocabulary.md`, read from the keyword and GRL tables.
    Vocab,
    /// Everything above.
    All,
}

/// Why a generation run failed.
#[derive(Debug, thiserror::Error)]
pub enum GenError {
    /// The binary never registered frob's side of the generator.
    #[error("frob product not registered; run the generator through `cargo dev gen` (frob-docgen)")]
    FrobNotRegistered,
    /// The rule registry disagrees with the linked rules, the redirects or the sources.
    #[error(transparent)]
    Registry(#[from] registry::RegistryCheckError),
    /// The per-crate rule indexes could not be generated.
    #[error(transparent)]
    RulesIndex(#[from] render::rules_index::RulesIndexError),
    /// The std GRL rules could not be compiled to Rust.
    #[error(transparent)]
    StdRules(#[from] render::std_rules::StdRulesError),
    /// The documentation index could not be generated.
    #[error(transparent)]
    DocsIndex(#[from] render::docs_index::DocsIndexError),
    /// The decision log could not be generated.
    #[error(transparent)]
    Decisions(#[from] render::decisions::DecisionsError),
    /// The crate map could not be generated.
    #[error(transparent)]
    CrateMap(#[from] render::crate_map::CrateMapError),
    /// The inline parser tests could not be extracted.
    #[error(transparent)]
    Inline(#[from] render::inline::InlineError),
    /// The keyword list could not be spliced.
    #[error(transparent)]
    Keywords(#[from] render::keywords::KeywordsError),
    /// The plan blocks could not be spliced.
    #[error(transparent)]
    PlanBlocks(#[from] render::plan_blocks::PlanBlocksError),
    /// The vocabulary registry could not be built.
    #[error(transparent)]
    Vocab(#[from] vocab::VocabError),
    /// A crate embeds a file outside itself, or a mirrored source is unreadable.
    #[error(transparent)]
    Embedded(Box<embedded::EmbeddedError>),
}

/// Verify the registry before generating: linked rules vs the product list, redirects, sources.
fn verify_registry() -> Result<(), GenError> {
    let indexes: Vec<_> = products::products()
        .into_iter()
        .flat_map(|(_, ix)| ix.iter().copied())
        .collect();
    registry::verify_linked(gob_rules::PRODUCT_CRATES, &indexes)?;
    registry::verify_clis(&products::clis())?;
    Ok(())
}

// frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH
/// Build the files for `kind`, sorted by path; `crates_dir` locates mdtest corpora.
///
/// # Errors
/// [`GenError`] when a generator rejects its inputs (a malformed rule file, a foreign family).
pub fn generate(kind: Kind, crates_dir: &Path) -> Result<Vec<GenFile>, GenError> {
    let frob = products::frob().ok_or(GenError::FrobNotRegistered)?;
    verify_registry()?;
    let mut files = Vec::new();
    let all = kind == Kind::All;
    if all || kind == Kind::Rules {
        files.extend(render::rules::generate(crates_dir));
        // frob:ticket 01M3ZX7DT0J6MRW68P60GAYD3N
        files.extend(render::grl_catalog::generate());
    }
    if all || kind == Kind::RulesIndex {
        files.extend(render::rules_index::generate(crates_dir)?);
    }
    if all || kind == Kind::Inline {
        // frob:ticket 01M47QTW8CA2FD3BQTH2GG2KXR
        let root = crates_dir.parent().unwrap_or(crates_dir);
        files.extend(render::inline::generate(root)?);
    }
    if all || kind == Kind::StdRules {
        // frob:ticket 01M3ZX7HN0YF3SYGVJRT5H07H5
        let root = crates_dir.parent().unwrap_or(crates_dir);
        files.extend(render::std_rules::generate(root)?);
    }
    if all || kind == Kind::DocsIndex {
        // frob:ticket 01M4H0RKJHHWWT0XC17W5JD1VG
        let root = crates_dir.parent().unwrap_or(crates_dir);
        files.extend(render::docs_index::generate(root)?);
    }
    if all || kind == Kind::Decisions {
        // frob:ticket 01M4H0X29ZW591D2AX69V9PQ94
        let root = crates_dir.parent().unwrap_or(crates_dir);
        files.extend(render::decisions::generate(root)?);
    }
    if all || kind == Kind::CrateMap {
        // frob:ticket 01M61MM4Z8F82DCCSZ87BCYC26
        let root = crates_dir.parent().unwrap_or(crates_dir);
        files.extend(render::crate_map::generate(root)?);
    }
    if all || kind == Kind::Keywords {
        // frob:ticket 01M9X5TBWHBR8991E27444GXNY
        let root = crates_dir.parent().unwrap_or(crates_dir);
        files.extend(render::keywords::generate(root, frob.keywords)?);
    }
    if all || kind == Kind::PlanBlocks {
        // frob:ticket 01MB94STEKHW92XV9WKRNA6DT2
        let root = crates_dir.parent().unwrap_or(crates_dir);
        files.extend(render::plan_blocks::generate(root)?);
    }
    if all || kind == Kind::Vocab {
        // frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
        let root = crates_dir.parent().unwrap_or(crates_dir);
        files.extend(render::vocab::generate(root)?);
    }
    if all || kind == Kind::Directives {
        files.extend(render::directives::generate());
    }
    if all || kind == Kind::Config {
        files.extend(render::config::generate());
        files.extend(render::artifacts::generate(
            gob_config::ArtifactFamily::Config,
        ));
    }
    if all || kind == Kind::Cli {
        files.extend(render::cli::generate());
    }
    if all || kind == Kind::Languages {
        // frob:ticket 01M48FXFZMWWZQ233HYSPZ6PP9
        files.extend(render::languages::generate());
    }
    if all || kind == Kind::Schemas {
        files.extend(render::schemas::generate(frob));
        files.extend(render::artifacts::generate(
            gob_config::ArtifactFamily::Schemas,
        ));
    }
    if all || kind == Kind::Embedded {
        // frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH
        let root = crates_dir.parent().unwrap_or(crates_dir);
        let mirrors =
            embedded::generate(root, &files).map_err(|e| GenError::Embedded(Box::new(e)))?;
        files.extend(mirrors);
    }
    for f in &mut files {
        if std::path::Path::new(&f.path)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        {
            f.content = render::with_visible_line(std::mem::take(&mut f.content));
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    tracing::info!(?kind, files = files.len(), "generated");
    Ok(files)
}

/// No enclosing directory holds a `Cargo.toml` with a `[workspace]` table.
#[derive(Debug, thiserror::Error)]
#[error(
    "no Cargo.toml with a [workspace] table found at or above {}",
    gob_path::Shown::with_home(start, None)
)]
pub struct RootError {
    /// Directory the upward search started from.
    pub start: PathBuf,
}

/// Walk up from `start` to the first directory whose `Cargo.toml` has a `[workspace]` table.
///
/// # Errors
/// Returns [`RootError`] when no ancestor of `start` is a workspace root.
pub fn find_workspace_root(start: &Path) -> Result<PathBuf, RootError> {
    for dir in start.ancestors() {
        let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        let is_workspace = text
            .parse::<toml::Table>()
            .is_ok_and(|t| t.contains_key("workspace"));
        if is_workspace {
            tracing::debug!(root = ?dir, "workspace root found");
            return Ok(dir.to_path_buf());
        }
    }
    tracing::error!(start = ?start, "no workspace root found");
    Err(RootError {
        start: start.to_path_buf(),
    })
}

/// Workspace root, resolved at run time from the current directory.
///
/// # Errors
/// Returns [`RootError`] when the current directory is unreadable or outside any workspace.
pub fn workspace_root() -> Result<PathBuf, RootError> {
    let cwd = std::env::current_dir().map_err(|e| {
        tracing::error!(error = %e, "current directory unreadable");
        RootError {
            start: PathBuf::from("."),
        }
    })?;
    find_workspace_root(&cwd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_workspace_root_from_nested_dir() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
        let member = tmp.path().join("crates/x");
        std::fs::create_dir_all(member.join("src/deep")).unwrap();
        std::fs::write(member.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        let found = find_workspace_root(&member.join("src/deep")).unwrap();
        assert_eq!(found, tmp.path());
    }

    #[test]
    fn real_workspace_found_regardless_of_compile_time_path() {
        // Start from this crate's dir; the result must be the live workspace,
        // not a compile-time-baked guess (its generated files are checked by frob-docgen).
        let start = std::env::current_dir().unwrap();
        let root = find_workspace_root(&start).unwrap();
        assert!(root.join("crates/gob-dev/Cargo.toml").is_file());
    }

    #[test]
    fn generate_refuses_without_frob_registered() {
        // This test binary never calls register_frob.
        let err = generate(Kind::Schemas, Path::new("crates")).unwrap_err();
        assert!(matches!(err, GenError::FrobNotRegistered), "{err}");
    }
}
