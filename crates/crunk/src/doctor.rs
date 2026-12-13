//! `doctor` rows: the environment crunk runs in and the state of `crunk.toml`.

use gob_cli::Payload;
use schemars::JsonSchema;
use serde::Serialize;

/// State of `crunk.toml`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ConfigRow {
    /// True when `crunk.toml` exists.
    pub present: bool,
    /// `ok`, `absent`, or the first config error.
    pub status: String,
    /// The product file `[compute]` is read from (`frob` or `crunk`).
    pub compute_source: Option<String>,
    /// The `compute_digest` in force.
    pub compute_digest: Option<String>,
}

/// One line of the Tailwind runtime presence table.
#[derive(Debug, Serialize, JsonSchema)]
pub struct TailwindRow {
    /// What was checked (`node`, `tailwindcss`, `helper`).
    pub item: String,
    /// `ok`, `missing`, `failed` or `skipped`.
    pub state: String,
    /// The path, version or reason.
    pub detail: String,
}

/// The Tailwind runtime presence table.
#[derive(Debug, Serialize, JsonSchema)]
pub struct TailwindTable {
    /// The table rows, in `node`, `tailwindcss`, `helper` order.
    pub rows: Vec<TailwindRow>,
    /// Anything that blocks node-verified Tailwind truth.
    pub issues: Vec<String>,
    /// Expected notices, such as the static fallback.
    pub info: Vec<String>,
}

/// Output of `doctor`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct DoctorData {
    /// The crunk build version (the workspace lockstep version).
    pub version: String,
    /// Repository root.
    pub root: String,
    /// `crunk.toml` state.
    pub config: ConfigRow,
    /// The Tailwind runtime presence table.
    pub tailwind: TailwindTable,
}

fn tailwind_table(root: &std::path::Path) -> TailwindTable {
    let report = crunk_check::tailwind_doctor(root);
    TailwindTable {
        rows: report
            .rows
            .into_iter()
            .map(|r| TailwindRow {
                item: r.item,
                state: r.state,
                detail: r.detail,
            })
            .collect(),
        issues: report.issues,
        info: report.info,
    }
}

// frob:ticket 01M9MHQ30JXC9NWETMHCC0RZMN
/// The config error `check` would refuse with for the `crunk.toml` at `root`, or `None` when the
/// spec loads (or there is no `crunk.toml`, which `check` also accepts). It is the same
/// `crunk_spec::load_spec` call `check` makes, so the two cannot disagree.
fn spec_error(root: &std::path::Path) -> Option<String> {
    match crunk_spec::load_spec(root) {
        Ok(_) | Err(crunk_spec::SpecError::Missing { reason: None, .. }) => None,
        Err(err) => Some(crunk_check::CheckError::Config(err.into_config_error()).to_string()),
    }
}

impl ConfigRow {
    // frob:ticket 01M9PTHNQM23CTDTGPB4EV85AA
    /// True when the status is neither `ok` nor `absent`, so the config cannot be used.
    pub fn is_problem(&self) -> bool {
        self.status != "ok" && self.status != "absent"
    }
}

// frob:ticket 01M9MHQ30JXC9NWETMHCC0RZMN
fn config_row(root: &std::path::Path) -> ConfigRow {
    let present = crunk_check::has_config(root);
    let invalid = spec_error(root);
    match gob_config::ComputeTable::load_for_product(root, crunk_check::PRODUCT) {
        Ok((compute, source)) => ConfigRow {
            present,
            status: invalid.unwrap_or_else(|| if present { "ok" } else { "absent" }.to_owned()),
            compute_source: Some(source.to_owned()),
            compute_digest: Some(gob_config::compute_digest(&compute)),
        },
        Err(e) => ConfigRow {
            present,
            status: e.to_string(),
            compute_source: None,
            compute_digest: None,
        },
    }
}

/// The crunk doctor report for the repository at `root`.
pub fn report(root: &std::path::Path) -> Payload<DoctorData> {
    let config = config_row(root);
    tracing::info!(status = %config.status, "doctor finished");
    Payload::new(DoctorData {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        root: root.display().to_string(),
        config,
        tailwind: tailwind_table(root),
    })
}
