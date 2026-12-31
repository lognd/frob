//! Read-only ticket verbs: show (`--format md` is the brief), list (`--category triage` is the inbox, `--doable` the startable tickets); `brief` stays as a hidden alias.

use crate::pretty::PrettyExt;
use frob_ledger::TicketId;
use frob_ledger::event::{Event, EventBody};
use frob_ledger::guards::{LeaseCheck, NoLeases};
use frob_ledger::index::{ListFilter, Summary};
use frob_ledger::model::{Category, Stamp, TicketType};
use frob_ledger::ops::TicketView;
use frob_ledger::triage::InboxEntry;
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome as CliOutcome, Payload};
use gob_path::Shown;
use schemars::JsonSchema;
use serde::Serialize;

use super::triage_cmd::parse_when;
use super::{TicketArg, choices, cli_err, open, parsed, resolve};
use crate::config::FrobConfig;

/// One event as shown by `show --events`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct EventView {
    /// Event ULID.
    pub id: String,
    /// When it happened.
    pub at: String,
    /// Who did it.
    pub actor: String,
    /// The kind string.
    pub kind: String,
    /// Kind-specific fields (null for kinds this version does not interpret).
    pub body: serde_json::Value,
}

impl From<&Event> for EventView {
    fn from(e: &Event) -> Self {
        let body = match &e.body {
            EventBody::Other => serde_json::Value::Null,
            other => serde_json::to_value(other).unwrap_or(serde_json::Value::Null),
        };
        Self {
            id: e.id.to_string(),
            at: e.at.to_string(),
            actor: e.actor.clone(),
            kind: e.kind.clone(),
            body,
        }
    }
}

/// One evidence record of a ticket as `show` and `brief` present it: an attestation is labelled, never a measurement.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct EvidenceView {
    /// The evidence event id.
    pub event: String,
    /// `nextest`, `command`, `file` or `attestation`.
    pub provider: String,
    /// What was measured (for an attestation, a digest key of the statement).
    pub reference: String,
    /// The criteria it is offered for, numbered as they are now (removed ones dropped).
    pub accepts: Vec<usize>,
    /// The verdict, when there is one.
    pub passed: Option<bool>,
    /// How the record shows its criteria: `measured`, `attested` or `landed`.
    pub class: frob_evidence::record::EvidenceClass,
    /// `[attested by X: "statement"]` (escaped, origin ledger) when a person attested; absent for a tool measurement.
    pub label: Option<String>,
    /// The attestation exactly as stored; text renders use `label`.
    pub attestation: Option<frob_evidence::record::Attestation>,
}

impl EvidenceView {
    /// The one-line markdown form: attestations lead with their label, tool records with provider and verdict.
    pub(crate) fn line(&self) -> String {
        let at = if self.accepts.is_empty() {
            "no criterion".to_owned()
        } else {
            format!(
                "criterion {}",
                self.accepts
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        if let (Some(label), Some(a)) = (&self.label, &self.attestation) {
            let facts = if a.facts.is_empty() {
                String::new()
            } else {
                let each: Vec<String> = a
                    .facts
                    .iter()
                    .map(|f| frob_evidence::attestation::escape_line(f))
                    .collect();
                format!(" (facts: {})", each.join(", "))
            };
            return format!("- {at}: {label}{facts}");
        }
        let verdict = match self.passed {
            Some(true) => "passed",
            Some(false) => "failed",
            None => "recorded",
        };
        format!(
            "- {at}: [{}] {} {} {verdict}",
            self.class,
            self.provider,
            frob_evidence::attestation::escape_line(&self.reference)
        )
    }
}

/// The evidence records of ticket `id`, criteria renumbered to now, attestations labelled.
fn evidence_views(
    ledger: &frob_ledger::Ledger,
    id: TicketId,
) -> Result<Vec<EvidenceView>, CliError> {
    let mut out = Vec::new();
    for stored in
        frob_evidence::events::list(ledger, id).map_err(frob_evidence::EvidenceError::into_cli)?
    {
        let event: frob_ledger::EventId = stored
            .event
            .parse()
            .map_err(|e: frob_ledger::id::ParseIdError| CliError::internal(e))?;
        let accepts = ledger
            .criteria_now(id, event, &stored.record.accepts)
            .map_err(cli_err)?
            .into_iter()
            .flatten()
            .collect();
        out.push(EvidenceView {
            event: stored.event,
            provider: stored.record.provider.as_str().to_owned(),
            class: stored.record.class(),
            label: stored.record.attestation_label(),
            reference: stored.record.reference,
            accepts,
            passed: stored.record.passed,
            attestation: stored.record.attestation,
        });
    }
    Ok(out)
}

// frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
/// The class of the newest passing-or-not record per criterion, as `ticket show` prints it beside the criterion.
///
/// The newest record offered for a criterion decides, as the ledger fold binds it; a failing or unmeasured newest record leaves the criterion without a class.
pub(crate) fn criterion_classes(
    evidence: &[EvidenceView],
    criteria: usize,
) -> Vec<Option<frob_evidence::record::EvidenceClass>> {
    let mut out = vec![None; criteria];
    for e in evidence {
        for n in e.accepts.iter().filter(|n| **n >= 1 && **n <= criteria) {
            out[n - 1] = (e.passed != Some(false)).then_some(e.class);
        }
    }
    out
}

/// Output of `ticket show`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ShowData {
    /// The ticket with its links and children.
    #[serde(flatten)]
    pub view: TicketView,
    /// Every frontmatter field by name (unset scalars null, empty lists `[]`), plus `body`.
    pub fields: serde_json::Map<String, serde_json::Value>,
    /// The timeline, with `--events`.
    pub events: Option<Vec<EventView>>,
    /// Evidence records, each attestation marked as one.
    pub evidence: Vec<EvidenceView>,
    /// The `--no-changelog` exemption the ticket was closed with: who, when and why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changelog_exempt: Option<frob_ledger::event::ChangelogExemption>,
    /// The one-line forecast for an open ticket (same function as `release status`); absent once done.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forecast: Option<String>,
    /// Owner rows of `[[owner]]` whose capability words appear in the title.
    // frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<crate::owners::OwnerRow>,
}

/// Show one ticket from the index; `--events` adds its timeline, `--format md` prints it as markdown.
///
/// Each evidenced criterion shows its evidence class (`measured`, `attested` or `landed`), and each
/// record in the Evidence section carries the class too; `frob ticket evidence list` has the same field.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket show",
    next = "work <ticket>",
    topic = "tickets",
    example = "ticket show <ticket> --events",
    read_only,
    product = "frob",
    markdown,
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct Show {
    ticket: String,
    events: bool,
}

/// The flags of `ticket show`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ShowArgs {
    #[command(flatten)]
    ticket: TicketArg,
    #[arg(long, help = "Include the event timeline")]
    events: bool,
}

