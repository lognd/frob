//! The host trait crunk's `#[rule]` declarations evaluate against.

// frob:ticket 01M43ATASM383KB9130JY79XVV
// frob:ticket 01M43ATB4X0B56W8T0G8MQFYVM

use crunk_ingest::ProjectStyles;
use crunk_spec::DesignSpec;
use crunk_spec::table::ScreenKind;
use gob_rules::{Out, RuleDecl};

use crate::component_files::{ComponentFacts, ComponentFile};
use crate::content_files::ContentFacts;
use crate::flow_files::FlowFacts;
use crate::render_ledger::RenderLedger;
use crate::review::ReviewFacts;
use crate::scene_docs::SceneDocFacts;
use crate::scene_files::SceneFacts;
use crate::screen_files::{ScreenFacts, ScreenFile};
use crate::tailwind::TailwindFacts;
use crate::token_files::TokenFacts;

/// What a crunk rule may ask of its product: the validated design spec and the ingested styles.
///
/// Both default to `None` (no valid `crunk.toml`, nothing ingested), which is what a rule that
/// reads only a file's text sees. A rule that needs either returns a reason from `inapplicable`
/// when it is absent, so the pipeline counts the skip instead of reporting a clean pass.
pub trait CrunkHost {
    /// The validated `crunk.toml`, when the project has a usable one.
    fn spec(&self) -> Option<&DesignSpec> {
        None
    }

    /// Every ingested stylesheet and JSX source of the project, when ingest ran.
    fn styles(&self) -> Option<&ProjectStyles> {
        None
    }

    /// The Tailwind theme and compiled utilities, when the pipeline collected them (the TW rules'
    /// side input).
    fn tailwind(&self) -> Option<&TailwindFacts> {
        None
    }

    // frob:ticket 01M4CXR0EQH7WHQSNXCGKXE3V8
    /// The authored `design/tokens/*.toml` files, when the pipeline loaded them (the TOKEN rules'
    /// input).
    fn tokens(&self) -> Option<&TokenFacts> {
        None
    }

    // frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
    /// The authored `design/scenes/*.scene.json` files, solved (the LAYOUT and RESP rules' input).
    fn scenes(&self) -> Option<&SceneFacts> {
        None
    }

    // frob:ticket 01M5H30AMSB0THE4GW322D4K54
    /// The authored `design/scenes/*.scene.html` files, parsed (the SCENE rules' input).
    fn scene_docs(&self) -> Option<&SceneDocFacts> {
        None
    }

    // frob:ticket 01M4CXR96GDDX460SZZVAAWD0R
    /// The authored `design/content/*.toml` copy files (the CONTENT rules' input).
    fn content(&self) -> Option<&ContentFacts> {
        None
    }

    // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
    /// The authored `design/screens/*.screen.toml` files (the STATE rules' input).
    fn screens(&self) -> Option<&ScreenFacts> {
        None
    }

    // frob:ticket 01M4CXR7CHD30VMWHMRD6TTN3F
    /// The authored `design/components/*.component.toml` files (the COMP and STATE rules' input).
    fn components(&self) -> Option<&ComponentFacts> {
        None
    }

    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    /// The judged human reviews, when the pipeline gathered them (HUMAN001 and HUMAN002's input).
    fn reviews(&self) -> Option<&ReviewFacts> {
        None
    }

    // frob:ticket 01M5HA924E3PTBVH6J8EBXP7XW
    /// The authored `design/flows/*.flow.toml` files (the scene-to-scene half of GX002 and GX003).
    fn flows(&self) -> Option<&FlowFacts> {
        None
    }

    // frob:ticket 01M5EF4A7DQJQ2SHXYAYCAB73X
    /// The render ledger (which cells have a render), when the pipeline gathered it (STATE004's input).
    fn renders(&self) -> Option<&RenderLedger> {
        None
    }
}

/// Why a rule that reads the spec and the ingested styles cannot run on `host`, if it cannot.
pub fn missing_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    if host.spec().is_none() {
        return Some("no valid crunk.toml".to_owned());
    }
    if host.styles().is_none() {
        return Some("no stylesheets were ingested".to_owned());
    }
    None
}

/// Why a scale rule cannot run on `host`: missing inputs, or `is_empty` says its scale is undeclared.
pub fn missing_scale<H: CrunkHost + ?Sized>(
    host: &H,
    is_empty: impl FnOnce(&DesignSpec) -> bool,
    why: &str,
) -> Option<String> {
    missing_inputs(host).or_else(|| host.spec().is_some_and(is_empty).then(|| why.to_owned()))
}

/// Why a TOKEN rule cannot run on `host`, if it cannot: no valid spec, or no authored token files.
pub fn missing_token_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    if host.spec().is_none() {
        return Some("no valid crunk.toml".to_owned());
    }
    match host.tokens() {
        Some(facts) if !facts.files.is_empty() => None,
        _ => Some("no design/tokens/*.toml files".to_owned()),
    }
}

