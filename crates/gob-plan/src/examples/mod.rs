//! Examples are tests (docs/design/shared/grl-spec.md section 9): the expectation markers an example carries and the
//! judge that compares them with what a run reported.
//!
//! This layer is pure: it reads marker comments and `expect` lines, takes the findings a run
//! produced as plain [`Actual`] values and says pass or GRL016 with the expected-versus-actual
//! diff. [`runner`] produces those findings: it lowers the rule, builds the example's model, runs
//! the executor and hands the result to the judge.

mod cells;
pub mod judge;
pub mod markers;
mod model_reader;
mod paths;
mod resolves;
pub mod runner;
mod side;

pub use judge::{ExampleResult, GRL016, judge, judge_fixed};
pub use markers::{Actual, Expected, Level, Mark, expect_line, parse_markers};
pub use model_reader::{
    ArtifactReader, FlowReader, ModelArtifactRow, ModelFlowRow, ModelNodeRow, ModelReader,
    ScopedGrant, install_artifact_reader, install_flow_reader, install_model_reader,
};
pub use paths::{AttrPath, attr_paths, flow_paths};
pub use runner::{RunError, run_example};

/// Section-12 corpus rules run through `run_example`: directive, `calls`, `resolves to` and language-less examples.
#[cfg(test)]
mod tests {
    // frob:ticket 01M4XJMM949EHC6X13TYJPYE5V
    use super::run_example;
    use crate::grl::parse;
    use gob_text::FileInterner;

    fn run_all(name: &str, src: &str) {
        run_except(name, src, &[]);
    }

    /// Runs every example except the indices in `skip` (blocked on model gaps outside this crate).
    fn run_except(name: &str, src: &str, skip: &[usize]) {
        let parsed = parse(FileInterner::new().intern(name), src);
        assert!(parsed.is_ok(), "{name}: {:?}", parsed.errors);
        let rule = &parsed.file.rules[0];
        assert!(!rule.examples.is_empty(), "{name} has no examples");
        for (i, e) in rule.examples.iter().enumerate() {
            if skip.contains(&i) {
                continue;
            }
            let r = run_example(rule, e).unwrap_or_else(|err| panic!("{name} example {i}: {err}"));
            assert!(r.passed, "{name} example {i}: {}", r.diff);
        }
    }

    // frob:tests crates/gob-plan/src/examples/runner.rs::run_example
    #[test]
    fn todo001_directive_examples_pass() {
        run_all("TODO001.grl", include_str!("corpus/TODO001.grl"));
    }

    // frob:tests crates/gob-plan/src/examples/runner.rs::run_example
    #[test]
    fn cov001_calls_examples_pass() {
        run_all("COV001.grl", include_str!("corpus/COV001.grl"));
    }

    // frob:tests crates/gob-plan/src/examples/runner.rs::run_example
    #[test]
    fn neat013_resolves_to_examples_pass() {
        run_all("NEAT013.grl", include_str!("corpus/NEAT013.grl"));
    }

    // frob:tests crates/gob-plan/src/examples/runner.rs::run_example
    #[test]
    fn scope001_language_less_examples_pass() {
        run_all("SCOPE001.grl", include_str!("corpus/SCOPE001.grl"));
    }

    // frob:tests crates/gob-plan/src/examples/runner.rs::run_example
    #[test]
    fn inv002_config_row_import_examples_pass() {
        run_all("INV002.grl", include_str!("corpus/INV002.grl"));
    }

    // frob:tests crates/gob-plan/src/examples/runner.rs::run_example
    #[test]
    fn doc002_multi_file_link_examples_pass() {
        run_all("DOC002.grl", include_str!("corpus/DOC002.grl"));
    }

    /// The six section-12 rules (TODO001 DOC002 COV001 INV002 SCOPE001 NEAT013) lower, so no example fails to lower.
    // frob:tests crates/gob-plan/src/examples/runner.rs::run_example
    #[test]
    fn section_12_rules_never_fail_with_a_lowering_error() {
        use crate::examples::RunError;
        let fixtures = [
            (
                "TODO001.grl",
                include_str!("../grl/parse/tests/fixtures/TODO001.grl"),
            ),
            (
                "DOC002.grl",
                include_str!("../grl/parse/tests/fixtures/DOC002.grl"),
            ),
            (
                "COV001.grl",
                include_str!("../grl/parse/tests/fixtures/COV001.grl"),
            ),
            (
                "INV002.grl",
                include_str!("../grl/parse/tests/fixtures/INV002.grl"),
            ),
            (
                "SCOPE001.grl",
                include_str!("../grl/parse/tests/fixtures/SCOPE001.grl"),
            ),
            (
                "NEAT013.grl",
                include_str!("../grl/parse/tests/fixtures/NEAT013.grl"),
            ),
        ];
        for (name, src) in fixtures {
            let parsed = parse(FileInterner::new().intern(name), src);
            assert!(parsed.is_ok(), "{name}: {:?}", parsed.errors);
            let rule = &parsed.file.rules[0];
            for (i, e) in rule.examples.iter().enumerate() {
                if let Err(RunError::Lower(err)) = run_example(rule, e) {
                    panic!("{name} example {i}: {err}");
                }
            }
        }
    }
}
