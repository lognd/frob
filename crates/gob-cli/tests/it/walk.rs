//! The breadcrumb walk: `Cli::crumb_walk` names dead ends, loops and usage errors without their
//! example, and `Cli::walk_problems` holds the walk to a shrinking allowlist (discoverability.md DS8).
// frob:ticket 01MA5Z0YRDJNAP2G1JB2SMRCV7

use gob_cli::clap::ArgMatches;
use gob_cli::{
    Cli, CliError, Command, Context, FRONT_DOOR, GapKind, GroupDoc, Outcome, Payload,
    WALK_ALLOWLIST,
};

/// A verb whose run does nothing; the walk never runs a verb.
macro_rules! verb {
    ($name:ident, $($attr:tt)*) => {
        /// A walk test verb.
        #[derive(Debug, Default, Command)]
        #[command(product = "walktest", exits(ok, usage), $($attr)*)]
        struct $name;

        impl Command for $name {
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
    };
}

verb!(
    Next,
    verb = "next",
    next = "check",
    topic = "first",
    example = "next --all"
);
verb!(
    Check,
    verb = "check",
    next = "next",
    topic = "first",
    example = "check --all"
);
verb!(
    TrailShow,
    verb = "trail show",
    next = "trail list --all",
    topic = "first",
    example = "trail show <id>"
);
verb!(
    TrailList,
    verb = "trail list",
    next = "next",
    topic = "first",
    example = "trail list --all"
);
verb!(
    LoopA,
    verb = "loop a",
    next = "loop b",
    topic = "first",
    example = "loop a"
);
verb!(
    LoopB,
    verb = "loop b",
    next = "loop a",
    topic = "first",
    example = "loop b"
);
verb!(Lost, verb = "lost", topic = "first", example = "lost -x");

/// A verb whose words may start with a hyphen, so an unknown flag after it is a value, not an error.
#[derive(Debug, Default, Command)]
#[command(
    product = "walktest",
    exits(ok, usage),
    verb = "explain",
    next = "check",
    topic = "first",
    example = "explain <id>"
)]
struct Explain;

impl Command for Explain {
    type Data = ();
    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd.arg(
            gob_cli::clap::Arg::new("id")
                .num_args(0..)
                .allow_hyphen_values(true),
        )
    }
    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }
    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

const TRAIL: GroupDoc = GroupDoc::new(
    "trail",
    "Use when you follow a trail: `trail show` prints one step.",
    "trail show <id>",
    "first",
    "trail list",
);

const LOOP: GroupDoc = GroupDoc::new(
    "loop",
    "Use when you want to go round: `loop a` starts.",
    "next",
    "first",
    "loop a",
);

/// The healthy trail: `next`, `check` and the `trail` group, every page reaching `next`.
fn healthy() -> Cli {
    Cli::new("walktest", "0.0.0")
        .register::<Next>()
        .register::<Check>()
        .register::<TrailShow>()
        .register::<TrailList>()
        .with_groups(&[TRAIL])
}

fn gaps_of(cli: &Cli, kind: GapKind) -> Vec<String> {
    cli.crumb_walk()
        .into_iter()
        .filter(|g| g.kind == kind)
        .map(|g| g.page)
        .collect()
}

#[test]
fn a_trail_that_reaches_next_has_no_gap() {
    assert_eq!(healthy().crumb_walk(), Vec::new());
}

#[test]
fn a_cycle_without_next_is_a_loop_gap_on_each_member() {
    let cli = healthy()
        .register::<LoopA>()
        .register::<LoopB>()
        .with_groups(&[LOOP]);
    assert_eq!(gaps_of(&cli, GapKind::Loop), ["loop a", "loop b"]);
}

#[test]
fn a_page_with_no_next_line_is_a_dead_end() {
    let cli = healthy().register::<Lost>();
    assert_eq!(gaps_of(&cli, GapKind::DeadEnd), ["lost"]);
}

#[test]
fn a_usage_error_without_its_example_is_a_usage_gap() {
    let cli = healthy().register::<Lost>();
    assert_eq!(gaps_of(&cli, GapKind::Usage), ["lost"]);
}

#[test]
fn a_verb_that_takes_hyphenated_words_still_shows_its_usage_error() {
    let cli = healthy().register::<Explain>();
    assert_eq!(gaps_of(&cli, GapKind::Usage), Vec::<String>::new());
}

#[test]
fn a_product_without_a_next_verb_has_a_dead_front_door() {
    let cli = Cli::new("walktest", "0.0.0").register::<Check>();
    assert!(gaps_of(&cli, GapKind::DeadEnd).contains(&FRONT_DOOR.to_owned()));
}

#[test]
fn an_unlisted_gap_is_a_walk_problem() {
    let cli = healthy().register::<Lost>();
    let text = cli.walk_problems("").join("\n");
    assert!(text.contains("`lost` dead-end"), "{text}");
}

#[test]
fn a_listed_gap_that_is_gone_must_be_deleted() {
    let text = healthy()
        .walk_problems("walktest | check | loop | was a loop once\n")
        .join("\n");
    assert!(
        text.contains("matches no gap any more: delete it"),
        "{text}"
    );
}

#[test]
fn a_listed_gap_is_no_problem() {
    let cli = healthy().register::<Lost>();
    let listed = "walktest | lost | dead-end | no next yet\nwalktest | lost | usage | short flag\n";
    assert_eq!(cli.walk_problems(listed), Vec::<String>::new());
}

#[test]
fn the_shipped_allowlist_is_well_formed() {
    assert_eq!(
        healthy().walk_problems(WALK_ALLOWLIST),
        Vec::<String>::new()
    );
}