/// Why a TOKEN rule that also reads the stylesheets cannot run on `host`, if it cannot.
pub fn missing_token_style_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    missing_token_inputs(host).or_else(|| {
        host.styles()
            .is_none()
            .then(|| "no stylesheets were ingested".to_owned())
    })
}

/// How many authored token files `host` carries (the TOKEN rules' subject count).
pub fn token_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    host.tokens().map_or(0, |facts| facts.files.len())
}

// frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
/// Why a LAYOUT or RESP rule cannot run on `host`, if it cannot: no valid spec, or no solved
/// scene files.
pub fn missing_scene_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    if host.spec().is_none() {
        return Some("no valid crunk.toml".to_owned());
    }
    match host.scenes() {
        Some(facts) if !facts.files.is_empty() => None,
        _ => Some("no design/scenes/*.scene.json files".to_owned()),
    }
}

/// How many solved scene files `host` carries (the LAYOUT and RESP rules' subject count).
pub fn scene_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    host.scenes().map_or(0, |facts| facts.files.len())
}

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
/// Why a LAYOUT rule that judges both scene formats cannot run on `host`, if it cannot: no valid
/// spec, or neither `design/scenes/*.scene.html` nor `*.scene.json` files.
pub fn missing_any_scene_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    if host.spec().is_none() {
        return Some("no valid crunk.toml".to_owned());
    }
    (any_scene_subjects(host) == 0)
        .then(|| "no design/scenes/*.scene.html or *.scene.json files".to_owned())
}

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
/// How many scene files of either format `host` carries.
pub fn any_scene_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    scene_doc_subjects(host) + scene_subjects(host)
}

// frob:ticket 01M5H30AMSB0THE4GW322D4K54
/// Why a SCENE rule cannot run on `host`, if it cannot: no valid spec, or no scene files.
pub fn missing_scene_doc_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    if host.spec().is_none() {
        return Some("no valid crunk.toml".to_owned());
    }
    match host.scene_docs() {
        Some(facts) if !facts.files.is_empty() => None,
        _ => Some("no design/scenes/*.scene.html files".to_owned()),
    }
}

// frob:ticket 01M8MMBWYDB4VEVTWET7T6962H
/// Why a gamepad (GX focus) rule cannot run on `host`: it needs scene files, and the project must
/// opt into game UI by declaring a `[game]` table (a web or mobile project with no pad has no
/// focus graph to judge). `[lint] GX = "off"` turns the family off for a project that does.
pub fn missing_gamepad_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    if let Some(why) = missing_scene_doc_inputs(host) {
        return Some(why);
    }
    host.spec()
        .is_none_or(|s| s.game.is_none())
        .then(|| "no [game] table: the project does not target a gamepad".to_owned())
}

// frob:ticket 01M5H30AMSB0THE4GW322D4K54
/// How many parsed scene files `host` carries (the SCENE rules' subject count).
pub fn scene_doc_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    host.scene_docs().map_or(0, |facts| facts.files.len())
}

// frob:ticket 01M5H30AT7FM2BAXCTTDEGWV6J
/// How many scene documents `host` found, loaded or not (SCENE005's subject count).
pub fn scene_doc_load_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    host.scene_docs()
        .map_or(0, |facts| facts.files.len() + facts.problems.len())
}

// frob:ticket 01M7ETK8WHHFV8590QXMH57TRZ
/// Why a rule counting `subjects` cannot run on `host`: no valid spec, or zero subjects (`none`).
pub fn inapplicable_without<H: CrunkHost + ?Sized>(
    host: &H,
    subjects: usize,
    none: &str,
) -> Option<String> {
    if host.spec().is_none() {
        return Some("no valid crunk.toml".to_owned());
    }
    (subjects == 0).then(|| none.to_owned())
}

// frob:ticket 01M4CXR96GDDX460SZZVAAWD0R
/// Why a CONTENT rule that reads the content files cannot run on `host`, if it cannot.
pub fn missing_content_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    if host.spec().is_none() {
        return Some("no valid crunk.toml".to_owned());
    }
    match host.content() {
        Some(facts) if !facts.files.is_empty() => None,
        _ => Some("no design/content/*.toml files".to_owned()),
    }
}

// frob:ticket 01M4CXR96GDDX460SZZVAAWD0R
/// How many parsed content files `host` carries (a content-file rule's subject count).
pub fn content_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    host.content().map_or(0, |facts| facts.files.len())
}

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
// frob:ticket 01M4CXR7CHD30VMWHMRD6TTN3F
/// Why a STATE rule cannot run on `host`, if it cannot: no valid spec, or neither screen nor
/// component files.
pub fn missing_screen_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    if host.spec().is_none() {
        return Some("no valid crunk.toml".to_owned());
    }
    if screen_subjects(host) + component_subjects(host) > 0 {
        return None;
    }
    Some("no design/screens/*.screen.toml or design/components/*.component.toml files".to_owned())
}

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
// frob:ticket 01M4CXR7CHD30VMWHMRD6TTN3F
/// How many screen and component files `host` carries (the STATE rules' subject count).
pub fn state_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    screen_subjects(host) + component_subjects(host)
}

