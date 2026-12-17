//! crunk as a [`gob_check::Product`]: the design spec and the ingested styles as inputs, the rules
//! of the `product_rules!` list as the rule set.

use std::sync::Arc;

use crunk_ingest::{INGEST_VERSION, ProjectStyles};
use gob_check::{
    CheckError, CollectCx, Collected, FileCheck, NoScope, Product, RepoGroup, RuleSet, Snapshot,
};
use gob_rules::{BoundException, Resolved};
use gob_text::FileInterner;

use crunk_rules::CrunkHost;
use crunk_rules::tailwind::TailwindFacts;
use crunk_spec::DesignSpec;

use crate::{PRODUCT, product_rules};

/// Language tags whose files can carry `crunk:waive` comments (CSS, TS/TSX style props, HTML, C# prefab generators).
const STYLE_TAGS: [&str; 7] = ["css", "tsx", "jsx", "ts", "js", "html", "cs"];

/// Thread-safe facts the pipeline reads for applicability and cache keys (none yet).
#[derive(Debug, Clone, Copy, Default)]
pub struct CrunkShared;

/// Everything crunk's rules read besides the walk: the validated design spec, when `crunk.toml`
/// has one, and the styles ingested under it.
#[derive(Debug, Default)]
pub struct CrunkInputs {
    /// `None` when `crunk.toml` is absent or invalid; the spec rules are then not applicable.
    pub spec: Option<DesignSpec>,
    /// `None` when there is no spec or the ingest could not start (a `css_root` that is a file).
    pub styles: Option<ProjectStyles>,
    /// The Tailwind theme and compiled utilities; `None` when there are no styles to scan.
    pub tailwind: Option<TailwindFacts>,
    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    /// Judged human-review subjects (crunk.md 4.1); `None` when there is no spec.
    pub reviews: Option<crunk_rules::review::ReviewFacts>,
    // frob:ticket 01M4CXR0EQH7WHQSNXCGKXE3V8
    /// The authored `design/tokens/*.toml` files, compiled one by one.
    pub tokens: Option<crunk_rules::token_files::TokenFacts>,
    // frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
    /// The authored `design/scenes/*.scene.json` files, parsed and solved (T1).
    pub scenes: Option<crunk_rules::scene_files::SceneFacts>,
    // frob:ticket 01M5H30AMSB0THE4GW322D4K54
    /// The authored `design/scenes/*.scene.html` files, parsed (the SCENE rules' input).
    pub scene_docs: Option<crunk_rules::scene_docs::SceneDocFacts>,
    // frob:ticket 01M4CXR96GDDX460SZZVAAWD0R
    /// The authored `design/content/*.toml` copy files (the CONTENT rules' input).
    pub content: Option<crunk_rules::content_files::ContentFacts>,
    // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
    /// The authored `design/screens/*.screen.toml` files, parsed (the STATE rules' input).
    pub screens: Option<crunk_rules::screen_files::ScreenFacts>,
    /// The authored `design/components/*.component.toml` files, parsed (the COMP rules' input).
    // frob:ticket 01M4CXR7CHD30VMWHMRD6TTN3F
    pub components: Option<crunk_rules::component_files::ComponentFacts>,
    // frob:ticket 01M7A3AHXFBFA5WT97NRGJWYQ4
    /// Which spec cells have a render in the gallery manifest; `None` when there is no manifest or spec.
    pub renders: Option<crunk_rules::render_ledger::RenderLedger>,
    // frob:ticket 01M7HC8TXG8C5YBWXB8FP71BSA
    /// The authored `design/flows/*.flow.toml` files (cross-scene GX002/GX003's input).
    pub flows: Option<crunk_rules::flow_files::FlowFacts>,
    // frob:ticket 01M912BCVEZBNHAVBT4J83C68P
    /// Today as the run's clock reads it; `None` when no clock was given, which leaves the checks that compare a date (UX009, UX012) silent.
    pub today: Option<gob_time::Day>,
    /// The repository `frob-baseline.toml`; tables of other products' rules never match a crunk finding.
    pub baseline: gob_rules::Baseline,
}

impl CrunkHost for CrunkInputs {
    fn spec(&self) -> Option<&DesignSpec> {
        self.spec.as_ref()
    }

    fn styles(&self) -> Option<&ProjectStyles> {
        self.styles.as_ref()
    }

    fn tailwind(&self) -> Option<&TailwindFacts> {
        self.tailwind.as_ref()
    }

    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    fn reviews(&self) -> Option<&crunk_rules::review::ReviewFacts> {
        self.reviews.as_ref()
    }

    fn tokens(&self) -> Option<&crunk_rules::token_files::TokenFacts> {
        self.tokens.as_ref()
    }

    // frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
    fn scenes(&self) -> Option<&crunk_rules::scene_files::SceneFacts> {
        self.scenes.as_ref()
    }

    // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
    fn screens(&self) -> Option<&crunk_rules::screen_files::ScreenFacts> {
        self.screens.as_ref()
    }
    fn scene_docs(&self) -> Option<&crunk_rules::scene_docs::SceneDocFacts> {
        self.scene_docs.as_ref()
    }
    fn content(&self) -> Option<&crunk_rules::content_files::ContentFacts> {
        self.content.as_ref()
    }

    fn components(&self) -> Option<&crunk_rules::component_files::ComponentFacts> {
        self.components.as_ref()
    }

    // frob:ticket 01M7A3AHXFBFA5WT97NRGJWYQ4
    fn renders(&self) -> Option<&crunk_rules::render_ledger::RenderLedger> {
        self.renders.as_ref()
    }

    // frob:ticket 01M7HC8TXG8C5YBWXB8FP71BSA
    fn flows(&self) -> Option<&crunk_rules::flow_files::FlowFacts> {
        self.flows.as_ref()
    }
}

/// The digest bytes of `value`: its JSON, or when it cannot serialize a marker plus its debug form,
/// so a spec that fails to serialize still changes the digest when it changes and never collapses
/// to an empty contribution that would keep a stale cached result alive.
fn digest_bytes<T: serde::Serialize + std::fmt::Debug>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).unwrap_or_else(|err| {
        tracing::warn!(%err, "digest input does not serialize; digesting its debug form");
        format!("unserializable:{value:?}").into_bytes()
    })
}

/// The host the declared rules judge: crunk's inputs.
fn host<'a>(_: &'a Crunk, snap: &'a Snapshot<Crunk>) -> &'a (dyn CrunkHost + 'static) {
    &snap.inputs
}

/// The waivers of every style-bearing file: the `crunk:waive` comments that carry a reason.
fn waiver_exceptions(snap: &Snapshot<Crunk>) -> Vec<BoundException> {
    let mut bound = Vec::new();
    for entry in snap
        .core
        .entries
        .iter()
        .filter(|e| STYLE_TAGS.contains(&e.language.tag()))
    {
        let Ok(text) = snap.core.text(&entry.path) else {
            tracing::debug!(path = %entry.path, "waivers: cannot read file");
            continue;
        };
        if text.contains("crunk:waive") {
            bound.extend(crunk_rules::waiver::exceptions(&entry.path, &text));
        }
    }
    tracing::debug!(waivers = bound.len(), "crunk waivers bound");
    bound
}

/// The crunk product driving the shared check pipeline.
#[derive(Debug, Clone, Default)]
pub struct Crunk {
    // frob:ticket 01M7AV37ZMX53C3NNTGFA8TB2V
    /// `--static`: never run the project's Tailwind, whatever `[tailwind] engine` says.
    pub static_tailwind: bool,
    // frob:ticket 01M9R5FJNNZG9SGN75075G7HWS
    /// The user trusts this run to execute repository JavaScript (`[tailwind] engine = "node"`).
    pub trust_node_tailwind: bool,
    // frob:ticket 01M912BCVEZBNHAVBT4J83C68P
    /// The clock the date-dependent checks read once per run; `None` gives them no date.
    pub clock: Option<Arc<dyn gob_time::Clock>>,
}

impl Product for Crunk {
    type Shared = CrunkShared;
    type Inputs = CrunkInputs;
    type Scope = NoScope;

