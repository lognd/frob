//! `explain NAME`: everything that defines or touches one design token.

// frob:ticket 01M43ATCZXK3B3952GGEBT1ASJ

use crunk_query::rows::ExplainRow;
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use schemars::JsonSchema;
use serde::Serialize;

use crate::query::load;

/// Explain a rule id (its documentation page, plus each tell's date and source when it has a tell list), an error code or verb (when, next step, topic, example) or, when the argument is none of these, a token (value, group, where defined, every use site and utilities).
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "explain",
    next = "check",
    topic = "first",
    example = "explain <rule>",
    product = "crunk",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct Explain {
    name: String,
    // frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
    more: Vec<String>,
}

/// Output of `explain`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ExplainData {
    /// The explained token (one row).
    pub results: Vec<ExplainRow>,
    /// For a rule id: each tell with its date and source (empty for a token).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tells: Vec<String>,
    // frob:ticket 01M8MMBXAKHZJA9NEXXNXZZ1JN
    /// For a rule id: the rule's documentation page (absent for a token).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<crate::rule::RuleDoc>,
    // frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
    /// For a shared rule (`ADOPT`, `LADDER`), an error code or a verb: its id and page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<gob_cli::ExplainData>,
}

// frob:ticket 01M9GPDZR03GDE8MAX5C6GYP9M
/// `Explain` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ExplainArgs {
    #[arg(
        value_name = "NAME",
        allow_hyphen_values = true,
        help = "A rule id (TOKEN004), an error code (E-NO-CONFIG), a verb path (cache ls) or a token name, with or without the leading --"
    )]
    name: String,
    // frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
    #[arg(
        value_name = "WORD",
        help = "The further words of a verb path (`ls` in `cache ls`)"
    )]
    more: Vec<String>,
}

impl Explain {
    // frob:ticket 01M8MMBXAKHZJA9NEXXNXZZ1JN
    /// The rule page of `doc`, plus its tell list when the project has one (best effort: a
    /// project that does not load still gets the page).
    fn explain_rule(ctx: &Context, doc: crate::rule::RuleDoc) -> Payload<ExplainData> {
        let mut lines = crate::rule::rule_doc_lines(&doc);
        let mut tells = Vec::new();
        if crunk_spec::tells::has_list(&doc.id) {
            let root = gob_product::workspace::locate_root(crate::PRODUCT, &ctx.cwd);
            match crunk_spec::tells::TellList::load(&doc.id, &root) {
                Ok(list) => {
                    tells = list
                        .tells
                        .iter()
                        .map(crunk_spec::tells::Tell::provenance)
                        .collect();
                    lines.push(String::new());
                    lines.extend(list.provenance_lines());
                }
                Err(e) => tracing::debug!(rule = %doc.id, error = %e, "tell list not loaded"),
            }
        }
        tracing::info!(rule = %doc.id, "explained rule");
        Payload::new(ExplainData {
            results: Vec::new(),
            tells,
            rule: Some(doc),
            entry: None,
        })
        .with_rendered(lines)
    }
}

// frob:ticket 01M97DS13NM2SBWMA1N32NBR18
/// Why `name` matched neither a rule nor a token: an id-shaped name (`NOPE001`) is an unknown rule.
fn not_found_message(name: &str) -> String {
    let letters = name.bytes().take_while(u8::is_ascii_uppercase).count();
    let rule_shaped = letters >= 2
        && name.len() > letters
        && name.bytes().skip(letters).all(|b| b.is_ascii_digit());
    if rule_shaped {
        format!("explain: no rule with the id '{name}'; `crunk rule list` lists the pack rules")
    } else {
        format!("explain: token name not found among the project's exported tokens: '{name}'")
    }
}

impl Command for Explain {
    type Data = ExplainData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<ExplainArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ExplainArgs>(m)?;
        Ok(Self {
            name: a.name,
            more: a.more,
        })
    }

    // frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
    fn run(&self, ctx: &Context) -> Outcome<ExplainData> {
        let cli = crate::cli();
        // frob:ticket 01M8MMBXAKHZJA9NEXXNXZZ1JN
        if let Some(doc) = crate::rule::rule_doc(&self.name) {
            return Ok(cli.with_explain_next(Self::explain_rule(ctx, doc)));
        }
        if let Some(payload) = self.shared_or_entry(&cli, ctx) {
            return Ok(entry_payload(payload));
        }
        self.explain_token(ctx).map(|p| cli.with_explain_next(p))
    }
}

impl Explain {
    /// The id as typed: the name, then the further words of a verb path.
    fn words(&self) -> String {
        std::iter::once(self.name.as_str())
            .chain(self.more.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" ")
    }

    // frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
    /// A shared rule page (`ADOPT`, `LADDER`), else an error code or verb path from the registry.
    fn shared_or_entry(
        &self,
        cli: &gob_cli::Cli,
        ctx: &Context,
    ) -> Option<Payload<gob_cli::ExplainData>> {
        if let Ok((id, page)) = gob_cli::find(gob_product::SHARED_PAGES, &self.name) {
            return Some(cli.explain_rule(ctx, id, page));
        }
        cli.explain_entry(&self.words())
    }

    /// A token: its tell list when it names a rule with one, else its value, group and use sites.
    ///
    /// # Errors
    /// `E-NO-CONFIG` without a crunk.toml; usage when no exported token has the name.
    fn explain_token(&self, ctx: &Context) -> Outcome<ExplainData> {
        // Tokens live in crunk.toml: refuse with the shared no-config code, as every crunk verb that reads it does.
        gob_product::workspace::require_config::<crate::CrunkProduct>("explain token", ctx)?;
        let loaded = load("explain", ctx)?;
        if crunk_spec::tells::has_list(&self.name) {
            let list = crunk_spec::tells::TellList::load(&self.name, &loaded.spec.root)
                .map_err(|e| CliError::Usage(format!("explain: {e}")))?;
            tracing::info!(rule = %self.name, tells = list.tells.len(), "explained rule tells");
            let tells = list
                .tells
                .iter()
                .map(crunk_spec::tells::Tell::provenance)
                .collect();
            return Ok(Payload::new(ExplainData {
                results: Vec::new(),
                tells,
                rule: None,
                entry: None,
            })
            .with_rendered(list.provenance_lines()));
        }
        let defined_in = loaded.spec.tokens_path();
        let row = loaded
            .model()
            .explain(&self.name, Some(defined_in.as_path()))
            .map_err(|close| {
                let mut message = not_found_message(&self.name);
                if !close.is_empty() {
                    message.push_str("\ndid you mean: ");
                    message.push_str(&close.join(", "));
                }
                CliError::Usage(message)
            })?;
        let mut lines = vec![
            format!("{} = {}", row.name, row.value.as_deref().unwrap_or("-")),
            format!("group: {}", row.group),
        ];
        lines.extend(row.sites.iter().map(|s| format!("  {}:{}", s.path, s.line)));
        tracing::info!(name = %row.name, sites = row.sites.len(), "explained");
        Ok(Payload::new(ExplainData {
            results: vec![row],
            tells: Vec::new(),
            rule: None,
            entry: None,
        })
        .with_rendered(lines))
    }
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
/// A shared page or registry entry as crunk's `explain` data, its rows and next step kept.
fn entry_payload(entry: Payload<gob_cli::ExplainData>) -> Payload<ExplainData> {
    let mut payload = Payload::new(ExplainData {
        results: Vec::new(),
        tells: Vec::new(),
        rule: None,
        entry: Some(entry.data),
    });
    payload.rendered = entry.rendered;
    payload.next_command = entry.next_command;
    payload
}
