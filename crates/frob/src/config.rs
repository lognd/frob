//! The `frob.toml` tables the M1 verbs need.

use gob_path::Shown;
use std::path::Path;

use gob_config::{ConfigDocument, ConfigError, ConfigTable};

/// `[tickets]` and `[git]` are owned by `frob-ledger`; re-exported for callers of this crate.
pub use frob_ledger::config::{
    GitTable, IndexWriterKnob, RefModeKnob, SyncTable, TicketsTable, TourTable,
};

use crate::PRODUCT;

/// `[check]` and `[perf]` are owned by `frob-check`; re-exported for callers of this crate.
pub use frob_check::{AdoptionTable, CheckTable, FailOn, GrlTable, PerfTable};

/// Settings of the per-worktree cache.
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "cache")]
pub struct CacheTable {
    /// Milliseconds a connection waits on a locked cache database.
    #[config(default = 500)]
    pub busy_timeout_ms: u64,
}

// frob:ticket 01M5BJ2EVKDA4RYRDFRVHZ1FDQ
/// The agent-neutral manifest `frob agent sync` publishes into each coding agent's home.
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "agent")]
pub struct AgentTable {
    /// Canonical items, each `"KIND:NAME = SRC"` (kind: instruction, hook, agent, skill, support).
    #[config(default = Vec::<String>::new())]
    pub items: Vec<String>,
    /// Hook registrations, each `"NAME:EVENT:MATCHER"` naming a `hook` item.
    #[config(default = Vec::<String>::new())]
    pub hooks: Vec<String>,
    // frob:ticket 01M4P2N1M00A5XSDA8SW5FBRR8
    /// Byte budget of `frob agent brief`; longer output is cut and marked.
    #[config(default = 2048)]
    pub brief_max_bytes: u64,
    // frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC
    // frob:ticket 01MAMTBVSQM1YMG06YVNHFBP7T
    /// Standing rules `frob agent brief` prints, one line each; a repository adds its own house rules here.
    #[config(default = vec![
        "Edit only files inside the lease scope; widen it with `frob lease widen`.".to_owned(),
        "Verify with `frob check --ticket` before landing.".to_owned(),
        "A criterion closes on evidence of its floor class (`frob ticket evidence add --help` lists the class per provider); a presence-only commit record does not.".to_owned(),
        "A bug or incident needs a regression test: `frob test prove TICKET --test ID`; `--no-regression KIND --reason TEXT` waives it only with a reason.".to_owned(),
    ])]
    pub brief_rules: Vec<String>,
    // frob:ticket 01M4P2N1D8ZJN8A3EDD9T7ZT21
    /// Largest file (bytes) the `pre-read` hook lets an agent read whole; bigger ones need offset/limit.
    #[config(default = 200_000)]
    pub hook_read_max_bytes: u64,
    /// Line cap the `pre-bash` hook appends (`| head -n N`) to an unbounded-output command.
    #[config(default = 200)]
    pub hook_bash_max_lines: u64,
    /// Command prefixes the `pre-bash` hook sends through `frob agent heavy`.
    #[config(default = vec![
        "cargo build".to_owned(),
        "cargo test".to_owned(),
        "cargo nextest".to_owned(),
        "cargo clippy".to_owned(),
        "cargo check".to_owned(),
        "npm test".to_owned(),
        "pytest".to_owned(),
    ])]
    pub hook_heavy_commands: Vec<String>,
    // frob:ticket 01M4P2N1XMDZAGS1EAZPR6WQMQ
    /// Wall time (ms) above which a recorded command counts as heavy in `heavy-profile.toml`.
    #[config(default = 60_000)]
    pub heavy_wall_ms: u64,
    /// Peak disk growth (bytes) above which a recorded command counts as heavy in `heavy-profile.toml`.
    #[config(default = 500_000_000)]
    pub heavy_disk_bytes: u64,
}