impl Command for Show {
    type Data = ShowData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<ShowArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ShowArgs>(m)?;
        Ok(Self {
            ticket: a.ticket.ticket,
            events: a.events,
        })
    }

    fn run(&self, ctx: &Context) -> CliOutcome<ShowData> {
        let ledger = open(ctx)?;
        let id = resolve(&ledger, &self.ticket)?;
        let view = ledger.show(id).map_err(cli_err)?;
        let all = ledger.events(id).map_err(cli_err)?;
        let changelog_exempt = frob_ledger::event::changelog_exemption(&all);
        // frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
        let events = if self.events {
            // Archived v1 done-reports are cold history: read only when the timeline is asked for.
            let mut timeline = all.clone();
            timeline.extend(ledger.archived_events(id).map_err(cli_err)?);
            frob_ledger::event::sort_events(&mut timeline);
            Some(timeline.iter().map(EventView::from).collect())
        } else {
            None
        };
        let fields = frob_ledger::schema::field_map(&view.ticket);
        let evidence = evidence_views(&ledger, id)?;
        let rendered = if ctx.markdown() {
            let md = brief_markdown(&ledger, id)?;
            tracing::debug!(ticket = %id, bytes = md.len(), "ticket show: markdown view");
            Some(md.lines().map(str::to_owned).collect::<Vec<_>>())
        } else {
            None
        };
        let forecast = if view.summary.category == frob_ledger::model::Category::Done {
            None
        } else {
            let root = crate::workspace::Located::discover(&ctx.cwd).into_repo()?.1;
            let cfg = FrobConfig::load(&root).map_err(|e| crate::workspace::config_refusal(&e))?;
            Some(crate::forecast_view::forecast_line_for(
                &ledger,
                &[id],
                cfg.pm.pm.min_history,
            )?)
        };
        let owners = crate::workspace::Located::discover(&ctx.cwd)
            .into_repo()
            .map(|(_, root)| {
                let rows = crate::owners::load(&root);
                crate::owners::matching(&rows, &view.ticket.front.title)
                    .into_iter()
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let data = ShowData {
            view,
            fields,
            events,
            evidence,
            changelog_exempt,
            forecast,
            owners,
        };
        let mut rows = rendered.unwrap_or_else(|| crate::text_view::show_rows(&data));
        rows.extend(crate::owners::section(&data.owners));
        // frob:ticket 01M5D5PZVVDVE6ZJ2Z9CERYYYA
        let view = super::view_freshness(ctx);
        rows.extend(super::freshness_footer(view.as_ref()));
        Ok(Payload::new(data)
            .with_pretty(rows)
            .with_freshness(super::envelope_freshness(view.as_ref())))
    }
}

// frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
/// The markdown brief of ticket `id`: the ledger brief plus an Evidence section.
fn brief_markdown(ledger: &frob_ledger::Ledger, id: TicketId) -> Result<String, CliError> {
    use std::fmt::Write as _;
    let mut markdown = ledger.brief(id).map_err(cli_err)?;
    let evidence = evidence_views(ledger, id)?;
    if !evidence.is_empty() {
        markdown.push_str("\n## Evidence\n\n");
        for e in &evidence {
            markdown.push_str(&EvidenceView::line(e));
            markdown.push('\n');
        }
        let count = ledger
            .show(id)
            .map_err(cli_err)?
            .ticket
            .front
            .acceptance
            .len();
        for (i, class) in criterion_classes(&evidence, count).iter().enumerate() {
            if let Some(class) = class {
                writeln!(markdown, "- criterion {} class: {class}", i + 1).ok();
            }
        }
    }
    Ok(markdown)
}

/// One listed ticket: its index row, plus when it returns if it is a snoozed triage ticket.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ListRow {
    /// The ticket's index row.
    #[serde(flatten)]
    pub summary: Summary,
    /// Set for a snoozed ticket listed with `--category triage --all`: when it returns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snoozed_until: Option<Stamp>,
    /// With `--full`: the ticket's v1 aliases.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aliases: Option<Vec<String>>,
    /// With `--full`: the ticket's events in fold order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<EventView>>,
    /// With `--newcomer`: the ticket's `## Start here` notes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_here: Option<String>,
    /// Set when the cached view is past `stale_error`, so another actor may already hold this ticket.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub may_be_taken: bool,
}

