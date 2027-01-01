//! The shared `tutorial` verb: a guided, offline walkthrough that is a graph of small pages.
//!
//! One engine for all three products (docs/design/shared/tutorial.md section 2 and 4). A product
//! embeds its topic files with [`tutorial_topics!`](crate::tutorial_topics) and registers the
//! verb with [`tutorial_verb!`](crate::tutorial_verb); the pages are the only place the text and
//! examples live, and tests execute them (see [`crate::tutorial_check`]).
// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use schemars::JsonSchema;
use serde::Serialize;

use crate::tutorial_page::{Page, Status, TopicFile, fences, parse_page, product_digest, tokens};
use crate::{CliError, Context, Outcome, Payload};

/// The schema id every product's `tutorial --json` carries.
pub const SCHEMA_ID: &str = "gob.tutorial/1";

/// The id of the menu page.
pub const MENU_ID: &str = "menu";

/// The positional every product's `tutorial` verb takes.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
pub struct TutorialArgs {
    /// The topic id; omit it for the menu.
    #[arg(value_name = "TOPIC", help = "The topic id; omit it for the menu")]
    pub topic: Option<String>,
    /// Who reads the page: `agent` prints only the commands, `human` the whole page.
    #[arg(
        long = "for",
        value_name = "WHO",
        value_parser = ["agent", "human"],
        help = "Format for an agent (only the commands) or a human; default is detected from the environment"
    )]
    pub who: Option<String>,
}

/// One runnable or shown example of a topic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ExampleData {
    /// The fence language (`grmb`, `sh`, `text`).
    pub lang: String,
    /// The example text.
    pub source: String,
    /// The `expect=` attribute (`clean`, `fire`), empty when the fence has none.
    pub expect: String,
}

/// One `next:` choice: an id, its title and the exact command to run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NextData {
    /// The topic id.
    pub id: String,
    /// The topic title.
    pub title: String,
    /// The copy-pasteable command.
    pub command: String,
}

/// One topic as listed by the menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct MenuEntry {
    /// The topic id.
    pub id: String,
    /// The topic title.
    pub title: String,
    /// `built`, `planned` or `partly`.
    pub status: String,
    /// The copy-pasteable command.
    pub command: String,
}

/// The menu: every topic, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct MenuData {
    /// The schema id (`gob.tutorial/1`).
    pub schema: String,
    /// Digest of the topic set this binary embeds.
    pub digest: String,
    /// The menu title.
    pub title: String,
    /// The menu text.
    pub body: String,
    /// The topics in menu order.
    pub topics: Vec<MenuEntry>,
}

/// One topic page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TopicData {
    /// The schema id (`gob.tutorial/1`).
    pub schema: String,
    /// The topic id.
    pub id: String,
    /// The page title.
    pub title: String,
    /// `built`, `planned` or `partly`.
    pub status: String,
    /// The slice that builds the planned part, empty when built.
    pub slice: String,
    /// The planned words a `partly` page uses.
    pub planned: Vec<String>,
    /// The page size in tokens (bytes / 4, rounded up).
    pub tokens: usize,
    /// Digest of the topic set this binary embeds.
    pub digest: String,
    /// The page text.
    pub body: String,
    /// The fenced examples, in order.
    pub examples: Vec<ExampleData>,
    /// The choices that follow; the last is always the menu.
    pub next: Vec<NextData>,
}

/// Output of `tutorial`: the menu or one topic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum TutorialData {
    /// No topic id was given.
    Menu(MenuData),
    /// A topic page.
    Topic(TopicData),
}

fn command_for(product: &str, id: &str) -> String {
    if id == MENU_ID {
        format!("{product} tutorial")
    } else {
        format!("{product} tutorial {id}")
    }
}

fn load(files: &[TopicFile], id: &str) -> Result<Page, CliError> {
    let (_, text) = files
        .iter()
        .find(|(known, _)| *known == id)
        .ok_or_else(|| CliError::internal(format!("tutorial page `{id}` is not embedded")))?;
    parse_page(text)
        .map_err(|e| CliError::internal(format!("tutorial page `{id}` is malformed: {e}")))
}

