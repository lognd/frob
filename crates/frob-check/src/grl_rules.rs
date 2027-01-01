//! The repository's own GRL rules run by `frob check`: every `.grl` file under the `[grl] paths`
//! (default `rules/`) is compiled and each of its rules is executed over the walked source files,
//! reporting findings like native rules (`docs/design/shared/grl-spec.md` section 9).
//!
//! `GRL016` (see [`crate::grl`]) judges that a rule file's examples hold; this module judges the
//! repository against the rules. A file that does not compile is a warning naming `frob rule check`
//! and its rules do not run; a source file that cannot be folded to a model is an Unresolved
//! finding, never a silent clean. A rule scoped to one language stays quiet on files of another:
//! that is scope, not a gap.

// frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW

use std::path::Path;

use gob_check::{External, Snapshot};
use gob_config::ConfigTable;
use gob_plan::check::{Severity as DiagSeverity, compile_diagnostics};
use gob_plan::exec::Input;
use gob_plan::exec::message::render_message;
use gob_plan::exec::outcome::{Kind, outcomes};
use gob_plan::exec::relations::Relations;
use gob_plan::lower::lower_source;
use gob_plan::plan::{Langs, Plan};
use gob_rules::{Finding, RuleId, Severity, UnresolvedReason};
use gob_text::{FileInterner, Span, TextRange};

use crate::product::Frob;

/// The largest file (bytes) folded to a model; bigger ones are warned about and skipped.
const MAX_FILE_BYTES: usize = 1 << 20;

/// The `[grl]` table of `frob.toml`: which repository rule files `frob check` runs.
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "grl")]
pub struct GrlTable {
    /// Run the repository's `.grl` rules over the repository; false leaves only the `GRL016` example check.
    #[config(default = true)]
    pub enabled: bool,
    /// Rule files to run: a directory prefix ending in `/` or one `.grl` file, relative to the repository root.
    #[config(default = vec!["rules/".to_owned()])]
    pub paths: Vec<String>,
    /// Rule ids that do not run (`"NOPE001"`); the rule file still compiles and its examples still run.
    #[config(default = Vec::new())]
    pub disable: Vec<String>,
    /// When not empty, only these rule ids run (`disable` still removes from them).
    #[config(default = Vec::new())]
    pub only: Vec<String>,
}

/// Whether `path` is a `.grl` file named by one of the configured `paths`.
// frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
fn is_rule_file(path: &str, paths: &[String]) -> bool {
    Path::new(path).extension().is_some_and(|x| x == "grl")
        && paths
            .iter()
            .any(|p| path == p || (p.ends_with('/') && path.starts_with(p.as_str())))
}

/// The GRL language word of a source path, from its extension; `None` for a file no rule reads.
// frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
fn lang_word(path: &str) -> Option<&'static str> {
    let ext = path.rsplit_once('.')?.1.to_ascii_lowercase();
    match ext.as_str() {
        "rs" => Some("rust"),
        "py" => Some("python"),
        "ts" | "tsx" => Some("typescript"),
        "js" | "jsx" | "mjs" | "cjs" => Some("javascript"),
        "cs" => Some("csharp"),
        "go" => Some("go"),
        "java" => Some("java"),
        "md" => Some("markdown"),
        "toml" => Some("toml"),
        "yml" | "yaml" => Some("yaml"),
        _ => None,
    }
}

/// Whether `plan` reads files of GRL language `lang`.
// frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
fn reads(plan: &Plan, lang: &str) -> bool {
    let p = plan.parts();
    match &p.langs {
        Langs::Any => true,
        Langs::Nothing => false,
        Langs::Only(ids) => ids.iter().any(|&i| p.strings[i as usize] == lang),
    }
}

/// Whether the configuration lets rule `id` run.
// frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
fn selected(id: &str, cfg: &GrlTable) -> bool {
    (cfg.only.is_empty() || cfg.only.iter().any(|o| o == id))
        && !cfg.disable.iter().any(|d| d == id)
}

