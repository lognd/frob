//! The authored scene documents (`design/scenes/*.scene.html`) as the SCENE rules read them: each
//! parsed through the scene dialect reader, with its text kept so findings can anchor.

// frob:ticket 01M5H30AMSB0THE4GW322D4K54

use crunk_ingest::scene::{SceneDocProblem, load_scene_docs};
use std::sync::OnceLock;

use crunk_layout::output::LayoutSolve;
use crunk_layout::solve::solve_scene_html;
use crunk_layout::style::TokenMap;
use crunk_layout::text::TextMeasurer;
use crunk_scene::SceneDoc;
use crunk_spec::DesignSpec;
use crunk_tokens::TokenSet;

pub use crunk_ingest::scene::SCENE_DOC_SUFFIX;

/// The project directory holding the authored scene files, relative to the root.
pub const SCENES_DIR: &str = "design/scenes";

// frob:ticket 01M7AV3827P32YDAGDXDVS8CWV
// frob:ticket 01M8MMBF7JKARPK5WK1D7RPZS6
/// The spec's tokens plus every compiling `design/tokens/*.toml` token as the solver's `var()`
/// map (as `crunk render` builds it); empty, with a warning, when the token set cannot be built
/// (TOKENS rules report that).
fn token_map(spec: &DesignSpec) -> TokenMap {
    match TokenSet::from_spec_with_authored(spec) {
        Ok(set) => TokenMap::from_pairs(
            set.css_entries()
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value)),
        ),
        Err(e) => {
            tracing::warn!(error = %e, "token set cannot be built; scenes solve with no tokens");
            TokenMap::new()
        }
    }
}

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
/// The token map of every non-default palette mode: the spec with that mode's palette in place of
/// the base one, run through the same token build, so a mode's colours land under the same
/// `--color-*` names.
fn mode_token_maps(spec: &DesignSpec) -> std::collections::BTreeMap<String, TokenMap> {
    let mut maps = std::collections::BTreeMap::new();
    for mode in crate::mode::modes(spec)
        .into_iter()
        .filter(|m| !m.is_default())
    {
        let mut moded = spec.clone();
        moded.palette = mode
            .palette(spec)
            .into_iter()
            .map(|(name, colour)| (name.to_owned(), colour))
            .collect();
        maps.insert(mode.name.to_string(), token_map(&moded));
    }
    maps
}

/// One scene document that parsed.
#[derive(Debug, Clone)]
pub struct SceneDocFile {
    /// The file, relative to the project root with forward slashes.
    pub path: String,
    /// The file's text, for anchoring findings.
    pub text: String,
    /// The parsed scene.
    pub doc: SceneDoc,
    /// The T1 layout solve, computed on first use.
    solved: OnceLock<Result<LayoutSolve, String>>,
    /// The spec's design tokens, so `var(--token)` in scene styles resolves as `crunk render` does.
    tokens: TokenMap,
}

/// The viewport the SLOP layout tells solve at: a desktop width, where card rows and section
/// bands show.
pub const SOLVE_VIEWPORT: (f32, f32) = (1280.0, 800.0);

impl SceneDocFile {
    /// A scene file whose layout solve has not run yet.
    pub fn new(path: String, text: String, doc: SceneDoc) -> Self {
        Self {
            path,
            text,
            doc,
            solved: OnceLock::new(),
            tokens: TokenMap::new(),
        }
    }

    /// The token map this file's `var()` reads resolve against (the default mode's).
    #[must_use]
    pub fn tokens(&self) -> &TokenMap {
        &self.tokens
    }

    // frob:ticket 01M7AV3827P32YDAGDXDVS8CWV
    /// This file with `tokens` as the map its solves resolve `var()` against.
    #[must_use]
    pub fn with_tokens(mut self, tokens: TokenMap) -> Self {
        self.tokens = tokens;
        self
    }

    // frob:ticket 01M4CXTCXCKKPRDHXEEZ2NK7PP
    // frob:ticket 01M7AV3827P32YDAGDXDVS8CWV
    /// The T1 layout solve at [`SOLVE_VIEWPORT`] with the spec's tokens; `Err` carries why the
    /// scene does not solve (a missing `data-id`, an undefined `var()`), which geometry rules
    /// must report as Unresolved rather than pass.
    ///
    /// # Errors
    /// The reason the scene cannot be solved.
    pub fn solve(&self) -> Result<&LayoutSolve, &str> {
        self.solved
            .get_or_init(|| {
                let solved = self.solve_at(SOLVE_VIEWPORT);
                if let Err(why) = &solved {
                    // frob:ticket 01M8MRHBBA28ZWPCP8D5NQ7YBA
                    // Once per scene: every geometry rule then reports the short form.
                    tracing::warn!(path = %self.path, %why, "scene does not solve at T1; its geometry rules are unresolved");
                }
                solved
            })
            .as_ref()
            .map_err(String::as_str)
    }

