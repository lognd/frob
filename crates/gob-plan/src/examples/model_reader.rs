//! The hook that reads an example's `model` text, so gob-plan never links a model parser.
//!
//! The `.grmb` parser lives in a higher layer (`grimble-model`); the product that has it installs
//! a [`ModelReader`] at startup, as `gob_git::install_content_backend` does for content.

// frob:ticket 01M5FRCMBS9DHQ223JWGN6RNW7
use std::sync::OnceLock;

/// One `may ATOM at SELECTOR` grant: the atom and the selector text bounding it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedGrant {
    /// The granted atom (for example `net.listen`).
    pub atom: String,
    /// The selector text as written: a file glob, optionally `::` and a dotted symbol pattern.
    pub at: String,
}

/// One model node an example `model` declares: its dotted name, kind and `owns` selectors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelNodeRow {
    /// The node name, namespaces joined with `.`.
    pub name: String,
    /// The node kind (`component` when it declares none).
    pub kind: String,
    /// The path the node was read from.
    pub path: String,
    /// The `owns` selectors of the node.
    pub selectors: Vec<String>,
    /// The atoms the node grants everywhere with `may` (for example `net.listen`); a `may ... at`
    /// grant covers only part of the node's code and is listed in `scoped_grants` instead.
    pub grants: Vec<String>,
    /// The `may ATOM at SELECTOR` grants, each covering only what its selector names.
    pub scoped_grants: Vec<ScopedGrant>,
    /// The `attr KEY [= VALUE];` clauses of the node as (key, value text), in declaration order with
    /// an identical repeat dropped; a string value is unquoted and a bare `attr KEY;` has the empty value.
    pub attrs: Vec<(String, String)>,
    /// Always empty: node-level `excuses` was removed (debt-forms.md 5); kept for the `excused` cell column.
    pub excuses: Vec<String>,
}

/// Reads an example's `model` text into node rows; the error is a one-line refusal reason.
pub type ModelReader = fn(&str) -> Result<Vec<ModelNodeRow>, String>;

static READER: OnceLock<ModelReader> = OnceLock::new();

/// Installs the process-wide model reader; call once at startup. Returns false when one was
/// already installed (the first stays).
pub fn install_model_reader(reader: ModelReader) -> bool {
    let fresh = READER.set(reader).is_ok();
    tracing::debug!(fresh, "example model reader installed");
    fresh
}

/// Reads `text` through the installed reader.
///
/// # Errors
/// The reader's refusal, or a note that no reader is installed.
pub(crate) fn read_model(text: &str) -> Result<Vec<ModelNodeRow>, String> {
    let Some(reader) = READER.get() else {
        tracing::warn!("example model text with no model reader installed");
        return Err("no model reader is installed in this product".to_owned());
    };
    reader(text)
}

/// One V-model item an example `model` declares: its full name, the artifact level when it is
/// an `artifact` (empty for a decision or a test), and the full names its `satisfies` links resolve to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelArtifactRow {
    /// The item's full name, namespaces joined with `.`.
    pub name: String,
    /// The canonical level of an `artifact`; empty for a vmodel item that is not one.
    pub level: String,
    /// The full names the item's resolving `satisfies` links point at.
    pub satisfies: Vec<String>,
}

/// Reads an example's `model` text into V-model rows; the error is a one-line refusal reason.
pub type ArtifactReader = fn(&str) -> Result<Vec<ModelArtifactRow>, String>;

static ARTIFACT_READER: OnceLock<ArtifactReader> = OnceLock::new();

/// Installs the process-wide V-model reader behind `model.artifacts`, `model.requirements` and
/// `model.traces`; call once at startup. Returns false when one was already installed.
// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
pub fn install_artifact_reader(reader: ArtifactReader) -> bool {
    let fresh = ARTIFACT_READER.set(reader).is_ok();
    tracing::debug!(fresh, "example artifact reader installed");
    fresh
}

/// Reads `text` through the installed V-model reader; with none installed the model has no
/// artifacts, so the V-model tables are empty.
///
/// # Errors
/// The reader's refusal.
// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
pub(crate) fn read_artifacts(text: &str) -> Result<Vec<ModelArtifactRow>, String> {
    ARTIFACT_READER
        .get()
        .map_or_else(|| Ok(Vec::new()), |r| r(text))
}

/// One declared flow an example `model` holds between two nodes: the full names of its subject and
/// object nodes and the label of the payload it sends (or, with none, returns).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFlowRow {
    /// The full name of the flow's subject node.
    pub from: String,
    /// The full name of the flow's object node.
    pub to: String,
    /// The payload label; empty when the flow declares none.
    pub label: String,
}

/// Reads an example's `model` text into flow rows; the error is a one-line refusal reason.
pub type FlowReader = fn(&str) -> Result<Vec<ModelFlowRow>, String>;

static FLOW_READER: OnceLock<FlowReader> = OnceLock::new();

/// Installs the process-wide flow reader behind `model.flows`; call once at startup. Returns false
/// when one was already installed.
// frob:ticket 01MADYTK8PXCMRECGB0WGDSH79
pub fn install_flow_reader(reader: FlowReader) -> bool {
    let fresh = FLOW_READER.set(reader).is_ok();
    tracing::debug!(fresh, "example flow reader installed");
    fresh
}

/// Reads `text` through the installed flow reader; with none installed the model has no flows.
///
/// # Errors
/// The reader's refusal.
// frob:ticket 01MADYTK8PXCMRECGB0WGDSH79
pub(crate) fn read_flows(text: &str) -> Result<Vec<ModelFlowRow>, String> {
    FLOW_READER
        .get()
        .map_or_else(|| Ok(Vec::new()), |r| r(text))
}
