//! `frob ticket plan --from-design [--apply]`: propose (or create) a ticket for every unplanned design entity.
//!
//! The planning join (pm-and-releases.md 10.3): each grimble `goal` becomes an epic, each `scenario` a
//! story and each `impl` a task, every one carrying `implements design:<anchor>`. Re-running proposes
//! nothing for an anchor that a live ticket already implements, so `--apply` twice is idempotent.
//! The anchor is also the ticket's idempotency key, scope is seeded from the entity's files (a story
//! takes the union of its children's), acceptance is seeded per type, and `requires` becomes
//! `blocked-by`. `--findings` lists the anchors that cannot be mapped to a ticket.

// frob:ticket 01M4FDBDC401KMNN4C12QTA3PK
// frob:ticket 01M6PJTS38G6EGSH32FPD01BKM
// frob:ticket 01M69J39HA547HNNCMCAMNDCCT

use std::collections::{BTreeMap, BTreeSet};

use frob_ledger::TicketId;
use frob_ledger::design::{DesignGraph, Entity, Overlay, RowVerdict, link_of, overlay};
use frob_ledger::model::TicketType;
use frob_ledger::ops::NewTicket;
use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload};

use crate::pretty::PrettyExt;
use schemars::JsonSchema;
use serde::Serialize;

use crate::ticket::{cli_err, open};
use crate::workspace::Located;

/// One proposed or created ticket.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PlanRow {
    /// The design anchor the ticket implements.
    pub anchor: String,
    /// The ticket type it gets (`epic`, `story` or `task`).
    #[serde(rename = "type")]
    pub ty: String,
    /// The proposed title.
    pub title: String,
    /// The handle of the created ticket; absent on a dry run.
    pub handle: Option<String>,
    /// The scope globs seeded from the design files.
    pub scope: Vec<String>,
    /// The anchors whose tickets block this one (from `requires`).
    pub blocked_by: Vec<String>,
}

/// The overlay verdict of one `manual` `verified_by` row (grmb-spec 12.8, D202).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ManualRowVerdict {
    /// The design clause anchor `KIND/NAME/verified_by[i]`.
    pub row: String,
    /// `pass` when a passed attestation carrying the row sits on a live ticket implementing the entity or a design ancestor, else `not-run`.
    pub verdict: String,
}

/// Output of `frob ticket plan --from-design`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PlanData {
    /// True when the tickets were created.
    pub applied: bool,
    /// The tickets proposed (dry run) or created (`--apply`); empty when everything is planned.
    pub proposed: Vec<PlanRow>,
    /// With `--findings`: anchors that cannot be mapped to a ticket (unmappable kind or unknown target); else empty.
    pub unmapped: Vec<String>,
    /// The verdict of every `manual` `verified_by` row of the design (the overlay's reading of passed attestations).
    pub manual_rows: Vec<ManualRowVerdict>,
}

/// The flags of `plan`.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct PlanArgs {
    #[arg(
        long,
        required = true,
        help = "Plan from the grimble design: one ticket per unplanned goal, scenario and impl"
    )]
    from_design: bool,
    #[arg(long, help = "Create the tickets (default: only propose them)")]
    apply: bool,
    #[arg(
        long,
        help = "List the design anchors that cannot be mapped to a ticket"
    )]
    findings: bool,
}

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Propose or create tickets for design items no live ticket implements; goal to epic, scenario to story, impl to task.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "ticket plan",
    next = "ticket list --doable",
    topic = "tickets",
    example = "ticket plan --from-design",
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct Plan {
    apply: bool,
    findings: bool,
}

/// The ticket type a design kind is planned as, with its depth (goal 0, scenario 1, impl 2).
fn plan_type(kind: &str) -> Option<(usize, TicketType)> {
    match kind {
        "goal" => Some((0, TicketType::Epic)),
        "scenario" => Some((1, TicketType::Story)),
        "impl" => Some((2, TicketType::Task)),
        _ => None,
    }
}