impl From<InboxEntry> for ListRow {
    fn from(e: InboxEntry) -> Self {
        Self {
            summary: e.summary,
            snoozed_until: e.snoozed_until,
            aliases: None,
            events: None,
            start_here: None,
            may_be_taken: false,
        }
    }
}

/// Output of `ticket list` and `ticket list --doable`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ListData {
    /// Number of tickets listed (after `--offset` and `--limit`).
    pub count: usize,
    /// Number of tickets that matched the filters, before `--offset` and `--limit` cut the page.
    pub total: usize,
    /// The inbox instant of a `--category triage` listing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<Stamp>,
    /// The tickets, oldest first.
    pub tickets: Vec<ListRow>,
    /// With `--tree`: the same tickets as a backlog hierarchy with roll-ups (`tickets` is then empty).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tree: Option<frob_ledger::backlog::Backlog>,
}

impl ListData {
    fn of(tickets: Vec<Summary>) -> Self {
        Self {
            count: tickets.len(),
            total: tickets.len(),
            at: None,
            tree: None,
            tickets: tickets
                .into_iter()
                .map(|summary| ListRow {
                    summary,
                    snoozed_until: None,
                    aliases: None,
                    events: None,
                    start_here: None,
                    may_be_taken: false,
                })
                .collect(),
        }
    }
}

/// List tickets from the index, filtered by category, type, parent, label or blocked; `--category triage` is the inbox; `--doable` lists what can start (todo, no open blocker, scope not leased), in dispatch order, with `--newcomer`, `--crate` and `--product` narrowing it.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket list",
    next = "ticket show <ticket>",
    topic = "tickets",
    example = "ticket list --category triage",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
#[allow(clippy::struct_excessive_bools)] // one bool per CLI switch
pub struct List {
    category: Option<Category>,
    ty: Option<TicketType>,
    parent: Option<String>,
    label: Option<String>,
    blocked: bool,
    at: Option<String>,
    all: bool,
    full: bool,
    tree: bool,
    depth: Option<usize>,
    search: Option<String>,
    limit: Option<usize>,
    offset: usize,
    /// Set by `--doable`: the startable listing, which takes only `--limit` and its own narrowing flags.
    doable: Option<Doable>,
}