    fn name(&self) -> &'static str {
        PRODUCT
    }

    // frob:ticket 01M4FD0EP322SV5ZNXD5SQT8RX
    fn telemetry_dir(&self, root: &std::path::Path) -> std::path::PathBuf {
        // The shared cache dir lives under the git dir, so a check never leaves a file in the worktree.
        gob_cache::shared_dir(root, &self.state_dir())
            .unwrap_or_else(|| root.join(self.state_dir()))
    }

    // frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
    fn collect(&self, cx: &mut CollectCx<'_>) -> Result<Collected<Self>, CheckError> {
        let spec = match crunk_spec::load_spec(&cx.core.root) {
            Ok(spec) => Some(spec),
            Err(err @ crunk_spec::SpecError::Missing { reason: None, .. }) => {
                tracing::info!(%err, "crunk collect: no crunk.toml; spec rules do not apply");
                None
            }
            Err(err) => {
                // The refusal below carries the reason to the caller; logging it as a warning too printed it twice.
                tracing::debug!(%err, "crunk collect: crunk.toml is unusable; the check refuses to run");
                return Err(CheckError::Config(err.into_config_error()));
            }
        };
        let styles = spec.as_ref().and_then(|spec| ingest_styles(spec, cx.cache));
        let tailwind = spec.as_ref().zip(styles.as_ref()).map(|(spec, styles)| {
            crate::tailwind::collect(
                spec,
                styles,
                &self.state_dir(),
                self.static_tailwind,
                self.trust_node_tailwind,
            )
        });
        // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
        let reviews = spec.as_ref().map(|spec| {
            crate::review::gather(spec, &crate::review::GitSignatures::new(&cx.core.root))
        });
        // frob:ticket 01M4CXR0EQH7WHQSNXCGKXE3V8
        let tokens = spec
            .as_ref()
            .map(crunk_rules::token_files::TokenFacts::load);
        // frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
        let scenes = spec
            .as_ref()
            .map(crunk_rules::scene_files::SceneFacts::load);
        // frob:ticket 01M5H30AMSB0THE4GW322D4K54
        let scene_docs = spec
            .as_ref()
            .map(crunk_rules::scene_docs::SceneDocFacts::load);
        // frob:ticket 01M4CXR96GDDX460SZZVAAWD0R
        let content = spec
            .as_ref()
            .map(crunk_rules::content_files::ContentFacts::load);
        // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
        let screens = spec
            .as_ref()
            .map(crunk_rules::screen_files::ScreenFacts::load);
        // frob:ticket 01M4CXR7CHD30VMWHMRD6TTN3F
        let components = spec
            .as_ref()
            .map(crunk_rules::component_files::ComponentFacts::load);
        // frob:ticket 01M7A3AHXFBFA5WT97NRGJWYQ4
        let renders = spec
            .as_ref()
            .and_then(|spec| crate::render_ledger::gather(&cx.core.root, spec));
        // frob:ticket 01M7HC8TXG8C5YBWXB8FP71BSA
        let flows = spec.as_ref().map(crunk_rules::flow_files::FlowFacts::load);
        tracing::debug!(
            flows = flows.as_ref().map_or(0, |f| f.files.len()),
            "crunk collect: flow files gathered"
        );
        let baseline = gob_rules::Baseline::load(&cx.core.root).map_err(|e| {
            tracing::warn!(%e, "crunk collect: frob-baseline.toml is unusable; the check refuses to run");
            CheckError::Config(gob_config::ConfigError::Invalid {
                table: "baseline".to_owned(),
                message: e.to_string(),
            })
        })?;
        let own = crate::select::own_rule_ids();
        baseline
            .check_known("crunk", |id| own.contains(id))
            .map_err(|e| {
                CheckError::Config(gob_config::ConfigError::Invalid {
                    table: "baseline".to_owned(),
                    message: e.to_string(),
                })
            })?;
        Ok(Collected {
            shared: CrunkShared,
            inputs: CrunkInputs {
                spec,
                styles,
                tailwind,
                reviews,
                tokens,
                scenes,
                scene_docs,
                content,
                screens,
                components,
                renders,
                flows,
                today: self.clock.as_ref().map(|clock| clock.today()),
                baseline,
            },
            findings: Vec::new(),
        })
    }

    fn rule_set(&self) -> RuleSet<Self> {
        RuleSet::new().bind(product_rules::rules(), host)
    }

    fn file_checks(&self) -> Vec<Arc<dyn FileCheck<Self>>> {
        vec![Arc::new(crate::ugui::UguiLiteralCheck)]
    }

    fn repo_groups(&self) -> Vec<RepoGroup<Self>> {
        // frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
        vec![
            crate::gx_pack::group(),
            crate::route_a11y::group(),
            crate::design_cycle::group(),
            crate::research_pack::group(),
        ]
    }

    // frob:ticket 01M963JYKB76RNZQQGJC8B7T1C
    fn defers_unknown_only(&self) -> bool {
        // The crunk-web pack's ids are known only once it is compiled (join_external reports them).
        true
    }

    // frob:ticket 01M963JYKB76RNZQQGJC8B7T1C
    fn join_external(
        &self,
        snap: &Snapshot<Self>,
        files: &mut FileInterner,
        _timing: &mut gob_check::Timing,
    ) -> gob_check::External {
        let mut ext = crate::web_pack::external(snap, files);
        ext.warnings.extend(crate::coverage::notes(snap));
        ext
    }

    // frob:ticket 01M9GM7RPAYHGZHXZYWZS82WDW
    fn repo_digest(&self, snap: &Snapshot<Self>) -> Vec<u8> {
        let mut digest = format!(
            "crunk/rules/11/ingest/{INGEST_VERSION}/{}",
            env!("CARGO_PKG_VERSION")
        )
        .into_bytes();
        if let Some(spec) = &snap.inputs.spec {
            digest.extend(digest_bytes(spec));
        }
        if let Some(facts) = &snap.inputs.tailwind {
            digest.extend(facts.fingerprint().into_bytes());
        }
        if let Some(facts) = &snap.inputs.reviews {
            // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
            digest.extend(format!("{facts:?}").into_bytes());
        }
        if let Some(facts) = &snap.inputs.tokens {
            // frob:ticket 01M4CXR0EQH7WHQSNXCGKXE3V8
            digest.extend(facts.fingerprint().into_bytes());
        }
        if let Some(facts) = &snap.inputs.scenes {
            // frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
            digest.extend(facts.fingerprint().into_bytes());
        }
        if let Some(facts) = &snap.inputs.scene_docs {
            // frob:ticket 01M5H30AMSB0THE4GW322D4K54
            digest.extend(facts.fingerprint().into_bytes());
        }
        if let Some(facts) = &snap.inputs.content {
            // frob:ticket 01M4CXR96GDDX460SZZVAAWD0R
            digest.extend(facts.fingerprint().into_bytes());
        }
        if let Some(facts) = &snap.inputs.screens {
            // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
            digest.extend(facts.fingerprint().into_bytes());
        }
        if let Some(facts) = &snap.inputs.components {
            // frob:ticket 01M4CXR7CHD30VMWHMRD6TTN3F
            digest.extend(facts.fingerprint().into_bytes());
        }
        if let Some(ledger) = &snap.inputs.renders {
            // frob:ticket 01M7A3AHXFBFA5WT97NRGJWYQ4
            digest.extend(format!("{ledger:?}").into_bytes());
        }
        if let Some(facts) = &snap.inputs.flows {
            // frob:ticket 01M7HC8TXG8C5YBWXB8FP71BSA
            digest.extend(format!("{facts:?}").into_bytes());
        }
        if let Some(spec) = &snap.inputs.spec {
            // TOKENS001 reads the generated files from disk, outside the walk.
            digest
                .extend(format!("{:?}", crunk_rules::tokens_drift::check(spec).ok()).into_bytes());
        }
        digest.extend(crate::route_a11y::fingerprint(snap));
        digest.extend(crate::design_cycle::fingerprint(snap));
        digest.extend(crate::research_pack::fingerprint(snap));
        digest
    }

    fn bound_exceptions(&self, snap: &Snapshot<Self>) -> Vec<BoundException> {
        waiver_exceptions(snap)
    }

    fn after_exceptions(
        &self,
        snap: &Snapshot<Self>,
        files: &FileInterner,
        _bound: &[BoundException],
        resolved: Resolved,
    ) -> Resolved {
        let findings = match &snap.inputs.spec {
            Some(spec) => crunk_rules::lint::apply(spec, resolved.findings),
            None => resolved.findings,
        };
        // The baseline mutes decided Errors only (Unresolved is never baselined).
        let (findings, baselined) = snap.inputs.baseline.mute(findings, |f| {
            f.span
                .and_then(|s| files.path(s.file))
                .unwrap_or_default()
                .to_owned()
        });
        tracing::info!(baselined = baselined.len(), "crunk baseline applied");
        let mut suppressed = resolved.suppressed;
        suppressed.extend(baselined);
        // frob:ticket 01M96D2ZHW3VDJ5DQM72QVKV13
        let mut findings = findings;
        crate::walked::onto_walked(
            snap,
            files,
            findings
                .iter_mut()
                .chain(suppressed.iter_mut().map(|(f, _)| f)),
        );
        Resolved {
            findings,
            suppressed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Unserializable(u8);

    impl serde::Serialize for Unserializable {
        fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(serde::ser::Error::custom(format!("refused {}", self.0)))
        }
    }

    // frob:tests crates/crunk-check/src/product.rs::digest_bytes
    #[test]
    fn a_value_that_cannot_serialize_still_contributes_its_content() {
        let one = digest_bytes(&Unserializable(1));
        assert!(!one.is_empty());
        assert_ne!(one, digest_bytes(&Unserializable(2)));
    }

    // frob:tests crates/crunk-check/src/product.rs::digest_bytes
    #[test]
    fn a_serializable_value_digests_as_its_json() {
        assert_eq!(digest_bytes(&[1, 2]), b"[1,2]".to_vec());
    }
}

/// The style sheets of the project, or `None` (with a warning) when ingest fails.
// frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
fn ingest_styles(
    spec: &crunk_spec::Spec,
    cache: &gob_check::Cache,
) -> Option<crunk_ingest::Styles> {
    match crunk_ingest::ingest_tree(spec, cache) {
        Ok(ingested) => {
            tracing::info!(
                sheets = ingested.styles.sheets.len(),
                parsed = ingested.stats.parsed,
                cached = ingested.stats.cached,
                "crunk collect: styles ingested"
            );
            Some(ingested.styles)
        }
        Err(err) => {
            tracing::warn!(%err, "crunk collect: ingest failed; style rules do not apply");
            None
        }
    }
}
