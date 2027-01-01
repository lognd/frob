//! The generic `next` verb: the one entry verb that tells a user what to do next (docs/design/shared/adoption.md section 6, slice AD2).
//!
//! Read-only and idempotent: it runs the adoption detectors of [`gob_check::adoption`] over the
//! repository and prints at most three steps (all of them with `--all`). It exits 0 always and works
//! with no config file, since it is the verb that explains what to set up. Nothing here can fail a build.
//! `frob next` lists every gap; `grimble next` and `crunk next` list only the gaps whose command is
//! that product's own ([`next_verb!`](crate::next_verb)), so the three never disagree about a step.

// frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ

use gob_check::adoption::Gap;
use schemars::JsonSchema;
use serde::Serialize;

/// Steps shown without `--all`.
const DEFAULT_STEPS: usize = 3;

/// The order steps are offered in: setup first, then the cheapest, most widely useful.
const PRIORITY: [&str; 11] = [
    "ADOPT000", "ADOPT004", "ADOPT001", "ADOPT003", "ADOPT005", "ADOPT008", "ADOPT006", "ADOPT007",
    "ADOPT002", "ADOPT009", "ADOPT010",
];

/// The GitHub Actions step `--ci` prints.
pub const CI_STEP: &str = "- name: frob check\n  run: frob check";

// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
/// Keep only the gaps about `product`, judged by the product whose tutorial teaches them (`None` keeps all).
///
/// The topic, not the command, decides: `frob init --with grimble` is a frob command that sets up
/// grimble, so `grimble next` still offers it.
#[must_use]
pub fn only_product(mut gaps: Vec<Gap>, product: Option<&str>) -> Vec<Gap> {
    if let Some(p) = product {
        gaps.retain(|g| g.topic.product == p);
    }
    gaps
}

// frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC
/// The adoption gaps of the repository at `root`, setup first, as `next` sees them: `configs` are the
/// config files whose `[rules.ADOPT...]` switches silence a gap, `product` keeps only that product's.
#[must_use]
pub fn gaps(root: &std::path::Path, configs: &[&str], product: Option<&str>) -> Vec<Gap> {
    let setup = gob_check::adoption::Setup::read(root);
    let mut gaps: Vec<Gap> = gob_check::adoption::setup_gap(&setup).into_iter().collect();
    gaps.extend(gob_check::adoption::detect(root, configs));
    only_product(gaps, product)
}

/// One step `<product> next` offers: an adoption gap seen as work to do.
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
    /// Ladder regressions: why a declared `[adoption] level` no longer holds (`LADDER001` messages).
    pub regressions: Vec<String>,
    /// Waived requirements: one line per `[adoption] skip` an independent approval makes effective.
    pub waived: Vec<String>,
    /// Dismissed gaps: one line per gap a live `frob ack adopt:ID` row silences.
    pub dismissed: Vec<String>,
    /// The CI step to add, with `--ci`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci_step: Option<String>,
    /// The one command to run now: the first step's, or the gate (`<product> check`) when no step is left.
    pub next_command: String,
}

