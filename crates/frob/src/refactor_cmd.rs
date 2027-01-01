//! `frob refactor list <path|symref>`: the read-only list of every pin a move or rename would break
//! (docs/design/shared/refactoring.md, slice R1). It writes nothing.

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP

use std::collections::BTreeMap;
use std::path::Path;

use frob_ack::Inputs;
use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;
use gob_walk::{FileEntry, WalkConfig, walk};
use schemars::JsonSchema;
use serde::Serialize;

use crate::pretty::PrettyExt;
use crate::refactor_cochange::{self as cochange, CoChange};
use crate::refactor_hotspots::{self as hotspots, HotspotReport};
use crate::refactor_pins::{self as pins, Pin};
use crate::refactor_target::{Target, TargetError};
use crate::refactor_text as text;
use crate::workspace::Located;

/// The schema id of `frob refactor list --json` data.
pub const SCHEMA_ID: &str = "frob.refactor.list/1";

/// Pin rows of docs/design/shared/refactoring.md section 3 that this verb does not read yet.
const NOT_REACHED: [&str; 4] = [
    "row 10: file-provider evidence records",
    "row 11: frob.reviews verdicts (never carried; a move needs a fresh review)",
    "row 13: generated and embedded mirrors (run `cargo dev gen all` after a move)",
    "dynamic references: string-built paths, reflection and generated code are never found",
];

/// Output of `frob refactor list`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ImpactData {
    /// Always `frob.refactor.list/1`.
    pub schema: String,
    /// The target as pins spell it.
    pub target: String,
    /// `file`, `dir` or `symbol`.
    pub kind: String,
    /// True when no pin names the target: a plain `git mv` is enough.
    pub pin_free: bool,
    /// Every pin found, ordered by row, file and line.
    pub pins: Vec<Pin>,
    /// Pin count per effect (`rewrite`, `rekey`, `reapprove`, `manual`, `follows`).
    pub counts: BTreeMap<String, usize>,
    /// What could not be read or matched this time (a missing ledger, baseline keys with no subject text).
    pub caveats: Vec<String>,
    /// Pin rows this version does not read.
    pub not_reached: Vec<String>,
    /// With `--cochange`: crate pairs that change together, most coupled first; empty otherwise.
    pub cochange: Vec<CoChange>,
    /// With `--hotspots`: the files that change most and are biggest, and how concentrated that is; absent otherwise.
    pub hotspots: Option<HotspotReport>,
}

/// The flags of `refactor list`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None, group = gob_cli::clap::ArgGroup::new("history").args(["cochange", "hotspots"]).multiple(false))]
struct Args {
    #[arg(
        value_name = "TARGET",
        required_unless_present_any = ["cochange", "hotspots"],
        conflicts_with_all = ["cochange", "hotspots"],
        help = "A file, a directory (trailing slash) or a symbol as path::name"
    )]
    target: Option<String>,
    #[arg(
        long,
        help = "List crate pairs that change together in git history (merge candidates) instead of the pins of a TARGET"
    )]
    cochange: bool,
    #[arg(
        long,
        help = "List the 20 files with the most transactions times non-blank lines, and the share of the total held by the top 5 percent (a report, not a finding)"
    )]
    hotspots: bool,
    #[arg(
        long,
        value_name = "PERCENT",
        default_value_t = cochange::DEFAULT_THRESHOLD,
        requires = "cochange",
        value_parser = gob_cli::clap::value_parser!(u32).range(1..=100),
        help = "With --cochange: smallest confidence listed, the percent of the less-changed crate's transactions that also touch the other"
    )]
    threshold: u32,
    #[arg(
        long,
        value_name = "N|all",
        default_value = "2000",
        requires = "history",
        value_parser = parse_window,
        help = "With --cochange or --hotspots: how many recent transactions (a ticket's commits count once) to read, or all of them"
    )]
    window: WindowArg,
    #[arg(
        long,
        value_name = "N",
        default_value_t = cochange::DEFAULT_SUPPORT,
        requires = "cochange",
        value_parser = gob_cli::clap::value_parser!(u32).range(1..=100_000),
        help = "With --cochange: fewest transactions touching both crates (each crate must also appear in twice this many)"
    )]
    support: u32,
    #[arg(
        long,
        value_name = "X",
        default_value_t = cochange::DEFAULT_MIN_LIFT,
        requires = "cochange",
        value_parser = parse_lift,
        help = "With --cochange: smallest lift (1 is chance; higher drops pairs that only meet through busy crates)"
    )]
    min_lift: f64,
}