/// The unplanned entities of `graph` in parent-first order, each paired with its type.
///
/// Planned means a live ticket implements the anchor, whatever the entity's design status: `covered`
/// only says the evidence selectors resolve, never that any test ran (planning-semantics 12.8).
// frob:ticket 01M9PV5XBWX60SMSS0M2781YRZ
fn unplanned<'g>(
    graph: &'g DesignGraph,
    state: &BTreeMap<String, frob_ledger::design::AnchorOverlay>,
) -> Vec<(usize, TicketType, &'g Entity)> {
    let mut rows: Vec<_> = graph
        .entities()
        .filter(|e| {
            state
                .get(&e.anchor)
                .is_some_and(|o| o.state == Overlay::Unplanned)
        })
        .filter_map(|e| plan_type(&e.kind).map(|(d, t)| (d, t, e)))
        .collect();
    rows.sort_by(|a, b| (a.0, &a.2.anchor).cmp(&(b.0, &b.2.anchor)));
    rows
}

/// The scope seeded for `entity`: its own files, or for a story the union of its children's.
fn seed_scope(graph: &DesignGraph, entity: &Entity) -> Vec<String> {
    let mut files: BTreeSet<String> = entity.files.iter().cloned().collect();
    if entity.kind == "scenario" {
        for child in graph.entities() {
            if child.anchor != entity.anchor
                && graph
                    .self_and_ancestors(&child.anchor)
                    .contains(&entity.anchor)
            {
                files.extend(child.files.iter().cloned());
            }
        }
    }
    files.into_iter().collect()
}

/// The ticket a new ticket for `anchor` (at `depth`) is parented to: the ticket of its nearest planned design ancestor, so an impl goes under its scenario's story and not the goal epic above it.
// frob:ticket 01M9PV5Y8FWR8WG61S3AQX4W3M
fn nearest_parent(
    graph: &DesignGraph,
    anchor: &str,
    depth: usize,
    tickets: &BTreeMap<String, TicketId>,
) -> Option<TicketId> {
    graph
        .self_and_ancestors(anchor)
        .into_iter()
        .filter(|a| a != anchor)
        .filter_map(|a| {
            let (d, _) = graph.entity(&a).and_then(|e| plan_type(&e.kind))?;
            (d < depth).then_some((d, *tickets.get(&a)?))
        })
        .max_by_key(|(d, _)| *d)
        .map(|(_, t)| t)
}

/// The acceptance criteria seeded for a ticket of `ty` implementing `entity`; a story gets one line per scenario arm.
// frob:ticket 01M9PV5Y8FWR8WG61S3AQX4W3M
fn seed_acceptance(ty: TicketType, entity: &Entity) -> Vec<String> {
    match ty {
        TicketType::Story if entity.arms.is_empty() => vec![format!(
            "Given the scenario {} is set up, when it runs, then it reaches its terminal",
            entity.name
        )],
        TicketType::Story => entity
            .arms
            .iter()
            .map(|arm| {
                format!(
                    "Given the scenario {} is set up, when it takes the {arm} arm, then it reaches that arm's terminal",
                    entity.name
                )
            })
            .collect(),
        TicketType::Task => vec![
            "Given the realization selectors and verified_by tests, when checked, then the selectors resolve and the tests pass"
                .to_owned(),
        ],
        _ => Vec::new(),
    }
}

/// Anchors that cannot be mapped: obligations on unmappable entities and `requires` targets outside the graph.
fn unmapped_anchors(graph: &DesignGraph) -> Vec<String> {
    let mut out = BTreeSet::new();
    for o in graph.obligations() {
        let mappable = graph
            .entity(&o.anchor)
            .is_some_and(|e| plan_type(&e.kind).is_some());
        if !mappable {
            out.insert(o.anchor.clone());
        }
    }
    for e in graph.entities() {
        for r in graph.requires_of(&e.anchor) {
            if graph
                .entity(&r)
                .is_none_or(|t| plan_type(&t.kind).is_none())
            {
                out.insert(r);
            }
        }
    }
    out.into_iter().collect()
}

/// Order `rows` so every row follows the rows it `requires` (cycles keep their original order).
fn order_by_requires<'g>(
    graph: &DesignGraph,
    rows: Vec<(usize, TicketType, &'g Entity)>,
) -> Vec<(usize, TicketType, &'g Entity)> {
    let mut pending = rows;
    let mut out = Vec::with_capacity(pending.len());
    while !pending.is_empty() {
        let waiting: BTreeSet<String> = pending.iter().map(|r| r.2.anchor.clone()).collect();
        let pos = pending
            .iter()
            .position(|r| {
                graph
                    .requires_of(&r.2.anchor)
                    .iter()
                    .all(|q| !waiting.contains(q) || *q == r.2.anchor)
            })
            .unwrap_or(0);
        out.push(pending.remove(pos));
    }
    out
}

