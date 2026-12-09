//! A structural summary of one CI workflow, and the string list of one YAML key, for `frob init`
//! (which describes a repository rather than judging it).

// frob:ticket 01M9CAHE1G83TGMZHVAYHXACME

use serde_json::Value;

/// What a parsed workflow declares, read from the YAML tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct WorkflowSummary {
    /// The top-level `name:`, when the workflow has one.
    pub name: Option<String>,
    /// The event names that trigger it, sorted.
    pub triggers: Vec<String>,
    /// The job ids in file order.
    pub jobs: Vec<String>,
    /// True when a `run:` step invokes the `frob` program.
    pub runs_frob: bool,
}

// frob:ticket 01M9CAHE1G83TGMZHVAYHXACME
/// Summarise the workflow `text`.
///
/// # Errors
/// The YAML parser's message when the text is not a workflow mapping.
pub(super) fn summarize_workflow(text: &str) -> Result<WorkflowSummary, String> {
    let root: Value = serde_saphyr::from_str(text).map_err(|e| e.to_string())?;
    if !root.is_object() {
        return Err("the workflow root is not a mapping".to_owned());
    }
    let jobs = root.get("jobs").and_then(Value::as_object);
    let runs_frob = jobs
        .into_iter()
        .flat_map(|j| j.values())
        .filter_map(|job| job.get("steps")?.as_array())
        .flatten()
        .filter_map(|step| step.get("run")?.as_str())
        .any(invokes_frob);
    Ok(WorkflowSummary {
        name: root.get("name").and_then(Value::as_str).map(str::to_owned),
        triggers: triggers(root.get("on")),
        jobs: jobs.map_or_else(Vec::new, |j| j.keys().cloned().collect()),
        runs_frob,
    })
}

// frob:ticket 01M9CAHE1G83TGMZHVAYHXACME
/// The sorted event names of an `on:` value (a name, a list of names, or a mapping keyed by name).
fn triggers(on: Option<&Value>) -> Vec<String> {
    let mut names: Vec<String> = match on {
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        Some(Value::Object(m)) => m.keys().cloned().collect(),
        _ => Vec::new(),
    };
    names.sort();
    names.dedup();
    names
}

// frob:ticket 01M9CAHE1G83TGMZHVAYHXACME
/// True when some command word of the script is the `frob` program (bare or by path).
fn invokes_frob(script: &str) -> bool {
    script
        .split(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|' | '(' | ')'))
        .any(|word| word.rsplit(['/', '\\']).next() == Some("frob"))
}

// frob:ticket 01M9CAHE1G83TGMZHVAYHXACME
/// The strings of the sequence under top-level `key_name` of a YAML mapping (`pnpm-workspace.yaml`'s `packages`).
///
/// # Errors
/// The YAML parser's message when the text does not parse.
pub(super) fn top_level_strings(text: &str, key_name: &str) -> Result<Vec<String>, String> {
    let root: Value = serde_saphyr::from_str(text).map_err(|e| e.to_string())?;
    Ok(root
        .get(key_name)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/init/workflow_yaml.rs::summarize_workflow
    #[test]
    fn a_workflow_is_summarised_structurally() {
        let text = "name: CI\non:\n  push:\n  pull_request:\njobs:\n  a:\n    steps:\n      - run: echo hi\n  b:\n    steps:\n      - run: |\n          cargo build\n          frob check\n";
        let s = summarize_workflow(text).unwrap();
        assert_eq!(s.name.as_deref(), Some("CI"));
        assert_eq!(s.triggers, ["pull_request", "push"]);
        assert_eq!(s.jobs, ["a", "b"]);
        assert!(s.runs_frob);
    }

    // frob:tests crates/frob/src/init/workflow_yaml.rs::summarize_workflow
    #[test]
    fn a_workflow_that_only_names_frob_in_a_word_does_not_run_it() {
        let text = "on: push\njobs:\n  a:\n    steps:\n      - run: echo frobnicate\n";
        assert!(!summarize_workflow(text).unwrap().runs_frob);
    }

    // frob:tests crates/frob/src/init/workflow_yaml.rs::summarize_workflow
    #[test]
    fn a_non_mapping_is_an_error() {
        assert!(summarize_workflow("- a\n- b\n").is_err());
    }

    // frob:tests crates/frob/src/init/workflow_yaml.rs::top_level_strings
    #[test]
    fn a_string_list_is_read_by_key() {
        let got = top_level_strings("packages:\n  - 'a/*'\n  - b\n", "packages").unwrap();
        assert_eq!(got, ["a/*", "b"]);
        assert!(top_level_strings("x: 1\n", "packages").unwrap().is_empty());
    }
}
