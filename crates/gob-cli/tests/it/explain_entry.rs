//! `explain` of error codes and verb paths, from the registry: each page is the one-liner and the
//! `Next:`/`Learn:`/`Example:` lines, each output ends in a next step, and an unknown id is refused
//! with the closest known id as its next command (discoverability.md DS9).
// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7

use gob_cli::clap::ArgMatches;
use gob_cli::{
    Cli, CliError, Command, Context, ErrorDoc, ExplainArgs, ExplainData, GroupDoc, Outcome, Page,
    Payload, run_for_test,
};
use serde_json::Value;

/// A verb whose run does nothing; only its registry entry is explained.
macro_rules! verb {
    ($name:ident, $($attr:tt)*) => {
        /// An explain test verb.
        #[derive(Debug, Default, Command)]
        #[command(product = "explaintest", exits(ok, usage), $($attr)*)]
        struct $name;

        impl Command for $name {
            type Data = ();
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
    Land,
    verb = "land",
    next = "next",
    topic = "first",
    example = "land <ticket>"
);
verb!(
    Next,
    verb = "next",
    next = "next",
    topic = "first",
    example = "next"
);
verb!(
    Init,
    verb = "init",
    next = "next",
    topic = "first",
    example = "init"
);
verb!(
    TicketNew,
    verb = "ticket new",
    next = "land <ticket>",
    topic = "first",
    example = "ticket new <title>"
);

/// Page one id: a rule, an error code or a verb.
#[derive(Debug, Default, Command)]
#[command(
    verb = "explain",
    product = "explaintest",
    next = "next",
    topic = "first",
    example = "explain RULE001",
    exits(ok, usage)
)]
struct Explain {
    id: String,
}

impl Command for Explain {
    type Data = ExplainData;
    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<ExplainArgs>(cmd)
    }
    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ExplainArgs>(m)?;
        Ok(Self { id: a.joined() })
    }
    fn run(&self, ctx: &Context) -> Outcome<ExplainData> {
        cli().explain(ctx, PAGES, &self.id)
    }
}

const PAGES: &[Page] = &[("RULE001", "# RULE001\n\nThe page.\n")];

const NO_CONFIG: ErrorDoc = ErrorDoc {
    code: "E-NO-CONFIG",
    product: Some("explaintest"),
    summary: "A verb that reads the config ran where there is none.",
    next: "init",
    topic: "first",
};

gob_cli::error_docs!(NO_CONFIG);

const TICKET: GroupDoc = GroupDoc::new(
    "ticket",
    "Use when you track work: `ticket new` files one.",
    "ticket new <title>",
    "first",
    "ticket new <title>",
);

fn cli() -> Cli {
    gob_cli::register_verbs!(
        Cli::new("explaintest", "0.0.0"),
        Explain,
        Land,
        Next,
        Init,
        TicketNew
    )
    .with_groups(&[TICKET])
}

fn run(args: &[&str]) -> (i32, String, String) {
    let dir = tempfile::tempdir().expect("tempdir");
    run_for_test(&cli(), args, dir.path())
}

fn envelope(args: &[&str]) -> Value {
    let (_, out, _) = run(args);
    serde_json::from_str(&out).expect("json envelope")
}

// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.explain_entry
#[test]
fn a_verb_page_is_its_summary_and_breadcrumbs_and_ends_in_its_example() {
    let (code, out, err) = run(&["explain", "land", "--text"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        out.trim_end(),
        "explaintest land: An explain test verb.\nNext: explaintest next\nLearn: explaintest tutorial first\nExample: explaintest land <ticket>\nnext: explaintest land <ticket>"
    );
}

// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.explain_entry
// frob:tests crates/gob-cli/src/explain.rs::ExplainArgs.joined
#[test]
fn a_verb_path_of_several_words_is_explained() {
    let doc = envelope(&["explain", "ticket", "new", "--json"]);
    assert_eq!(doc["data"]["id"], "ticket new", "{doc}");
}

// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.explain_entry
#[test]
fn a_verb_group_is_explained_with_its_group_doc() {
    let doc = envelope(&["explain", "ticket", "--json"]);
    let page = doc["data"]["page"].as_str().expect("page");
    assert!(
        page.starts_with("explaintest ticket: Use when you track work"),
        "{page}"
    );
}

// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.explain_entry
#[test]
fn an_error_code_page_names_when_next_and_learn_and_its_next_command() {
    let doc = envelope(&["explain", "e-no-config", "--json"]);
    assert_eq!(
        doc["data"]["page"],
        "E-NO-CONFIG: A verb that reads the config ran where there is none.\nNext: explaintest init\nLearn: explaintest tutorial first"
    );
    assert_eq!(doc["next_command"]["verb"][0], "init", "{doc}");
}

// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.explain_rule
// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.with_explain_next
// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.explain
#[test]
fn a_rule_page_ends_in_the_explain_verbs_next() {
    let (code, out, err) = run(&["explain", "RULE001", "--text"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.starts_with("# RULE001\n\nThe page.\n"), "{out}");
    assert!(out.trim_end().ends_with("next: explaintest next"), "{out}");
}

// frob:tests crates/gob-cli/src/explain_entry.rs::Cli.unknown_id
// frob:tests crates/gob-cli/src/explain.rs::near_ids
#[test]
fn an_unknown_id_is_refused_with_the_closest_id_as_next_command() {
    let (code, out, _) = run(&["explain", "lnd", "--json"]);
    assert_eq!(code, 2, "{out}");
    let doc: Value = serde_json::from_str(&out).expect("json");
    let message = doc["error"]["message"].as_str().expect("message");
    assert!(message.contains("did you mean `land`"), "{message}");
    assert_eq!(doc["error"]["next_command"]["verb"][0], "explain", "{doc}");
    assert_eq!(doc["error"]["next_command"]["args"][0], "land", "{doc}");
}

// frob:tests crates/gob-cli/src/crumbs_check.rs::error_problems
// frob:tests crates/gob-cli/src/error_doc.rs::error_docs
// frob:tests crates/gob-cli/src/error_doc.rs::ErrorEntry.new
#[test]
fn an_error_code_whose_next_names_no_verb_is_a_crumb_problem() {
    let topics: &[gob_cli::TopicFile] = &[(
        "first",
        "---\nid: first\ntitle: First\nstatus: built\n---\n\nThe first page.\n",
    )];
    let text = cli().crumb_problems(topics).join("\n");
    assert!(
        text.contains("error `E-USAGE` next `tutorial`: names no verb"),
        "{text}"
    );
    assert!(!text.contains("E-NO-CONFIG"), "{text}");
}
