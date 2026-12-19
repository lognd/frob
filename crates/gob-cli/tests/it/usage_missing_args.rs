//! Usage errors are built from clap's structured error and name every argument involved.

// frob:ticket 01M40FXV4AB47ASH79KJNF3JFH

use gob_cli::clap::{Arg, ArgAction, ArgMatches};
use gob_cli::{Cli, CliError, Command, Context, Outcome, Payload, run_for_test};
use gob_diagnostics::RemedyCommand;

/// Take two required options and a restricted one.
#[derive(Debug, Command)]
#[command(verb = "grp put", product = "usagetest", exits(ok, usage))]
struct PutCmd;

impl Command for PutCmd {
    type Data = ();

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd.arg(
            Arg::new("provider")
                .long("provider")
                .required(true)
                .action(ArgAction::Set),
        )
        .arg(
            Arg::new("ref")
                .long("ref")
                .required(true)
                .action(ArgAction::Set),
        )
        .arg(
            Arg::new("mode")
                .long("mode")
                .action(ArgAction::Set)
                .value_parser(["fast", "slow"]),
        )
    }

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

/// Run the dummy product and return the error object of the envelope.
fn failure(args: &[&str]) -> serde_json::Value {
    let cli = Cli::new("usagetest", "1.0.0").register::<PutCmd>();
    let (exit, out, _) = run_for_test(&cli, args, &std::env::temp_dir());
    assert_eq!(exit, 2, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("json envelope");
    v["error"].clone()
}

// frob:tests crates/gob-cli/src/cli.rs::usage_parts
#[test]
fn missing_required_arguments_are_all_named() {
    let e = failure(&["grp", "put"]);
    let msg = e["message"].as_str().unwrap();
    assert!(msg.contains("--provider") && msg.contains("--ref"), "{msg}");
    assert!(!msg.contains('\n'), "{msg}");
    let remedy = e["remedy"].as_str().unwrap();
    assert!(remedy.contains("usage: usagetest grp put"), "{remedy}");
}

// frob:tests crates/gob-cli/src/cli.rs::usage_parts
#[test]
fn unknown_flag_carries_a_did_you_mean() {
    let e = failure(&["grp", "put", "--provder", "x"]);
    assert!(e["message"].as_str().unwrap().contains("'--provder'"));
    assert!(
        e["remedy"]
            .as_str()
            .unwrap()
            .contains("did you mean `--provider`")
    );
}

// frob:tests crates/gob-cli/src/cli.rs::usage_parts
#[test]
fn invalid_value_lists_the_valid_values() {
    let e = failure(&[
        "grp",
        "put",
        "--provider",
        "a",
        "--ref",
        "b",
        "--mode",
        "fats",
    ]);
    let msg = e["message"].as_str().unwrap();
    assert!(msg.contains("'fats'") && msg.contains("--mode"), "{msg}");
    assert!(msg.contains("valid values: fast, slow"), "{msg}");
    assert!(
        e["remedy"]
            .as_str()
            .unwrap()
            .contains("did you mean `fast`")
    );
}

// frob:tests crates/gob-cli/src/cli.rs::usage_parts
#[test]
fn missing_subcommand_is_one_complete_line() {
    let e = failure(&["grp"]);
    let msg = e["message"].as_str().unwrap();
    assert!(!msg.is_empty() && !msg.contains('\n'), "{msg}");
    assert!(e["remedy"].as_str().unwrap().contains("usage:"), "{e}");
}

// frob:ticket 01MA5YTNGJPHQR5WKTQJJZXYB8
// frob:tests crates/gob-cli/src/cli.rs::Cli.front_door_failure
#[test]
fn a_bare_product_points_at_next() {
    let e = failure(&[]);
    assert_eq!(e["code"], "E-USAGE");
    assert_eq!(e["remedy"], "usagetest next", "{e}");
    assert_eq!(e["next_command"]["verb"][0], "next", "{e}");
}

// frob:ticket 01MA5YTNGJPHQR5WKTQJJZXYB8
// frob:tests crates/gob-cli/src/cli.rs::Cli.front_door_failure
#[test]
fn a_bare_product_shows_a_person_next_and_the_tutorial() {
    let cli = Cli::new("usagetest", "1.0.0").register::<PutCmd>();
    let human = gob_cli::Env::process().without_agent_markers();
    let (exit, _, err) =
        gob_cli::run_for_test_with_env(&cli, &["--text"], &std::env::temp_dir(), human);
    assert_eq!(exit, 2);
    assert!(err.contains("start here: usagetest next\n"), "{err}");
    assert!(err.contains("learn: usagetest tutorial\n"), "{err}");
    assert!(!err.contains("subcommands:"), "{err}");
}

// frob:ticket 01MA5YTNGJPHQR5WKTQJJZXYB8
// frob:tests crates/gob-cli/src/cli.rs::front_door_lines
#[test]
fn top_level_help_ends_with_the_front_door_lines_and_a_group_keeps_its_usage() {
    let cli = Cli::new("usagetest", "1.0.0").register::<PutCmd>();
    let (exit, out, _) = run_for_test(&cli, &["--help"], &std::env::temp_dir());
    assert_eq!(exit, 0);
    assert!(
        out.contains("start here: usagetest next\nlearn: usagetest tutorial\n"),
        "{out}"
    );
    assert!(
        out.trim_end().ends_with("`code, next command, topic` line"),
        "{out}"
    );
    let group = failure(&["grp"]);
    assert!(group["next_command"].is_null(), "{group}");
}

// frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
// frob:tests crates/gob-cli/src/cli.rs::Cli.fail
#[test]
fn in_agent_mode_a_text_error_is_the_code_next_topic_line() {
    let cli = Cli::new("usagetest", "1.0.0").register::<PutCmd>();
    for marker in ["GOB_AGENT", "AI_AGENT"] {
        let env = gob_cli::Env::process().with(marker, "1");
        let (exit, _, err) =
            gob_cli::run_for_test_with_env(&cli, &["--text"], &std::env::temp_dir(), env);
        assert_eq!(exit, 2);
        assert!(
            err.starts_with("E-USAGE, usagetest next, usagetest tutorial first\n"),
            "{marker}: {err}"
        );
        assert!(!err.contains("start here"), "{err}");
    }
}

// frob:tests crates/gob-cli/src/cli.rs::check_remedy
#[test]
fn check_remedy_accepts_real_paths_and_flags_and_rejects_bad_ones() {
    let cli = Cli::new("usagetest", "1.0.0").register::<PutCmd>();
    let ok = RemedyCommand::new("usagetest", "grp put")
        .flag("provider", "<p>")
        .flag("ref", "<r>");
    assert_eq!(cli.check_remedy(&ok), Ok(()));
    let bad_flag = RemedyCommand::new("usagetest", "grp put").switch("nope");
    assert!(cli.check_remedy(&bad_flag).unwrap_err().contains("--nope"));
    let bad_verb = RemedyCommand::new("usagetest", "grp nonesuch");
    assert!(cli.check_remedy(&bad_verb).is_err());
}

// frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
// frob:tests crates/gob-cli/src/cli.rs::suggested_command
#[test]
fn suggested_subcommand_is_carried_as_a_structured_command_under_its_group() {
    let e = failure(&["grp", "pu"]);
    assert_eq!(e["remedy"], "usagetest grp put", "{e}");
    assert_eq!(e["next_command"]["verb"], serde_json::json!(["grp", "put"]));
}

// frob:tests crates/gob-cli/src/cli.rs::Cli.valid_options
#[test]
fn an_unknown_flag_lists_the_options_the_verb_does_take() {
    let e = failure(&["grp", "put", "--label", "x"]);
    let remedy = e["remedy"].as_str().unwrap();
    assert!(
        remedy.contains("valid options:")
            && remedy.contains("--provider")
            && remedy.contains("--mode"),
        "{remedy}"
    );
}

// frob:tests crates/gob-cli/src/cli.rs::Cli.valid_options
#[test]
fn a_missing_argument_does_not_list_options() {
    let e = failure(&["grp", "put"]);
    let remedy = e["remedy"].as_str().unwrap();
    assert!(!remedy.contains("valid options"), "{remedy}");
}
