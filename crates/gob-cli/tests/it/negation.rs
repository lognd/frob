//! `--/flag` validates the flag like `--flag`, then drops it.

// frob:ticket 01MAFYPJJSFAR40ZEHM7R8JQG5

use gob_cli::clap::{Arg, ArgAction, ArgMatches};
use gob_cli::{Cli, CliError, Command, Context, Outcome, Payload, run_for_test};

/// Echo the flags the run saw.
#[derive(Debug, Command)]
#[command(verb = "neg echo", product = "negtest", exits(ok, usage))]
struct EchoCmd {
    flag: bool,
    mode: Option<String>,
    tags: Vec<String>,
    must: Option<String>,
    n: Option<u32>,
}

impl Command for EchoCmd {
    type Data = serde_json::Value;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd.arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue))
            .arg(Arg::new("mode").long("mode").value_parser(["fast", "slow"]))
            .arg(Arg::new("tag").long("tag").action(ArgAction::Append))
            .arg(Arg::new("must").long("must").required(true))
            .arg(Arg::new("n").long("n").value_parser(clap_u32))
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self {
            flag: m.get_flag("flag"),
            mode: m.get_one::<String>("mode").cloned(),
            tags: m
                .get_many::<String>("tag")
                .into_iter()
                .flatten()
                .cloned()
                .collect(),
            must: m.get_one::<String>("must").cloned(),
            n: m.get_one::<u32>("n").copied(),
        })
    }

    fn run(&self, _: &Context) -> Outcome<serde_json::Value> {
        Ok(Payload::new(serde_json::json!({
            "flag": self.flag, "mode": self.mode, "tags": self.tags, "must": self.must, "n": self.n,
        })))
    }
}

/// A whole number.
fn clap_u32(s: &str) -> Result<u32, String> {
    s.parse()
        .map_err(|_| "the format is a whole number".to_owned())
}

fn run(args: &[&str]) -> (i32, serde_json::Value, String) {
    let cli = Cli::new("negtest", "1.0.0").register::<EchoCmd>();
    let (exit, out, err) = run_for_test(&cli, args, &std::env::temp_dir());
    (
        exit,
        serde_json::from_str(&out).unwrap_or(serde_json::Value::Null),
        format!("{out}{err}"),
    )
}

// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
#[test]
fn a_negated_bool_is_as_if_absent() {
    let (exit, v, raw) = run(&["neg", "echo", "--must", "x", "--/flag"]);
    assert_eq!(exit, 0, "{raw}");
    assert_eq!(v["data"]["flag"], false);
}

// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
#[test]
fn only_the_negated_bool_token_is_dropped() {
    let (_, v, _) = run(&["neg", "echo", "--must", "x", "--flag", "--/flag"]);
    assert_eq!(v["data"]["flag"], true, "only the negated token is dropped");
}

#[test]
fn a_negated_valued_flag_drops_its_value() {
    let (exit, v, raw) = run(&["neg", "echo", "--must", "x", "--/mode", "fast"]);
    assert_eq!(exit, 0, "{raw}");
    assert_eq!(v["data"]["mode"], serde_json::Value::Null);
}

#[test]
fn a_negated_equals_value_is_dropped() {
    let (exit, v, raw) = run(&["neg", "echo", "--must", "x", "--/mode=slow"]);
    assert_eq!(exit, 0, "{raw}");
    assert_eq!(v["data"]["mode"], serde_json::Value::Null);
}

// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
#[test]
fn a_bad_plain_value_is_a_usage_error_naming_the_choices() {
    let (plain, _, plain_raw) = run(&["neg", "echo", "--must", "x", "--mode", "bogus"]);
    assert_eq!(plain, 2);
    assert!(plain_raw.contains("fast"));
}

// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
#[test]
fn a_bad_negated_value_errors_like_the_plain_flag() {
    let (exit, _, raw) = run(&["neg", "echo", "--must", "x", "--/mode", "bogus"]);
    assert_eq!(exit, 2, "{raw}");
    assert!(raw.contains("bogus") && raw.contains("fast"), "{raw}");
}

// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
#[test]
fn a_bad_negated_number_errors_like_the_plain_flag() {
    let (_, _, plain) = run(&["neg", "echo", "--must", "x", "--n", "abc"]);
    let (exit, _, raw) = run(&["neg", "echo", "--must", "x", "--/n", "abc"]);
    assert_eq!(exit, 2);
    assert_eq!(raw, plain);
}

#[test]
fn a_repeated_flag_is_dropped_everywhere_but_the_plain_ones_stay() {
    let (exit, v, raw) = run(&[
        "neg", "echo", "--must", "x", "--tag", "a", "--/tag", "b", "--/tag=c", "--tag", "d",
    ]);
    assert_eq!(exit, 0, "{raw}");
    assert_eq!(v["data"]["tags"], serde_json::json!(["a", "d"]));
}

#[test]
fn a_negated_required_flag_is_missing_after_validation() {
    let (exit, _, raw) = run(&["neg", "echo", "--/must", "x"]);
    assert_eq!(exit, 2, "{raw}");
    assert!(raw.contains("--must"), "{raw}");
}

#[test]
fn a_negated_required_flag_with_a_bad_value_reports_the_value_first() {
    let (exit, _, raw) = run(&["neg", "echo", "--/mode", "bogus"]);
    assert_eq!(exit, 2);
    assert!(raw.contains("bogus"), "{raw}");
}

#[test]
fn negated_help_and_version_print_nothing_and_the_command_runs() {
    for flag in ["--/help", "--/version"] {
        let (exit, v, raw) = run(&["neg", "echo", "--must", "x", flag]);
        assert_eq!(exit, 0, "{raw}");
        assert_eq!(v["data"]["must"], "x");
        assert!(!raw.contains("Usage") && !raw.contains("1.0.0"), "{raw}");
    }
}

#[test]
fn a_bare_run_with_negated_help_still_shows_the_front_door() {
    let (bare, _, bare_raw) = run(&[]);
    let (exit, _, raw) = run(&["--/help"]);
    assert_eq!(exit, bare);
    assert_eq!(raw, bare_raw);
    let (exit, _, raw) = run(&["--/version"]);
    assert_eq!(exit, bare);
    assert_eq!(raw, bare_raw);
}

// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
#[test]
fn global_flags_negate_before_and_after_the_verb() {
    let (exit, _, raw) = run(&["--/text", "neg", "echo", "--must", "x", "--/json"]);
    assert_eq!(exit, 0, "{raw}");
}

// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
#[test]
fn an_argument_after_dashes_is_not_a_negation() {
    let (exit, _, _) = run(&["neg", "echo", "--must", "x", "--", "--/flag"]);
    assert_eq!(exit, 2, "an argument after -- is not a negation");
}

#[test]
fn the_root_help_documents_the_form() {
    let cli = Cli::new("negtest", "1.0.0").register::<EchoCmd>();
    let (_, out, _) = run_for_test(&cli, &["--help"], &std::env::temp_dir());
    assert!(out.contains("--/flag"), "{out}");
}
