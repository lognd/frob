//! `render --engine solve`: write one layout-solve JSON per `(screen, state, platform)` cell.
//!
//! Scenes are `design/scenes/<screen>.<state>.scene.html`, falling back to
//! `design/scenes/<screen>.scene.html` for every state of the screen. Each cell is solved by the
//! T1 driver ([`crunk_layout::solve::solve_scene_html`]) at its platform's viewport with the
//! spec's design tokens, and written to `<out>/<screen>/<state>/<platform>.layout.json`. Cells
//! are solved on `--jobs` worker threads but always reported and written in cell order, so the
//! output is identical for every `--jobs` value. `--engine browser` ([`crate::render_browser`])
//! needs the `gallery` feature and exits 2 with `E-GALLERY-NOT-BUILT` and the remedy in the default
//! build. `Plan` and `solve_all` are shared with `snapshot`.

// frob:ticket 01M5XCWYMSEMEQPNZ7EFHHY9Z7

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crunk_layout::solve::solve_scene_html;
use crunk_layout::style::TokenMap;
use crunk_layout::text::TextMeasurer;
use crunk_spec::DesignSpec;
use crunk_spec::model::RendererParams;
use crunk_tokens::TokenSet;
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use schemars::JsonSchema;
use serde::Serialize;

use crate::PRODUCT;

/// Default directory `render` writes under, relative to the project root.
const DEFAULT_OUT: &str = ".crunk/render";
/// Default directory holding the scene files, relative to the project root.
pub(crate) const DEFAULT_SCENES: &str = "design/scenes";

/// Solve the scenes of the selected cells and write their layout-solve JSON.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "render",
    next = "snapshot",
    topic = "menu",
    example = "render --screen home",
    product = "crunk",
    idempotent = true,
    exits(ok, negative, refused, usage, internal)
)]
pub struct Render {
    engine: String,
    out: String,
    select: SelectArgs,
}

/// Which cells to act on, where the scenes live and how many workers solve them.
#[derive(Debug, Clone, Default, clap::Args)]
#[command(about = None, long_about = None)]
pub(crate) struct SelectArgs {
    #[arg(long, value_name = "SCREEN", help = "Only this screen")]
    pub screen: Option<String>,
    #[arg(long, value_name = "STATE", help = "Only this state id")]
    pub state: Option<String>,
    #[arg(long, value_name = "PLATFORM", help = "Only this platform")]
    pub platform: Option<String>,
    #[arg(
        long,
        value_name = "DIR",
        default_value = DEFAULT_SCENES,
        help = "Scene directory, relative to the project root"
    )]
    pub scenes: String,
    #[arg(
        long,
        value_name = "N",
        help = "Worker threads (default: available cores); output order never depends on it"
    )]
    pub jobs: Option<usize>,
}

/// `render` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct RenderArgs {
    #[arg(
        long,
        value_name = "ENGINE",
        default_value = "solve",
        value_parser = ["solve", "browser"],
        help = "solve (the scene solver) or browser (needs the gallery feature)"
    )]
    engine: String,
    #[arg(
        long,
        value_name = "DIR",
        default_value = DEFAULT_OUT,
        help = "Output directory, relative to the project root"
    )]
    out: String,
    #[command(flatten)]
    select: SelectArgs,
}

/// One written layout-solve file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RenderedCell {
    /// Screen id.
    pub screen: String,
    /// State id.
    pub state: String,
    /// Platform id.
    pub platform: String,
    /// The file written, relative to the project root.
    pub path: String,
    /// Nodes in the solve.
    pub nodes: usize,
    /// The screenshot, relative to the project root (`--engine browser` only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub png: Option<String>,
    /// Lowercase hex SHA-256 of the screenshot (`--engine browser` only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// The browser boxes in the layout-solve shape, relative to the project root (`--engine browser` only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boxes: Option<String>,
}

/// Output of `render`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RenderData {
    /// The engine that ran.
    pub engine: String,
    /// Files written, in cell order.
    pub cells: Vec<RenderedCell>,
}

/// One `(screen, state, platform)` cell with its scene file and viewport.
#[derive(Debug, Clone)]
pub(crate) struct Item {
    pub screen: String,
    pub state: String,
    pub platform: String,
    pub scene: PathBuf,
    pub viewport: (f32, f32),
}

/// A solved cell: the canonical JSON text and its node count.
#[derive(Debug, Clone)]
pub(crate) struct Solved {
    pub json: String,
    pub nodes: usize,
}

/// Everything needed to solve the selected cells.
#[derive(Debug)]
pub(crate) struct Plan {
    pub root: PathBuf,
    /// The loaded spec, for the browser engine.
    #[cfg(feature = "gallery")]
    pub spec: DesignSpec,
    pub tokens: TokenMap,
    pub items: Vec<Item>,
    pub jobs: usize,
    /// Cells skipped with the reason (platforms without a viewport).
    pub skipped: Vec<String>,
}

