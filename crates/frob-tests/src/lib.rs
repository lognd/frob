//! Touched-set test selection, nextest and pytest runs and the `TEST001` rule
//! (design: `build-test-ci.md`, `tickets.md` section 6).
//!
//! # Flow
//!
//! `frob test run --base <ref>`: [`build_repo_graph`] builds the symbol graph of
//! the work tree, [`touched_set`] diffs it against `<ref>` (files, and the
//! symbols whose signature or body digest changed), [`select_tests`] keeps the
//! test functions that reach those symbols through `SymbolGraph::affects` plus
//! every test of a touched `tests/` file, and [`run()`] executes exactly those
//! through `cargo nextest run -p <pkg> -E '<filterset>'` via gob-exec. When the
//! working directory is a worktree holding a lease ([`lease_ticket`]) the run is
//! appended to that ticket as one evidence event per runner (`frob-evidence`).
//!
//! Python tests are selected the same way (their symbols and calls are in the
//! graph) and run through `pytest <node id>...` via gob-exec; a pytest run needs
//! `pytest` in `[evidence] allowed_tools`.
//!
//! TypeScript tests are selected as units (`test$<title>`, `suite$<title>`) and run by file through
//! `vitest run` or `jest` in the member's directory ([`node`]); a missing `node` or runner is a
//! refusal, never a skip, and their names in evidence are the units' node ids.
//!
//! C# tests are selected as `Namespace.Type.Method` ids and owned by their project: a `.csproj`
//! project runs through `dotnet test` (the `dotnet` evidence provider), a Unity `.asmdef` assembly
//! needs the unity provider, which does not exist yet, so a run that selects one refuses before
//! running anything and prints the selection (`E-TESTS-UNITY-PROVIDER`).
//!
//! Every run also writes a run summary, a manifest of the tests that ran with their outcomes
//! ([`summary_verb`], `frob_evidence::summary`), which `frob test show` prints and
//! `frob test record --junit PATH` writes from a report.
//!
//! What counts as a test is a heuristic documented in [`catalog`]; `TEST001`
//! ([`test001`]) flags `frob:tests` directives that name nothing.

pub mod catalog;
pub mod error;
pub mod fetch_verb;
pub mod heavy;
pub mod host;
pub mod lease;
pub mod node;
pub mod prove_verb;
pub mod reach;
pub mod rule;
pub mod rules;
pub mod run;
pub mod select;
pub mod summary_verb;
pub mod touched;
pub mod verb;

pub use error::{Result, TestsError};
pub use host::TestsHost;
pub use lease::lease_ticket;
pub use rule::{test001, test001_with_sources};
pub use rules::test001::Test001;
pub use rules::test002::Test002;
pub use run::{
    DotnetGroup, FrameworkRun, JsGroup, MAX_FILTER_BYTES, RunOptions, RunReport, chunk_targets,
    dotnet_groups, failure_cause, js_groups, nextest_args, nextest_groups, pytest_args, run,
    unity_assemblies, unity_groups,
};
pub use select::{CsharpOwner, CsharpOwners, Framework, TestTarget, select_tests};
pub use touched::{
    TouchedSet, build_repo_graph, build_repo_graph_with_stats, bump_mtimes, touched_set,
};

/// Register the `test` verb on `cli`, mirroring how the binary registers `ticket`.
#[must_use]
pub fn register(cli: gob_cli::Cli) -> gob_cli::Cli {
    cli.register::<verb::TestVerb>()
        .register::<summary_verb::RecordVerb>()
        .register::<summary_verb::ShowVerb>()
        .register::<fetch_verb::FetchVerb>()
        .register::<prove_verb::ProveVerb>()
}

/// In-place form of [`register`] for callers that hold `&mut Cli`.
pub fn register_mut(cli: &mut gob_cli::Cli) {
    let taken = std::mem::replace(cli, gob_cli::Cli::new("frob", env!("CARGO_PKG_VERSION")));
    *cli = register(taken);
}
