//! Gathers the [`RenderLedger`] STATE004 reads from the gallery manifest (`gallery/manifest.json`).

// frob:ticket 01M7A3AHXFBFA5WT97NRGJWYQ4

use std::collections::HashMap;
use std::path::Path;

use crunk_gallery::manifest::{self, Manifest};
use crunk_rules::render_ledger::RenderLedger;
use crunk_spec::DesignSpec;

/// Where the gallery keeps its manifest, relative to the project root (the `crunk gallery` default).
pub const MANIFEST_PATH: &str = "gallery/manifest.json";

/// The most bytes of the manifest that are read; a larger (or non-regular) file is unreadable.
const MAX_MANIFEST_BYTES: u64 = 16 * 1024 * 1024;

/// The ledger for `spec` from the manifest under `root`; `None` when no manifest exists yet.
///
/// An unreadable or invalid manifest yields a ledger whose `unreadable` says why, so STATE004
/// reports it as unresolved rather than as every cell missing.
pub fn gather(root: &Path, spec: &DesignSpec) -> Option<RenderLedger> {
    let path = root.join(MANIFEST_PATH);
    let text = match gob_fs::read_regular_capped(&path, MAX_MANIFEST_BYTES) {
        Ok(Some(text)) => text,
        Ok(None) => {
            tracing::info!(path = %path.display(), "render ledger: no gallery manifest; STATE004 does not apply");
            return None;
        }
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "render ledger: manifest unreadable");
            return Some(unreadable(format!("cannot read {MANIFEST_PATH}: {e}")));
        }
    };
    Some(match manifest::parse(&text) {
        Ok(manifest) => from_manifest(&manifest, spec),
        Err(e) => {
            tracing::warn!(error = %e, "render ledger: manifest invalid");
            unreadable(format!("{MANIFEST_PATH}: {e}"))
        }
    })
}

/// Whether the entry that covers a cell holds a render, for the first exact-state row and the
/// first any-state (v1) row of one screen and platform.
#[derive(Default)]
struct Coverage<'a> {
    exact: HashMap<&'a str, bool>,
    any_state: Option<bool>,
}

/// The ledger of `spec`'s cells that `manifest` holds a render for (a v1 row covers every state).
///
/// The rows are indexed once by screen and platform, so the cost is linear in rows plus cells;
/// the verdict per cell is that of [`Manifest::find`] (an exact state wins over a v1 wildcard).
pub fn from_manifest(manifest: &Manifest, spec: &DesignSpec) -> RenderLedger {
    let mut index: HashMap<(&str, &str), Coverage<'_>> = HashMap::new();
    for e in &manifest.entries {
        let cover = index
            .entry((e.screen.as_str(), e.platform.as_str()))
            .or_default();
        let rendered = e.render.is_some();
        match &e.state {
            Some(state) => {
                cover.exact.entry(state.as_str()).or_insert(rendered);
            }
            None => {
                cover.any_state.get_or_insert(rendered);
            }
        }
    }
    let mut ledger = RenderLedger::default();
    for (screen, state, platform) in spec.cell_triples() {
        let rendered = index
            .get(&(screen.as_str(), platform.as_str()))
            .and_then(|c| c.exact.get(state.as_str()).copied().or(c.any_state));
        if rendered == Some(true) {
            ledger.record(&screen, &state, &platform);
        }
    }
    tracing::debug!(cells = ledger.rendered.len(), "render ledger gathered");
    ledger
}

fn unreadable(why: String) -> RenderLedger {
    RenderLedger {
        unreadable: Some(why),
        ..RenderLedger::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> DesignSpec {
        let dir = tempfile::tempdir().expect("tempdir");
        let preset = crunk_spec::presets::preset("default").expect("preset");
        let platform = "\n[[platform]]\nid = \"desk\"\nrenderer = \"web\"\nengine = \"chromium\"\nviewport = { width = 1280, height = 800 }\n";
        std::fs::write(dir.path().join("crunk.toml"), format!("{preset}{platform}"))
            .expect("write");
        crunk_spec::load_spec(dir.path()).expect("spec")
    }

    // frob:tests crates/crunk-check/src/render_ledger.rs::gather
    #[test]
    fn missing_manifest_gathers_no_ledger_and_bad_one_is_unreadable() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = spec();
        assert!(gather(dir.path(), &spec).is_none());
        std::fs::create_dir_all(dir.path().join("gallery")).expect("mkdir");
        std::fs::write(dir.path().join(MANIFEST_PATH), "not json").expect("write");
        let ledger = gather(dir.path(), &spec).expect("ledger");
        assert!(ledger.unreadable.is_some());
    }

    // frob:tests crates/crunk-check/src/render_ledger.rs::gather
    #[test]
    fn a_manifest_that_is_not_a_regular_file_is_unreadable_not_a_panic() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join(MANIFEST_PATH)).expect("mkdir");
        let ledger = gather(dir.path(), &spec()).expect("ledger");
        assert!(ledger.unreadable.is_some());
    }

    // frob:tests crates/crunk-check/src/render_ledger.rs::from_manifest
    #[test]
    fn an_exact_state_row_wins_over_a_wildcard_row_like_find() {
        let dir = tempfile::tempdir().expect("tempdir");
        let preset = crunk_spec::presets::preset("default").expect("preset");
        let toml = format!(
            "{preset}
[[platform]]
id = \"desk\"
renderer = \"web\"
engine = \"chromium\"
viewport = {{ width = 1280, height = 800 }}

[[screen]]
id = \"home\"
entry = \"/\"
[[screen.states]]
id = \"default\"
[[screen.states]]
id = \"empty\"
"
        );
        std::fs::write(dir.path().join("crunk.toml"), toml).expect("write");
        let spec = crunk_spec::load_spec(dir.path()).expect("spec");
        let row = |state: &str| {
            serde_json::json!({"screen": "home", "state": state, "platform": "desk",
             "render": {"path": "a.png", "sha256": "0".repeat(64)}})
        };
        let doc = serde_json::json!({"version": 3, "cells": [row("default"), row("empty")]});
        let mut manifest = manifest::parse(&doc.to_string()).expect("parse");
        manifest.entries[0].render = None;
        manifest.entries[1].state = None;
        let ledger = from_manifest(&manifest, &spec);
        assert!(!ledger.has("home", "default", "desk"));
        assert!(ledger.has("home", "empty", "desk"));
        assert!(
            manifest
                .find("home", "default", "desk")
                .is_some_and(|e| e.render.is_none())
        );
    }

    // frob:tests crates/crunk-check/src/render_ledger.rs::from_manifest
    #[test]
    fn only_cells_with_a_render_are_recorded() {
        let spec = spec();
        let triples = spec.cell_triples();
        let Some((screen, state, platform)) = triples.first().cloned() else {
            return;
        };
        let doc = serde_json::json!({"version": 3, "cells": [
            {"screen": screen, "state": state, "platform": platform,
             "render": {"path": "a.png", "sha256": "0".repeat(64)}}
        ]});
        let manifest = manifest::parse(&doc.to_string()).expect("parse");
        let ledger = from_manifest(&manifest, &spec);
        assert!(ledger.has(&screen, &state, &platform));
        assert_eq!(ledger.rendered.len(), 1);
        assert!(
            from_manifest(
                &Manifest {
                    version: 3,
                    entries: vec![]
                },
                &spec
            )
            .rendered
            .is_empty()
        );
    }
}