    // frob:ticket 01M6Z2SXMWBKP1SS1NPE0MT1GQ
    // frob:ticket 01M7AV3827P32YDAGDXDVS8CWV
    /// A fresh T1 layout solve at `viewport` (width, height) with the spec's tokens, uncached;
    /// `Err` carries why the scene does not solve. RESP001 solves each scene at every breakpoint.
    ///
    /// # Errors
    /// The reason the scene cannot be solved.
    pub fn solve_at(&self, viewport: (f32, f32)) -> Result<LayoutSolve, String> {
        let mut fonts = TextMeasurer::new();
        match solve_scene_html(&self.doc, &self.tokens, viewport, &mut fonts) {
            Ok(solved) => Ok(solved.doc),
            Err(e) => {
                tracing::debug!(path = %self.path, ?viewport, error = %e, "scene does not solve at T1");
                Err(e.to_string())
            }
        }
    }

    // frob:ticket 01M7AV3827P32YDAGDXDVS8CWV
    /// The Unresolved message for a geometry rule when `why` stopped this scene from solving.
    ///
    /// Every geometry rule repeats this per scene, so the cause is cut to its first line and 160
    /// characters; the scene's SCENE rules and a single warning carry the whole cause.
    // frob:ticket 01M8MRHBBA28ZWPCP8D5NQ7YBA
    pub(crate) fn unsolved_message(why: &str) -> String {
        const MAX: usize = 160;
        let first = why.lines().next().unwrap_or(why);
        let cause = match first.char_indices().nth(MAX) {
            Some((cut, _)) => format!("{}...", &first[..cut]),
            None => first.to_owned(),
        };
        format!("scene does not solve at T1, so its layout cannot be judged: {cause}")
    }
}

impl SceneDocFile {
    // frob:ticket 01M6Z15WBQCQDYSHC0HSXJJYWH
    /// Byte offset of the element whose `data-id` is `id`, so a finding anchors on it; 0 when the
    /// scene has no such element.
    pub fn offset_of(&self, id: &str) -> usize {
        self.doc
            .elements
            .iter()
            .find(|e| e.data_id.as_deref() == Some(id))
            .map_or(0, |e| e.offset)
    }

    /// A label for the element that holds byte `offset`: its `data-id`, else its tag, else the
    /// scene itself (the nearest start tag at or before the offset).
    pub fn element_label(&self, offset: usize) -> String {
        // Start tags are in document order, so the holder is the last one at or before `offset`.
        let after = self.doc.elements.partition_point(|e| e.offset <= offset);
        let holder = after
            .checked_sub(1)
            .and_then(|at| self.doc.elements.get(at));
        match holder {
            Some(e) => match &e.data_id {
                Some(id) => format!("data-id '{id}'"),
                None => format!("<{}>", e.tag),
            },
            None => "the scene".to_owned(),
        }
    }
}

impl SceneDocFile {
    // frob:ticket 01M4CXRSYQQW9C6D7K2Q2ZC9QM
    /// The gamepad focus graph of this scene (the GX focus rules' input).
    pub fn focus_graph(&self) -> crunk_layout::FocusGraph {
        crunk_layout::FocusGraph::from_scene(&self.doc)
    }
}

impl SceneDocFile {
    // frob:ticket 01M5HA924E3PTBVH6J8EBXP7XW
    /// The scene name flows refer to: the file name without its `.scene.html` suffix (the screen id).
    pub fn scene_name(&self) -> &str {
        let file = self.path.rsplit('/').next().unwrap_or(&self.path);
        file.strip_suffix(SCENE_DOC_SUFFIX).unwrap_or(file)
    }

    // frob:ticket 01M8MMBWYDB4VEVTWET7T6962H
    /// Where a finding about the whole scene is anchored: its first element, so a `crunk:waive`
    /// comment placed above the scene's markup covers it (offset 0 is the comment itself).
    pub fn anchor(&self) -> usize {
        self.doc.elements.first().map_or(0, |el| el.offset)
    }
}

// frob:ticket 01M5HA924E3PTBVH6J8EBXP7XW
/// The cross-scene focus atlas: every scene's focus graph joined by `host`'s flow transitions;
/// `None` when the host has no scene documents or no flow files.
pub fn focus_atlas<H: crate::CrunkHost + ?Sized>(
    host: &H,
) -> Option<(&SceneDocFacts, crunk_layout::FocusAtlas)> {
    let facts = host.scene_docs()?;
    let flows = host.flows().filter(|f| !f.files.is_empty())?;
    let scenes = facts
        .files
        .iter()
        .map(|f| crunk_layout::AtlasScene {
            name: f.scene_name().to_owned(),
            graph: f.focus_graph(),
        })
        .collect();
    Some((
        facts,
        crunk_layout::FocusAtlas::new(scenes, &flows.transitions()),
    ))
}