/// The `--window` value: a transaction count, or all of history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WindowArg(Option<usize>);

// frob:ticket 01MB9EG8DJT4VRX4Z956AYST3B
/// Parse `--window`: `all` or a count from 1 to 1,000,000.
fn parse_window(text: &str) -> Result<WindowArg, String> {
    if text == "all" {
        return Ok(WindowArg(None));
    }
    match text.parse::<usize>() {
        Ok(n) if (1..=1_000_000).contains(&n) => Ok(WindowArg(Some(n))),
        _ => Err("expected `all` or a whole number from 1 to 1000000".to_owned()),
    }
}

// frob:ticket 01MB9EG8DJT4VRX4Z956AYST3B
/// Parse `--min-lift`: a number from 0 to 1000.
fn parse_lift(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(x) if (0.0..=1000.0).contains(&x) => Ok(x),
        _ => Err("expected a number from 0 to 1000".to_owned()),
    }
}

/// Use when you move or rename a file or symbol and want every frob pin that would break, with a fix for each, or (--cochange) which crates change together, or (--hotspots) which files change most and are biggest; it writes nothing.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "refactor list",
    next = "check",
    topic = "refactor",
    example = "refactor list crates/frob/src/lib.rs",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, usage, refused, internal)
)]
pub struct RefactorList {
    target: Option<String>,
    cochange: bool,
    hotspots: bool,
    threshold: u32,
    window: WindowArg,
    support: u32,
    min_lift: f64,
}

/// The refusal for an argument that is not a repo-relative path or symref.
fn refuse(e: &TargetError) -> CliError {
    let (code, message) = match e {
        TargetError::Empty => ("E-REFACTOR-TARGET", "the target is empty".to_owned()),
        TargetError::Outside(arg) => (
            "E-REFACTOR-TARGET",
            format!("`{arg}` is not a path inside this repository"),
        ),
    };
    Refusal::new(code, RefusalClass::UsageError, message)
        .with_remedy("pass a repo-relative file, a directory with a trailing slash, or path::name")
        .with_command(RemedyCommand::new("frob", "refactor list").arg("crates/frob/src/lib.rs"))
        .into()
}