/// The warning for a rule file that did not compile.
// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
fn not_run(path: &str, why: &str) -> String {
    format!(
        "{path} does not compile, so its rules did not run: {why} (run `frob rule check {path}` for the diagnostics)"
    )
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// The message of the first error diagnostic of the rule file, if it has one.
fn first_compile_error(path: &str, text: &str) -> Option<String> {
    compile_diagnostics(path, text)
        .into_iter()
        .find(|d| d.severity == DiagSeverity::Error)
        .map(|d| d.message)
}

/// One rule file's selected plans, or the warning naming why it did not run.
// frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
pub(crate) fn compile(path: &str, text: &str, cfg: &GrlTable) -> Result<Vec<Plan>, String> {
    if let Some(why) = first_compile_error(path, text) {
        return Err(not_run(path, &why));
    }
    let plans = lower_source(path, text).map_err(|e| not_run(path, &e.to_string()))?;
    Ok(plans
        .into_iter()
        .filter(|p| selected(p.rule(), cfg))
        .collect())
}

/// The Unresolved finding of `plan` for a file that could not be folded: it was not judged.
// frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
fn not_judged(plan: &Plan, path: &str, why: &str, files: &mut FileInterner) -> Option<Finding> {
    let id = plan.rule().parse::<RuleId>().ok()?;
    let message = format!(
        "{} cannot judge {path}: {why}, so the absence of a finding there is not a clean result",
        plan.rule()
    );
    let span = Span::new(files.intern(path), TextRange::default());
    Some(
        Finding::new(
            id,
            Severity::Unresolved,
            Some(span),
            message,
            &format!("{path}:parse-failed"),
        )
        .with_reason(UnresolvedReason::ParseFailed),
    )
}

/// The fired findings of `plans` over one source file; the message names the next command.
// frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
pub(crate) fn judge(
    plans: &[&Plan],
    path: &str,
    text: &str,
    files: &mut FileInterner,
) -> Vec<Finding> {
    let folded = gob_symbols::model_of_source_checked(path, text)
        .map_err(|e| e.to_string())
        .and_then(|m| {
            gob_text::SourceText::new(text.to_owned())
                .map(|s| (m, s))
                .map_err(|e| e.to_string())
        });
    let (model, source) = match folded {
        Ok(x) => x,
        Err(why) => {
            return plans
                .iter()
                .filter_map(|p| not_judged(p, path, &why, files))
                .collect();
        }
    };
    let input = Input {
        model: &model,
        source: Some(&source),
    };
    let interned = files.intern(path);
    let mut out = Vec::new();
    for plan in plans {
        let Ok(id) = plan.rule().parse::<RuleId>() else {
            tracing::warn!(
                rule = plan.rule(),
                "GRL rule id is not a valid rule id; skipped"
            );
            continue;
        };
        let found = match outcomes(plan, &input, &Relations::new()) {
            Ok(o) => o.findings,
            Err(err) => {
                tracing::warn!(path, rule = plan.rule(), %err, "repository GRL rule did not run");
                continue;
            }
        };
        for f in found.iter().filter(|f| f.kind == Kind::Fire) {
            let Some(span) = f
                .subject
                .and_then(|n| model.term().node(n).location().span())
                .map(|s| s.range)
            else {
                continue;
            };
            let message = format!(
                "{} (repository rule {}; see `frob rule why {} {path}:LINE` and `frob rule test` on its rule file)",
                render_message(plan, &input, f),
                plan.rule(),
                plan.rule()
            );
            out.push(Finding::new(
                id.clone(),
                Severity::Error,
                Some(Span::new(interned, span)),
                message,
                path,
            ));
        }
    }
    out
}

/// The repository rules' external stage: findings, rule ids and warnings.
///
/// Empty when `[grl] enabled = false`, when no rule file is configured, or when none compile.
// frob:ticket 01MADYTKXNB3PQKJ5SWC9FK5ZW
pub(crate) fn external(snap: &Snapshot<Frob>, files: &mut FileInterner) -> External {
    let cfg = match gob_config::load::<GrlTable>(&snap.core.root, "frob") {
        Ok(t) => t.value,
        Err(err) => {
            return External {
                warnings: vec![format!(
                    "[grl] in frob.toml is unusable, so repository rules did not run: {err}"
                )],
                ..External::default()
            };
        }
    };
    if !cfg.enabled {
        tracing::info!("[grl] enabled = false: repository GRL rules not run");
        return External::default();
    }
    let mut ext = External::default();
    let mut plans: Vec<Plan> = Vec::new();
    for entry in snap
        .core
        .entries
        .iter()
        .filter(|e| is_rule_file(&e.path, &cfg.paths))
    {
        let Ok(text) = snap.core.text(&entry.path) else {
            continue;
        };
        match compile(&entry.path, &text, &cfg) {
            Ok(found) => plans.extend(found),
            Err(warning) => ext.warnings.push(warning),
        }
    }
    if plans.is_empty() {
        return ext;
    }
    ext.rule_ids = plans.iter().map(|p| p.rule().to_owned()).collect();
    for entry in snap
        .core
        .entries
        .iter()
        .filter(|e| !is_rule_file(&e.path, &cfg.paths))
    {
        let Some(lang) = lang_word(&entry.path) else {
            continue;
        };
        let applicable: Vec<&Plan> = plans.iter().filter(|p| reads(p, lang)).collect();
        if applicable.is_empty() {
            continue;
        }
        let Ok(text) = snap.core.text(&entry.path) else {
            continue;
        };
        if text.len() > MAX_FILE_BYTES {
            ext.warnings.push(format!(
                "not analyzed by repository rules: {} is {} bytes, over the {MAX_FILE_BYTES}-byte limit; split the file or exclude it",
                entry.path,
                text.len()
            ));
            continue;
        }
        ext.findings
            .extend(judge(&applicable, &entry.path, &text, files));
    }
    tracing::info!(
        rules = plans.len(),
        findings = ext.findings.len(),
        "repository GRL rules ran"
    );
    ext
}

#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    reason = "tests write fixtures with std::fs, not a walked snapshot"
)]
mod tests {
    use crate::{CheckOptions, run};