/// Define and register the `next` verb of one product.
///
/// `$product` is the product name literal; `$root` is `fn(&Path) -> PathBuf` locating the
/// repository root from the working directory; `$configs` is the `&[&str]` of config files whose
/// `[rules.ADOPT...]` switches silence a gap; `$only` is `Some(product)` to list only that
/// product's gaps, or `None` to list every gap; `$regressions` is `fn(&Path) -> Vec<String>`, the
/// messages of a declared adoption level that no longer holds (frob's `LADDER001`; none elsewhere);
/// `$render` is `fn(Payload<NextData>, Vec<String>, &Path) -> Payload<NextData>` attaching the text rows
/// (plain `with_rendered`, or colour-decorated).
#[macro_export]
macro_rules! next_verb {
    ($product:literal, $root:path, $configs:expr, $only:expr, $regressions:expr, $render:expr) => {
        use gob_cli::clap::{ArgMatches, Command as ClapCommand};
        use gob_cli::{CliError, Command, Context, Outcome, Payload};
        use gob_rules::Audience;
        use $crate::next_cmd::{NextData, build, gaps, rows};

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

        /// Say what to do next: the adoption gaps of this repository as at most three copyable steps; never fails.
        #[derive(Debug, Clone, Default, gob_cli::Command)]
        #[command(
            verb = "next",
            next = "check",
            topic = "first",
            example = "next --all",
            read_only,
            product = $product,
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
            // frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
            fn run(&self, ctx: &Context) -> Outcome<NextData> {
                let root = $root(&ctx.cwd);
                let agent = match self.who.as_deref() {
                    Some("agent") => true,
                    Some(_) => false,
                    None => ctx.audience == Audience::Agent,
                };
                // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
                let (open, dismissed) = $crate::next_cmd::open_gaps(
                    &root,
                    gaps(&root, $configs, $only),
                    ctx.clock.now(),
                );
                let mut data = build(open, self.all, self.ci, $product);
                data.dismissed = dismissed;
                data.waived = $crate::next_cmd::waived(&root);
                data.regressions = $regressions(&root);
                $crate::tracing::info!(product = $product, steps = data.steps.len(), more = data.more, agent, "next");
                let rows = rows(&data, agent, $product);
                Ok($render(Payload::new(data), rows, &root))
            }
        }
    };
}

/// `gaps` without those a live `frob ack adopt:ID` row silences, and one line per silenced gap.
// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
#[must_use]
pub fn open_gaps(
    root: &std::path::Path,
    gaps: Vec<Gap>,
    now: gob_time::Stamp,
) -> (Vec<Gap>, Vec<String>) {
    gob_check::adoption_state::without_dismissed(root, gaps, gob_time::Day::of(now))
}

/// One line per `[adoption] skip` that an independent approval makes effective.
// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
#[must_use]
pub fn waived(root: &std::path::Path) -> Vec<String> {
    gob_check::adoption_state::waiver_lines(root)
}

// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
/// The document for `gaps` as `product` offers it: ordered, capped unless `all`, or only the CI step when `ci`.
pub fn build(mut gaps: Vec<Gap>, all: bool, ci: bool, product: &str) -> NextData {
    gaps.sort_by_key(|g| {
        PRIORITY
            .iter()
            .position(|p| *p == g.rule)
            .unwrap_or(PRIORITY.len())
    });
    // frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
    let ci_step = ci.then(|| CI_STEP.to_owned());
    if ci {
        gaps.retain(|g| g.rule == "ADOPT004");
    }
    let total = gaps.len();
    let shown = if all { total } else { DEFAULT_STEPS.min(total) };
    let steps: Vec<NextStep> = gaps.into_iter().take(shown).map(step).collect();
    let next_command = steps
        .first()
        .map_or_else(|| gate(product), |s| s.run.clone());
    NextData {
        steps,
        more: total - shown,
        regressions: Vec::new(),
        waived: Vec::new(),
        dismissed: Vec::new(),
        ci_step,
        next_command,
    }
}