// frob:ticket 01M5HA924E3PTBVH6J8EBXP7XW
/// Which focus failure a GX rule reports (GX002 and GX003 share one checker).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusKind {
    /// Focusables or scenes the pad cannot reach (GX002).
    Unreachable,
    /// Focusables or scenes the pad can reach but not leave (GX003).
    Trapped,
}

impl FocusKind {
    fn rule(self) -> &'static str {
        match self {
            Self::Unreachable => "GX002",
            Self::Trapped => "GX003",
        }
    }

    fn nodes(self, graph: &crunk_layout::FocusGraph) -> Vec<usize> {
        match self {
            Self::Unreachable => graph.unreachable(),
            Self::Trapped => graph.traps(),
        }
    }

    fn node_message(self, node: &crunk_layout::FocusNode) -> String {
        let (label, line) = (&node.label, node.line);
        match self {
            Self::Unreachable => format!(
                "{label} (line {line}) cannot be reached by the pad from the default selection: give a neighbour a data-nav-* move to it, or put it in document order inside a focus group"
            ),
            Self::Trapped => format!(
                "{label} (line {line}) is a focus trap: once the pad lands there no move leads back to the default selection; add a data-nav-* move out, or wrap the group"
            ),
        }
    }

    fn scenes(self, atlas: &crunk_layout::FocusAtlas) -> Vec<usize> {
        match self {
            Self::Unreachable => atlas.unreachable_scenes(),
            Self::Trapped => atlas.stranded_scenes(),
        }
    }

    fn scene_message(self, name: &str) -> String {
        match self {
            Self::Unreachable => format!(
                "scene '{name}' cannot be reached by the pad: no flow transition leads to it from an entry scene; add a flow edge into this screen"
            ),
            Self::Trapped => format!(
                "scene '{name}' is a focus trap across screens: the flow leaves it only for scenes that never lead back to an entry; add a flow edge back out"
            ),
        }
    }
}

// frob:ticket 01M5HA924E3PTBVH6J8EBXP7XW
/// Fire the `kind` findings of a GX focus rule, shared by GX002 and GX003: offending focusables of
/// each scene, then offending scenes of the cross-scene atlas.
pub fn focus_findings<H: crate::CrunkHost + ?Sized, R: gob_rules::RuleDecl>(
    host: &H,
    out: &mut gob_rules::Out<'_, R>,
    kind: FocusKind,
) {
    let Some(facts) = host.scene_docs() else {
        return;
    };
    let rule = kind.rule();
    for file in &facts.files {
        let graph = file.focus_graph();
        for n in kind.nodes(&graph) {
            let node = &graph.nodes[n];
            tracing::debug!(path = %file.path, node = %node.label, rule, "focusable flagged");
            out.fire_in(&file.path, node.offset, kind.node_message(node));
        }
    }
    if let Some((facts, atlas)) = focus_atlas(host) {
        for i in kind.scenes(&atlas) {
            let path = &facts.files[i].path;
            tracing::debug!(path = %path, rule, "scene flagged");
            out.fire_in(
                path,
                facts.files[i].anchor(),
                kind.scene_message(&atlas.scenes[i].name),
            );
        }
    }
}

// frob:ticket 01M7HC8V5DNXKG467M2C4WBARE
/// Scenes a flow transition enters that have no focusable control, so the pad arrives with no
/// default selection to land on (the cross-scene half of GX004).
#[must_use]
pub fn blind_arrival_scenes(atlas: &crunk_layout::FocusAtlas) -> Vec<usize> {
    let entered: std::collections::BTreeSet<usize> =
        atlas.links.iter().map(|&(_, to)| to).collect();
    (0..atlas.scenes.len())
        .filter(|i| atlas.scenes[*i].graph.nodes.is_empty() && entered.contains(i))
        .collect()
}

// frob:ticket 01M7HC8V5DNXKG467M2C4WBARE
/// Fire GX004's cross-scene findings: each scene a flow enters that offers nothing to select.
pub fn blind_arrival_findings<H: crate::CrunkHost + ?Sized, R: gob_rules::RuleDecl>(
    host: &H,
    out: &mut gob_rules::Out<'_, R>,
) {
    let Some((facts, atlas)) = focus_atlas(host) else {
        return;
    };
    for i in blind_arrival_scenes(&atlas) {
        let path = &facts.files[i].path;
        tracing::debug!(path = %path, "GX004: flow enters a scene with nothing to select");
        out.fire_in(
            path,
            facts.files[i].anchor(),
            format!(
                "scene '{}' is entered by a flow transition but has no focusable control: the pad arrives with no default selection; add an enabled control marked data-focus-default",
                atlas.scenes[i].name
            ),
        );
    }
}

