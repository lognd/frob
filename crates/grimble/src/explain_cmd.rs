//! `explain RULE`: the full rule page, offline, from pages embedded in the binary.

// frob:ticket 01M3ZX7ZD77ZW385N5B992NX3A
// frob:ticket 01MAEZ6AQG13BEXVSP0YMH3XW7
// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
// frob:ticket 01MB9EGAQZAWRN1Q6XMPRQCD2E
// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, ExplainData, Outcome, Page};

/// Every `grimble` rule page (`docs/reference/rules/<ID>.md`), embedded at build time.
static PAGES: &[Page] = gob_cli::rule_pages![
    "CAP002",
    "CAP005",
    "CAP006",
    "CAP007",
    "CAP009",
    "CLAIM004",
    "CLAIM005",
    "CLAIM006",
    "MDL000",
    "MDL011",
    "CLAIM001",
    "CAP001",
    "CLAIM003",
    "MDL001",
    "MDL010",
    "MDL012",
    "FLOW001",
    "CYCLE001",
    "MDL002",
    "SYS007",
    "LARGE001",
    "MDL005",
    "MDL013",
    "MDL004",
    "MDL016",
    "MDL006",
    "FLOW003",
    "VMOD001",
    "VMOD002",
    "MDL015",
    "PATH001",
    "MDL017",
    "FLOW002",
    "MDL008",
    "PATH002",
    "DEAD001",
    "MDL007",
    "MDL020",
    "SYS008",
    "SYS001",
    "MDL019",
    "MDL014",
    "MDL003",
    "SYS013",
    "SYS014",
    "FLOW012",
    "FLOW018",
    "FLOW006",
    "FLOW007",
    "FLOW008",
    "FLOW009",
    "FLOW010",
    "FLOW011",
    "FLOW013",
    "FLOW014",
    "FLOW015",
    "FLOW016",
    "FLOW017",
    "GUAR005",
    "FLOW019",
    "FLOW020",
    "FLOW021",
    "MDL009",
    "SYS011",
    "PATH003",
    "MDL021",
    "SYS002",
    "SYS010",
    "SYS003",
    "SYS004",
    "SYS005",
    "TIME001",
    "TIME002",
    "PAIR001",
    "UNITY201",
    "UNITY202",
    "UNITY301",
    "UNITY302",
    "COH001",
    "COH002",
    "COH003",
    "DUP001",
    "DUP002",
    "DUP003",
    "DUP004",
    "DUP005",
    "DUP006",
    "DUP007",
    "STAB001",
    "HIST001",
    "HIST002",
    "HIST003",
    "HIST004",
    "COH005",
    "ERR001",
    "ERR002",
    "ERR003",
    "RES001",
    "VIS001",
    "CI001",
    "CI002",
    "CI003",
    "CI004",
    "CI005",
    "CI006",
    "CI007",
    "CI008",
    "CI009",
    "CI010",
    "CI011",
    "CI012",
    "CI013",
    "CI014",
    "CI015",
    "CI016",
    "CI017",
    "DK001",
    "DK002",
    "DK003",
    "DK004",
    "PACK001",
    "PACK002",
    "PACK003",
    "PACK004",
    "PACK005",
    "PACK006",
    "PACK007",
    "PACK008",
    "LOG001",
    "LOG002",
    "MDL022",
    "MDL023",
    "MDL024",
    "MDL025",
    "MDL026",
    "MDL027",
    "MDL028",
    "MDL029",
    "MDL030",
    "MDL031",
    "MDL032",
    "MDL033",
    "MDL034",
    "MDL035",
    "PLAN016",
    "AMB001",
    "AMB003",
    "AMB005",
    "AMB007",
    "PLAN001",
    "PLAN002",
    "PLAN003",
    "PLAN004",
    "PLAN005",
    "PLAN006",
    "PLAN007",
    "PLAN008",
    "PLAN009",
    "PLAN010",
    "AMB004",
    "AMB008",
    "AMB009",
    "PLAN012",
    "PLAN013",
    "PLAN014",
    "PLAN015",
    "PLAN018",
    "PLAN020",
    "PLAN027",
    "PLAN041",
    "PLAN042",
    "PLAN044",
    "PLAN046",
    "PLAN071",
    "PLAN072",
    "PLAN073",
    "PLAN074",
    "SYS015",
    "SYS016",
    "SYS017",
    "UNIT001",
    "UNIT002",
    "UNIT003",
    "UNIT004",
    "UNIT005",
    "UNIT006",
    "UNIT007",
    "UNIT008",
    "UNIT010",
    "UNIT011",
    "UNIT012",
    "UNIT013",
    "UNIT014",
    "UNIT016",
    "VET001",
    "VET002",
    "VET003",
    "VET004",
    "VET005",
    "VET006",
    "VET007",
    "VET008",
    "CAP004",
    "SYS012",
    "COH004",
    "TESTQ001",
    "TESTQ002",
    "TESTQ003",
    "TYPING004",
    "VMOD014",
    "VMOD018",
    "VMOD021",
    "VMOD023",
    "VMOD026",
    "WORK001",
    "WORK002",
    "WORK004",
    "DECL001",
    "DECL002",
    "DECL003",
    "DECL004",
    "DECL014",
    "DECL006",
    "DECL005",
    "DECL007",
    "DECL008",
    "DECL009",
    "DECL012",
    "DECL011",
    "EVAL003",
    "DECL010",
    "DECL013",
    "DECL015",
    "DECL016",
    "DECL017",
    "DECL018",
    "DECL019",
];

