//! `next_command` on every outcome: non-usage errors fall back to the product's `next`, usage errors
//! carry the verb's registry example, a success can name its next command, and a far did-you-mean
//! (`next` -> `export`) is never offered (docs/design/shared/discoverability.md, slice DS6).
// frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67

use gob_cli::clap::{Arg, ArgAction, ArgMatches};
use gob_cli::{Cli, CliError, Command, Context, Outcome, Payload, run_for_test};
use gob_diagnostics::RemedyCommand;

/// Show one item; takes an id and a `--as` format.
#[derive(Debug, Command)]
#[command(
    verb = "show",
    product = "nctest",
    next = "export",
    topic = "first",
    example = "show <id> --as md",
    exits(ok, usage)
)]
struct ShowCmd;

impl Command for ShowCmd {
    type Data = ();

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd.arg(Arg::new("id").required(true))
            .arg(Arg::new("as").long("as").action(ArgAction::Set))
    }

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

/// Export everything and say what to run next.
#[derive(Debug, Command)]
#[command(verb = "export", product = "nctest", exits(ok))]
struct ExportCmd;

impl Command for ExportCmd {
    type Data = u32;

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    fn run(&self, _: &Context) -> Outcome<u32> {
        Ok(Payload::new(3).with_next(RemedyCommand::new("nctest", "show").arg("<id>")))
    }
}

/// The entry verb the fill-in names.
#[derive(Debug, Command)]
#[command(verb = "next", product = "nctest", exits(ok))]
struct NextCmd;