fn usage(message: String) -> CliError {
    tracing::info!(%message, "render: usage error");
    CliError::Usage(message)
}

fn refusal(code: &str, message: impl Into<String>) -> Refusal {
    Refusal::new(code, RefusalClass::GuardNeedsAction, message)
}

// frob:ticket 01M9PTHPVGRNGWDG3SPRPFHRNA
/// Why no cell is wanted: names the missing part (no `[[platform]]`, no screens, or the filters
/// that matched nothing) and where each lives, so the message is a remedy rather than a dead end.
fn no_cell_reason(spec: &DesignSpec, select: &SelectArgs) -> String {
    let base = "no (screen, state, platform) cell matches the filters";
    if spec.screens.is_empty() {
        return format!(
            "{base}: the project declares no screens; add one with `crunk design new screen NAME` (design/screens/NAME.screen.toml) or a `[[screen]]` table in crunk.toml"
        );
    }
    if spec.platforms.is_empty() {
        return format!(
            "{base}: crunk.toml declares no `[[platform]]`, and a cell is a screen state on a platform; add a `[[platform]]` table, then put each scene in {}/<screen>.<state>.scene.html",
            select.scenes
        );
    }
    let filters: Vec<String> = [
        ("--screen", &select.screen),
        ("--state", &select.state),
        ("--platform", &select.platform),
    ]
    .into_iter()
    .filter_map(|(flag, v)| v.as_ref().map(|v| format!("{flag} {v}")))
    .collect();
    if filters.is_empty() {
        format!("{base}: no screen applies to any declared platform (check `applies_to`)")
    } else {
        format!(
            "{base} ({}); run `crunk design show` to list the cells",
            filters.join(", ")
        )
    }
}

/// The `(screen, state, platform)` triples of `spec` passing `select`, in declaration order.
fn triples(spec: &DesignSpec, select: &SelectArgs) -> Vec<(String, String, String)> {
    let keep = |want: &Option<String>, have: &str| want.as_deref().is_none_or(|w| w == have);
    spec.cell_triples()
        .into_iter()
        .filter(|(screen, state, platform)| {
            keep(&select.screen, screen)
                && keep(&select.state, state)
                && keep(&select.platform, platform)
        })
        .collect()
}

/// The scene file for a screen state under `dir`, state-specific first.
fn scene_for(dir: &Path, screen: &str, state: &str) -> Option<PathBuf> {
    [
        dir.join(format!("{screen}.{state}.scene.html")),
        dir.join(format!("{screen}.scene.html")),
    ]
    .into_iter()
    .find(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file()))
}

/// Refuse a project-relative directory option that is absolute, climbs with `..`, or passes
/// through an existing symbolic link, so a write or read stays inside `root`.
pub(crate) fn confine_rel(root: &Path, flag: &str, rel: &str) -> Result<(), CliError> {
    use std::path::Component;
    let mut here = root.to_path_buf();
    for part in Path::new(rel).components() {
        match part {
            Component::Normal(name) => here.push(name),
            Component::CurDir => {}
            _ => {
                return Err(usage(format!(
                    "{flag} must be a path inside the project root (no absolute path, no `..`)"
                )));
            }
        }
        if std::fs::symlink_metadata(&here).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(usage(format!(
                "{flag} passes through a symbolic link, which is not followed"
            )));
        }
    }
    Ok(())
}

// frob:ticket 01M8MMBF7JKARPK5WK1D7RPZS6
/// The spec's tokens plus every compiling `design/tokens/*.toml` token, as scenes read them.
fn token_map(spec: &DesignSpec) -> Result<TokenMap, Refusal> {
    let set = TokenSet::from_spec_with_authored(spec).map_err(|e| {
        refusal("E-TOKENS", e.to_string())
            .with_remedy("rename one of the colliding entries in crunk.toml")
    })?;
    Ok(TokenMap::from_pairs(
        set.css_entries()
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value)),
    ))
}

/// Locate the project root, load its spec and build the token map.
fn load(ctx: &Context) -> Result<(PathBuf, DesignSpec, TokenMap), Refusal> {
    let root = gob_product::workspace::locate_root(PRODUCT, &ctx.cwd);
    let spec = crunk_spec::load_spec(&root).map_err(|e| {
        tracing::info!(error = %e, "render: spec did not load");
        refusal(
            "E-SPEC",
            format!("crunk.toml is not a valid design spec: {e}"),
        )
        .with_remedy("fix crunk.toml as described, then rerun")
    })?;
    let tokens = token_map(&spec)?;
    Ok((root, spec, tokens))
}