/// When a finding, error code, verb or word is unclear: print its page offline (a rule page, an error code's or verb's when, next step, topic and example, or a language or GRL word's group, status, doc anchor and neighbours); an unknown id exits 2 with the closest ids.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "explain",
    next = "check",
    topic = "loop",
    example = "explain <rule>",
    product = "grimble",
    idempotent = true,
    read_only,
    exits(ok, usage, internal)
)]
pub struct Explain {
    rule: String,
    name: Option<String>,
}

/// `explain` arguments: a rule id, or `layers`, `links`, `flow NAME`, `outage NODE`, or `rest LABEL`.
#[derive(Debug, Clone, gob_cli::clap::Args)]
#[command(about = None, long_about = None)]
struct Args {
    #[arg(
        value_name = "RULE",
        help = "A rule id (CAP002), an error code (E-USAGE), a verb path (vet refresh) or a language or GRL word (ambient, node, is pure); or `links`, `layers`, `attrs`, `interface [NAME]`, `flow NAME`, `claim NAME`, `outage NODE`, `rest LABEL`"
    )]
    rule: String,
    #[arg(
        value_name = "NAME",
        help = "The flow, node or label to explain, after `flow`, `claim`, `outage` or `rest`; `suggest` after `attrs` prints a `declare attr KEY: TYPE;` line for each attr key written but not declared; the second word of a verb path"
    )]
    name: Option<String>,
}

impl Command for Explain {
    type Data = ExplainData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<Args>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<Args>(m)?;
        Ok(Self {
            rule: a.rule,
            name: a.name,
        })
    }

    // frob:ticket 01M973ME9BEGE8P0W25B44SJ9X
    // frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
    fn run(&self, ctx: &Context) -> Outcome<ExplainData> {
        if let Some(rows) = self.view_rows(ctx)? {
            let data = ExplainData {
                id: self.rule.trim().to_ascii_lowercase(),
                page: rows.join("\n"),
            };
            let payload = gob_cli::Payload::new(data).with_rendered(rows);
            return Ok(crate::cli().with_explain_next(payload));
        }
        // A GRL compile diagnostic is not a rule, but its `= explain:` line points here.
        if let Some((id, page)) = gob_plan::check::Code::page(&self.rule) {
            return Ok(crate::cli().explain_rule(ctx, id, &page));
        }
        self.rule_or_entry(ctx)
    }
}

impl Explain {
    /// The rows of a repository view (`links`, `outage NODE`, `layers`, `flow NAME`), `None` for any other id.
    fn view_rows(&self, ctx: &Context) -> Result<Option<Vec<String>>, CliError> {
        let word = self.rule.trim().to_ascii_lowercase();
        let root = || crate::workspace::locate_root(&ctx.cwd);
        let rows = match word.as_str() {
            // `explain links` is a view of the repository, not a rule page (links.md 4.4).
            // `explain attrs [suggest]`: the declared attr keys and the ones written but not declared (comptime.md 3).
            "attrs" => {
                let files = grimble_check::read_repo_models(&root())
                    .map_err(crate::workspace::check_error)?;
                grimble_model::explain_view::attrs(&files, self.name.as_deref() == Some("suggest"))
            }
            // `explain interface [NAME]`: the interfaces of the model (comptime.md 4.4).
            "interface" => {
                let files = grimble_check::read_repo_models(&root())
                    .map_err(crate::workspace::check_error)?;
                grimble_model::explain_view::interface(&files, self.name.as_deref())
            }
            "links" => crate::links_cmd::lines(&root())?,
            "outage" => self.outage_rows(&root())?,
            "rest" => self.rest_rows(&root())?,
            // A bare `flow` or `claim` is the keyword, answered from the vocabulary.
            "flow" | "claim" if self.name.is_none() => return Ok(None),
            "claim" => {
                crate::explain_claim::rows(&root(), self.name.as_deref().unwrap_or_default())?
            }
            "layers" | "flow" => self.flow_rows(&root(), &word)?,
            _ => return Ok(None),
        };
        Ok(Some(rows))
    }

