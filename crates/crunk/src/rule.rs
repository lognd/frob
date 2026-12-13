//! `rule catalog`: the std pack rules the project's `[packs]` switches turn on.

// frob:ticket 01M50AQ6XHV6Z8GS0V8J66M9GD

use crunk_check::packs::{self, CatalogRow, PacksSwitch};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use schemars::JsonSchema;
use serde::Serialize;

use crate::PRODUCT;

/// One `rule catalog` row: the pack, its family and the rule id.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PackRuleRow {
    /// The pack name.
    pub pack: String,
    /// The family prefix (`A11Y`).
    pub family: String,
    /// The rule id (`A11Y101`).
    pub rule: String,
}

impl From<CatalogRow> for PackRuleRow {
    fn from(r: CatalogRow) -> Self {
        Self {
            pack: r.pack,
            family: r.family,
            rule: r.rule,
        }
    }
}

/// Output of `rule catalog`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RuleCatalogData {
    /// Pack rules enabled by `[packs]`, in pack order (empty when every pack is off).
    pub packs: Vec<PackRuleRow>,
}

/// List the std pack rules that `[packs]` in crunk.toml switches on.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "rule catalog",
    product = "crunk",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct RuleCatalog;

/// The pack switches a loaded spec declares.
fn switch_of(spec: &crunk_spec::DesignSpec) -> PacksSwitch {
    PacksSwitch {
        crunk_web: spec.packs.crunk_web,
    }
}

impl Command for RuleCatalog {
    type Data = RuleCatalogData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd
    }

    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    // frob:ticket 01M9R5HDFZVR3Y36PGRJT5J6NH
    fn run(&self, ctx: &Context) -> Outcome<RuleCatalogData> {
        let root = gob_product::workspace::locate_root(PRODUCT, &ctx.cwd);
        let spec = crunk_spec::load_spec(&root).map_err(|e| {
            Refusal::new(
                "E-SPEC",
                RefusalClass::GuardNeedsAction,
                format!("crunk.toml is not a valid design spec: {e}"),
            )
            .with_remedy("fix crunk.toml as described, then rerun")
        })?;
        let rows = packs::catalog(switch_of(&spec)).map_err(|e| {
            Refusal::new(
                "E-PACK",
                RefusalClass::GuardNeedsAction,
                format!("the crunk-web pack does not build: {e}"),
            )
        })?;
        let packs: Vec<PackRuleRow> = rows.into_iter().map(PackRuleRow::from).collect();
        tracing::info!(rules = packs.len(), "rule catalog built");
        let mut lines: Vec<String> = packs
            .iter()
            .map(|r| format!("{:<10} {:<8} {}", r.pack, r.family, r.rule))
            .collect();
        if lines.is_empty() {
            lines.push(
                "no pack is switched on in [packs]; the core rules are always enforced (`crunk explain RULE` shows a rule's page)"
                    .to_owned(),
            );
        }
        Ok(Payload::new(RuleCatalogData { packs }).with_rendered(lines))
    }
}

// frob:ticket 01M8MMBXAKHZJA9NEXXNXZZ1JN
/// One rule's documentation: what `rule show ID` and `explain ID` print.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RuleDoc {
    /// The rule id (`TOKEN004`).
    pub id: String,
    /// The rule's kebab-case slug.
    pub slug: String,
    /// The family prefix (`TOKEN`).
    pub family: String,
    /// The rule's declared default severity.
    pub severity: String,
    /// The rule page, markdown: what it does, why it matters, the remedy, examples.
    pub doc: String,
}

// frob:ticket 01M8MMBXAKHZJA9NEXXNXZZ1JN
/// The documentation of crunk rule `id` (any case), or `None` when `id` is not a crunk rule id.
pub fn rule_doc(id: &str) -> Option<RuleDoc> {
    let wanted = id.trim().to_ascii_uppercase();
    crunk_check::product_rules::RULE_INDEXES
        .iter()
        .flat_map(|ix| ix.metas.iter())
        .find(|def| def.id == wanted)
        .map(|def| RuleDoc {
            id: def.id.to_owned(),
            slug: def.slug.to_owned(),
            family: def.family.to_owned(),
            severity: format!("{:?}", def.severity).to_ascii_lowercase(),
            doc: def.doc.to_owned(),
        })
        .or_else(|| pack_rule_doc(&wanted))
}

// frob:ticket 01M963JYKB76RNZQQGJC8B7T1C
/// The page of a `crunk-web` pack rule, read from its GRL source (shown whether or not the pack is on).
fn pack_rule_doc(id: &str) -> Option<RuleDoc> {
    let (slug, doc) = packs::rule_page(id)?;
    Some(RuleDoc {
        id: id.to_owned(),
        slug,
        family: packs::family_of(id).to_owned(),
        severity: "error".to_owned(),
        doc,
    })
}

// frob:ticket 01M8MMBXAKHZJA9NEXXNXZZ1JN
/// The rendered lines of a rule page: a header line, then the markdown as written.
pub fn rule_doc_lines(doc: &RuleDoc) -> Vec<String> {
    let mut lines = vec![format!(
        "{} {} (family {}, default severity {})",
        doc.id, doc.slug, doc.family, doc.severity
    )];
    lines.extend(without_html_comments(&doc.doc));
    lines
}

// frob:ticket 01M9GPE0B1SGA6ZFHW9ZC7W4KV
/// The lines of the markdown `page` outside HTML comments (`<!-- mdtest: rule=X -->` is test
/// scaffolding, not documentation). A comment may span lines; a fenced code block's text is
/// kept as written, so an example that shows a comment keeps it.
fn without_html_comments(page: &str) -> Vec<String> {
    let (mut kept, mut fenced, mut in_comment) = (Vec::new(), false, false);
    for line in page.lines() {
        if in_comment {
            in_comment = !line.contains("-->");
            continue;
        }
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && line.trim_start().starts_with("<!--") {
            in_comment = !line.contains("-->");
            continue;
        }
        kept.push(line.to_owned());
    }
    kept
}

// frob:ticket 01M8MMBXAKHZJA9NEXXNXZZ1JN
/// Print the documentation page of one rule.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "rule show",
    product = "crunk",
    idempotent = true,
    exits(ok, usage, internal)
)]
pub struct RuleShow {
    id: String,
}

/// `RuleShow` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ShowArgs {
    #[arg(
        required = true,
        value_name = "ID",
        help = "The rule id, such as TOKEN004"
    )]
    id: String,
}

impl Command for RuleShow {
    type Data = RuleDoc;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<ShowArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ShowArgs>(m)?;
        Ok(Self { id: a.id })
    }

    fn run(&self, _ctx: &Context) -> Outcome<RuleDoc> {
        let doc = rule_doc(&self.id).ok_or_else(|| {
            CliError::Usage(format!(
                "rule show: `{}` is not a crunk rule id (docs/reference/rules/README.md lists them)",
                self.id
            ))
        })?;
        tracing::info!(rule = %doc.id, "rule documentation shown");
        let lines = rule_doc_lines(&doc);
        Ok(Payload::new(doc).with_rendered(lines))
    }
}