/// The flags of `ticket list`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
#[allow(clippy::struct_excessive_bools)] // one bool per CLI flag
struct ListArgs {
    #[arg(long, value_name = "VALUE", value_parser = choices(Category::NAMES), help = "Only this category")]
    category: Option<String>,
    #[arg(long = "type", value_name = "VALUE", value_parser = choices(TicketType::NAMES), help = "Only this type")]
    ty: Option<String>,
    #[arg(long, value_name = "TEXT", help = "Only children of this ticket")]
    parent: Option<String>,
    #[arg(long, value_name = "TEXT", help = "Only tickets with this label")]
    label: Option<String>,
    #[arg(long, help = "Only tickets blocked by an open blocker")]
    blocked: bool,
    #[arg(
        long,
        value_name = "TEXT",
        help = "With --category triage: list the inbox as of this date or RFC 3339 time (default now)"
    )]
    at: Option<String>,
    #[arg(
        long,
        help = "With --category triage: include snoozed tickets, with the time each returns"
    )]
    all: bool,
    #[arg(
        long,
        help = "Also emit every listed ticket's aliases and events, read in one pass"
    )]
    full: bool,
    #[arg(
        long,
        help = "The backlog as a parent hierarchy with points roll-ups and percent done"
    )]
    tree: bool,
    #[arg(
        long,
        value_name = "TEXT",
        help = "With --tree: show this many levels (1 = top only); deeper tickets fold into a count"
    )]
    depth: Option<String>,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Only tickets whose title or body contains this text, ignoring case"
    )]
    search: Option<String>,
    #[arg(
        long,
        value_name = "TEXT",
        help = "List at most this many tickets; `total` in the output still counts every match"
    )]
    limit: Option<String>,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Skip this many matching tickets first (default 0)"
    )]
    offset: Option<String>,
    #[arg(
        long,
        help = "Only tickets that can start: todo, no open blocker, scope not leased, in dispatch order (takes --limit, --newcomer, --crate, --product)"
    )]
    doable: bool,
    #[arg(
        long,
        help = "With --doable: only good-first tickets, smallest first, with their start notes"
    )]
    newcomer: bool,
    #[arg(
        long = "crate",
        value_name = "TEXT",
        help = "With --doable: only tickets whose scope touches this crate"
    )]
    krate: Option<String>,
    #[arg(
        long,
        value_name = "TEXT",
        help = "With --doable: only tickets whose scope touches a crate of this product"
    )]
    product: Option<String>,
}

/// A `--limit` or `--offset` value: a non-negative whole number.
// frob:ticket 01M9Q0TW0G10PXAJMP474Y3RQA
fn page_number(flag: &str, text: &str) -> Result<usize, CliError> {
    text.parse::<usize>().map_err(|_| {
        CliError::Usage(format!(
            "--{flag} expects a non-negative number, got `{text}`"
        ))
    })
}

impl Command for List {
    type Data = ListData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<ListArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ListArgs>(m)?;
        let doable = Self::doable_of(&a)?;
        Ok(Self {
            doable,
            category: parsed("category", a.category)?,
            ty: parsed("type", a.ty)?,
            parent: a.parent,
            label: a.label,
            blocked: a.blocked,
            at: a.at,
            all: a.all,
            full: a.full,
            tree: a.tree,
            depth: a
                .depth
                .map(|d| match d.parse::<usize>() {
                    Ok(n) if n > 0 => Ok(n),
                    _ => Err(CliError::Usage(format!(
                        "--depth expects a positive number, got `{d}`"
                    ))),
                })
                .transpose()?,
            search: a.search,
            limit: a.limit.map(|l| page_number("limit", &l)).transpose()?,
            offset: a.offset.map_or(Ok(0), |o| page_number("offset", &o))?,
        })
    }

    // frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
    fn run(&self, ctx: &Context) -> CliOutcome<ListData> {
        match &self.doable {
            Some(d) => d.run(ctx),
            None => self.listing(ctx).map(with_list_next),
        }
    }
}

impl List {
    /// The `--doable` listing the flags ask for, `None` without `--doable`; the narrowing flags need it and the other filters do not mix with it.
    // frob:ticket 01MAEM142R1R0GDESHBPWFE16X
    fn doable_of(a: &ListArgs) -> Result<Option<Doable>, CliError> {
        if !a.doable {
            for (flag, set) in [
                ("--newcomer", a.newcomer),
                ("--crate", a.krate.is_some()),
                ("--product", a.product.is_some()),
            ] {
                if set {
                    return Err(CliError::Usage(format!(
                        "{flag} applies only with --doable (`frob ticket list --doable {flag}`)"
                    )));
                }
            }
            return Ok(None);
        }
        let others = [
            ("--category", a.category.is_some()),
            ("--type", a.ty.is_some()),
            ("--parent", a.parent.is_some()),
            ("--label", a.label.is_some()),
            ("--blocked", a.blocked),
            ("--at", a.at.is_some()),
            ("--all", a.all),
            ("--full", a.full),
            ("--tree", a.tree),
            ("--depth", a.depth.is_some()),
            ("--search", a.search.is_some()),
            ("--offset", a.offset.is_some()),
        ];
        if let Some((flag, _)) = others.iter().find(|(_, set)| *set) {
            return Err(CliError::Usage(format!(
                "{flag} does not combine with --doable: the startable list takes only --limit, --newcomer, --crate and --product"
            )));
        }
        let limit = a
            .limit
            .as_deref()
            .map(|l| {
                l.parse::<usize>()
                    .map_err(|_| CliError::Usage(format!("--limit expects a number, got `{l}`")))
            })
            .transpose()?;
        Ok(Some(Doable {
            limit,
            newcomer: a.newcomer,
            krate: a.krate.clone(),
            product: a.product.clone(),
        }))
    }
}