// frob:ticket 01M7HC8V5DNXKG467M2C4WBARE
/// Fire GX005's cross-scene findings: each flow transition that names a screen no scene renders.
pub fn dangling_transition_findings<H: crate::CrunkHost + ?Sized, R: gob_rules::RuleDecl>(
    host: &H,
    out: &mut gob_rules::Out<'_, R>,
) {
    let (Some((_, atlas)), Some(flows)) = (focus_atlas(host), host.flows()) else {
        return;
    };
    for d in &atlas.dangling {
        let Some(path) = flows.path_of_transition(&d.from, &d.to) else {
            continue;
        };
        tracing::debug!(path, from = %d.from, to = %d.to, "GX005: flow names a missing scene");
        out.fire_in(
            path,
            0,
            format!(
                "flow transition '{}' -> '{}' names a screen no scene renders: add design/scenes/<screen>.scene.html or correct the edge",
                d.from, d.to
            ),
        );
    }
}

/// Every scene document of a project that parsed, sorted by path, and those that did not.
#[derive(Debug, Clone, Default)]
pub struct SceneDocFacts {
    /// The files, in path order.
    pub files: Vec<SceneDocFile>,
    /// The documents that did not load, and duplicate scene names, in path order.
    pub problems: Vec<SceneDocProblem>,
    // frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
    /// The token map of each non-default `[palette.modes.<name>]` mode, so a scene's `var()`
    /// colours can be judged in dark and colour-blind-safe modes too.
    pub mode_tokens: std::collections::BTreeMap<String, TokenMap>,
}

impl SceneDocFacts {
    /// Discover and parse `<root>/design/scenes/**/*.scene.html` through `crunk-ingest`; a missing
    /// directory gives no files, and a file that does not load becomes a [`SceneDocProblem`].
    pub fn load(spec: &DesignSpec) -> Self {
        let loaded = load_scene_docs(&spec.root, SCENES_DIR);
        let tokens = token_map(spec);
        // frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
        let mode_tokens = if loaded.docs.is_empty() {
            std::collections::BTreeMap::new()
        } else {
            mode_token_maps(spec)
        };
        let files = loaded
            .docs
            .into_iter()
            .map(|d| SceneDocFile::new(d.path, d.text, d.doc).with_tokens(tokens.clone()))
            .collect();
        Self {
            files,
            problems: loaded.problems,
            mode_tokens,
        }
    }

    // frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
    /// The token map `file` resolves `var()` against in `mode`: its own for the default mode, the
    /// mode's overlay otherwise (the file's own when the mode has none).
    pub fn tokens_in<'a>(
        &'a self,
        file: &'a SceneDocFile,
        mode: &crate::mode::Mode,
    ) -> &'a TokenMap {
        if mode.is_default() {
            return &file.tokens;
        }
        self.mode_tokens
            .get(mode.name.as_ref())
            .unwrap_or(&file.tokens)
    }

    // frob:ticket 01M8MMBF7JKARPK5WK1D7RPZS6
    /// The custom properties the scene documents read through `var(--name)` in a `<style>` body or
    /// an inline `style` attribute (a `var()` nested in a fallback counts), with the leading `--`.
    pub fn used_vars(&self) -> std::collections::BTreeSet<String> {
        let mut used = std::collections::BTreeSet::new();
        for file in &self.files {
            for decl in &file.doc.declarations {
                let mut rest = decl.value.as_str();
                while let Some(at) = rest.find("var(") {
                    rest = &rest[at + 4..];
                    let name: String = rest
                        .trim_start()
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                        .collect();
                    if name.starts_with("--") && name.len() > 2 {
                        used.insert(name);
                    }
                }
            }
        }
        used
    }

    /// A stable digest of the files' paths and texts, for the repo digest.
    pub fn fingerprint(&self) -> String {
        let mut hasher = blake3::Hasher::new();
        for file in &self.files {
            hasher.update(file.path.as_bytes());
            hasher.update(b"\0");
            hasher.update(file.text.as_bytes());
            hasher.update(b"\0");
        }
        for problem in &self.problems {
            hasher.update(problem.path.as_bytes());
            hasher.update(b"\0");
            hasher.update(problem.message.as_bytes());
            hasher.update(b"\0");
        }
        hasher.finalize().to_hex().to_string()
    }
}
