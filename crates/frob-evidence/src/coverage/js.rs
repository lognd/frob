//! JavaScript/TypeScript coverage: vitest (`@vitest/coverage-v8`/`-istanbul`) and jest (built-in istanbul) writing lcov.

// frob:ticket 01M5XD3SSSJP0R696S51X6RRD6

use std::path::{Path, PathBuf};

use gob_exec::Program;

use super::{CoverageError, CoveragePlan, CoverageProvider};
use crate::provider::{find_js_runner, js_bin_path, split_args};
use crate::record::Provider;
use crate::workspace::Workspace;

/// The vitest coverage provider (`vitest run --coverage`, v8 or istanbul).
#[derive(Debug, Clone, Copy, Default)]
pub struct VitestCoverage;

/// The jest coverage provider (`jest --coverage`, jest's bundled istanbul instrumentation).
#[derive(Debug, Clone, Copy, Default)]
pub struct JestCoverage;

/// The language name both runners record: `javascript` (covers TypeScript sources too).
pub const LANGUAGE: &str = "javascript";

/// Directories never searched for JavaScript tests.
const SKIPPED: &[&str] = &[
    "target",
    ".git",
    ".frob",
    "node_modules",
    "dist",
    "build",
    "coverage",
    ".next",
];

/// Extensions of JavaScript and TypeScript sources.
const EXTENSIONS: &[&str] = &["js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts"];

/// Whether `name` is a source file inside a `__tests__` directory.
fn is_source(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(stem, ext)| !stem.is_empty() && EXTENSIONS.contains(&ext))
}

// frob:ticket 01M9GT8EQN716G23453DY7M1EW
/// Whether any JavaScript or TypeScript test file lives under `dir` (`in_tests` inside a `__tests__` directory).
fn any_js_test(dir: &Path, in_tests: bool) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let Some(text) = gob_path::exact_text(Path::new(&name)) else {
            continue;
        };
        if gob_fs::is_real_dir(&path) {
            if !SKIPPED.contains(&text) && any_js_test(&path, in_tests || text == "__tests__") {
                return true;
            }
        } else if gob_symbols::is_typescript_runner_test_file(text) || (in_tests && is_source(text))
        {
            return true;
        }
    }
    false
}

// frob:ticket 01M9GT8SGMZDP8NQQHVHTWVTG2
/// Whether the parsed `package.json` `manifest` declares `runner`: a dependency key, a top-level config key of that name, or a script that runs it.
fn manifest_declares(manifest: &serde_json::Value, runner: &str) -> bool {
    const DEPENDENCIES: [&str; 4] = [
        "dependencies",
        "devDependencies",
        "peerDependencies",
        "optionalDependencies",
    ];
    DEPENDENCIES
        .iter()
        .any(|table| manifest[table].get(runner).is_some())
        || manifest.get(runner).is_some()
        || manifest["scripts"].as_object().is_some_and(|s| {
            s.values()
                .filter_map(|v| v.as_str())
                .any(|v| v.split_whitespace().any(|w| w == runner))
        })
}

// frob:ticket 01M9GT8SGMZDP8NQQHVHTWVTG2
/// Whether `dir` itself declares `runner`: its parsed `package.json` names it or a `<runner>.config.*` file exists.
fn declares_in(dir: &Path, runner: &str) -> bool {
    if gob_fs::read_repo_file_capped(dir, "package.json", gob_fs::MAX_CONFIG_BYTES)
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .is_some_and(|m| manifest_declares(&m, runner))
    {
        return true;
    }
    let prefix = format!("{runner}.config.");
    std::fs::read_dir(dir).is_ok_and(|rd| {
        rd.flatten().any(|e| {
            gob_path::exact_text(Path::new(&e.file_name())).is_some_and(|n| n.starts_with(&prefix))
        })
    })
}

// frob:ticket 01M9GMW8FARR67DRW0SBW9A19M
/// The globs of `pnpm-workspace.yaml`'s `packages:` list at `root`, through the shared YAML reader; none when absent or malformed.
fn pnpm_patterns(root: &Path) -> Vec<String> {
    let Some(yaml) =
        gob_fs::read_repo_file_capped(root, "pnpm-workspace.yaml", gob_fs::MAX_CONFIG_BYTES)
            .ok()
            .flatten()
    else {
        return Vec::new();
    };
    gob_symbols::pnpm_workspace_patterns(&yaml).unwrap_or_else(|reason| {
        tracing::warn!(reason, "malformed pnpm-workspace.yaml; no patterns");
        Vec::new()
    })
}

