//! `frob next`: the one entry verb that tells a user what to do next (docs/design/shared/adoption.md section 6, slice AD2).
//!
//! Read-only and idempotent: it runs the adoption detectors of `frob_check::adoption` over the
//! repository and prints at most three steps (all of them with `--all`). It exits 0 always and works
//! with no `frob.toml`, since it is the verb that explains what to set up. Nothing here can fail a build.

// frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use gob_rules::Audience;
use schemars::JsonSchema;
use serde::Serialize;

use frob_check::adoption::{Gap, detect};

use crate::pretty::PrettyExt;
use crate::workspace::Located;

/// Steps shown without `--all`.
const DEFAULT_STEPS: usize = 3;

/// The order steps are offered in: the cheapest, most widely useful first.
const PRIORITY: [&str; 4] = ["ADOPT004", "ADOPT001", "ADOPT003", "ADOPT007"];

/// The GitHub Actions step `--ci` prints.
const CI_STEP: &str = "- name: frob check\n  run: frob check";

/// `next` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct NextArgs {
    #[arg(long, help = "List every step, not only the first three")]
    all: bool,
    #[arg(long, help = "Print the CI workflow step that runs `frob check`")]
    ci: bool,
    #[arg(
        long = "for",
        value_name = "WHO",
        value_parser = ["agent", "human"],
        help = "Format for an agent (no prose) or a human; default is detected from the environment"
    )]
    who: Option<String>,
}

/// One step `frob next` offers: an adoption gap seen as work to do.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct NextStep {
    /// The `ADOPT` rule id; `frob explain <id>` is its page.
    pub id: String,
    /// What was seen.
    pub fact: String,
    /// The command to run, structured.
    pub command: gob_diagnostics::RemedyCommand,
    /// The command as pasteable text.
    pub run: String,
    /// The tutorial command that teaches it.
    pub topic: String,
    /// `low` or `medium`: how much work the step is.
    pub effort: String,
    /// The product whose verb runs the step.
    pub product: String,
}

/// The `gob.next/1` document.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct NextData {
    /// The steps, in the order to take them.
    pub steps: Vec<NextStep>,
    /// Gaps beyond those shown (0 with `--all`).
    pub more: usize,
    /// Ladder regressions: always empty until the `[adoption]` ladder exists (slice AD5).
    pub regressions: Vec<String>,
    /// Waived requirements: always empty until waivers exist (slice AD6).
    pub waived: Vec<String>,
    /// Dismissed gaps: always empty until dismissals exist (slice AD6).
    pub dismissed: Vec<String>,
    /// The CI step to add, with `--ci`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci_step: Option<String>,
}

/// Say what to do next: the adoption gaps of this repository as at most three copyable steps; never fails.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "next",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, usage, internal)
)]
pub struct Next {
    all: bool,
    ci: bool,
    who: Option<String>,
}

impl Command for Next {
    type Data = NextData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<NextArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<NextArgs>(m)?;
        Ok(Self {
            all: a.all,
            ci: a.ci,
            who: a.who,
        })
    }

    // frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
    fn run(&self, ctx: &Context) -> Outcome<NextData> {
        let root = Located::discover(&ctx.cwd).root;
        let agent = match self.who.as_deref() {
            Some("agent") => true,
            Some(_) => false,
            None => ctx.audience == Audience::Agent,
        };
        let data = build(detect(&root), self.all, self.ci);
        tracing::info!(steps = data.steps.len(), more = data.more, agent, "next");
        let rows = rows(&data, agent);
        Ok(Payload::new(data).with_pretty(rows))
    }
}