/// The overlay verdict of every `manual` `verified_by` row of `graph`, read from the passed attestations in `ledger`.
fn manual_rows(
    ledger: &frob_ledger::Ledger,
    graph: &DesignGraph,
) -> Result<Vec<ManualRowVerdict>, CliError> {
    Ok(ledger
        .manual_row_verdicts(graph)
        .map_err(cli_err)?
        .into_iter()
        .map(|(row, verdict)| ManualRowVerdict {
            row,
            verdict: match verdict {
                RowVerdict::Pass => "pass",
                RowVerdict::NotRun => "not-run",
            }
            .to_owned(),
        })
        .collect())
}

impl Command for Plan {
    type Data = PlanData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<PlanArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<PlanArgs>(m)?;
        Ok(Self {
            apply: a.apply,
            findings: a.findings,
        })
    }

    // frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
    fn run(&self, ctx: &Context) -> Outcome<PlanData> {
        let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
        let graph = DesignGraph::load(&root)
            .map_err(|e| CliError::Usage(format!("cannot plan from design: {e}")))?;
        let ledger = open(ctx)?;
        let links = ledger.design_links().map_err(cli_err)?;
        let state = overlay(&graph, &links);
        // anchor -> ticket of every live implementer, so a child can name its parent
        let mut tickets: BTreeMap<String, TicketId> = state
            .values()
            .filter_map(|o| o.tickets.first().map(|t| (o.anchor.clone(), *t)))
            .collect();
        let mut rows = Vec::new();
        for (depth, ty, entity) in order_by_requires(&graph, unplanned(&graph, &state)) {
            let parent = nearest_parent(&graph, &entity.anchor, depth, &tickets);
            let scope = seed_scope(&graph, entity);
            let blocked_anchors = graph.requires_of(&entity.anchor);
            let mut row = PlanRow {
                anchor: entity.anchor.clone(),
                ty: ty.as_str().to_owned(),
                title: entity.name.clone(),
                handle: None,
                scope: scope.clone(),
                blocked_by: blocked_anchors.clone(),
            };
            if self.apply {
                let mut req = NewTicket::new(entity.name.clone(), ty);
                req.implements = vec![link_of(&entity.anchor)];
                req.parent = parent;
                req.idempotency_key = Some(entity.anchor.clone());
                req.scope = scope;
                req.acceptance = seed_acceptance(ty, entity);
                req.blocked_by = blocked_anchors
                    .iter()
                    .filter_map(|a| tickets.get(a).copied())
                    .collect();
                if ty == TicketType::Story {
                    req.persona = Some("user".to_owned());
                    req.capability = Some(entity.name.clone());
                    req.outcome_text = Some("the scenario holds".to_owned());
                }
                let applied = ledger.new_ticket(req).map_err(cli_err)?;
                tickets.insert(entity.anchor.clone(), applied.ticket.front.id);
                row.handle = Some(applied.handle.clone());
                tracing::info!(anchor = %entity.anchor, handle = %applied.handle, "planned from design");
            } else {
                tracing::debug!(anchor = %entity.anchor, "would plan from design");
            }
            rows.push(row);
        }
        let manual_rows = manual_rows(&ledger, &graph)?;
        let unmapped = if self.findings {
            unmapped_anchors(&graph)
        } else {
            Vec::new()
        };
        for a in &unmapped {
            tracing::warn!(anchor = %a, "design anchor cannot be mapped to a ticket");
        }
        let mut text = if rows.is_empty() {
            vec!["every design item is planned".to_owned()]
        } else {
            rows.iter()
                .map(|r| {
                    let mut line = format!(
                        "{} {} {} {}",
                        if self.apply { "created" } else { "propose" },
                        r.ty,
                        r.anchor,
                        r.title
                    );
                    if let Some(h) = &r.handle {
                        line.push(' ');
                        line.push_str(h);
                    }
                    line
                })
                .collect::<Vec<_>>()
        };
        text.extend(unmapped.iter().map(|a| format!("unmapped {a}")));
        text.extend(
            manual_rows
                .iter()
                .map(|m| format!("manual {} {}", m.row, m.verdict)),
        );
        Ok(Payload::new(PlanData {
            applied: self.apply,
            proposed: rows,
            unmapped,
            manual_rows,
        })
        .with_pretty(text))
    }
}

