//! The project's own GRL rules: every `rules/**/*.grl` file next to `grimble.toml`, the files
//! `grimble rule new` scaffolds (`docs/design/shared/grl-spec.md` section 2).
//!
//! Nothing activates by configuration: a rule file under the root's `rules/` directory runs on
//! every `grimble check`, the same way the `grimble-websec` pack's rules do
//! (through `websec_run::run_plans`). A file that does not compile is reported as a warning and
//! its rules do not run; `grimble rule check` prints the full diagnostics. A rule scoped to one
//! language stays quiet on files of another: that is scope, not a gap, so no Unresolved is made.

// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16

use gob_check::{External, Snapshot};
use gob_plan::check::{Severity, compile_diagnostics};
use gob_plan::lower::lower_source;
use gob_plan::plan::Plan;
use gob_text::FileInterner;

use crate::Grimble;

/// The directory (relative to the root) whose `.grl` files are the project's rules.
pub const RULES_DIR: &str = "rules/";

/// The label the project rules carry in warnings.
const LABEL: &str = "project rules";

/// Whether `path` is a project rule file: a `.grl` file under [`RULES_DIR`].
// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16
fn is_rule_file(path: &str) -> bool {
    path.starts_with(RULES_DIR)
        && std::path::Path::new(path)
            .extension()
            .is_some_and(|x| x == "grl")
}

/// The plans of one rule file, or why it does not compile (the first error's headline).
// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16
fn compile(path: &str, text: &str) -> Result<Vec<Plan>, String> {
    if let Some(d) = compile_diagnostics(path, text)
        .into_iter()
        .find(|d| d.severity == Severity::Error)
    {
        return Err(d.message);
    }
    lower_source(path, text).map_err(|e| e.to_string())
}

/// Every compiled project rule and a warning for each file that does not compile.
// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16
fn load(snap: &Snapshot<Grimble>) -> (Vec<Plan>, Vec<String>) {
    let (mut plans, mut warnings) = (Vec::new(), Vec::new());
    for entry in snap.core.entries.iter().filter(|e| is_rule_file(&e.path)) {
        let Ok(text) = snap.core.text(&entry.path) else {
            continue;
        };
        match compile(&entry.path, &text) {
            Ok(found) => plans.extend(found),
            Err(why) => warnings.push(format!(
                "{} does not compile, so its rules did not run: {why} (see `grimble rule check {}`)",
                entry.path, entry.path
            )),
        }
    }
    (plans, warnings)
}

/// The project rules' external stage: findings, rule ids and warnings (empty without rule files).
// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16
pub fn external(snap: &Snapshot<Grimble>, files: &mut FileInterner) -> External {
    let (plans, warnings) = load(snap);
    if plans.is_empty() {
        return External {
            warnings,
            ..External::default()
        };
    }
    let mut ext = crate::websec_run::run_plans(snap, &plans, (LABEL, false), files);
    ext.warnings.extend(warnings);
    ext
}

/// `base` with the project rules' findings, rule ids and warnings added.
// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16
// frob:ticket 01M9QFJY82D6M52RMP6WZB5TPA
pub fn join(mut base: External, snap: &Snapshot<Grimble>, files: &mut FileInterner) -> External {
    let project = external(snap, files);
    base.findings.extend(project.findings);
    base.rule_ids.extend(project.rule_ids);
    base.warnings.extend(project.warnings);
    base
}