// frob:ticket 01M97W4HAGPCPQ62HX49WJ249H
/// Report each screen of `host` declared as `kind` (spelled `name`) that lacks a state its kind requires.
pub fn fire_screen_states<H: CrunkHost + ?Sized, R: RuleDecl>(
    host: &H,
    out: &mut Out<'_, R>,
    (kind, name): (ScreenKind, &str),
) {
    for file in screen_files(host) {
        if !file.screen.kinds.contains(&kind) {
            continue;
        }
        let missing = file.missing_states(kind);
        if missing.is_empty() {
            continue;
        }
        tracing::debug!(rule = R::DEF.id, path = %file.path, ?missing, "states missing");
        out.fire_in(
            &file.path,
            file.offset_of("kinds"),
            format!(
                "screen '{}' is `{name}` but declares no {} state",
                file.screen.id,
                missing.join(", ")
            ),
        );
    }
}

// frob:ticket 01M97W4HAGPCPQ62HX49WJ249H
/// Report each component of `host` declared as `kind` (spelled `name`) that lacks a state its kind requires.
pub fn fire_component_states<H: CrunkHost + ?Sized, R: RuleDecl>(
    host: &H,
    out: &mut Out<'_, R>,
    (kind, name): (ScreenKind, &str),
) {
    for file in component_files(host) {
        if !file.component.kinds.contains(&kind) {
            continue;
        }
        let missing = file.missing_states(kind);
        if missing.is_empty() {
            continue;
        }
        tracing::debug!(rule = R::DEF.id, path = %file.path, ?missing, "component states missing");
        out.fire_in(
            &file.path,
            file.offset_of("kinds"),
            format!(
                "component '{0}' (node '{0}') is `{name}` but declares no {1} state",
                file.component.name,
                missing.join(", ")
            ),
        );
    }
}

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
/// How many screen files `host` carries.
pub fn screen_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    host.screens().map_or(0, |facts| facts.files.len())
}

// frob:ticket 01M4CXR7CHD30VMWHMRD6TTN3F
/// Why a COMP rule cannot run on `host`, if it cannot: no valid spec, or no component files.
pub fn missing_component_inputs<H: CrunkHost + ?Sized>(host: &H) -> Option<String> {
    if host.spec().is_none() {
        return Some("no valid crunk.toml".to_owned());
    }
    if component_subjects(host) > 0 {
        return None;
    }
    Some("no design/components/*.component.toml files".to_owned())
}

// frob:ticket 01M4CXR7CHD30VMWHMRD6TTN3F
/// How many component files `host` carries (the COMP rules' subject count).
pub fn component_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    host.components().map_or(0, |facts| facts.files.len())
}

/// The component files of `host`, none when it has none.
pub fn component_files<H: CrunkHost + ?Sized>(host: &H) -> &[ComponentFile] {
    host.components().map_or(&[], |facts| &facts.files)
}

/// The screen files of `host`, none when it has none.
pub fn screen_files<H: CrunkHost + ?Sized>(host: &H) -> &[ScreenFile] {
    host.screens().map_or(&[], |facts| &facts.files)
}

// frob:ticket 01M7ETK8WHHFV8590QXMH57TRZ
/// Every design file of `host` that did not load (components, screens, content, flows), in that order.
pub fn design_file_problems<H: CrunkHost + ?Sized>(
    host: &H,
) -> Vec<&crate::file_problem::DesignFileProblem> {
    let components = host.components().map(|f| &f.problems);
    let screens = host.screens().map(|f| &f.problems);
    let content = host.content().map(|f| &f.problems);
    let flows = host.flows().map(|f| &f.problems);
    [components, screens, content, flows]
        .into_iter()
        .flatten()
        .flatten()
        .collect()
}

// frob:ticket 01M7ETK8WHHFV8590QXMH57TRZ
/// How many component, screen, content and flow files `host` carries, loaded or not (SPEC001's subjects).
pub fn design_file_subjects<H: CrunkHost + ?Sized>(host: &H) -> usize {
    let flows = host.flows().map_or(0, |f| f.files.len());
    let loaded = component_subjects(host) + screen_subjects(host) + content_subjects(host) + flows;
    loaded + design_file_problems(host).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Bare;
    impl CrunkHost for Bare {}

    // frob:tests crates/crunk-rules/src/host.rs::component_files
    #[test]
    fn a_host_without_component_facts_has_no_component_files() {
        assert!(component_files(&Bare).is_empty());
    }

    // frob:tests crates/crunk-rules/src/host.rs::screen_files
    #[test]
    fn a_host_without_screen_facts_has_no_screen_files() {
        assert!(screen_files(&Bare).is_empty());
    }
}
