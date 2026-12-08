//! `Cli::flag_docs`: the flags the generated CLI reference lists.
// frob:ticket 01M9BEDR1XAM9A0R53M03EKZKX

use gob_cli::clap::{Arg, ArgAction, ArgMatches};
use gob_cli::{Cli, CliError, Command, Context, Outcome, Payload};

/// Greet someone, loudly if asked.
#[derive(Debug, Default, Command)]
#[command(verb = "greet", product = "flagdocs", exits(ok, usage))]
struct GreetCmd;

impl Command for GreetCmd {
    type Data = ();

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd.arg(
            Arg::new("shout")
                .long("shout")
                .short('s')
                .action(ArgAction::SetTrue)
                .help("Say it loudly.\nSecond line is not shown."),
        )
        .arg(
            Arg::new("to")
                .long("to")
                .value_name("WHO")
                .action(ArgAction::Set)
                .help("Who to greet"),
        )
        .arg(
            Arg::new("secret")
                .long("secret")
                .action(ArgAction::SetTrue)
                .hide(true),
        )
    }

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

/// The CLI under test.
fn cli() -> Cli {
    Cli::new("flagdocs", "0.0.0").register::<GreetCmd>()
}

/// A verb lists the flags it declares, with short alias, value placeholder and first help line.
// frob:tests crates/gob-cli/src/flag_docs.rs::Cli.flag_docs
#[test]
fn a_verb_lists_its_own_flags() {
    let docs = cli().flag_docs();
    let flags = &docs.verbs["greet"];
    let names: Vec<&str> = flags.iter().map(|f| f.long.as_str()).collect();
    assert_eq!(names, ["shout", "to"]);
    assert_eq!(flags[0].short, Some('s'));
    assert_eq!(flags[0].value, None);
    assert_eq!(flags[0].help, "Say it loudly.");
    assert_eq!(flags[1].value.as_deref(), Some("WHO"));
}

/// Global flags are listed once and not repeated under each verb; hidden flags are left out.
// frob:tests crates/gob-cli/src/flag_docs.rs::Cli.flag_docs
#[test]
fn globals_are_listed_once_and_hidden_flags_are_left_out() {
    let docs = cli().flag_docs();
    let globals: Vec<&str> = docs.globals.iter().map(|f| f.long.as_str()).collect();
    assert!(globals.contains(&"format") && globals.contains(&"cwd"));
    let own: Vec<&str> = docs.verbs["greet"]
        .iter()
        .map(|f| f.long.as_str())
        .collect();
    assert!(!own.contains(&"format"));
    assert!(!own.contains(&"secret"));
}
