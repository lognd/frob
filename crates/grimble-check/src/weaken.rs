//! Policy weakened from outside the model (ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0).
//!
//! The model file is the one source of authority. Three config knobs can still make a run
//! judge less than the model says: a `[packs.severity]` demotion of a CAP rule, a `[check] exclude`
//! that hides files a node owns, and a selected profile (`[grimble] profile` or
//! `GRIMBLE_PROFILE`). Every run that has one of them says so, once, in the text header and in the
//! `weakened_by_config` array of the JSON document.

use std::path::Path;

use gob_walk::{FileEntry, Glob};
use grimble_model::ModelFiles;

use crate::config::{GrimbleTable, PRODUCT, RuleOverrides};

/// The sentences for every way the run's policy is weaker than the model, in a stable order.
#[must_use]
pub fn collect(
    root: &Path,
    model: &ModelFiles,
    table: &GrimbleTable,
    overrides: &RuleOverrides,
    walked: &[FileEntry],
) -> Vec<String> {
    let mut out = Vec::new();
    let env_profile = std::env::var("GRIMBLE_PROFILE").unwrap_or_default();
    if !env_profile.is_empty() {
        out.push(format!(
            "profile `{env_profile}` is selected by GRIMBLE_PROFILE: `profile=` grants are judged under it everywhere"
        ));
    } else if !table.profile.is_empty() {
        out.push(format!(
            "profile `{}` is selected by `[grimble] profile`: `profile=` grants are judged under it everywhere",
            table.profile
        ));
    }
    for (atom, rules) in &model.pack_severity {
        for (rule, level) in rules {
            if rule.starts_with("CAP") && level != "error" {
                out.push(format!(
                    "`[packs.severity]` demotes {rule} for `{atom}` to `{level}`"
                ));
            }
        }
    }
    // frob:ticket 01M8MRTDGQ0B11WWQ45XJB9SY4
    for id in &overrides.off {
        out.push(format!(
            "`[rules.{id}] severity = \"off\"` switches {id} off"
        ));
    }
    if table.accept_max_days > u64::from(grimble_model::check::DEFAULT_ACCEPT_MAX_DAYS) {
        let ceiling = grimble_model::check::MAX_ACCEPT_MAX_DAYS;
        let clamp = if table.accept_max_days > u64::from(ceiling) {
            format!("; it is clamped to the ceiling of {ceiling} days")
        } else {
            String::new()
        };
        out.push(format!(
            "`[grimble] accept_max_days = {}` lets an `accept` run longer than the default {} days{clamp}",
            table.accept_max_days,
            grimble_model::check::DEFAULT_ACCEPT_MAX_DAYS
        ));
    }
    out.extend(excluded_owned(root, model, walked));
    tracing::info!(count = out.len(), "policy weakened outside the model");
    out
}