// frob:ticket 01M9GMW8FARR67DRW0SBW9A19M
/// The workspace globs the root declares: npm/yarn `workspaces` (array or `{packages}`) and pnpm's `pnpm-workspace.yaml` `packages:` list.
fn workspace_patterns(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(value) =
        gob_fs::read_repo_file_capped(root, "package.json", gob_fs::MAX_CONFIG_BYTES)
            .ok()
            .flatten()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
    {
        let list = match &value["workspaces"] {
            serde_json::Value::Object(o) => o.get("packages"),
            other => Some(other),
        };
        if let Some(items) = list.and_then(serde_json::Value::as_array) {
            out.extend(items.iter().filter_map(|v| v.as_str().map(str::to_owned)));
        }
    }
    out.extend(pnpm_patterns(root));
    out
}

/// Child directories of `base` (recursively when `deep`), skipping dependency and build directories.
fn child_dirs(base: &Path, deep: bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(base) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let skipped = gob_path::exact_text(Path::new(&entry.file_name()))
            .is_none_or(|n| SKIPPED.contains(&n) || n.starts_with('.'));
        if gob_fs::is_real_dir(&path) && !skipped {
            if deep {
                child_dirs(&path, true, out);
            }
            out.push(path);
        }
    }
}

/// The member directories the workspace globs name; supports literal paths, `dir/*` and `dir/**`, ignores `!` negations and other wildcards.
fn member_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for pattern in workspace_patterns(root) {
        let pattern = pattern.trim_start_matches("./").trim_end_matches('/');
        if pattern.starts_with('!') {
            continue;
        }
        let (base, deep) = match pattern.strip_suffix("/**") {
            Some(base) => (base, Some(true)),
            None => match pattern.strip_suffix("/*") {
                Some(base) => (base, Some(false)),
                None => (pattern, None),
            },
        };
        if base.contains('*') {
            tracing::debug!(pattern, "unsupported workspace glob; ignored");
            continue;
        }
        match deep {
            Some(deep) => child_dirs(&root.join(base), deep, &mut dirs),
            None => dirs.push(root.join(base)),
        }
    }
    tracing::debug!(members = dirs.len(), "js workspace members resolved");
    dirs
}

/// Whether the repository declares `runner`: at the root or in any workspace member (`package.json` or `<runner>.config.*`).
fn declares(root: &Path, runner: &str) -> bool {
    declares_in(root, runner) || member_dirs(root).iter().any(|d| declares_in(d, runner))
}

/// The first `node_modules/<package>` directory from `cwd` up to `root`.
fn installed_package(root: &Path, cwd: &Path, package: &str) -> Option<PathBuf> {
    gob_fs::node_modules_dirs(root, cwd)
        .into_iter()
        .map(|modules| modules.join(package))
        .find(|hit| hit.is_dir())
}

/// The report path of `out_dir` as text.
fn report_in(out_dir: &Path) -> Result<(PathBuf, String), CoverageError> {
    let report = out_dir.join("lcov.info");
    let text = gob_path::exact_text(out_dir)
        .ok_or_else(|| CoverageError::Unparseable("report path is not unicode".to_owned()))?
        .to_owned();
    Ok((report, text))
}

/// The runner binary and the `PATH` that leads with the project's `node_modules/.bin`.
fn launcher(
    ws: &Workspace,
    runner: &str,
) -> Result<(Program, Vec<(String, String)>), CoverageError> {
    let Some(path) = find_js_runner(&ws.root, &ws.root, runner) else {
        tracing::info!(runner, "coverage runner not found; not run");
        return Err(CoverageError::ToolMissing(runner.to_owned()));
    };
    let env = js_bin_path(&ws.root, &ws.root, std::env::var_os("PATH"))
        .map(|p| vec![("PATH".to_owned(), p)])
        .unwrap_or_default();
    Ok((Program::Hook { path }, env))
}

/// The lcov file a JavaScript runner wrote, with records for dependencies dropped.
fn read_lcov(plan: &CoveragePlan) -> Result<String, CoverageError> {
    let text = gob_fs::read_regular_capped(&plan.report, crate::provider::MAX_REPORT_BYTES)
        .ok()
        .flatten()
        .ok_or_else(|| CoverageError::NoReport(gob_path::Shown::of(&plan.report).to_string()))?;
    let kept = drop_dependencies(&text);
    if kept.trim().is_empty() {
        return Err(CoverageError::Unparseable(
            "empty lcov report (no instrumented source files)".to_owned(),
        ));
    }
    Ok(kept)
}