    const RULE: &str = r#"rule NOPE001 "danger-call" {
  lang rust
  severity error
  find c: call where c.callee == "danger"
  report c "danger on line {c.line}"
  example fire rust """
    fn b() {
        danger(); //~ error
    }
  """
  example clean rust """
    fn b() {
        safe();
    }
  """
  explain """
    Danger bites.

    ## Remedy
    Call something safe.
  """
}
"#;

    fn repo(src: &str, config: Option<&str>) -> tempfile::TempDir {
        let d = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(d.path().join("rules")).expect("mkdir");
        std::fs::create_dir_all(d.path().join("src")).expect("mkdir");
        std::fs::write(d.path().join("rules/nope.grl"), RULE).expect("write");
        std::fs::write(d.path().join("src/lib.rs"), src).expect("write");
        if let Some(c) = config {
            std::fs::write(d.path().join("frob.toml"), c).expect("write");
        }
        d
    }

    fn report(root: &std::path::Path) -> gob_check::CheckReport {
        let opts = CheckOptions {
            skip_telemetry: true,
            skip_tools: true,
            ..CheckOptions::default()
        };
        run(root, &opts).expect("check runs")
    }

    fn nope(r: &gob_check::CheckReport) -> Vec<&gob_rules::Finding> {
        r.findings
            .iter()
            .filter(|f| f.rule.as_str() == "NOPE001")
            .collect()
    }

    // frob:tests crates/frob-check/src/grl_rules.rs::external
    #[test]
    fn a_repository_rule_that_matches_is_a_finding_naming_the_next_command() {
        let d = repo("fn a() {\n    danger();\n}\n", None);
        let r = report(d.path());
        let found = nope(&r);
        assert_eq!(found.len(), 1, "{:?}", r.findings);
        assert!(
            found[0].message.contains("danger on line 2"),
            "{}",
            found[0].message
        );
        assert!(
            found[0].message.contains("frob rule why"),
            "{}",
            found[0].message
        );
    }

    // frob:tests crates/frob-check/src/grl_rules.rs::external
    #[test]
    fn a_repository_rule_that_does_not_match_is_clean() {
        let d = repo("fn a() {\n    safe();\n}\n", None);
        let r = report(d.path());
        assert!(nope(&r).is_empty(), "{:?}", r.findings);
    }

    // frob:tests crates/frob-check/src/grl_rules.rs::selected
    #[test]
    fn a_disabled_rule_does_not_run() {
        let d = repo(
            "fn a() {\n    danger();\n}\n",
            Some("[grl]\ndisable = [\"NOPE001\"]\n"),
        );
        let r = report(d.path());
        assert!(nope(&r).is_empty(), "{:?}", r.findings);
    }

    // frob:tests crates/frob-check/src/grl_rules.rs::external
    #[test]
    fn the_whole_stage_can_be_turned_off() {
        let d = repo(
            "fn a() {\n    danger();\n}\n",
            Some("[grl]\nenabled = false\n"),
        );
        let r = report(d.path());
        assert!(nope(&r).is_empty(), "{:?}", r.findings);
    }

    // frob:tests crates/frob-check/src/grl_rules.rs::selected
    #[test]
    fn only_selects_rules_and_paths_selects_files() {
        let d = repo(
            "fn a() {\n    danger();\n}\n",
            Some("[grl]\nonly = [\"OTHER001\"]\n"),
        );
        assert!(nope(&report(d.path())).is_empty());
        let d = repo(
            "fn a() {\n    danger();\n}\n",
            Some("[grl]\npaths = [\"elsewhere/\"]\n"),
        );
        assert!(nope(&report(d.path())).is_empty());
    }
}