/// One sentence when a `[check] exclude` hides files a node's `owns` selector reaches.
fn excluded_owned(root: &Path, model: &ModelFiles, walked: &[FileEntry]) -> Option<String> {
    let table = gob_check::CheckTable::load(root, PRODUCT).ok()?;
    if table.exclude.is_empty() {
        return None;
    }
    let base = vec![format!("/.{PRODUCT}/"), "/target/".to_owned()];
    let all = gob_walk::walk(
        root,
        &gob_walk::WalkConfig {
            exclude: base,
            size_cap: table.size_cap,
            ..gob_walk::WalkConfig::default()
        },
    )
    .ok()?;
    let seen: std::collections::BTreeSet<&str> = walked.iter().map(|e| e.path.as_str()).collect();
    let bound = grimble_bind::model::load(model);
    let globs: Vec<Glob> = bound
        .entities
        .values()
        .filter(|e| e.kind == grimble_model::ast::EntityKind::Node)
        .flat_map(|e| e.clauses_of(grimble_bind::Role::Owns))
        .filter_map(|c| c.selector_text.as_deref())
        .map(|t| t.trim().trim_matches('"'))
        .map(|t| t.split_once("::").map_or(t, |(f, _)| f))
        .filter_map(|t| Glob::parse(t).ok())
        .collect();
    let hidden: Vec<&str> = all
        .files
        .iter()
        .map(|e| e.path.as_str())
        .filter(|p| !seen.contains(p))
        .filter(|p| globs.iter().any(|g| g.matches_path(p)))
        .collect();
    let first = hidden.first()?;
    Some(format!(
        "`[check] exclude` hides {} file(s) a node owns from every rule (first: {first})",
        hidden.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: &str = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/**\";\n}\n";

    /// A repo with `src/a.py`, the model and a `grimble.toml` of `toml`; returns the walk with its excludes.
    fn repo(toml: &str) -> (tempfile::TempDir, ModelFiles, GrimbleTable, Vec<FileEntry>) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::create_dir_all(dir.path().join("design")).unwrap();
        // frob:accept LOG001 because="test fixture writes temp files, not log output"
        std::fs::write(dir.path().join("src/a.py"), "x = 1\n").unwrap();
        // frob:accept LOG001 because="test fixture writes temp files, not log output"
        std::fs::write(dir.path().join("design/model.grmb"), MODEL).unwrap();
        // frob:accept LOG001 because="test fixture writes temp files, not log output"
        std::fs::write(dir.path().join("grimble.toml"), toml).unwrap();
        let walked = crate::walk_repo(dir.path()).unwrap();
        let mut model = ModelFiles::new().with_file("design/model.grmb", MODEL.as_bytes().to_vec());
        if let Ok(p) = crate::config::PacksTable::load(dir.path()) {
            model.pack_severity = p.severity;
        }
        let table = GrimbleTable::load(dir.path()).unwrap();
        (dir, model, table, walked)
    }

    // frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
    // frob:tests crates/grimble-check/src/weaken.rs::collect
    /// A repo with default config weakens nothing.
    #[test]
    fn a_default_config_weakens_nothing() {
        let (dir, model, table, walked) = repo("");
        assert!(
            collect(
                dir.path(),
                &model,
                &table,
                &RuleOverrides::default(),
                &walked
            )
            .is_empty()
        );
    }

    // frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
    // frob:tests crates/grimble-check/src/weaken.rs::collect
    /// A `[packs.severity]` demotion of a CAP rule is listed.
    #[test]
    fn a_packs_severity_demotion_is_listed() {
        let (dir, model, table, walked) =
            repo("[packs.severity.\"env.read\"]\nCAP001 = \"warn\"\n");
        let got = collect(
            dir.path(),
            &model,
            &table,
            &RuleOverrides::default(),
            &walked,
        );
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].contains("CAP001") && got[0].contains("env.read"),
            "{got:?}"
        );
    }

    // frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
    // frob:tests crates/grimble-check/src/weaken.rs::collect
    /// A rule switched off and an `accept_max_days` above the default are listed.
    #[test]
    fn an_off_rule_and_a_long_accept_horizon_are_listed() {
        let (dir, model, table, walked) = repo(
            "[grimble]
accept_max_days = 400
",
        );
        let off = RuleOverrides::parse(
            "[rules.NEAT001]
severity = \"off\"
",
            Path::new("grimble.toml"),
        )
        .unwrap();
        let got = collect(dir.path(), &model, &table, &off, &walked);
        assert!(got.iter().any(|g| g.contains("NEAT001")), "{got:?}");
        assert!(
            got.iter().any(|g| g.contains("accept_max_days = 400")),
            "{got:?}"
        );
    }

    // frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
    // frob:tests crates/grimble-check/src/weaken.rs::collect
    /// A `[grimble] profile` is listed.
    #[test]
    fn a_selected_profile_is_listed() {
        let (dir, model, table, walked) = repo("[grimble]\nprofile = \"test\"\n");
        let got = collect(
            dir.path(),
            &model,
            &table,
            &RuleOverrides::default(),
            &walked,
        );
        assert!(got.iter().any(|g| g.contains("profile `test`")), "{got:?}");
    }

    // frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
    // frob:tests crates/grimble-check/src/weaken.rs::collect
    /// An exclude that hits owned files is listed; one that hits only unowned files is not.
    #[test]
    fn an_exclude_hitting_owned_files_is_listed() {
        let (dir, model, table, walked) = repo("[check]\nexclude = [\"src/\"]\n");
        let got = collect(
            dir.path(),
            &model,
            &table,
            &RuleOverrides::default(),
            &walked,
        );
        assert!(got.iter().any(|g| g.contains("src/a.py")), "{got:?}");
        let (dir, model, table, walked) = repo("[check]\nexclude = [\"docs/\"]\n");
        assert!(
            collect(
                dir.path(),
                &model,
                &table,
                &RuleOverrides::default(),
                &walked
            )
            .is_empty()
        );
    }
}
