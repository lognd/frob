//! `explain RULE`: the full rule page, offline, from pages embedded in the binary.

// frob:ticket 01M3ZX7ZD77ZW385N5B992NX3A
// frob:ticket 01M5NFNV870VQSGDJAT79HY9GP

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, ExplainArgs, ExplainData, Outcome, Page, RefusalClass};

/// Every `frob` rule page (`docs/reference/rules/<ID>.md`), embedded at build time.
static PAGES: &[Page] = gob_cli::rule_pages![
    "ADOPT000",
    "ADOPT001",
    "ADOPT002",
    "ADOPT003",
    "ADOPT004",
    "ADOPT005",
    "ADOPT006",
    "ADOPT007",
    "ADOPT008",
    "ADOPT009",
    "ADOPT010",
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
    "DRIFT007",
    "DRIFT008",
    "DRIFT009",
    "GEN001",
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
    "PM040",
    "PM047",
    "PM051",
    "PM052",
    "PM053",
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
    "REFAC001",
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

/// When a finding, error code or verb is unclear: print its page offline (a rule page, or an error code's or verb's when, next step, topic and example); an unknown id exits 2 with the closest ids.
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
    id: String,
}

impl Command for Explain {
    type Data = ExplainData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<ExplainArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ExplainArgs>(m)?;
        Ok(Self { id: a.joined() })
    }

    // frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
    // frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
    fn run(&self, ctx: &Context) -> Outcome<ExplainData> {
        crate::cli()
            .explain(ctx, PAGES, &self.id)
            .map_err(|e| append_usage_hint(e, frob_check::sibling_explain_hint()))
    }
}

/// A usage error or usage-class refusal with `hint` appended to its message; anything else unchanged.
// frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
fn append_usage_hint(err: CliError, hint: &str) -> CliError {
    match err {
        CliError::Usage(message) => CliError::Usage(format!("{message} ({hint})")),
        CliError::Refusal(mut r) if r.class == RefusalClass::UsageError => {
            r.message = format!("{} ({hint})", r.message);
            CliError::Refusal(r)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
    // frob:tests crates/frob/src/explain_cmd.rs::append_usage_hint
    #[test]
    fn an_id_of_a_sibling_product_is_refused_with_the_tool_that_explains_it() {
        let err = crate::cli().unknown_id("LOG001", &[]);
        let CliError::Refusal(r) = append_usage_hint(err, frob_check::sibling_explain_hint())
        else {
            panic!("still a usage refusal");
        };
        assert!(r.message.contains("grimble explain RULE"), "{}", r.message);
        assert!(r.message.contains("crunk explain RULE"), "{}", r.message);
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
