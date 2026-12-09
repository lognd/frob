//! A structural summary of one workflow, and the string list of one YAML key, for callers that
//! describe a repository (`frob init`) rather than judge it.

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD

use crate::workflow::{Job, Workflow, key, run_of};
use crate::yaml::Value;

/// What a parsed workflow declares, read from the YAML tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowSummary {
    /// The top-level `name:`, when the workflow has one.
    pub name: Option<String>,
    /// The event names that trigger it, sorted.
    pub triggers: Vec<String>,
    /// The job ids in file order.
    pub jobs: Vec<String>,
    /// True when a `run:` step invokes the `frob` program.
    pub runs_frob: bool,
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
/// Summarise the workflow `text` read from `path`.
///
/// # Errors
/// The YAML parser's message when the text is not a workflow mapping.
pub fn summarize_workflow(path: &str, text: &str) -> Result<WorkflowSummary, String> {
    let wf = Workflow::parse(path, text)?;
    let jobs = wf.jobs();
    let runs_frob = jobs
        .iter()
        .flat_map(Job::steps)
        .filter_map(run_of)
        .any(invokes_frob);
    Ok(WorkflowSummary {
        name: key(&wf.root, "name")
            .and_then(Value::as_str)
            .map(str::to_owned),
        triggers: wf.triggers().into_iter().collect(),
        jobs: jobs.iter().map(|j| j.id.to_owned()).collect(),
        runs_frob,
    })
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
/// True when some command word of the script is the `frob` program (bare or by path).
fn invokes_frob(script: &str) -> bool {
    script
        .split(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|' | '(' | ')'))
        .any(|word| word.rsplit(['/', '\\']).next() == Some("frob"))
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
/// The strings of the sequence under top-level `key_name` of a YAML mapping (`pnpm-workspace.yaml`'s `packages`).
///
/// # Errors
/// The YAML parser's message when the text does not parse.
pub fn top_level_strings(text: &str, key_name: &str) -> Result<Vec<String>, String> {
    let root = crate::yaml::from_str(text)?;
    Ok(key(&root, key_name)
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

    // frob:tests crates/grimble-ci/src/summary.rs::summarize_workflow
    #[test]
    fn a_workflow_is_summarised_structurally() {
        let text = "name: CI\non:\n  push:\n  pull_request:\njobs:\n  a:\n    steps:\n      - run: echo hi\n  b:\n    steps:\n      - run: |\n          cargo build\n          frob check\n";
        let s = summarize_workflow("ci.yml", text).unwrap();
        assert_eq!(s.name.as_deref(), Some("CI"));
        assert_eq!(s.triggers, ["pull_request", "push"]);
        assert_eq!(s.jobs, ["a", "b"]);
        assert!(s.runs_frob);
    }

    // frob:tests crates/grimble-ci/src/summary.rs::summarize_workflow
    #[test]
    fn a_workflow_that_only_names_frob_in_a_word_does_not_run_it() {
        let text = "on: push\njobs:\n  a:\n    steps:\n      - run: echo frobnicate\n";
        assert!(!summarize_workflow("ci.yml", text).unwrap().runs_frob);
    }

    // frob:tests crates/grimble-ci/src/summary.rs::summarize_workflow
    #[test]
    fn a_non_mapping_is_an_error() {
        assert!(summarize_workflow("ci.yml", "- a\n- b\n").is_err());
    }

    // frob:tests crates/grimble-ci/src/summary.rs::top_level_strings
    #[test]
    fn a_string_list_is_read_by_key() {
        let got = top_level_strings("packages:\n  - 'a/*'\n  - b\n", "packages").unwrap();
        assert_eq!(got, ["a/*", "b"]);
        assert!(top_level_strings("x: 1\n", "packages").unwrap().is_empty());
    }
}