/// The `next_command` of a ticket list: the first ticket's `ticket show`, `ticket new` when nothing matched.
// frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
fn with_list_next(payload: Payload<ListData>) -> Payload<ListData> {
    let data = &payload.data;
    let first = data.tickets.first().map(|r| r.summary.handle.as_str());
    let next = crate::next_steps::after_list(first, data.total == 0);
    payload.with_next(next)
}

impl List {
    // frob:ticket 01M9Q0TW0G10PXAJMP474Y3RQA
    /// The listing `run` prints, before its next step is named.
    fn listing(&self, ctx: &Context) -> CliOutcome<ListData> {
        if self.tree && (self.limit.is_some() || self.offset > 0) {
            return Err(CliError::Usage(
                "--limit and --offset do not apply with --tree".to_owned(),
            ));
        }
        if self.category != Some(Category::Triage) && (self.at.is_some() || self.all) {
            return Err(CliError::Usage(
                "--at and --all apply only with --category triage".to_owned(),
            ));
        }
        if self.depth.is_some() && !self.tree {
            return Err(CliError::Usage(
                "--depth applies only with --tree".to_owned(),
            ));
        }
        if self.tree && (self.category == Some(Category::Triage) || self.full) {
            return Err(CliError::Usage(
                "--tree cannot combine with --full or --category triage".to_owned(),
            ));
        }
        let ledger = open(ctx)?;
        if self.category == Some(Category::Triage) {
            return self.run_inbox(&ledger, ctx);
        }
        let parent: Option<TicketId> = self
            .parent
            .as_deref()
            .map(|p| resolve(&ledger, p))
            .transpose()?;
        let filter = ListFilter {
            category: self.category,
            ty: self.ty,
            parent,
            label: self.label.clone(),
            blocked: self.blocked.then_some(true),
            text: self.search.clone(),
            ..ListFilter::default()
        };
        let tickets = ledger.list(&filter).map_err(cli_err)?;
        tracing::debug!(count = tickets.len(), "ticket list");
        if self.tree {
            return Ok(self.tree_payload(ctx, &ledger, &tickets));
        }
        let total = tickets.len();
        let mut data = ListData::of(self.page(tickets));
        data.total = total;
        if self.full {
            fill_full(&ledger, &mut data)?;
        }
        // frob:ticket 01M5D5PZVVDVE6ZJ2Z9CERYYYA
        let view = super::view_freshness(ctx);
        let mut rows = crate::text_view::list_rows(&data);
        rows.extend(super::freshness_footer(view.as_ref()));
        Ok(Payload::new(data)
            .with_pretty(rows)
            .with_freshness(super::envelope_freshness(view.as_ref())))
    }
}

// frob:ticket 01M4GKAYSGHAE5QAXN1BJBTQN2
/// Add aliases and events to every row of `data` with one ledger sync and one tree walk.
fn fill_full(ledger: &frob_ledger::Ledger, data: &mut ListData) -> Result<(), CliError> {
    let ids: std::collections::BTreeSet<TicketId> =
        data.tickets.iter().map(|r| r.summary.id).collect();
    let mut aliases = ledger.aliases_many(&ids).map_err(cli_err)?;
    let mut events = ledger.events_many(&ids).map_err(cli_err)?;
    for row in &mut data.tickets {
        row.aliases = aliases.remove(&row.summary.id);
        row.events = events
            .remove(&row.summary.id)
            .map(|all| all.iter().map(EventView::from).collect());
    }
    tracing::debug!(tickets = data.tickets.len(), "ticket list --full filled");
    Ok(())
}

impl List {
    /// The page `--offset` and `--limit` select out of `rows`.
    // frob:ticket 01M9Q0TW0G10PXAJMP474Y3RQA
    fn page<T>(&self, rows: Vec<T>) -> Vec<T> {
        let rest = rows.into_iter().skip(self.offset);
        match self.limit {
            Some(n) => rest.take(n).collect(),
            None => rest.collect(),
        }
    }