#[allow(clippy::cast_precision_loss)]
/// The viewport of `platform` in pixels, or `None` when it is not a web platform.
fn viewport_for(spec: &DesignSpec, platform: &str) -> Option<(f32, f32)> {
    match spec.platforms.get(platform).map(|p| &p.params) {
        Some(RendererParams::Web(w)) => Some((w.viewport.width as f32, w.viewport.height as f32)),
        _ => None,
    }
}

/// The usage hint naming a screen/state that has no scene file and the paths tried.
fn missing_scene_hint(select: &SelectArgs, screen: &str, state: &str) -> String {
    format!(
        "screen '{screen}' state '{state}' has no scene file (expected {d}/{screen}.{state}.scene.html or {d}/{screen}.scene.html); add one of those files or narrow the run with --screen/--state",
        d = select.scenes
    )
}

/// How one wanted cell resolved: a renderable item, a missing-scene hint, or a skip note.
enum Resolved {
    Item(Item),
    Missing(String),
    Skipped(String),
}

/// Resolve one wanted cell against its scene file and platform viewport.
fn resolve_cell(
    dir: &Path,
    spec: &DesignSpec,
    select: &SelectArgs,
    (screen, state, platform): (String, String, String),
) -> Resolved {
    let Some(scene) = scene_for(dir, &screen, &state) else {
        return Resolved::Missing(missing_scene_hint(select, &screen, &state));
    };
    let Some(viewport) = viewport_for(spec, &platform) else {
        tracing::info!(%screen, %state, %platform, "render: platform has no viewport, skipped");
        return Resolved::Skipped(format!(
            "{screen}/{state} on {platform}: platform has no viewport, skipped"
        ));
    };
    Resolved::Item(Item {
        screen,
        state,
        platform,
        scene,
        viewport,
    })
}

/// Pair each wanted cell with its scene file and viewport; cells on viewport-less platforms are skipped.
fn resolve_items(
    root: &Path,
    spec: &DesignSpec,
    select: &SelectArgs,
    wanted: Vec<(String, String, String)>,
) -> Result<(Vec<Item>, Vec<String>), CliError> {
    let dir = root.join(&select.scenes);
    let mut items = Vec::new();
    let mut missing = Vec::new();
    let mut skipped = Vec::new();
    for cell in wanted {
        match resolve_cell(&dir, spec, select, cell) {
            Resolved::Item(item) => items.push(item),
            Resolved::Missing(hint) if !missing.contains(&hint) => missing.push(hint),
            Resolved::Missing(_) => {}
            Resolved::Skipped(note) => skipped.push(note),
        }
    }
    if !missing.is_empty() {
        return Err(usage(missing.join("; ")));
    }
    Ok((items, skipped))
}

/// Load the spec and resolve the cells `select` names into a [`Plan`].
///
/// # Errors
///
/// Exit 3 when the spec or its tokens do not load; exit 2 when no cell matches or a selected
/// screen has no scene file (the message names it and the paths tried).
pub(crate) fn plan(ctx: &Context, select: &SelectArgs) -> Result<Plan, CliError> {
    let (root, spec, tokens) = load(ctx)?;
    confine_rel(&root, "--scenes", &select.scenes)?;
    let wanted = triples(&spec, select);
    if wanted.is_empty() {
        return Err(usage(no_cell_reason(&spec, select)));
    }
    let (items, skipped) = resolve_items(&root, &spec, select, wanted)?;
    let jobs = select
        .jobs
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from))
        .clamp(1, items.len().max(1));
    tracing::info!(cells = items.len(), jobs, "render: plan ready");
    Ok(Plan {
        root,
        #[cfg(feature = "gallery")]
        spec,
        tokens,
        items,
        jobs,
        skipped,
    })
}

/// Solve one cell: parse its scene, solve at its viewport, serialize canonically.
fn solve_one(item: &Item, tokens: &TokenMap, fonts: &mut TextMeasurer) -> Result<Solved, String> {
    let text = crunk_spec::read_design_file(&item.scene)
        .map_err(|e| format!("read {}: {e}", item.scene.display()))?;
    let doc = crunk_scene::parse_scene_html(&text).map_err(|e| format!("parse scene: {e}"))?;
    let solved = solve_scene_html(&doc, tokens, item.viewport, fonts).map_err(|e| e.to_string())?;
    for note in &solved.notes {
        tracing::debug!(screen = %item.screen, state = %item.state, ?note, "render: solve note");
    }
    let json = solved.doc.to_json().map_err(|e| e.to_string())?;
    Ok(Solved {
        json,
        nodes: solved.doc.nodes.len(),
    })
}