/// Every table above, loaded and validated from one `frob.toml`.
#[derive(Debug, Clone, Default)]
pub struct FrobConfig {
    /// `[tickets]`.
    pub tickets: TicketsTable,
    /// `[check]`, owned by `frob-check`.
    pub check: CheckTable,
    /// `[perf]`, owned by `frob-check`.
    pub perf: PerfTable,
    /// `[types]`, owned by `gob-check`.
    pub types: gob_check::TypesTable,
    // frob:ticket 01MA567V9PQ0KZY3ARC2VS2NWF
    /// `[adoption]`, owned by `frob-check`: the declared adoption level.
    pub adoption: AdoptionTable,
    // frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
    /// `[grl]`, owned by `frob-check`: which repository `.grl` rule files `frob check` runs.
    pub grl: GrlTable,
    /// `[cache]`.
    pub cache: CacheTable,
    /// `[agent]`.
    pub agent: AgentTable,
    /// `[git]`.
    pub git: GitTable,
    // frob:ticket 01M5CW046DKVK5QSJR8TMEN0F2
    /// `[sync]`, owned by `frob-ledger`: remote and freshness-probe settings.
    pub sync: SyncTable,
    // frob:ticket 01M4PWQPZHABWZJ3VXT4KXPVAV
    /// `[tour]`, owned by `frob-ledger`: pinned examples, code map and gates of `TOUR.md`.
    pub tour: TourTable,
    // frob:ticket 01M5CW04YABDJW6ZXSWFGTCB9E
    /// `[claims]` and `[claims.class]`, owned by `frob-ledger`: claim idle windows and warnings.
    pub claims: frob_ledger::claim_window::ClaimWindows,
    /// `[lease]`, owned by `frob-lease`.
    pub lease: frob_lease::LeaseConfig,
    /// `[worktree]`, owned by `frob-worktree`.
    pub worktree: frob_worktree::WorktreeConfig,
    // frob:ticket 01M424QEMYGC9VZZYX9BZXZK29
    /// `[gc]`, owned by `frob-worktree`.
    pub gc: frob_worktree::GcConfig,
    /// `[evidence]`, owned by `frob-evidence`.
    pub evidence: frob_evidence::EvidenceTable,
    // frob:ticket 01M4DYPG8A4CEY04ARSW3H4AJR
    /// `[evidence.dotnet]`, owned by `frob-evidence`.
    pub dotnet: frob_evidence::DotnetTable,
    // frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
    /// `[review]`, owned by `frob-evidence`.
    pub review: frob_evidence::ReviewTable,
    /// `[pm]`, `[pm.wip]` and `[pm.classes]`, owned by `frob-pm`.
    pub pm: frob_pm::PmConfig,
    /// `[release]`, owned by `frob-release`.
    pub release: frob_release::ReleaseConfig,
    // frob:ticket 01M4D6NWQ3F11S4MB3KT5K4JHZ
    /// `[land]`, owned by `frob-land`.
    pub land: frob_land::LandConfig,
    // frob:ticket 01M5BA1W8S9BW9Z47AV2ZKVEX0
    /// `[mirror]`, owned by `gob-config`: tracker identity for `frob mirror recreate`.
    pub mirror: gob_config::MirrorTable,
    // frob:ticket 01MA5ASDW5WPBAA7DB6J851AJM
    /// `[drift.<class>]`, owned by `gob-config`: approval tier and age ladder per drift-lock class.
    pub drift: gob_config::DriftConfig,
}

impl FrobConfig {
    /// The ledger settings these tables imply.
    pub fn ledger(&self) -> frob_ledger::LedgerConfig {
        // The `[tour]` table was validated by `load`; an invalid one degrades to the picked examples.
        let tour = self.tour.settings().unwrap_or_default();
        frob_ledger::LedgerConfig::from_tables(&self.tickets, &self.git, tour)
    }

    /// Load every table from `<root>/frob.toml` (a missing file is defaults).
    ///
    /// # Errors
    ///
    /// The first [`ConfigError`] from any table: unreadable file, bad TOML,
    /// unknown key (with a suggestion) or mistyped value.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        let doc = ConfigDocument::read(root, PRODUCT)?;
        let cfg = Self {
            tickets: doc.table::<TicketsTable>()?.value,
            check: CheckTable::from_document(&doc)?,
            perf: doc.table::<PerfTable>()?.value,
            types: gob_check::TypesTable::from_document(&doc)?,
            // frob:ticket 01MA567V9PQ0KZY3ARC2VS2NWF
            adoption: doc.table::<AdoptionTable>()?.value,
            // frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
            grl: doc.table::<GrlTable>()?.value,
            cache: doc.table::<CacheTable>()?.value,
            agent: doc.table::<AgentTable>()?.value,
            git: doc.table::<GitTable>()?.value,
            sync: doc.table::<SyncTable>()?.value,
            // frob:ticket 01M4PWQPZHABWZJ3VXT4KXPVAV
            tour: doc.table::<TourTable>()?.value,
            // frob:ticket 01M5CW04YABDJW6ZXSWFGTCB9E
            claims: frob_ledger::claim_window::ClaimWindows::from_tables(
                &doc.table::<frob_ledger::claim_window::ClaimsTable>()?.value,
                &doc.table::<frob_ledger::claim_window::ClaimsClassTable>()?
                    .value,
            )
            .map_err(|message| ConfigError::Invalid {
                table: "claims".to_owned(),
                message,
            })?,
            lease: doc.table::<frob_lease::LeaseConfig>()?.value,
            worktree: doc.table::<frob_worktree::WorktreeConfig>()?.value,
            // frob:ticket 01M424QEMYGC9VZZYX9BZXZK29
            gc: doc.table::<frob_worktree::GcConfig>()?.value,
            evidence: doc.table::<frob_evidence::EvidenceTable>()?.value,
            // frob:ticket 01M4DYPG8A4CEY04ARSW3H4AJR
            dotnet: doc.table::<frob_evidence::DotnetTable>()?.value,
            // frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
            review: doc.table::<frob_evidence::ReviewTable>()?.value,
            pm: frob_pm::PmConfig::from_document(&doc)?,
            release: doc.table::<frob_release::ReleaseConfig>()?.value,
            // frob:ticket 01M4D6NWQ3F11S4MB3KT5K4JHZ
            land: doc.table::<frob_land::LandConfig>()?.value,
            // frob:ticket 01M5BA1W8S9BW9Z47AV2ZKVEX0
            mirror: doc.table::<gob_config::MirrorTable>()?.value,
            // frob:ticket 01MA5ASDW5WPBAA7DB6J851AJM
            drift: gob_config::DriftConfig::from_document(&doc)?,
        };
        // The `[[owner]]` rows are read lazily by `find`/`ticket show`; a malformed row fails here.
        crate::owners::from_document(&doc)?;
        tracing::debug!(root = %Shown::of(root), "frob config loaded");
        Ok(cfg)
    }
}