/// The gate command of `product`: what to run when nothing is left to set up.
fn gate(product: &str) -> String {
    format!("{product} check")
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

// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
/// The text view of `product next`: prose for a human, bare `id, command, topic` lines for an agent.
///
/// Never empty: with no step left a human reads `nothing to do; gate: <product> check` and an agent
/// reads the one line `none, <product> check, <product> tutorial first`.
pub fn rows(data: &NextData, agent: bool, product: &str) -> Vec<String> {
    if agent {
        let mut out: Vec<String> = data
            .regressions
            .iter()
            .map(|_| format!("LADDER001, {}, {product} explain LADDER001", gate(product)))
            .collect();
        out.extend(
            data.steps
                .iter()
                .map(|s| format!("{}, {}, {}", s.id, s.run, s.topic)),
        );
        if out.is_empty() && data.ci_step.is_none() {
            out.push(format!("none, {}, {product} tutorial first", gate(product)));
        }
        out.extend(data.ci_step.clone());
        return out;
    }
    let quiet = data.dismissed.is_empty() && data.waived.is_empty();
    if data.steps.is_empty() && data.ci_step.is_none() && data.regressions.is_empty() && quiet {
        return vec![format!("nothing to do; gate: {}", gate(product))];
    }
    let failing = match data.regressions.len() {
        0 => "nothing failing".to_owned(),
        n => format!("{n} failing"),
    };
    let mut out = vec![format!("{} step(s), {failing}", data.steps.len())];
    out.extend(
        data.regressions
            .iter()
            .map(|r| format!("failing: LADDER001 {r}")),
    );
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
        out.push(format!("{} more: {product} next --all", data.more));
    }
    out.extend(data.dismissed.iter().map(|d| format!("dismissed: {d}")));
    out.extend(data.waived.iter().map(|w| format!("waived: {w}")));
    if !quiet {
        out.push(
            "dismissals and waivers are rows in frob.lock; `frob stale` lists them".to_owned(),
        );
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

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/gob-product/src/next_cmd.rs::rows
    #[test]
    fn dismissed_and_waived_lines_show_in_the_text_view_and_the_view_is_never_bare() {
        let mut data = build(Vec::new(), false, false, "frob");
        data.dismissed = vec!["ADOPT003: dismissed (vetted)".to_owned()];
        let text = rows(&data, false, "frob").join("\n");
        assert!(text.contains("dismissed: ADOPT003"), "{text}");
        assert!(text.contains("frob stale"), "{text}");
        data.dismissed.clear();
        data.waived = vec!["ci: waived (no CI; ticket T)".to_owned()];
        assert!(rows(&data, false, "frob").join("\n").contains("waived: ci"));
        data.waived.clear();
        assert_eq!(
            rows(&data, false, "frob"),
            ["nothing to do; gate: frob check"]
        );
    }

    use gob_check::adoption::{Facts, detect_from};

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
            ..Facts::default()
        };
        detect_from(&facts, &BTreeSet::new())
    }

    // frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-product/src/next_cmd.rs::build
    #[test]
    fn three_steps_by_priority_and_the_rest_counted() {
        let d = build(loud(), false, false, "frob");
        let ids: Vec<&str> = d.steps.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["ADOPT004", "ADOPT001", "ADOPT003"]);
        assert_eq!(d.more, 1);
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-product/src/next_cmd.rs::build
    #[test]
    fn all_lists_every_step() {
        let all = build(loud(), true, false, "frob");
        assert_eq!(all.steps.len(), 4);
        assert_eq!(all.more, 0);
    }

    // frob:ticket 01MAH8N7MV2FCJGSPVJRVWGQFA
    // frob:tests crates/gob-product/src/next_cmd.rs::open_gaps
    #[test]
    fn without_a_ledger_every_gap_stays_open_and_nothing_is_dismissed() {
        let dir = tempfile::tempdir().unwrap();
        let now = gob_time::Stamp::from_unix(1_800_000_000);
        let (open, dismissed) = open_gaps(dir.path(), loud(), now);
        assert_eq!(open.len(), loud().len());
        assert!(dismissed.is_empty());
        let (none, lines) = open_gaps(dir.path(), Vec::new(), now);
        assert!(none.is_empty() && lines.is_empty());
    }

    // frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
    // frob:tests crates/gob-product/src/next_cmd.rs::build
    #[test]
    fn ci_keeps_only_the_check_step_and_prints_the_snippet() {
        let d = build(loud(), false, true, "frob");
        assert_eq!(d.steps.len(), 1);
        assert_eq!(d.ci_step.as_deref(), Some(CI_STEP));
    }

    // frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
    // frob:tests crates/gob-product/src/next_cmd.rs::build
    #[test]
    fn ci_prints_the_snippet_with_no_workflow_too() {
        let none = build(Vec::new(), false, true, "frob");
        assert_eq!(
            none.ci_step.as_deref(),
            Some(CI_STEP),
            "printed with no workflow too"
        );
    }

    // frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
    // frob:tests crates/gob-product/src/next_cmd.rs::rows
    #[test]
    fn regressions_lead_both_views() {
        let mut d = build(Vec::new(), false, false, "frob");
        d.regressions = vec!["`ci.runs_check` no longer holds".to_owned()];
        let human = rows(&d, false, "frob");
        assert_eq!(human[0], "0 step(s), 1 failing");
        assert_eq!(
            human[1],
            "failing: LADDER001 `ci.runs_check` no longer holds"
        );
        assert_eq!(
            rows(&d, true, "frob"),
            ["LADDER001, frob check, frob explain LADDER001"]
        );
    }

    // frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-product/src/next_cmd.rs::rows
    #[test]
    fn agent_rows_are_bare_lines_and_an_empty_human_view_says_nothing_to_do() {
        let d = build(loud(), false, false, "frob");
        let agent = rows(&d, true, "frob");
        assert_eq!(agent[0], "ADOPT004, frob next --ci, frob tutorial ci");
        assert!(agent.iter().all(|r| r.matches(", ").count() == 2));
    }

    // frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
    // frob:tests crates/gob-product/src/next_cmd.rs::rows
    #[test]
    fn with_no_step_left_both_views_name_the_gate_and_next_command_is_it() {
        let empty = build(Vec::new(), false, false, "grimble");
        assert_eq!(empty.next_command, "grimble check");
        assert_eq!(
            rows(&empty, false, "grimble"),
            ["nothing to do; gate: grimble check"]
        );
        assert_eq!(
            rows(&empty, true, "grimble"),
            ["none, grimble check, grimble tutorial first"]
        );
        assert_eq!(
            build(loud(), false, false, "frob").next_command,
            "frob next --ci"
        );
    }

    // frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
    // frob:tests crates/gob-product/src/next_cmd.rs::build
    #[test]
    fn the_setup_step_comes_first_and_only_frob_offers_it() {
        let setup = gob_check::adoption::setup_gap(&gob_check::adoption::Setup::NoRepo)
            .expect("a bare directory needs setup");
        let mut gaps = loud();
        gaps.push(setup);
        let d = build(gaps.clone(), false, false, "frob");
        assert_eq!(d.steps[0].id, "ADOPT000");
        assert_eq!(d.next_command, "git init");
        assert!(
            only_product(gaps, Some("grimble"))
                .iter()
                .all(|g| g.rule != "ADOPT000")
        );
    }

    // frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC
    // frob:tests crates/gob-product/src/next_cmd.rs::gaps
    #[test]
    fn a_directory_outside_git_gets_the_setup_gap_and_grimble_does_not() {
        let dir = tempfile::tempdir().expect("tempdir");
        let all = gaps(dir.path(), &[], None);
        assert_eq!(all.first().map(|g| g.run.as_str()), Some("git init"));
        assert!(
            gaps(dir.path(), &[], Some("grimble"))
                .iter()
                .all(|g| g.rule != "ADOPT000")
        );
    }

    // frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
    // frob:tests crates/gob-product/src/next_cmd.rs::only_product
    #[test]
    fn a_product_keeps_only_gaps_whose_command_runs_in_it() {
        let ids = |p| -> Vec<String> {
            only_product(loud(), p)
                .into_iter()
                .map(|g| g.rule)
                .collect()
        };
        assert_eq!(ids(None).len(), 4);
        assert_eq!(ids(Some("grimble")), ["ADOPT001", "ADOPT003"]);
        assert_eq!(ids(Some("crunk")), ["ADOPT007"]);
        assert_eq!(ids(Some("frob")), ["ADOPT004"]);
    }
}