/// Solve every item of `plan` on `plan.jobs` workers; results are in item order.
pub(crate) fn solve_all(plan: &Plan) -> Vec<Result<Solved, String>> {
    let next = AtomicUsize::new(0);
    let mut results: Vec<Option<Result<Solved, String>>> = vec![None; plan.items.len()];
    let done = std::sync::Mutex::new(&mut results);
    std::thread::scope(|scope| {
        for worker in 0..plan.jobs {
            let (next, done) = (&next, &done);
            scope.spawn(move || {
                let mut fonts = TextMeasurer::new();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = plan.items.get(i) else { break };
                    tracing::debug!(worker, i, screen = %item.screen, "render: solving cell");
                    let r = solve_one(item, &plan.tokens, &mut fonts);
                    if let Ok(mut slots) = done.lock() {
                        slots[i] = Some(r);
                    }
                }
            });
        }
    });
    results
        .into_iter()
        .map(|r| r.unwrap_or_else(|| Err("cell was not solved".to_owned())))
        .collect()
}

/// The project-relative file for a cell under `base`: `<base>/<screen>/<state>/<platform>.layout.json`.
pub(crate) fn cell_file(base: &str, item: &Item) -> PathBuf {
    Path::new(base)
        .join(&item.screen)
        .join(&item.state)
        .join(format!("{}.layout.json", item.platform))
}

/// Create the parent directories of `path`.
fn create_parent(path: &Path) -> Result<(), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))
}

/// Create parent directories, then write `text` atomically.
pub(crate) fn write_file(path: &Path, text: &str) -> Result<(), String> {
    create_parent(path)?;
    gob_fs::write_atomic(path, text.as_bytes())
        .map_err(|e| format!("write {}: {e}", path.display()))
}

/// `/`-joined text of a relative path, stable across platforms.
pub(crate) fn posix(path: &Path) -> String {
    gob_path::forward_slashes(path)
}

impl Command for Render {
    type Data = RenderData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<RenderArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<RenderArgs>(m)?;
        Ok(Self {
            engine: a.engine,
            out: a.out,
            select: a.select,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<RenderData> {
        if self.engine == "browser" {
            #[cfg(not(feature = "gallery"))]
            return Err(crate::render_browser::not_built());
            #[cfg(feature = "gallery")]
            {
                let plan = plan(ctx, &self.select)?;
                confine_rel(&plan.root, "--out", &self.out)?;
                return crate::render_browser::run(&plan, &self.out);
            }
        }
        let plan = plan(ctx, &self.select)?;
        confine_rel(&plan.root, "--out", &self.out)?;
        let results = solve_all(&plan);
        let mut data = RenderData {
            engine: self.engine.clone(),
            cells: Vec::new(),
        };
        let mut text = plan.skipped.clone();
        let mut failures = Vec::new();
        for (item, result) in plan.items.iter().zip(results) {
            let label = format!("{}/{} on {}", item.screen, item.state, item.platform);
            let rel = cell_file(&self.out, item);
            let wrote = result.and_then(|s| {
                write_file(&plan.root.join(&rel), &s.json)?;
                Ok(s.nodes)
            });
            match wrote {
                Ok(nodes) => {
                    tracing::info!(cell = %label, nodes, "render: cell written");
                    text.push(format!("{label}: {}", posix(&rel)));
                    data.cells.push(RenderedCell {
                        screen: item.screen.clone(),
                        state: item.state.clone(),
                        platform: item.platform.clone(),
                        path: posix(&rel),
                        nodes,
                        png: None,
                        sha256: None,
                        boxes: None,
                    });
                }
                Err(e) => {
                    tracing::info!(cell = %label, error = %e, "render: cell failed");
                    failures.push(format!("{label}: {e}"));
                }
            }
        }
        if failures.is_empty() {
            return Ok(Payload::new(data).with_rendered(text));
        }
        let value = serde_json::to_value(&data).map_err(CliError::internal)?;
        Err(cells_failed("render", value, failures))
    }
}

// frob:ticket 01M8MRHDRC3GWTHGQ8SP44RD9H
/// The error for a run in which some cells failed: the envelope is `ok: false`, its message names
/// the first failure (`<cell>: <cause>`) and the text view lists every one, so the cause is
/// never only in a warning. `data` keeps the cells that did succeed.
pub(crate) fn cells_failed(verb: &str, data: serde_json::Value, failures: Vec<String>) -> CliError {
    let first = failures.first().cloned().unwrap_or_default();
    let more = failures.len().saturating_sub(1);
    let tail = if more == 0 {
        String::new()
    } else {
        format!(" (and {more} more)")
    };
    CliError::Findings(Box::new(gob_cli::FindingsFailure {
        summary: format!("{verb}: {first}{tail}"),
        detail: failures.join("\n"),
        detail_on_stdout: false,
        data,
        findings: Vec::new(),
        warnings: failures,
        next_command: None,
    }))
}
