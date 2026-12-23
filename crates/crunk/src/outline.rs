//! `design show [--node ID] [--sheet]`: a sparse tree of tokens, components, screens and flows, then one node.
//!
//! The token-economy entry to the design system for agents (design crunk.md section 5, interop
//! row): the bare verb returns ids and one-line summaries only, and `--node ID` drills into the
//! single node it names. Search over the design system is [`crate::query`] (`find`) and the
//! code map is [`crate::map`]; this module does not repeat either. The verb is `read_only`, so
//! `crunk serve` lists it as an MCP tool.
//!
//! # Edge cases
//!
//! - A bare id that names nodes of more than one kind is a usage error listing the `kind:id`
//!   forms; `token:`, `component:`, `screen:` and `flow:` prefixes pick one.
//! - A token id may be written with or without its leading `--`.
//! - An unreadable or invalid flow or screen file is left out of the outline and listed under
//!   `problems`, so a missing node is never silent.

// frob:ticket 01M5XCW9WCHSZBR5F29VKYBM25

use std::path::Path;

use crunk_rules::component_files::ComponentFacts;
use crunk_spec::{DesignSpec, FlowFile, parse_flow_file};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

use crate::query::load;

/// Directory under the project root holding flow files.
pub const FLOWS_DIR: &str = "design/flows";

/// File-name suffix of a flow file.
pub const FLOW_SUFFIX: &str = ".flow.toml";

/// The longest summary, in characters, before it is cut with an ellipsis.
const SUMMARY_MAX: usize = 72;

/// The node kinds, in outline order.
pub const KINDS: [&str; 4] = ["token", "component", "screen", "flow"];

/// Return a sparse outline of the design system, or with `--node ID` only that node in full.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "design show",
    next = "design show --node <id>",
    topic = "menu",
    example = "design show",
    product = "crunk",
    idempotent = true,
    read_only,
    exits(ok, refused, usage, internal)
)]
pub struct Outline {
    node: Option<String>,
    sheet: bool,
}

/// One outline entry: what it is, its id and a one-line summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OutlineEntry {
    /// `token`, `component`, `screen` or `flow`.
    pub kind: String,
    /// The id to pass to `design show --node` (a token's custom property name, else its name or id).
    pub id: String,
    /// One line describing the node.
    pub summary: String,
}

/// Output of `outline`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct OutlineData {
    /// The drilled node's id; absent for the whole outline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    /// The entries: every node for the whole outline, the one node when drilled.
    pub entries: Vec<OutlineEntry>,
    /// The drilled node in full; absent for the whole outline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Design files that were found but not loaded, so their nodes are missing above.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<OutlineProblem>,
}

/// A design file left out of the outline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OutlineProblem {
    /// The file, relative to the project root.
    pub path: String,
    /// Why it was not loaded.
    pub message: String,
}

/// `Outline` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct OutlineArgs {
    #[arg(
        long,
        value_name = "ID",
        help = "Drill into one node by id (a token name, component name, screen id or flow name; `kind:id` when ambiguous)"
    )]
    node: Option<String>,
    // frob:ticket 01MAFZ4E1R8GHF1WN3K9WVJV9T
    #[arg(
        long,
        conflicts_with = "node",
        help = "Print the design spec as a terminal sheet (palette, scales, stacks, layers) instead of the outline"
    )]
    sheet: bool,
}

/// Output of `design show`: the outline, or with `--sheet` the terminal sheet.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum ShowData {
    /// The outline (or one drilled node).
    Outline(OutlineData),
    /// The sheet of `--sheet`.
    Sheet(crate::preview::PreviewData),
}

/// A node with its outline entry and its full JSON.
struct Node {
    entry: OutlineEntry,
    detail: Value,
}

/// Cut `text` to one short line.
fn one_line(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= SUMMARY_MAX {
        return flat;
    }
    let cut: String = flat.chars().take(SUMMARY_MAX - 3).collect();
    format!("{cut}...")
}

/// The authored `design/flows/*.flow.toml` files that parse, sorted by path, and a problem for
/// each one that does not.
fn load_flows(root: &Path) -> (Vec<FlowFile>, Vec<OutlineProblem>) {
    let dir = root.join(FLOWS_DIR);
    let mut problems = Vec::new();
    let read = match std::fs::read_dir(&dir) {
        Ok(read) => read,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            tracing::debug!("no flows directory");
            return (Vec::new(), problems);
        }
        Err(e) => {
            problems.push(OutlineProblem {
                path: FLOWS_DIR.to_owned(),
                message: format!("flows directory unreadable: {e}"),
            });
            return (Vec::new(), problems);
        }
    };
    let mut names: Vec<String> = read
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(FLOW_SUFFIX))
        .collect();
    names.sort();
    let mut flows = Vec::new();
    for name in names {
        let rel = format!("{FLOWS_DIR}/{name}");
        let parsed = crunk_spec::read_design_file(&dir.join(&name))
            .map_err(|e| format!("flow file unreadable: {e}"))
            .and_then(|text| parse_flow_file(&text).map_err(|e| format!("flow file invalid: {e}")));
        match parsed {
            Ok(flow) => flows.push(flow),
            Err(message) => {
                tracing::warn!(path = %rel, %message, "flow file skipped");
                problems.push(OutlineProblem { path: rel, message });
            }
        }
    }
    (flows, problems)
}

