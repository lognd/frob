//! Breadcrumbs: `--help` ends with `Next:`/`Learn:`/`Example:`, groups carry their when-line, and
//! `Cli::crumb_problems` names every crumb that does not resolve (discoverability.md DS5).
// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D

use gob_cli::clap::ArgMatches;
use gob_cli::{Cli, CliError, Command, Context, GroupDoc, Outcome, Payload, run_for_test};

/// Show one crumb.
#[derive(Debug, Default, Command)]
#[command(
    verb = "crumb show",
    product = "crumbtest",
    next = "crumb list --all",
    topic = "first",
    example = "crumb show <id>",
    exits(ok, usage)
)]
struct CrumbShow;

impl Command for CrumbShow {
    type Data = ();
    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }
    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

/// List the crumbs.
#[derive(Debug, Default, Command)]
#[command(
    verb = "crumb list",
    product = "crumbtest",
    next = "crumb gone",
    topic = "missing",
    example = "crumb list --nope",
    exits(ok, usage)
)]
struct CrumbList;

impl Command for CrumbList {
    type Data = ();
    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd.arg(
            gob_cli::clap::Arg::new("all")
                .long("all")
                .action(gob_cli::clap::ArgAction::SetTrue),
        )
    }
    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }
    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

const GROUP: GroupDoc = GroupDoc::new(
    "crumb",
    "Use when you follow a trail: `crumb show` prints one crumb.",
    "crumb show <id>",
    "first",
    "crumb list",
);

const TOPICS: &[gob_cli::TopicFile] = &[(
    "first",
    "---\nid: first\ntitle: First\nstatus: built\n---\n\nThe first page.\n",
)];

fn cli(groups: &[GroupDoc]) -> Cli {
    Cli::new("crumbtest", "0.0.0")
        .register::<CrumbShow>()
        .register::<CrumbList>()
        .with_groups(groups)
}

fn help(cli: &Cli, args: &[&str]) -> String {
    let dir = tempfile::tempdir().expect("tempdir");
    let (code, out, _) = run_for_test(cli, args, dir.path());
    assert_eq!(code, 0, "{out}");
    out
}

#[test]
fn a_verb_help_ends_with_its_breadcrumbs() {
    let out = help(&cli(&[GROUP]), &["crumb", "show", "--help"]);
    assert!(
        out.trim_end().ends_with(
            "Next: crumbtest crumb list --all\nLearn: crumbtest tutorial first\nExample: crumbtest crumb show <id>"
        ),
        "{out}"
    );
}

#[test]
fn a_group_help_has_its_when_line_and_breadcrumbs() {
    let out = help(&cli(&[GROUP]), &["crumb", "--help"]);
    assert!(out.starts_with("Use when you follow a trail"), "{out}");
    assert!(out.contains("Next: crumbtest crumb show <id>"), "{out}");
    let bare = help(&cli(&[]), &["crumb", "--help"]);
    assert!(bare.starts_with("crumb commands"), "{bare}");
}

#[test]
fn crumb_problems_name_every_broken_crumb() {
    let problems = cli(&[GROUP]).crumb_problems(TOPICS);
    let text = problems.join("\n");
    assert!(
        text.contains("`crumb list` next `crumb gone`: names no verb"),
        "{text}"
    );
    assert!(
        text.contains("`crumb list --nope`: `crumb list` has no flag --nope"),
        "{text}"
    );
    assert!(text.contains("topic `missing` is not a built"), "{text}");
    assert!(!text.contains("`crumb show`"), "{text}");
    assert!(!text.contains("group `crumb`"), "{text}");
}

#[test]
fn a_group_without_a_doc_or_a_stale_doc_is_a_problem() {
    let stale = GroupDoc::new(
        "gone",
        "Use when nothing.",
        "crumb show <id>",
        "first",
        "crumb list",
    );
    let text = cli(&[stale]).crumb_problems(TOPICS).join("\n");
    assert!(
        text.contains("group `crumb` has no GroupDoc one-liner"),
        "{text}"
    );
    assert!(
        text.contains("GroupDoc `gone` names no verb group"),
        "{text}"
    );
}