    /// `explain outage NODE`: what each scenario does when NODE is out (language-v2 L12).
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    fn outage_rows(&self, root: &std::path::Path) -> Result<Vec<String>, CliError> {
        let name = self.name.as_deref().ok_or_else(|| {
            CliError::Usage("`explain outage` needs a node: `explain outage NODE`".to_owned())
        })?;
        let b = grimble_check::bind_repo(root).map_err(crate::workspace::check_error)?;
        let tail = format!("/{name}");
        let rows: Vec<String> = b
            .outage
            .iter()
            .filter(|r| r.unit == format!("node/{name}") || r.unit.ends_with(&tail))
            .map(|r| format!("{}  {}  {}", r.scenario, r.status, r.text))
            .collect();
        if rows.is_empty() {
            return Ok(vec![format!(
                "no scenario crosses into `{name}`, or the model has no `survives` claim or `critical;` goal"
            )]);
        }
        Ok(rows)
    }

    /// `explain rest [LABEL]`: each node an owed label rests in, the flow that brought it and its answer (language-v2 L15).
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    fn rest_rows(&self, root: &std::path::Path) -> Result<Vec<String>, CliError> {
        let b = grimble_check::bind_repo(root).map_err(crate::workspace::check_error)?;
        let rows: Vec<String> = b
            .rest
            .iter()
            .filter(|r| self.name.as_deref().is_none_or(|l| r.label == l))
            .map(grimble_bind::rest::RestRow::line)
            .collect();
        if rows.is_empty() {
            return Ok(vec![
                "no owed label rests at a store, queue, cache or external node (`Pii` is always owed; others once a scenario writes `erases LABEL everywhere within Q;`; a node answers by a Must delete, by `exempt FLOW013 owner= because=` as a legal hold, or by an `offers retention = Q;` within the window once config backs it); see `grimble explain FLOW013`".to_owned(),
            ]);
        }
        Ok(rows)
    }

    /// `explain layers` and `explain flow NAME`: views of the declared flows (flows-v2.md 7).
    // frob:ticket 01MA59QQTQQE4TDBAMKQP3VV3M
    fn flow_rows(&self, root: &std::path::Path, word: &str) -> Result<Vec<String>, CliError> {
        let files = grimble_check::read_repo_models(root).map_err(crate::workspace::check_error)?;
        if word == "layers" {
            return Ok(grimble_model::explain_view::layers(&files));
        }
        let name = self.name.as_deref().ok_or_else(|| {
            CliError::Usage("`explain flow` needs a flow name: `explain flow NAME`".to_owned())
        })?;
        grimble_model::explain_view::flow(&files, name)
            .ok_or_else(|| CliError::Usage(format!("no flow named `{name}` in the model")))
    }

    // frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
    /// A grimble or shared (`ADOPT`, `LADDER`) rule page, a pack rule page, else an error code or
    /// verb path from the registry; an unknown id is refused with the closest known ids.
    fn rule_or_entry(&self, ctx: &Context) -> Outcome<ExplainData> {
        let cli = crate::cli();
        let rules: Vec<Page> = PAGES
            .iter()
            .chain(gob_product::SHARED_PAGES)
            .copied()
            .collect();
        if let Ok((id, page)) = gob_cli::find(&rules, &self.rule) {
            return Ok(cli.explain_rule(ctx, id, page));
        }
        if let Some((id, page)) = pack_page(&self.rule) {
            return Ok(cli.explain_rule(ctx, &id, &page));
        }
        let words = self.words();
        if let Some(payload) = cli.explain_entry(&words) {
            return Ok(payload);
        }
        // A word of the language or of GRL: the vocabulary registry's page.
        for typed in [words.as_str(), self.rule.trim()] {
            if let Some((word, page)) = crate::vocab_page::page(typed) {
                return Ok(cli.explain_rule(ctx, word, &page));
            }
        }
        let mut ids: Vec<&'static str> = rules.iter().map(|(id, _)| *id).collect();
        ids.extend(crate::vocab_page::ids());
        Err(cli.unknown_id(&words, &ids))
    }

    /// The id as typed: the first word, then the second when there is one (`vet refresh`).
    fn words(&self) -> String {
        match &self.name {
            Some(name) => format!("{} {name}", self.rule.trim()),
            None => self.rule.trim().to_owned(),
        }
    }
}

