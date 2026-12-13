//! Inline `style="..."` attributes and `<style>` blocks of the project's HTML pages, as [`Declaration`]s of a
//! [`Bucket::Html`] sheet.
//!
//! The HTML adapter folds each style attribute to a css region of declarations located in the
//! page; [`parse_html_source`] reads them with the stylesheet walker, so a value in a page is
//! judged (COLOR001, SPACE001, ...) and fixed exactly as one in a `.css` file, and every span is
//! a byte offset into the page itself.
//!
//! The walk covers every `.html` and `.htm` file under the project root (ignore files honored,
//! build and vendor directories skipped) except authored `*.scene.html` mockups, which the scene
//! rules own. A page with no `style` text at all is never folded. `<style>` blocks are read too,
//! as stylesheets (their rules, class selectors, media queries and keyframes).

// frob:ticket 01M9PZBY4CNK8WMJD7Q28CG67Z
// frob:ticket 01M9KRRJ6BN7RYQN5Y8BHF1DG2

use std::path::PathBuf;

use crunk_spec::DesignSpec;
use gob_cache::{ArtifactKey, Cache};
use gob_symbols::{Adapter, HtmlAdapter, is_html_path};
use gob_walk::{Digest, FileEntry, LanguageHint, WalkConfig, walk_paths};

use crate::error::IngestError;
use crate::jsx::{NOISE_DIRS, named};
use crate::model::{ParseDiagnostic, Stylesheet};
use crate::parse::{ParsedCss, parse_html_source};

/// Bump when the parsed output changes for the same input; part of the cache key.
const HTML_INGEST_VERSION: u32 = 2;

fn identity(root_font_size: f64) -> String {
    format!(
        "crunk-ingest-html/v{HTML_INGEST_VERSION}/{}/{}/rfs={root_font_size}",
        env!("CARGO_PKG_VERSION"),
        HtmlAdapter.identity()
    )
}

/// What the HTML part of an ingest produced.
#[derive(Debug, Default)]
pub(crate) struct HtmlIngest {
    /// One sheet per page that carries a style attribute, in path order.
    pub sheets: Vec<Stylesheet>,
    /// Unreadable pages and syntax errors.
    pub diagnostics: Vec<ParseDiagnostic>,
}

/// Whether `text` could hold a `style` attribute (any case), so folding the page is worth it.
fn may_have_style(text: &str) -> bool {
    text.as_bytes()
        .windows(5)
        .any(|w| w.eq_ignore_ascii_case(b"style"))
}

/// Ingest the inline styles of the project's HTML pages (or, with `only`, the named ones).
///
/// # Errors
///
/// [`IngestError::Walk`] when the project root cannot be walked.
pub(crate) fn ingest(
    spec: &DesignSpec,
    cache: &Cache,
    only: Option<&[PathBuf]>,
) -> Result<HtmlIngest, IngestError> {
    let root = spec.root.as_path();
    let mut out = HtmlIngest::default();
    if !root.is_dir() {
        return Ok(out);
    }
    let mut exclude: Vec<String> = NOISE_DIRS.iter().map(|d| format!("{d}/")).collect();
    exclude.push(".*/".to_owned());
    // Path-only: each page is read and hashed as bytes below.
    let walked = walk_paths(
        root,
        &WalkConfig {
            exclude,
            ..WalkConfig::default()
        },
    )
    .map_err(|source| IngestError::Walk {
        path: root.to_path_buf(),
        source,
    })?;
    let mut pages: Vec<String> = walked
        .files
        .into_iter()
        .map(|f| f.path)
        .filter(|p| is_html_path(p) && !crate::scene::is_scene_doc_path(p))
        .collect();
    pages.sort();
    let identity = identity(spec.project.root_font_size);
    for relative in pages {
        let path = root.join(&relative);
        if only.is_some_and(|paths| !named(paths, &path)) {
            continue;
        }
        let source = match std::fs::read(&path).map(String::from_utf8) {
            Ok(Ok(text)) => text,
            Ok(Err(_)) => {
                tracing::debug!(path = %path.display(), "html ingest: page is not UTF-8; skipped");
                continue;
            }
            Err(err) => {
                out.diagnostics.push(diagnostic(&path, err.to_string()));
                continue;
            }
        };
        if !may_have_style(&source) {
            continue;
        }
        let digest = Digest::of(source.as_bytes());
        let key = ArtifactKey {
            content_digest: digest.to_string(),
            producer_identity: identity.clone(),
        };
        let cached = cache
            .get_artifact(&key)
            .and_then(|b| serde_json::from_slice::<ParsedCss>(&b).ok());
        let parsed = if let Some(hit) = cached {
            tracing::debug!(path = %path.display(), "html ingest: cache hit");
            hit
        } else {
            let entry = FileEntry {
                path: relative.clone(),
                size: source.len() as u64,
                digest,
                language: LanguageHint::from_path(&relative),
            };
            match parse_html_source(&entry, &source, spec.project.root_font_size) {
                Ok(p) => {
                    if let Ok(bytes) = serde_json::to_vec(&p) {
                        cache.put_artifact(&key, &bytes);
                    }
                    p
                }
                Err(err) => {
                    out.diagnostics.push(diagnostic(&path, err.to_string()));
                    continue;
                }
            }
        };
        if parsed.declarations.is_empty() && parsed.class_selectors.is_empty() {
            continue;
        }
        if !parsed.errors.is_empty() {
            out.diagnostics
                .push(diagnostic(&path, parsed.errors.join("; ")));
        }
        out.sheets.push(Stylesheet {
            component: path.file_stem().map(|s| s.to_string_lossy().into_owned()),
            path,
            bucket: None,
            source,
            declarations: parsed.declarations,
            class_selectors: parsed.class_selectors,
            custom_props: parsed.custom_props,
            orphan_waivers: Vec::new(),
            media_queries: parsed.media_queries,
            keyframes: parsed.keyframes,
            utilities: Vec::new(),
            dynamic_classes: Vec::new(),
        });
    }
    tracing::info!(sheets = out.sheets.len(), "html ingest complete");
    Ok(out)
}

fn diagnostic(path: &std::path::Path, message: String) -> ParseDiagnostic {
    tracing::info!(path = %path.display(), %message, "html ingest: diagnostic");
    ParseDiagnostic {
        path: path.to_path_buf(),
        message,
    }
}
