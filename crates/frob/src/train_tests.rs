//! The merge train's test runner (frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA): `frob-land` asks for the tests members deferred
//! with `ticket evidence add --defer`, and this runs them over `frob-tests` on the train's candidate checkout.

use frob_evidence::Workspace;
use frob_evidence::provider::run_nextest;
use frob_evidence::record::Provider;
use frob_evidence::summary::Manifest;
use frob_land::train_tests::{TrainTestRequest, TrainTestRunner};
use frob_tests::run::{RunOptions, run};
use frob_tests::select::select_tests;
use frob_tests::touched::{build_repo_graph, touched_set};

/// Runs the `--base` selection and the deferred nextest filters, as one manifest.
#[derive(Debug, Clone, Copy)]
pub struct TrainTests;

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The deferred filters, or an error when a deferred filter names a provider the train cannot run.
fn nextest_filters(filters: &[(Provider, String)]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (provider, filter) in filters {
        if *provider != Provider::Nextest {
            return Err(format!(
                "the train can run deferred tests of provider nextest only; `{}` is {}",
                filter,
                provider.as_str()
            ));
        }
        out.push(filter.clone());
    }
    Ok(out)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The tests reaching `base..candidate` (what `frob test run --base` runs), as a manifest.
fn selected_run(ws: &Workspace, base: &str, manifest: &mut Manifest) -> Result<(), String> {
    let graph = build_repo_graph(&ws.root).map_err(|e| e.to_string())?;
    let touched = touched_set(ws.ledger.repo(), &graph, base).map_err(|e| e.to_string())?;
    let selected = select_tests(&ws.root, &graph, &touched);
    if selected.is_empty() {
        return Ok(());
    }
    let mut opts = RunOptions::new(
        ws.root.clone(),
        ws.timeout(),
        ws.evidence.nextest_profile.clone(),
        ws.evidence.allowed_tools.clone(),
        false,
    );
    opts.dotnet_path.clone_from(&ws.dotnet.path);
    opts.python.clone_from(&ws.tests.python);
    opts.non_passing_counts
        .clone_from(&ws.tests.non_passing_counts);
    opts.rust_exclude.clone_from(&ws.tests.rust_exclude);
    opts.unity_editor.clone_from(&ws.unity.editor);
    let report = run(&ws.runner(), &selected, &opts).map_err(|e| e.to_string())?;
    for one in &report.runs {
        manifest.add_capture(&one.capture);
    }
    Ok(())
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The deferred filters in one nextest run, as a manifest entry.
fn filter_run(ws: &Workspace, filters: &[String], manifest: &mut Manifest) -> Result<(), String> {
    if filters.is_empty() {
        return Ok(());
    }
    let expression = frob_evidence::commit::defer::nextest_expression(filters)?;
    let args = vec!["-E".to_owned(), expression];
    let capture = run_nextest(
        &ws.runner(),
        &ws.root,
        &args,
        &ws.evidence.nextest_profile,
        ws.timeout(),
    )
    .map_err(|e| e.to_string())?;
    manifest.add_capture(&capture);
    Ok(())
}

impl TrainTestRunner for TrainTests {
    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    fn run(&self, req: &TrainTestRequest<'_>) -> Result<Manifest, String> {
        let filters = nextest_filters(req.filters)?;
        let ws = Workspace::open(req.root, req.clock.clone()).map_err(|e| e.to_string())?;
        let mut manifest = Manifest::default();
        selected_run(&ws, req.base, &mut manifest)?;
        filter_run(&ws, &filters, &mut manifest)?;
        Ok(manifest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/train_tests.rs::nextest_filters
    #[test]
    fn a_deferred_filter_of_another_provider_is_refused_not_skipped() {
        let ok = nextest_filters(&[(Provider::Nextest, "test(=a)".to_owned())]).expect("nextest");
        assert_eq!(ok, ["test(=a)"]);
        let err = nextest_filters(&[(Provider::Pytest, "x".to_owned())]).expect_err("pytest");
        assert!(err.contains("nextest only"), "{err}");
    }
}