/// Verbs of this module, registered on the root in one place.
pub(crate) fn register(cli: gob_cli::Cli) -> gob_cli::Cli {
    cli.register::<Plan>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use frob_ledger::design::AnchorOverlay;

    const GRAPH: &str = r#"{"schema":"grimble.graph/1","entities":[{"anchor":"goal/a","kind":"goal","status":"covered","status_hi":"covered","name":"A"},{"anchor":"impl/a.b","kind":"impl","status":"covered","status_hi":"covered","name":"B"}],"obligations":[],"edges":[{"from":"impl/a.b","to":"goal/a","kind":"serves"}]}"#;

    const SCENARIO_GRAPH: &str = r#"{"schema":"grimble.graph/1","entities":[{"anchor":"goal/a","kind":"goal","name":"A"},{"anchor":"scenario/a.s","kind":"scenario","name":"s","plan":{"arms":["duplicate","ok"]}},{"anchor":"impl/a.s.i","kind":"impl","name":"i","files":["src/x.py"]}],"obligations":[],"edges":[{"from":"impl/a.s.i","to":"scenario/a.s","kind":"impl_for"},{"from":"scenario/a.s","to":"goal/a","kind":"realizes"}]}"#;

    // frob:ticket 01M9PV5Y8FWR8WG61S3AQX4W3M
    // frob:tests crates/frob/src/plan_cmd.rs::nearest_parent
    #[test]
    fn an_impl_is_parented_to_its_scenario_story_not_the_goal_epic() {
        let graph = DesignGraph::from_json(SCENARIO_GRAPH).expect("graph");
        let epic = TicketId::mint();
        let story = TicketId::mint();
        let tickets: BTreeMap<String, TicketId> = [
            ("goal/a".to_owned(), epic),
            ("scenario/a.s".to_owned(), story),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            nearest_parent(&graph, "impl/a.s.i", 2, &tickets),
            Some(story)
        );
        // Negative twin: with no story ticket the epic is the parent.
        let only_epic: BTreeMap<String, TicketId> =
            [("goal/a".to_owned(), epic)].into_iter().collect();
        assert_eq!(
            nearest_parent(&graph, "impl/a.s.i", 2, &only_epic),
            Some(epic)
        );
    }

    // frob:ticket 01M9PV5Y8FWR8WG61S3AQX4W3M
    // frob:tests crates/frob/src/plan_cmd.rs::seed_acceptance
    #[test]
    fn a_story_gets_one_acceptance_line_per_arm_and_scope_from_its_impl() {
        let graph = DesignGraph::from_json(SCENARIO_GRAPH).expect("graph");
        let story = graph.entity("scenario/a.s").expect("scenario");
        let lines = seed_acceptance(TicketType::Story, story);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("duplicate") && lines[1].contains("ok"));
        assert_eq!(seed_scope(&graph, story), ["src/x.py"]);
    }

    fn state(of: Overlay) -> BTreeMap<String, AnchorOverlay> {
        ["goal/a", "impl/a.b"]
            .into_iter()
            .map(|a| {
                (
                    a.to_owned(),
                    AnchorOverlay {
                        anchor: a.to_owned(),
                        state: of,
                        tickets: Vec::new(),
                        verdict: None,
                    },
                )
            })
            .collect()
    }

    // frob:ticket 01M9PV5XBWX60SMSS0M2781YRZ
    // frob:tests crates/frob/src/plan_cmd.rs::unplanned
    #[test]
    fn covered_entities_with_no_ticket_are_still_proposed() {
        let graph = DesignGraph::from_json(GRAPH).expect("graph");
        let rows = unplanned(&graph, &state(Overlay::Unplanned));
        let anchors: Vec<&str> = rows.iter().map(|r| r.2.anchor.as_str()).collect();
        assert_eq!(anchors, ["goal/a", "impl/a.b"]);
    }

    // frob:ticket 01M9PV5XBWX60SMSS0M2781YRZ
    // frob:tests crates/frob/src/plan_cmd.rs::unplanned
    #[test]
    fn covered_entities_a_live_ticket_implements_are_not_proposed() {
        // Negative twin: the overlay, not the design status, decides what is planned.
        let graph = DesignGraph::from_json(GRAPH).expect("graph");
        assert!(unplanned(&graph, &state(Overlay::Planned)).is_empty());
    }
}