    /// The `--tree` view of `tickets`: doable markers from the live-lease check, text rendered as an indented hierarchy.
    // frob:ticket 01M48Q2A6GSSETPGKGJ6NJDNWV
    fn tree_payload(
        &self,
        ctx: &Context,
        ledger: &frob_ledger::Ledger,
        tickets: &[Summary],
    ) -> Payload<ListData> {
        let (leases, warning) = lease_check(ctx);
        let doable: std::collections::BTreeSet<TicketId> = match ledger.doable(&*leases) {
            Ok(rows) => rows.into_iter().map(|s| s.id).collect(),
            Err(e) => {
                tracing::warn!(error = %e, "ticket list --tree: doable markers unavailable");
                std::collections::BTreeSet::new()
            }
        };
        let tree = frob_ledger::backlog::build(tickets, &doable, self.depth);
        tracing::debug!(nodes = tree.len(), depth = ?self.depth, "ticket list --tree");
        let rows = tree.render();
        let payload = Payload::new(ListData {
            count: tickets.len(),
            total: tickets.len(),
            at: None,
            tickets: Vec::new(),
            tree: Some(tree),
        })
        .with_pretty(rows);
        match warning {
            Some(w) => payload.with_warning(w),
            None => payload,
        }
    }

    /// The triage inbox (snoozed tickets hidden until their date unless `--all`), as the old `ticket triage list` printed it.
    fn run_inbox(&self, ledger: &frob_ledger::Ledger, ctx: &Context) -> CliOutcome<ListData> {
        let at = self
            .at
            .as_deref()
            .map(|a| parse_when("at", a))
            .transpose()?
            .unwrap_or_else(|| ctx.clock.now());
        let parent: Option<TicketId> = self
            .parent
            .as_deref()
            .map(|p| resolve(ledger, p))
            .transpose()?;
        let filter = ListFilter {
            label: self.label.clone(),
            ty: self.ty,
            parent,
            blocked: self.blocked.then_some(true),
            text: self.search.clone(),
            ..ListFilter::default()
        };
        let entries = ledger.inbox(&filter, at, self.all).map_err(cli_err)?;
        tracing::debug!(count = entries.len(), %at, "ticket list: triage inbox");
        let total = entries.len();
        let entries = self.page(entries);
        let data = ListData {
            count: entries.len(),
            total,
            at: Some(at),
            tree: None,
            tickets: entries.into_iter().map(ListRow::from).collect(),
        };
        let rows = crate::text_view::list_rows(&data);
        Ok(Payload::new(data).with_pretty(rows))
    }
}

/// The `--doable` view of `ticket list`: todo, no open blocker, scope not leased; `--newcomer` keeps the good-first ones, smallest first, with start notes; `--crate` and `--product` keep tickets whose scope touches that crate or product.
// frob:ticket 01MAEM142R1R0GDESHBPWFE16X
#[derive(Debug, Clone)]
struct Doable {
    limit: Option<usize>,
    newcomer: bool,
    krate: Option<String>,
    product: Option<String>,
}

impl Doable {
    fn run(&self, ctx: &Context) -> CliOutcome<ListData> {
        let ledger = open(ctx)?;
        let (leases, warning) = lease_check(ctx);
        let freshness = freshness_notice(ctx);
        // frob:ticket 01M5D9NM6D3DSGD980M52CRMYV
        let view = super::view_freshness(ctx);
        if let Some(v) = &view {
            super::refuse_if_stale(v)?;
        }
        let tickets = ledger
            .doable_in(&*leases, self.krate.as_deref(), self.product.as_deref())
            .map_err(cli_err)?;
        // frob:ticket 01M5DBVT9HH0MRR30JVCJZYRTY
        let (tickets, claimed_note) = drop_remote_claimed(ctx, tickets);
        let mut data = if self.newcomer {
            newcomer_rows(&ledger, tickets)?
        } else if crate::profile::Profile::for_cwd(&ctx.cwd) == crate::profile::Profile::Newcomer {
            good_first_first(&ledger, tickets)?
        } else {
            ListData::of(tickets)
        };
        if let Some(n) = self.limit {
            data.tickets.truncate(n);
            data.count = data.tickets.len();
        }
        // frob:ticket 01M5D5PZVVDVE6ZJ2Z9CERYYYA
        mark_may_be_taken(&mut data, view.as_ref());
        let mut rows = crate::text_view::list_rows(&data);
        rows.extend(super::freshness_footer(view.as_ref()));
        let payload = Payload::new(data)
            .with_pretty(rows)
            .with_freshness(super::envelope_freshness(view.as_ref()));
        let payload = match warning {
            Some(w) => payload.with_warning(w),
            None => payload,
        };
        let payload = match claimed_note {
            Some(n) => payload.with_warning(n),
            None => payload,
        };
        // frob:ticket 01M6P6117CXPW6TTAAEAQ9F2RW
        let payload = frob_worktree::verbs::idle_others_lines(ctx)
            .into_iter()
            .fold(payload, Payload::with_warning);
        let payload = match freshness {
            Some(n) => payload.with_warning(n),
            None => payload,
        };
        Ok(with_doable_next(payload))
    }
}