/// The ids of `files` closest to `wanted` (lower-case), best first, at most three.
// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
fn near_ids(files: &[TopicFile], wanted: &str) -> Vec<&'static str> {
    let mut scored: Vec<(usize, &'static str)> = files
        .iter()
        .filter(|(id, _)| *id != MENU_ID)
        .map(|(id, _)| (topic_distance(id, wanted), *id))
        .filter(|(d, _)| *d <= 3)
        .collect();
    scored.sort_unstable();
    scored.into_iter().take(3).map(|(_, id)| id).collect()
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// The edit distance from topic `id` to `wanted`, one at most when either is a prefix of the other.
fn topic_distance(id: &str, wanted: &str) -> usize {
    let d = gob_text::edit_distance(id, wanted);
    if id.starts_with(wanted) || wanted.starts_with(id) {
        d.min(1)
    } else {
        d
    }
}

fn unknown_topic(product: &str, files: &[TopicFile], id: &str) -> CliError {
    let near = near_ids(files, id);
    let list = if near.is_empty() {
        files
            .iter()
            .filter(|(known, _)| *known != MENU_ID)
            .map(|(known, _)| format!("`{known}`"))
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        near.iter()
            .map(|n| format!("`{n}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    CliError::Usage(format!(
        "no topic `{id}`; did you mean {list}? (the menu: `{}`)",
        command_for(product, MENU_ID)
    ))
}

fn status_text(page: &Page) -> String {
    let front = &page.front;
    let slice = front.slice.as_deref().unwrap_or("later");
    match front.status {
        Status::Built => "built".to_owned(),
        Status::Planned => format!("planned (slice {slice})"),
        Status::Partly => format!(
            "partly built (planned: {}; slice {slice})",
            front.planned.join(", ")
        ),
    }
}

fn menu_entries(
    product: &str,
    files: &[TopicFile],
    menu: &Page,
) -> Result<Vec<MenuEntry>, CliError> {
    menu.front
        .topics
        .iter()
        .map(|id| {
            let page = load(files, id)?;
            Ok(MenuEntry {
                id: id.clone(),
                title: page.front.title.clone(),
                status: page.front.status.word().to_owned(),
                command: command_for(product, id),
            })
        })
        .collect()
}

// frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
fn menu_outcome(product: &str, files: &[TopicFile], agent: bool) -> Outcome<TutorialData> {
    let menu = load(files, MENU_ID)?;
    let topics = menu_entries(product, files, &menu)?;
    let rows = if agent {
        topics
            .iter()
            .map(|t| format!("{}, {}", t.id, t.command))
            .collect()
    } else {
        let mut rows = vec![menu.front.title.clone(), String::new()];
        rows.push(menu.body.trim_end().to_owned());
        rows.push(String::new());
        for t in &topics {
            rows.push(format!(
                "  {}  {}  [{}]  ->  {}",
                t.id, t.title, t.status, t.command
            ));
        }
        rows
    };
    tracing::debug!(product, topics = topics.len(), "tutorial: menu");
    let data = TutorialData::Menu(MenuData {
        schema: SCHEMA_ID.to_owned(),
        digest: product_digest(files),
        title: menu.front.title.clone(),
        body: menu.body.clone(),
        topics,
    });
    Ok(Payload::new(data).with_rendered(rows))
}

fn next_of(product: &str, files: &[TopicFile], page: &Page) -> Result<Vec<NextData>, CliError> {
    let menu = load(files, MENU_ID)?;
    let mut next: Vec<NextData> = page
        .front
        .next
        .iter()
        .map(|(id, title)| NextData {
            id: id.clone(),
            title: title.clone(),
            command: command_for(product, id),
        })
        .collect();
    next.push(NextData {
        id: MENU_ID.to_owned(),
        title: menu.front.title,
        command: command_for(product, MENU_ID),
    });
    Ok(next)
}

/// Fence languages whose examples are commands to run.
const COMMAND_LANGS: [&str; 3] = ["sh", "bash", "console"];

// frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
/// The agent view of a topic: the lines of its command blocks, then one `next:` line per choice.
fn agent_rows(examples: &[ExampleData], next: &[NextData]) -> Vec<String> {
    let mut rows: Vec<String> = examples
        .iter()
        .filter(|e| COMMAND_LANGS.contains(&e.lang.as_str()))
        .flat_map(|e| e.source.lines().map(str::to_owned).collect::<Vec<_>>())
        .filter(|l| !l.trim().is_empty())
        .collect();
    rows.extend(next.iter().map(|n| format!("next: {}", n.command)));
    rows
}

// frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
fn topic_outcome(
    product: &str,
    files: &[TopicFile],
    id: &str,
    agent: bool,
) -> Outcome<TutorialData> {
    let page = load(files, id)?;
    let next = next_of(product, files, &page)?;
    let examples: Vec<ExampleData> = fences(&page)
        .into_iter()
        .map(|f| ExampleData {
            expect: f.attr("expect").unwrap_or_default().to_owned(),
            lang: f.lang,
            source: f.source,
        })
        .collect();
    let rows = if agent {
        agent_rows(&examples, &next)
    } else {
        let mut rows = vec![
            page.front.title.clone(),
            format!("status: {}", status_text(&page)),
            String::new(),
            page.body.trim_end().to_owned(),
            String::new(),
            "next:".to_owned(),
        ];
        for n in &next {
            rows.push(format!("  {}  {}  ->  {}", n.id, n.title, n.command));
        }
        rows
    };
    let data = TutorialData::Topic(TopicData {
        schema: SCHEMA_ID.to_owned(),
        id: page.front.id.clone(),
        title: page.front.title.clone(),
        status: page.front.status.word().to_owned(),
        slice: page.front.slice.clone().unwrap_or_default(),
        planned: page.front.planned.clone(),
        tokens: tokens(&page),
        digest: product_digest(files),
        body: page.body.clone(),
        examples,
        next,
    });
    Ok(Payload::new(data).with_rendered(rows))
}

// frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
/// Run `<product> tutorial [TOPIC] [--for WHO]` against a product's embedded topic files.
///
/// No topic prints the menu. Read-only, idempotent, offline. `who` is `agent` or `human`; absent,
/// the reader is detected from the environment. An agent's text view is only the commands: the
/// menu as `id, command` lines, a topic as its command blocks and `next:` lines. JSON is the same for both.
///
/// # Errors
/// `CliError::Usage` (exit 2) with the closest ids when `topic` names no page, and an internal
/// error when an embedded page is malformed (a test prevents it).
pub fn tutorial(
    ctx: &Context,
    product: &str,
    files: &[TopicFile],
    topic: Option<&str>,
    who: Option<&str>,
) -> Outcome<TutorialData> {
    let agent = match who {
        Some(w) => w == "agent",
        None => ctx.audience == gob_rules::Audience::Agent,
    };
    pick(product, files, topic, agent)
}

/// The page `topic` names (the menu when absent), for an agent or a human, with no context needed.
fn pick(
    product: &str,
    files: &[TopicFile],
    topic: Option<&str>,
    agent: bool,
) -> Outcome<TutorialData> {
    let Some(raw) = topic else {
        return menu_outcome(product, files, agent);
    };
    let id = raw.trim().to_ascii_lowercase();
    if id == MENU_ID {
        return menu_outcome(product, files, agent);
    }
    if !files.iter().any(|(known, _)| *known == id) {
        return Err(unknown_topic(product, files, raw.trim()));
    }
    topic_outcome(product, files, &id, agent)
}

/// Define a product's `tutorial` verb over its embedded `$topics` (a [`tutorial_topics!`](crate::tutorial_topics) table).
///
/// The verb is read-only, idempotent and offline; register it with `.register::<$name>()`.
#[macro_export]
macro_rules! tutorial_verb {
    ($name:ident, $product:literal, $topics:expr) => {
        /// Guided, offline walkthrough: pick a path, get the commands.
        #[derive(Debug, Clone, Default, $crate::Command)]
        #[rustfmt::skip]
        #[command(verb = "tutorial", next = "next", topic = "menu", example = "tutorial first", product = $product, idempotent = true, read_only, exits(ok, usage, internal))]
        pub struct $name {
            topic: Option<String>,
            who: Option<String>,
        }

        impl $crate::Command for $name {
            type Data = $crate::TutorialData;

            fn configure(cmd: $crate::clap::Command) -> $crate::clap::Command {
                $crate::augment::<$crate::TutorialArgs>(cmd)
            }

            fn from_matches(m: &$crate::clap::ArgMatches) -> Result<Self, $crate::CliError> {
                let a = $crate::parse::<$crate::TutorialArgs>(m)?;
                Ok(Self { topic: a.topic, who: a.who })
            }

            fn run(&self, ctx: &$crate::Context) -> $crate::Outcome<$crate::TutorialData> {
                $crate::tutorial(ctx, $product, $topics, self.topic.as_deref(), self.who.as_deref())
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const MENU: &str = "---\nid: menu\ntitle: Menu\ntopic: first\n---\n\nPick a path.\n";
    const FIRST: &str = "---\nid: first\ntitle: First\nstatus: built\nnext: other | Other\n---\n\nWhy.\n\n```sh\nx check\n```\n";
    const FILES: &[TopicFile] = &[("menu", MENU), ("first", FIRST)];

    /// A context with a pinned clock and a private environment, as a verb sees it.
    fn test_ctx() -> Context {
        Context {
            cwd: std::path::PathBuf::from("."),
            color: gob_diagnostics::ColorChoice::Never,
            json: true,
            verbosity: 0,
            format: crate::context::FormatChoice::Json,
            quiet: false,
            dry_run: false,
            audience: gob_rules::Audience::Agent,
            clock: std::sync::Arc::new(gob_time::SystemClock::pin()),
            env: crate::env::Env::process(),
        }
    }

    // frob:tests crates/gob-cli/src/tutorial.rs::tutorial
    #[test]
    fn the_verb_entry_point_serves_the_menu_a_topic_and_refuses_an_unknown_id() {
        let ctx = test_ctx();
        let menu = tutorial(&ctx, "x", FILES, None, Some("human")).expect("menu");
        assert!(matches!(menu.data, TutorialData::Menu(_)));
        let topic = tutorial(&ctx, "x", FILES, Some("first"), None).expect("topic");
        assert!(matches!(topic.data, TutorialData::Topic(_)));
        assert!(tutorial(&ctx, "x", FILES, Some("nope"), None).is_err());
    }

    // frob:tests crates/gob-cli/src/tutorial.rs::pick
    #[test]
    fn no_topic_prints_the_menu_with_one_command_per_topic() {
        let out = pick("x", FILES, None, false).expect("menu");
        let TutorialData::Menu(menu) = out.data else {
            panic!("a menu")
        };
        assert_eq!(menu.topics[0].command, "x tutorial first");
        let rows = out.rendered.expect("rows").join("\n");
        assert!(
            rows.contains("first  First  [built]  ->  x tutorial first"),
            "{rows}"
        );
    }

    // frob:tests crates/gob-cli/src/tutorial.rs::pick
    #[test]
    fn a_topic_ends_its_next_lines_with_the_menu() {
        let out = pick("x", FILES, Some("FIRST"), false).expect("topic");
        let TutorialData::Topic(t) = out.data else {
            panic!("a topic")
        };
        assert_eq!(t.next.last().map(|n| n.id.as_str()), Some("menu"));
        assert_eq!(t.examples.len(), 1);
        let rows = out.rendered.expect("rows").join("\n");
        assert!(rows.contains("status: built"), "{rows}");
        assert!(
            rows.trim_end().ends_with("menu  Menu  ->  x tutorial"),
            "{rows}"
        );
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:tests crates/gob-cli/src/tutorial.rs::agent_rows
    #[test]
    fn an_agent_reads_the_same_json_as_a_person() {
        let human = pick("x", FILES, Some("first"), false).expect("topic");
        let agent = pick("x", FILES, Some("first"), true).expect("topic");
        assert_eq!(human.data, agent.data);
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:tests crates/gob-cli/src/tutorial.rs::agent_rows
    #[test]
    fn an_agent_reads_only_the_commands_of_a_topic() {
        let agent = pick("x", FILES, Some("first"), true).expect("topic");
        assert_eq!(
            agent.rendered.expect("rows"),
            ["x check", "next: x tutorial other", "next: x tutorial"]
        );
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:tests crates/gob-cli/src/tutorial.rs::agent_rows
    #[test]
    fn an_agent_reads_only_the_commands_of_the_menu() {
        let menu = pick("x", FILES, None, true).expect("menu");
        assert_eq!(menu.rendered.expect("rows"), ["first, x tutorial first"]);
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:tests crates/gob-cli/src/tutorial.rs::agent_rows
    #[test]
    fn a_detected_agent_reads_only_the_commands_of_the_menu() {
        let detected = tutorial(&test_ctx(), "x", FILES, None, None).expect("menu");
        assert_eq!(
            detected.rendered.expect("rows"),
            ["first, x tutorial first"]
        );
    }

    // frob:tests crates/gob-cli/src/tutorial.rs::pick
    #[test]
    fn an_unknown_topic_is_a_usage_error_naming_the_closest() {
        let err = pick("x", FILES, Some("frist"), false).expect_err("unknown");
        assert_eq!(err.exit_code(), crate::ExitCode::Usage);
        assert!(err.to_string().contains("`first`"), "{err}");
    }
}