/// `text` without the records whose `SF:` lies under a `node_modules` directory.
fn drop_dependencies(text: &str) -> String {
    let mut out = String::new();
    let mut record = String::new();
    let mut skip = false;
    for line in text.lines() {
        if let Some(sf) = line.trim().strip_prefix("SF:") {
            skip = gob_path::slash_text(sf).contains("/node_modules/")
                || sf.starts_with("node_modules/");
        }
        record.push_str(line);
        record.push('\n');
        if line.trim() == "end_of_record" {
            if !skip {
                out.push_str(&record);
            }
            record.clear();
            skip = false;
        }
    }
    out
}

impl CoverageProvider for VitestCoverage {
    /// Vitest is measured under the vitest provider.
    fn provider(&self) -> Provider {
        Provider::Vitest
    }

    /// The language name `javascript`.
    fn language(&self) -> &'static str {
        LANGUAGE
    }

    /// `node` must be on `PATH`; the vitest binary and coverage package are checked in `plan` (absent means not run).
    fn required_tool(&self) -> &'static str {
        crate::provider::NODE_PROGRAM
    }

    /// True when a JS/TS test file exists and the repository declares vitest.
    fn has_tests(&self, root: &Path) -> bool {
        declares(root, "vitest") && any_js_test(root, false)
    }

    /// `vitest run --coverage.enabled --coverage.provider=<v8|istanbul> --coverage.reporter=lcov --coverage.reportsDirectory=<out_dir> <args>`.
    fn plan(
        &self,
        ws: &Workspace,
        reference: &str,
        out_dir: &Path,
    ) -> Result<CoveragePlan, CoverageError> {
        let args = split_args(reference).map_err(CoverageError::Io)?;
        let (report, dir) = report_in(out_dir)?;
        let (program, env) = launcher(ws, "vitest")?;
        let backend = if installed_package(&ws.root, &ws.root, "@vitest/coverage-v8").is_some() {
            "v8"
        } else if installed_package(&ws.root, &ws.root, "@vitest/coverage-istanbul").is_some() {
            "istanbul"
        } else {
            tracing::info!("no @vitest/coverage-* package installed; not run");
            return Err(CoverageError::ToolMissing("@vitest/coverage-v8".to_owned()));
        };
        let mut full = vec![
            "run".to_owned(),
            "--coverage.enabled".to_owned(),
            format!("--coverage.provider={backend}"),
            "--coverage.reporter=lcov".to_owned(),
            format!("--coverage.reportsDirectory={dir}"),
        ];
        full.extend(args);
        tracing::info!(args = ?full, "planned vitest coverage");
        Ok(CoveragePlan {
            program,
            args: full,
            cwd: ws.root.clone(),
            env,
            report,
        })
    }

    /// The lcov file vitest wrote (dependency records dropped; the shared normaliser fixes paths).
    fn to_lcov(&self, _ws: &Workspace, plan: &CoveragePlan) -> Result<String, CoverageError> {
        read_lcov(plan)
    }
}

impl CoverageProvider for JestCoverage {
    /// Jest is measured under the jest provider.
    fn provider(&self) -> Provider {
        Provider::Jest
    }

    /// The language name `javascript`.
    fn language(&self) -> &'static str {
        LANGUAGE
    }

    /// `node` must be on `PATH`; the jest binary is checked in `plan` (absent means not run).
    fn required_tool(&self) -> &'static str {
        crate::provider::NODE_PROGRAM
    }

    /// True when a JS/TS test file exists, the repository declares jest, and vitest does not claim it.
    fn has_tests(&self, root: &Path) -> bool {
        declares(root, "jest") && !declares(root, "vitest") && any_js_test(root, false)
    }

    /// `jest --ci --coverage --coverageReporters=lcov --coverageDirectory=<out_dir> <args>`.
    fn plan(
        &self,
        ws: &Workspace,
        reference: &str,
        out_dir: &Path,
    ) -> Result<CoveragePlan, CoverageError> {
        let args = split_args(reference).map_err(CoverageError::Io)?;
        let (report, dir) = report_in(out_dir)?;
        let (program, env) = launcher(ws, "jest")?;
        let mut full = vec![
            "--ci".to_owned(),
            "--coverage".to_owned(),
            "--coverageReporters=lcov".to_owned(),
            format!("--coverageDirectory={dir}"),
        ];
        full.extend(args);
        tracing::info!(args = ?full, "planned jest coverage");
        Ok(CoveragePlan {
            program,
            args: full,
            cwd: ws.root.clone(),
            env,
            report,
        })
    }

    /// The lcov file jest wrote (dependency records dropped; the shared normaliser fixes paths).
    fn to_lcov(&self, _ws: &Workspace, plan: &CoveragePlan) -> Result<String, CoverageError> {
        read_lcov(plan)
    }
}