/// The `next_command` of `ticket list --doable`: work on the first ticket, `ticket new` when none is doable.
// frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
fn with_doable_next(payload: Payload<ListData>) -> Payload<ListData> {
    let first = payload
        .data
        .tickets
        .first()
        .map(|r| r.summary.handle.as_str());
    let next = crate::next_steps::after_doable(first);
    payload.with_next(next)
}

/// Drop tickets whose `ticket/<handle>` is in the remote-tracking refs (an unrecorded claim) and describe what was hidden.
///
/// Offline by design: only refs already fetched by a sync are read
/// (`distributed-tickets.md` sections 3.3 and 5.2), so a claim that has not
/// been fetched yet is not seen until the next refresh.
// frob:ticket 01M5DBVT9HH0MRR30JVCJZYRTY
// frob:ticket 01M96DJK1MV847FY362DVNNMMG
// frob:tests crates/frob/tests/it/doable_remote_claims.rs::doable_skips_tickets_claimed_on_origin_without_a_ledger_event
pub(super) fn drop_remote_claimed(
    ctx: &Context,
    tickets: Vec<Summary>,
) -> (Vec<Summary>, Option<String>) {
    let Ok((repo, root)) = crate::workspace::Located::discover(&ctx.cwd).into_repo() else {
        return (tickets, None);
    };
    let Ok(cfg) = FrobConfig::load(&root) else {
        return (tickets, None);
    };
    let remote = cfg.sync.remote;
    // One listing of the remote's claim refs answers every candidate; a listing that fails falls back to one lookup each.
    let listed = repo.refs_under(&format!("refs/remotes/{remote}/ticket/"));
    if let Err(e) = &listed {
        tracing::debug!(error = %e, "claim refs not listable; looking each up");
    }
    let (kept, hidden): (Vec<Summary>, Vec<Summary>) = tickets.into_iter().partition(|s| {
        let name = s.handle.trim_start_matches('~');
        if let Ok(set) = &listed {
            return !set.contains(name);
        }
        let branch = format!("ticket/{name}");
        frob_worktree::claim::cached_remote_claim(&repo, &remote, &branch).is_none()
    });
    if hidden.is_empty() {
        return (kept, None);
    }
    let handles: Vec<&str> = hidden.iter().map(|s| s.handle.as_str()).collect();
    tracing::info!(hidden = hidden.len(), %remote, "doable: hid tickets claimed on the remote");
    let note = format!(
        "{} ticket(s) hidden: claimed on {remote} without a ledger event yet ({})",
        hidden.len(),
        handles.join(", ")
    );
    (kept, Some(note))
}

/// Flag every row `may_be_taken` when the view is past `stale_error` (only reachable when the refusal is tolerated, e.g. `CI`).
// frob:ticket 01M5D5PZVVDVE6ZJ2Z9CERYYYA
pub(super) fn mark_may_be_taken(data: &mut ListData, view: Option<&crate::freshness::Freshness>) {
    if view.is_some_and(|v| v.stale_error().is_some()) {
        tracing::debug!(rows = data.tickets.len(), "doable: rows may be taken");
        for row in &mut data.tickets {
            row.may_be_taken = true;
        }
    }
}

/// Probe the remote within the foreground budget and describe a stale ticket view, if it is one (`distributed-tickets.md` section 5.3, `doable`).
// frob:ticket 01M5CW04GHM970H5KR4EV5KK0X
fn freshness_notice(ctx: &Context) -> Option<String> {
    let (repo, root) = crate::workspace::Located::discover(&ctx.cwd)
        .into_repo()
        .ok()?;
    let cfg = FrobConfig::load(&root).ok()?;
    crate::sync_hook::foreground(&repo, &cfg, ctx)
}