/// The files the readers scan: the whole walk minus the cache and build output.
pub(crate) fn walked(root: &Path) -> Result<Vec<FileEntry>, CliError> {
    let config = WalkConfig {
        exclude: vec!["/.frob/".to_owned(), "/target/".to_owned()],
        ..WalkConfig::default()
    };
    walk(root, &config)
        .map(|w| w.files)
        .map_err(CliError::internal)
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// The tickets' scope pins, or the reason they could not be read.
fn scope_rows(ctx: &Context, target: &Target, caveats: &mut Vec<String>) -> Vec<Pin> {
    let found = crate::ticket::open(ctx)
        .map_err(|e| e.to_string())
        .and_then(|ledger| text::scope_pins(&ledger, target));
    found.unwrap_or_else(|why| {
        caveats.push(format!("ticket scopes not read: {why}"));
        Vec::new()
    })
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Join every reader's rows for `target`, prose mentions of a symbol's bare name included.
pub(crate) fn gather(
    ctx: &Context,
    root: &Path,
    target: &Target,
) -> Result<(Vec<Pin>, Vec<String>), CliError> {
    gather_with(ctx, root, target, true)
}

// frob:ticket 01MAKA8XZA1X8J3EDM8DATBMRE
/// [`gather`], with `short_name` saying whether prose mentions of a symbol's bare name are listed (a rename; a symbol move keeps its name).
pub(crate) fn gather_with(
    ctx: &Context,
    root: &Path,
    target: &Target,
    short_name: bool,
) -> Result<(Vec<Pin>, Vec<String>), CliError> {
    let inputs = Inputs::collect(root)?;
    let files = walked(root)?;
    let mut caveats = Vec::new();
    if target.is_symref && inputs.graph.resolve(&target.text).is_err() {
        caveats.push(format!(
            "`{}` does not resolve in the symbol graph today; check the spelling (pins that name it are marked manual)",
            target.text
        ));
    }
    let mut all = pins::lock_pins(&inputs, target);
    all.extend(pins::doc_pins(&inputs, target));
    all.extend(pins::approval_pins(&inputs, target));
    all.extend(crate::refactor_tests::tests_pins(
        root, &files, &inputs, target,
    ));
    all.extend(text::grmb_pins(root, &files, target));
    all.extend(text::doc_link_pins(root, &files, target));
    let (baseline, blind) = pins::baseline_pins(root, target);
    all.extend(baseline);
    if blind > 0 {
        caveats.push(format!(
            "{blind} baseline key(s) carry no subject text and cannot be matched to a path"
        ));
    }
    all.extend(scope_rows(ctx, target, &mut caveats));
    let prose = crate::refactor_prose::prose_pins(root, &files, target, &all, short_name);
    all.extend(prose);
    all.sort_by(|a, b| (a.row, &a.file, a.line, &a.key).cmp(&(b.row, &b.file, b.line, &b.key)));
    Ok((all, caveats))
}

/// The text view: a header, one block per pin, and what to run after.
fn render(data: &ImpactData) -> Vec<String> {
    if data.pin_free {
        return vec![format!(
            "no pins; plain `git mv` is enough ({} {})",
            data.kind, data.target
        )];
    }
    let mut rows = vec![format!(
        "{} pin(s) name {} {}",
        data.pins.len(),
        data.kind,
        data.target
    )];
    for p in &data.pins {
        let at = p
            .line
            .map_or_else(|| p.file.clone(), |l| format!("{}:{l}", p.file));
        rows.push(format!("row {}  {}  {}  {at}", p.row, p.kind, p.effect));
        rows.push(format!("  key: {}", p.key));
        rows.push(format!("  fix: {}", p.fix));
        if let Some(c) = &p.fix_command {
            rows.push(format!("  run: {c}"));
        }
    }
    rows.extend(data.caveats.iter().map(|c| format!("note: {c}")));
    rows
}

/// The refusal for history git could not read.
fn history_refusal(why: &str) -> CliError {
    Refusal::new(
        "E-REFACTOR-HISTORY",
        RefusalClass::UsageError,
        format!("git history could not be read: {why}"),
    )
    .with_remedy("run inside a git repository with full history, or pass a TARGET")
    .with_command(RemedyCommand::new("frob", "refactor list").arg("crates/frob/src/lib.rs"))
    .into()
}

// frob:ticket 01MB9EGC623J4C0Z7DHGMWD1BZ
/// Refuse `--threshold`, `--support` or `--min-lift` typed without `--cochange`: clap's `requires` does not
/// fire for arguments that carry a default, so the check reads where each value came from.
fn refuse_cochange_floors(m: &ArgMatches, a: &Args) -> Result<(), CliError> {
    use gob_cli::clap::parser::ValueSource;
    if a.cochange {
        return Ok(());
    }
    let typed: Vec<&str> = ["threshold", "support", "min-lift"]
        .into_iter()
        .filter(|flag| m.value_source(&flag.replace('-', "_")) == Some(ValueSource::CommandLine))
        .collect();
    if typed.is_empty() {
        return Ok(());
    }
    let flags: Vec<String> = typed.iter().map(|f| format!("--{f}")).collect();
    Err(Refusal::new(
        "E-USAGE",
        RefusalClass::UsageError,
        format!("{} only apply with --cochange", flags.join(", ")),
    )
    .with_remedy("add --cochange to list crate pairs, or drop the flag; --hotspots has no floors")
    .with_command(RemedyCommand::new("frob", "refactor list").arg("--cochange"))
    .into())
}

/// The pretty rows of a hotspot report.
fn hotspot_rows(report: &HotspotReport) -> Vec<String> {
    let mut rows = vec![format!(
        "top {} of {} touched file(s) by transactions x non-blank lines, over {} transactions",
        report.top.len(),
        report.files,
        report.window
    )];
    rows.extend(report.top.iter().map(|h| {
        format!(
            "{:>8}  {} transactions x {} lines  {}",
            h.score, h.transactions, h.lines, h.path
        )
    }));
    rows.push(format!(
        "concentration: the top {} file(s), 5% of the touched files, hold {}% of the total score",
        report.top_files, report.top_share_percent
    ));
    rows.push("note: an ordering aid for refactoring, never a finding; generated files and a file mid-refactor can top it".to_owned());
    rows
}

impl RefactorList {
    // frob:ticket 01MB9EGC623J4C0Z7DHGMWD1BZ
    /// `--hotspots`: the top files by transactions times size over the last `--window` transactions.
    fn run_hotspots(&self, root: &Path) -> Outcome<ImpactData> {
        let txs = hotspots::window(root, self.window.0).map_err(|why| history_refusal(&why))?;
        let report = hotspots::rank(&txs, &hotspots::sizes(root, &txs));
        let rows = hotspot_rows(&report);
        let data = ImpactData {
            schema: SCHEMA_ID.to_owned(),
            target: "--hotspots".to_owned(),
            kind: "hotspots".to_owned(),
            pin_free: true,
            pins: Vec::new(),
            counts: BTreeMap::new(),
            caveats: Vec::new(),
            not_reached: Vec::new(),
            cochange: Vec::new(),
            hotspots: Some(report),
        };
        Ok(Payload::new(data)
            .with_pretty(rows)
            .with_next(RemedyCommand::new("frob", "refactor list").arg("crates/frob/src/lib.rs")))
    }

    // frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41
    // frob:ticket 01MB9EG8DJT4VRX4Z956AYST3B
    /// `--cochange`: crate pairs that change together over the last `--window` transactions.
    fn run_cochange(&self, root: &Path) -> Outcome<ImpactData> {
        let txs = cochange::window(root, self.window.0).map_err(|why| history_refusal(&why))?;
        let floors = cochange::Floors {
            support: usize::try_from(self.support).unwrap_or(usize::MAX),
            confidence: self.threshold,
            lift: self.min_lift,
        };
        let pairs = cochange::pairs(&txs, &cochange::load_graph(root), &floors);
        let span = self.window.0.map_or_else(
            || format!("all {} transactions", txs.len()),
            |n| format!("the last {} transactions", n.min(txs.len())),
        );
        let mut rows = vec![format!(
            "{} crate pair(s) changed together in at least {}% of the smaller crate's transactions, at least {} together, lift at least {}, over {span}",
            pairs.len(),
            self.threshold,
            self.support,
            self.min_lift
        )];
        rows.extend(pairs.iter().map(|p| {
            format!(
                "{}% {} + {}  (s {} of {} and {}; lift {:.2}{})",
                p.percent,
                p.a,
                p.b,
                p.together,
                p.a_commits,
                p.b_commits,
                p.lift,
                if p.ripple { "; ripple" } else { "" }
            )
        }));
        rows.push("note: `ripple` pairs reach each other through other crates, so their co-change is expected propagation".to_owned());
        rows.push("note: pairs that always change together are merge candidates; this is a hint, not a plan".to_owned());
        let data = ImpactData {
            schema: SCHEMA_ID.to_owned(),
            target: "--cochange".to_owned(),
            kind: "cochange".to_owned(),
            pin_free: true,
            pins: Vec::new(),
            counts: BTreeMap::new(),
            caveats: Vec::new(),
            not_reached: Vec::new(),
            cochange: pairs,
            hotspots: None,
        };
        Ok(Payload::new(data)
            .with_pretty(rows)
            .with_next(RemedyCommand::new("frob", "refactor list").arg("crates/frob/src/lib.rs")))
    }
}

impl Command for RefactorList {
    type Data = ImpactData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<Args>(cmd)
    }

    // frob:ticket 01MB9EGC623J4C0Z7DHGMWD1BZ
    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<Args>(m)?;
        refuse_cochange_floors(m, &a)?;
        Ok(Self {
            target: a.target,
            cochange: a.cochange,
            hotspots: a.hotspots,
            threshold: a.threshold,
            window: a.window,
            support: a.support,
            min_lift: a.min_lift,
        })
    }

    // frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
    fn run(&self, ctx: &Context) -> Outcome<ImpactData> {
        let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
        let Some(arg) = self
            .target
            .as_deref()
            .filter(|_| !self.cochange && !self.hotspots)
        else {
            return if self.hotspots {
                self.run_hotspots(&root)
            } else {
                self.run_cochange(&root)
            };
        };
        let target = Target::parse(arg, &root).map_err(|e| refuse(&e))?;
        let (all, caveats) = gather(ctx, &root, &target)?;
        let mut counts = BTreeMap::new();
        for p in &all {
            *counts.entry(p.effect.clone()).or_insert(0) += 1;
        }
        let data = ImpactData {
            schema: SCHEMA_ID.to_owned(),
            target: target.text.clone(),
            kind: match (target.is_symref, target.is_dir) {
                (true, _) => "symbol",
                (_, true) => "dir",
                _ => "file",
            }
            .to_owned(),
            pin_free: all.is_empty(),
            pins: all,
            counts,
            caveats,
            not_reached: NOT_REACHED.iter().map(|s| (*s).to_owned()).collect(),
            cochange: Vec::new(),
            hotspots: None,
        };
        tracing::info!(target = %data.target, pins = data.pins.len(), "refactor list");
        let rows = render(&data);
        Ok(Payload::new(data)
            .with_pretty(rows)
            .with_next(RemedyCommand::new("frob", "check")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty(kind: &str) -> ImpactData {
        ImpactData {
            schema: SCHEMA_ID.to_owned(),
            target: "a.rs".to_owned(),
            kind: kind.to_owned(),
            pin_free: true,
            pins: Vec::new(),
            counts: BTreeMap::new(),
            caveats: Vec::new(),
            not_reached: Vec::new(),
            cochange: Vec::new(),
            hotspots: None,
        }
    }

    // frob:tests crates/frob/src/refactor_cmd.rs::render
    #[test]
    fn a_pin_free_view_says_plain_git_mv_is_enough() {
        let rows = render(&empty("file"));
        assert!(
            rows[0].starts_with("no pins; plain `git mv` is enough"),
            "{rows:?}"
        );
    }

    // frob:tests crates/frob/src/refactor_cmd.rs::render
    #[test]
    fn a_pin_view_names_row_effect_fix_and_command() {
        let mut data = empty("file");
        data.pin_free = false;
        data.pins = vec![
            Pin::new(4, "lock", "frob.lock", "a.rs::f", "rekey", "re-key it").run("frob stale"),
        ];
        let rows = render(&data).join("\n");
        for want in [
            "row 4  lock  rekey",
            "key: a.rs::f",
            "fix: re-key it",
            "run: frob stale",
        ] {
            assert!(rows.contains(want), "{rows}");
        }
    }

    // frob:tests crates/frob/src/refactor_cmd.rs::refuse
    #[test]
    fn a_bad_target_is_a_usage_refusal_with_a_runnable_example() {
        let err = refuse(&TargetError::Empty);
        assert!(err.to_string().contains("empty"), "{err}");
    }
}
