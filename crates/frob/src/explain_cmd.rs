//! `explain RULE`: the full rule page, offline, from pages embedded in the binary.

// frob:ticket 01M3ZX7ZD77ZW385N5B992NX3A
// frob:ticket 01M5NFNV870VQSGDJAT79HY9GP

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, ExplainArgs, ExplainData, Outcome, Page};

/// Every `frob` rule page (`docs/reference/rules/<ID>.md`), embedded at build time.
static PAGES: &[Page] = gob_cli::rule_pages![
    "ADOPT000",
    "ADOPT001",
    "ADOPT003",
    "ADOPT004",
    "ADOPT007",
    "LADDER001",
    "BASE001",
    "BASE002",
    "AFFECT001",
    "DOC001",
    "DRIFT003",
    "EXC005",
    "DOC002",
    "DRIFT001",
    "EXC007",
    "EXC017",
    "DRIFT002",
    "EXC014",
    "DRIFT004",
    "DRIFT005",
    "DRIFT006",
    "EXC016",
    "INV002",
    "PM002",
    "INV001",
    "PM013",
    "CFG001",
    "GATE001",
    "REL001",
    "COV003",
    "COV001",
    "DSL002",
    "EXC003",
    "GRL016",
    "PM004",
    "PM009",
    "PM001",
    "TEST001",
    "TEST002",
    "PM012",
    "PM003",
    "REF001",
    "PM032",
    "DSL003",
    "DSL001",
    "REL003",
    "REL004",
    "PARSE001",
    "PARSE002",
    "TICK004",
    "PM031",
    "TICK003",
    "REL002",
    "PM005",
    "PM007",
    "PM036",
    "PM037",
    "PM038",
    "PM039",
    "PM033",
    "PM010",
    "TICK006",
    "PM008",
    "EXC001",
    "SIB001",
    "TICK005",
    "PROC001",
    "PROC002",
    "READ001",
    "PERF001",
    "TICK009",
    "TICK010",
    "TICK011",
    "TODO001",
    "TICK001",
    "SCOPE001",
    "TODO002",
    "TOOL001",
    "PM034",
    "PM006",
    "TICK008",
    "TICK002",
    "TOOL002",
    "TICK007",
    "PM011",
    "UNITY001",
    "UNITY002",
    "UNITY003",
    "UNITY004",
    "COV004",
    "COV005",
    "DOC003",
    "DOC006",
    "DOC007",
];

/// Print the full page of one rule offline; an unknown id exits 2 with the closest ids.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "explain",
    next = "check",
    topic = "first",
    example = "explain DOC001",
    product = "frob",
    idempotent = true,
    read_only,
    exits(ok, usage, internal)
)]
pub struct Explain {
    rule: String,
}

impl Command for Explain {
    type Data = ExplainData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<ExplainArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ExplainArgs>(m)?;
        Ok(Self { rule: a.rule })
    }

    // frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
    fn run(&self, ctx: &Context) -> Outcome<ExplainData> {
        gob_cli::explain(ctx, PAGES, &self.rule).map_err(with_sibling_hint)
    }
}

/// An unknown-rule refusal, plus where the sibling products' rules are explained.
// frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
fn with_sibling_hint(err: CliError) -> CliError {
    match err {
        CliError::Usage(message) => CliError::Usage(format!(
            "{message} ({})",
            frob_check::sibling_explain_hint()
        )),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
    // frob:tests crates/frob/src/explain_cmd.rs::with_sibling_hint
    #[test]
    fn an_id_of_a_sibling_product_is_refused_with_the_tool_that_explains_it() {
        let err = gob_cli::find(PAGES, "LOG001").expect_err("LOG001 is not a frob rule");
        let CliError::Usage(message) = with_sibling_hint(err) else {
            panic!("still a usage error");
        };
        assert!(message.contains("grimble explain RULE"), "{message}");
        assert!(message.contains("crunk explain RULE"), "{message}");
    }

    // frob:tests crates/frob/src/explain_cmd.rs::PAGES
    #[test]
    fn the_table_covers_every_generated_page_of_the_product() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference/rules");
        let mut on_disk = Vec::new();
        for entry in std::fs::read_dir(&dir).expect("rules dir") {
            let path = entry.expect("entry").path();
            let text = std::fs::read_to_string(&path).expect("page");
            if text.contains("| product | frob |") {
                on_disk.push(crate::pathtext::name_text(path.file_stem().expect("stem")));
            }
        }
        on_disk.sort();
        let mut embedded: Vec<&str> = PAGES.iter().map(|(id, _)| *id).collect();
        embedded.sort_unstable();
        assert_eq!(
            on_disk, embedded,
            "regenerate the page list of explain_cmd.rs"
        );
    }
}