impl Command for NextCmd {
    type Data = ();

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

/// Answer no.
#[derive(Debug, Command)]
#[command(verb = "gate", product = "nctest", exits(ok, negative))]
struct GateCmd;

impl Command for GateCmd {
    type Data = ();

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    fn run(&self, _: &Context) -> Outcome<()> {
        Err(CliError::Negative("1 error".to_owned()))
    }
}

/// Refuse with a step only a person can take.
#[derive(Debug, Command)]
#[command(verb = "trust", product = "nctest", exits(ok, refused))]
struct TrustCmd;

impl Command for TrustCmd {
    type Data = ();

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    fn run(&self, _: &Context) -> Outcome<()> {
        Err(CliError::Refusal(
            gob_cli::Refusal::new("E-HUMAN", gob_cli::RefusalClass::GuardNeedsAction, "no")
                .with_remedy("run it yourself")
                .requiring_human(),
        ))
    }
}

fn cli() -> Cli {
    gob_cli::register_verbs!(
        Cli::new("nctest", "1.0.0"),
        ShowCmd,
        ExportCmd,
        NextCmd,
        GateCmd,
        TrustCmd
    )
}

/// Run with `args`; returns exit, the JSON envelope (null for text) and stderr.
fn run(args: &[&str]) -> (i32, serde_json::Value, String, String) {
    let (exit, out, err) = run_for_test(&cli(), args, &std::env::temp_dir());
    let v = serde_json::from_str(&out).unwrap_or_default();
    (exit, v, out, err)
}

// frob:tests crates/gob-cli/src/render.rs::envelope_error
#[test]
fn a_non_usage_error_without_a_command_names_the_products_next() {
    let (exit, v, _, _) = run(&["--json", "gate"]);
    assert_eq!(exit, 1);
    let next = &v["error"]["next_command"];
    assert_eq!(next["product"], "nctest", "{v}");
    assert_eq!(next["verb"], serde_json::json!(["next"]), "{v}");
    assert!(v["error"].get("command").is_none(), "{v}");
    let (_, _, _, text) = run(&["--text", "gate"]);
    assert!(text.contains("  next: nctest next\n"), "{text}");
}

// frob:tests crates/gob-cli/src/render.rs::envelope_error
#[test]
fn a_step_for_a_person_gets_no_next_command() {
    let (exit, v, _, _) = run(&["--json", "trust"]);
    assert_eq!(exit, 3);
    assert_eq!(v["error"]["requires_human"], true, "{v}");
    assert!(v["error"].get("next_command").is_none(), "{v}");
}

// frob:tests crates/gob-cli/src/cli.rs::Cli.failure_crumbs
#[test]
fn a_usage_error_carries_the_verbs_example_as_its_next_command() {
    let (exit, v, _, _) = run(&["--json", "show"]);
    assert_eq!(exit, 2);
    let e = &v["error"];
    assert_eq!(e["example"], "nctest show <id> --as md", "{v}");
    assert_eq!(
        e["next_command"]["verb"],
        serde_json::json!(["show"]),
        "{v}"
    );
    assert_eq!(
        e["next_command"]["args"],
        serde_json::json!(["<id>"]),
        "{v}"
    );
    assert_eq!(e["next_command"]["flags"][0]["name"], "as", "{v}");
    assert_eq!(e["next_command"]["flags"][0]["value"], "md", "{v}");
}

// frob:tests crates/gob-cli/src/cli.rs::Cli.failure_crumbs
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
#[test]
fn a_usage_error_prints_the_verbs_example_in_text() {
    let (_, _, _, text) = run(&["--text", "show"]);
    assert!(
        text.contains("  example: nctest show <id> --as md\n"),
        "{text}"
    );
}

// frob:tests crates/gob-cli/src/cli.rs::Cli.check_remedy
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
#[test]
fn the_verbs_example_is_a_runnable_remedy() {
    let command: RemedyCommand = RemedyCommand::new("nctest", "show")
        .arg("<id>")
        .flag("as", "md");
    assert_eq!(cli().check_remedy(&command), Ok(()));
}

// frob:tests crates/gob-cli/src/cli.rs::suggested_command
#[test]
fn a_close_did_you_mean_is_the_remedy() {
    // clap offers `export` for `exprt` (close) and would for `nxt`-like words that are far.
    let (_, close, _, _) = run(&["--json", "exprt"]);
    assert_eq!(close["error"]["remedy"], "nctest export", "{close}");
}

// frob:tests crates/gob-cli/src/cli.rs::suggested_command
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
#[test]
fn a_far_did_you_mean_is_not_the_remedy() {
    let (exit, far, _, _) = run(&["--json", "expound"]);
    assert_eq!(exit, 2);
    let e = &far["error"];
    assert!(
        !e["remedy"]
            .as_str()
            .unwrap_or_default()
            .starts_with("nctest export"),
        "{far}"
    );
    assert_eq!(
        e["next_command"]["verb"],
        serde_json::json!(["next"]),
        "{far}"
    );
}

// frob:tests crates/gob-cli/src/cli.rs::suggested_command
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
#[test]
fn a_product_without_next_never_sends_next_to_a_far_verb() {
    // The audit's case: a product without `next` must not send `next` to `export`.
    let no_next = gob_cli::register_verbs!(Cli::new("nctest", "1.0.0"), ShowCmd, ExportCmd);
    let (exit, out, _) = run_for_test(&no_next, &["--json", "next"], &std::env::temp_dir());
    assert_eq!(exit, 2);
    let v: serde_json::Value = serde_json::from_str(&out).expect("json");
    assert!(
        !v["error"]["remedy"]
            .as_str()
            .unwrap_or_default()
            .starts_with("nctest export"),
        "{v}"
    );
    assert!(v["error"].get("next_command").is_none(), "{v}");
}

// frob:tests crates/gob-cli/src/cli.rs::Cli.run_verb
#[test]
fn a_verbs_own_next_command_replaces_the_presenter_line() {
    let cli = cli().with_presenter(gob_cli::Presenter {
        next_step: |_, _, _| Some("next: from the presenter".to_owned()),
        failure_help: |_| None,
    });
    let (_, out, _) = run_for_test(&cli, &["--text", "export"], &std::env::temp_dir());
    assert!(!out.contains("from the presenter"), "{out}");
    let (_, out, _) = run_for_test(&cli, &["--text", "next"], &std::env::temp_dir());
    assert!(out.contains("next: from the presenter"), "{out}");
}

// frob:tests crates/gob-cli/src/error.rs::Payload.with_next
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
#[test]
fn a_success_next_command_is_in_the_envelope() {
    let (exit, v, _, _) = run(&["--json", "export"]);
    assert_eq!(exit, 0);
    assert_eq!(
        v["next_command"]["verb"],
        serde_json::json!(["show"]),
        "{v}"
    );
}

// frob:tests crates/gob-cli/src/render.rs::success
#[test]
fn a_success_next_command_is_a_text_next_line() {
    let (_, _, out, _) = run(&["--text", "export"]);
    assert!(out.ends_with("next: nctest show <id>\n"), "{out}");
}

// frob:tests crates/gob-cli/src/render.rs::success
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
#[test]
fn a_success_without_a_next_command_omits_it() {
    let (_, plain, _, _) = run(&["--json", "next"]);
    assert!(plain.get("next_command").is_none(), "{plain}");
}