/// The document for `gaps`: ordered, capped unless `all`, or only the CI step when `ci`.
fn build(mut gaps: Vec<Gap>, all: bool, ci: bool) -> NextData {
    gaps.sort_by_key(|g| {
        PRIORITY
            .iter()
            .position(|p| *p == g.rule)
            .unwrap_or(PRIORITY.len())
    });
    let ci_step = (ci && gaps.iter().any(|g| g.rule == "ADOPT004")).then(|| CI_STEP.to_owned());
    if ci {
        gaps.retain(|g| g.rule == "ADOPT004");
    }
    let total = gaps.len();
    let shown = if all { total } else { DEFAULT_STEPS.min(total) };
    let steps = gaps.into_iter().take(shown).map(step).collect();
    NextData {
        steps,
        more: total - shown,
        regressions: Vec::new(),
        waived: Vec::new(),
        dismissed: Vec::new(),
        ci_step,
    }
}

/// One gap as a step.
fn step(gap: Gap) -> NextStep {
    let effort = match gap.rule.as_str() {
        "ADOPT001" | "ADOPT007" => "medium",
        _ => "low",
    };
    NextStep {
        id: gap.rule,
        fact: gap.fact,
        product: gap.command.product.clone(),
        command: gap.command,
        run: gap.run,
        topic: gap.topic.render(),
        effort: effort.to_owned(),
    }
}

/// The text view: prose for a human, bare `id, command, topic` lines for an agent.
fn rows(data: &NextData, agent: bool) -> Vec<String> {
    if agent {
        let mut out: Vec<String> = data
            .steps
            .iter()
            .map(|s| format!("{}, {}, {}", s.id, s.run, s.topic))
            .collect();
        out.extend(data.ci_step.clone());
        return out;
    }
    if data.steps.is_empty() {
        return vec!["nothing to do".to_owned()];
    }
    let mut out = vec![format!("{} step(s), nothing failing", data.steps.len())];
    for (i, s) in data.steps.iter().enumerate() {
        out.push(format!(
            "{}. {}   {}      learn: {}",
            i + 1,
            s.fact,
            s.run,
            s.topic
        ));
    }
    if data.more > 0 {
        out.push(format!("{} more: frob next --all", data.more));
    }
    if let Some(step) = &data.ci_step {
        out.push(step.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    use frob_check::adoption::{Facts, detect_from};

    fn loud() -> Vec<Gap> {
        let mut files: Vec<String> = (0..6).map(|i| format!("src/m{i}.rs")).collect();
        files.extend(["Cargo.lock", "a.css", "b.css", "c.tsx"].map(str::to_owned));
        let facts = Facts {
            files,
            markers: BTreeSet::new(),
            workflows: vec![(
                ".github/workflows/ci.yml".to_owned(),
                "run: make".to_owned(),
            )],
        };
        detect_from(&facts, &BTreeSet::new())
    }

    // frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
    // frob:tests crates/frob/src/next_cmd.rs::build
    #[test]
    fn three_steps_by_priority_and_the_rest_counted_then_all_lists_them() {
        let d = build(loud(), false, false);
        let ids: Vec<&str> = d.steps.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["ADOPT004", "ADOPT001", "ADOPT003"]);
        assert_eq!(d.more, 1);
        let all = build(loud(), true, false);
        assert_eq!(all.steps.len(), 4);
        assert_eq!(all.more, 0);
    }

    // frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
    // frob:tests crates/frob/src/next_cmd.rs::build
    #[test]
    fn ci_keeps_only_the_check_step_and_prints_the_snippet() {
        let d = build(loud(), false, true);
        assert_eq!(d.steps.len(), 1);
        assert_eq!(d.ci_step.as_deref(), Some(CI_STEP));
        assert!(build(Vec::new(), false, true).ci_step.is_none());
    }

    // frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
    // frob:tests crates/frob/src/next_cmd.rs::rows
    #[test]
    fn agent_rows_are_bare_lines_and_an_empty_human_view_says_nothing_to_do() {
        let d = build(loud(), false, false);
        let agent = rows(&d, true);
        assert_eq!(agent[0], "ADOPT004, frob check, frob tutorial first");
        assert!(agent.iter().all(|r| r.matches(", ").count() == 2));
        let empty = build(Vec::new(), false, false);
        assert_eq!(rows(&empty, false), ["nothing to do"]);
        assert!(rows(&empty, true).is_empty());
    }
}