/// Every ticket in `tickets`: the good-first ones first (as `--newcomer` orders them, with start notes), then the rest in priority order.
// frob:ticket 01M3ZX87VKDKC0N65NH77EBEJP
fn good_first_first(
    ledger: &frob_ledger::Ledger,
    tickets: Vec<Summary>,
) -> Result<ListData, CliError> {
    let good = newcomer_rows(ledger, tickets.clone())?;
    let first: std::collections::BTreeSet<_> = good.tickets.iter().map(|r| r.summary.id).collect();
    let rest: Vec<Summary> = tickets
        .into_iter()
        .filter(|s| !first.contains(&s.id))
        .collect();
    tracing::debug!(
        good_first = first.len(),
        rest = rest.len(),
        "doable: newcomer order"
    );
    let mut rows = good.tickets;
    rows.extend(ListData::of(rest).tickets);
    Ok(ListData {
        count: rows.len(),
        total: rows.len(),
        at: None,
        tree: None,
        tickets: rows,
    })
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// The listed rows of the `tickets` whose view carries the good-first label, each with its start notes.
fn good_first_rows(
    tickets: Vec<Summary>,
    views: &std::collections::BTreeMap<TicketId, TicketView>,
) -> Vec<ListRow> {
    use frob_ledger::r#gen::good_first;
    let mut rows = Vec::new();
    for summary in tickets {
        let Some(view) = views.get(&summary.id) else {
            continue;
        };
        if good_first::is_good_first(&view.ticket.front.labels) {
            let start_here = good_first::start_here(&view.ticket.body);
            rows.push(ListRow {
                summary,
                snoozed_until: None,
                aliases: None,
                events: None,
                start_here,
                may_be_taken: false,
            });
        }
    }
    rows
}

/// The good-first subset of `tickets`, ordered like `indexes/good-first.md`, with start notes.
// frob:ticket 01M3ZX87QPD21PCSSSAJHVK7HJ
// frob:ticket 01M96DJQWHRXEEGSSPXFARBC9W
// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
fn newcomer_rows(
    ledger: &frob_ledger::Ledger,
    tickets: Vec<Summary>,
) -> Result<ListData, CliError> {
    use frob_ledger::r#gen::good_first;
    let ids: Vec<_> = tickets.iter().map(|s| s.id).collect();
    let views = ledger.show_many(&ids).map_err(cli_err)?;
    let mut rows = good_first_rows(tickets, &views);
    rows.sort_by_key(|r| good_first::order_key(r.summary.points, r.summary.id));
    Ok(ListData {
        count: rows.len(),
        total: rows.len(),
        at: None,
        tree: None,
        tickets: rows,
    })
}

/// The live-lease check for `ticket list --doable`, or `NoLeases` plus a warning when it cannot be built.
///
/// The store is opened with the materialized `[lease]` config, like every other verb.
fn lease_check(ctx: &Context) -> (Box<dyn LeaseCheck>, Option<String>) {
    match build_lease_guard(&ctx.cwd, ctx.clock.clone()) {
        Ok(g) => (Box::new(g), None),
        Err(msg) => {
            tracing::warn!(error = %msg, "lease check unavailable; showing every ticket");
            (
                Box::new(NoLeases),
                Some(format!(
                    "lease check skipped, scope overlaps not hidden: {msg}"
                )),
            )
        }
    }
}

/// Snapshot live leases with the materialized `[lease]` config.
pub(super) fn build_lease_guard(
    cwd: &std::path::Path,
    clock: std::sync::Arc<dyn gob_time::Clock>,
) -> Result<frob_lease::LeaseGuard, String> {
    let repo = gob_git::Repo::discover_shared(cwd).map_err(|e| e.to_string())?;
    let root = repo
        .work_dir()
        .map(std::path::Path::to_path_buf)
        .ok_or_else(|| format!("{} is not inside a git work tree", Shown::of(cwd)))?;
    let cfg = FrobConfig::load(&root).map_err(|e| e.to_string())?.lease;
    let store = frob_lease::LeaseStore::open(&repo, cfg, clock).map_err(|e| e.to_string())?;
    frob_lease::LeaseGuard::new(store).map_err(|e| e.to_string())
}

/// Output of `ticket brief`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BriefData {
    /// Full ULID.
    pub id: TicketId,
    /// Handle with `~`.
    pub handle: String,
    /// The brief as markdown.
    pub markdown: String,
}

/// Deprecated alias of `ticket show --format md`, removed in the next minor release.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket brief",
    read_only,
    product = "frob",
    deprecated = "ticket show --format md",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct Brief {
    ticket: String,
}

impl Command for Brief {
    type Data = BriefData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<TicketArg>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<TicketArg>(m)?;
        Ok(Self { ticket: a.ticket })
    }

    fn run(&self, ctx: &Context) -> CliOutcome<BriefData> {
        let ledger = open(ctx)?;
        let id = resolve(&ledger, &self.ticket)?;
        let view = ledger.show(id).map_err(cli_err)?;
        let markdown = brief_markdown(&ledger, id)?;
        Ok(Payload::new(BriefData {
            id,
            handle: view.summary.handle,
            markdown,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::EvidenceView;

    // frob:ticket 01M62AM9SH454DCNWR0ATTCAPV
    // frob:tests crates/frob/src/ticket/read.rs::line
    #[test]
    fn a_tool_record_renders_its_criterion_provider_and_verdict() {
        let view = EvidenceView {
            event: "e".to_owned(),
            provider: "nextest".to_owned(),
            reference: "a_test".to_owned(),
            accepts: vec![1],
            passed: Some(true),
            class: frob_evidence::record::EvidenceClass::Measured,
            label: None,
            attestation: None,
        };
        assert_eq!(
            EvidenceView::line(&view),
            "- criterion 1: [measured] nextest a_test passed"
        );
    }
}