// frob:ticket 01M97F90HN7C3Q5ASMZ3J46NWC
/// The page of a pack rule (grimble-websec, grimble-sysdesign): its `explain` text, read from the
/// embedded GRL source under a heading of the id and slug. A pack rule has no generated page.
fn pack_page(rule: &str) -> Option<(String, String)> {
    let id = rule.trim().to_ascii_uppercase();
    let (slug, text) = gob_packs::page::rule_page(&grimble_check::websec_pack::RULES, &id)
        .or_else(|| gob_packs::page::rule_page(&gob_packs::sysdesign::RULES, &id))?;
    let page = format!("# {id}: {slug}\n\n{text}\n");
    Some((id, page))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble/src/explain_cmd.rs::PAGES
    #[test]
    fn explain_resolves_ci_dk_and_pack_rules_through_the_registry() {
        for id in ["CI001", "DK001", "PACK001"] {
            assert!(
                PAGES.iter().any(|(page, _)| *page == id),
                "{id} must have an embedded page"
            );
        }
    }

    // frob:ticket 01M973ME9BEGE8P0W25B44SJ9X
    // frob:tests crates/grimble/src/explain_cmd.rs::Explain.run
    #[test]
    fn explain_answers_every_grl_code_the_diagnostics_point_at() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cli = crate::cli();
        for code in gob_plan::check::Code::ALL {
            let id = code.as_str();
            let (exit, out, err) =
                gob_cli::run_for_test(&cli, &["explain", id, "--text"], dir.path());
            assert_eq!(exit, 0, "{id}: {out}{err}");
            assert!(out.contains("## Remedy"), "{id}: {out}");
        }
    }

    // frob:tests crates/grimble/src/explain_cmd.rs::pack_page
    #[test]
    fn explain_prints_the_page_of_a_pack_rule_and_still_refuses_an_unknown_id() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cli = crate::cli();
        for id in ["SEC101", "sec101", "STORE101"] {
            let (exit, out, err) =
                gob_cli::run_for_test(&cli, &["explain", id, "--text"], dir.path());
            assert_eq!(exit, 0, "{id}: {out}{err}");
            assert!(out.contains("## Remedy"), "{id}: {out}");
        }
        let (exit, _, _) =
            gob_cli::run_for_test(&cli, &["explain", "NOPE999", "--text"], dir.path());
        assert_eq!(exit, 2);
    }

    // frob:tests crates/grimble/src/explain_cmd.rs::Explain.rule_or_entry
    #[test]
    fn explain_answers_a_word_and_suggests_the_nearest_for_a_typo() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cli = crate::cli();
        for word in ["ambient", "node", "flow"] {
            let (exit, out, err) =
                gob_cli::run_for_test(&cli, &["explain", word, "--text"], dir.path());
            assert_eq!(exit, 0, "{word}: {out}{err}");
            assert!(out.contains("Group:"), "{word}: {out}");
            assert!(out.contains("Documented in:"), "{word}: {out}");
            assert!(out.contains("Neighbours"), "{word}: {out}");
        }
        let (_, out, _) =
            gob_cli::run_for_test(&cli, &["explain", "ambient", "--text"], dir.path());
        assert!(out.contains("on_fault"), "{out}");
        let (exit, out, err) =
            gob_cli::run_for_test(&cli, &["explain", "exemptt", "--text"], dir.path());
        assert_eq!(exit, 2);
        assert!(format!("{out}{err}").contains("exempt"), "{out}{err}");
    }

    // frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
    // frob:tests crates/grimble/src/explain_cmd.rs::Explain.view_rows
    #[test]
    fn explain_where_points_at_explain_claim_and_an_unknown_claim_is_a_usage_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cli = crate::cli();
        let (exit, out, err) =
            gob_cli::run_for_test(&cli, &["explain", "where", "--text"], dir.path());
        assert_eq!(exit, 0, "{out}{err}");
        assert!(out.contains("grimble explain claim NAME"), "{out}");
        let (exit, out, err) =
            gob_cli::run_for_test(&cli, &["explain", "claim", "nope", "--text"], dir.path());
        assert_eq!(exit, 2, "{out}{err}");
        assert!(
            format!("{out}{err}").contains("grimble explain where"),
            "{out}{err}"
        );
    }

    // frob:tests crates/grimble/src/explain_cmd.rs::PAGES
    #[test]
    fn the_table_covers_every_generated_page_of_the_product() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("workspace root")
            .join("docs/reference/rules");
        let mut on_disk = Vec::new();
        for entry in std::fs::read_dir(&dir).expect("rules dir") {
            let path = entry.expect("entry").path();
            let text = std::fs::read_to_string(&path).expect("page");
            if text.contains("| product | grimble |") {
                let rel = gob_path::RelPath::from_host(&dir, &path).expect("under rules dir");
                on_disk.push(rel.as_str().trim_end_matches(".md").to_owned());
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