/// Serialize a node body; a type that cannot serialize is a programmer bug.
fn detail_of<T: Serialize>(value: &T) -> Value {
    serde_json::to_value(value).expect("a design node serializes to JSON")
}

/// Every node of the project in outline order: tokens, components, screens, flows.
fn nodes(spec: &DesignSpec, tokens: &crunk_tokens::TokenSet) -> (Vec<Node>, Vec<OutlineProblem>) {
    let mut problems: Vec<OutlineProblem> = spec
        .load_problems
        .iter()
        .map(|p| OutlineProblem {
            path: p.path.clone(),
            message: p.message.clone(),
        })
        .collect();
    let mut out = Vec::new();
    for token in tokens.iter() {
        let value = tokens
            .resolve(&token.name, None)
            .and_then(|v| serde_json::to_string(v).ok())
            .unwrap_or_default();
        let summary = match &token.description {
            Some(desc) => format!("{desc} ({value})"),
            None => format!("{:?} {value}", token.kind).to_lowercase(),
        };
        out.push(Node {
            entry: entry("token", &token.name, &summary),
            detail: detail_of(token),
        });
    }
    for file in ComponentFacts::load(spec).files {
        let c = &file.component;
        let summary = format!(
            "{} prop(s), {} variant(s), {} state(s), {} binding(s)",
            c.props.len(),
            c.variants.len(),
            c.states.len(),
            c.bindings.len()
        );
        out.push(Node {
            entry: entry("component", &c.name, &summary),
            detail: detail_of(c),
        });
    }
    for screen in spec.screens.values() {
        let summary = format!("{}, {} state(s)", screen.entry, screen.states.len());
        out.push(Node {
            entry: entry("screen", &screen.id, &summary),
            detail: detail_of(screen),
        });
    }
    let (flows, flow_problems) = load_flows(&spec.root);
    problems.extend(flow_problems);
    for flow in flows {
        let summary = format!("{} node(s), {} edge(s)", flow.nodes.len(), flow.edges.len());
        out.push(Node {
            entry: entry("flow", &flow.name, &summary),
            detail: detail_of(&flow),
        });
    }
    (out, problems)
}

/// An outline entry with a one-line summary.
fn entry(kind: &str, id: &str, summary: &str) -> OutlineEntry {
    OutlineEntry {
        kind: kind.to_owned(),
        id: id.to_owned(),
        summary: one_line(summary),
    }
}

/// Whether `node` is the one `wanted` names: bare, or `kind:id`.
fn matches_id(node: &Node, wanted: &str) -> bool {
    let (kind, id) = wanted
        .split_once(':')
        .filter(|(k, _)| KINDS.contains(k))
        .map_or((None, wanted), |(k, i)| (Some(k), i));
    if kind.is_some_and(|k| k != node.entry.kind) {
        return false;
    }
    let own = node.entry.id.as_str();
    own == id
        || (node.entry.kind == "token"
            && own.trim_start_matches("--") == id.trim_start_matches("--"))
}

/// The one node named `wanted`.
///
/// # Errors
///
/// A usage error when no node or more than one node matches.
fn pick(all: Vec<Node>, wanted: &str) -> Result<Node, CliError> {
    let mut hits: Vec<Node> = all.into_iter().filter(|n| matches_id(n, wanted)).collect();
    match hits.len() {
        0 => Err(CliError::Usage(format!(
            "design show --node: no token, component, screen or flow with id '{wanted}'"
        ))),
        1 => Ok(hits.remove(0)),
        _ => {
            let forms: Vec<String> = hits
                .iter()
                .map(|n| format!("{}:{}", n.entry.kind, n.entry.id))
                .collect();
            Err(CliError::Usage(format!(
                "design show --node: '{wanted}' is ambiguous; use one of {}",
                forms.join(", ")
            )))
        }
    }
}

impl Command for Outline {
    type Data = ShowData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<OutlineArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<OutlineArgs>(m)?;
        Ok(Self {
            node: a.node,
            sheet: a.sheet,
        })
    }

    // frob:ticket 01MAFZ4E1R8GHF1WN3K9WVJV9T
    fn run(&self, ctx: &Context) -> Outcome<ShowData> {
        if self.sheet {
            let (data, lines) = crate::preview::sheet(ctx)?;
            return Ok(Payload::new(ShowData::Sheet(data)).with_rendered(lines));
        }
        let loaded = load("design show", ctx)?;
        let (all, problems) = nodes(&loaded.spec, &loaded.tokens);
        let data = match &self.node {
            None => {
                tracing::info!(nodes = all.len(), "outline built");
                OutlineData {
                    node: None,
                    entries: all.into_iter().map(|n| n.entry).collect(),
                    detail: None,
                    problems,
                }
            }
            Some(wanted) => {
                let node = pick(all, wanted)?;
                tracing::info!(kind = %node.entry.kind, id = %node.entry.id, "outline node drilled");
                OutlineData {
                    node: Some(node.entry.id.clone()),
                    entries: vec![node.entry],
                    detail: Some(node.detail),
                    problems,
                }
            }
        };
        let lines: Vec<String> = data
            .entries
            .iter()
            .map(|e| format!("{:<9} {}  {}", e.kind, e.id, e.summary))
            .chain(
                data.problems
                    .iter()
                    .map(|p| format!("not loaded {}: {}", p.path, p.message)),
            )
            .collect();
        Ok(Payload::new(ShowData::Outline(data)).with_rendered(lines))
    }
}
