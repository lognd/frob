//! `frob ticket update` over several tickets: validate all, then ONE write commit and ONE reindex commit.

use frob_ledger::Applied;
use gob_cli::{CliError, Context, Outcome as CliOutcome, Refusal, RefusalClass};

use super::write::{Update, UpdateData, claim_cover, local_index_writer};
use super::{ChangeData, cli_err, resolve};

/// How many claim-move warnings a batch prints before it summarises the rest.
const MOVE_WARNINGS_SHOWN: usize = 5;

/// One batch line: the ticket as typed and the `key=value` sets that line adds.
type Line = (String, Vec<(String, String)>);

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
/// Parse `--from` text: `TICKET` or `TICKET key=value` per line, `#` comments and blank lines skipped; a repeated ticket accumulates its sets.
fn parse_lines(text: &str, lines: &mut Vec<Line>) -> Result<(), CliError> {
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (ticket, rest) = match line.split_once(char::is_whitespace) {
            Some((t, r)) => (t, r.trim()),
            None => (line, ""),
        };
        let mut sets = Vec::new();
        if !rest.is_empty() {
            let (k, v) = rest.split_once('=').ok_or_else(|| {
                CliError::Usage(format!(
                    "--from line {}: expected `TICKET` or `TICKET key=value`, got `{line}`",
                    n + 1
                ))
            })?;
            sets.push((k.trim().to_owned(), v.trim().to_owned()));
        }
        match lines.iter_mut().find(|(t, _)| t == ticket) {
            Some((_, have)) => have.extend(sets),
            None => lines.push((ticket.to_owned(), sets)),
        }
    }
    Ok(())
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
/// Read the batch text from stdin; the path is ignored.
fn read_stdin(_path: &str) -> std::io::Result<String> {
    std::io::read_to_string(std::io::stdin())
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
/// Read the batch text from the file at `path`.
fn read_file(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
/// The batch lines from the positional tickets and `--from FILE` (`-` reads stdin).
fn read_lines(cmd: &Update) -> Result<Vec<Line>, CliError> {
    let mut lines: Vec<Line> = Vec::new();
    for t in &cmd.tickets {
        if !lines.iter().any(|(l, _)| l == t) {
            lines.push((t.clone(), Vec::new()));
        }
    }
    if let Some(path) = &cmd.from {
        let read = if path == "-" { read_stdin } else { read_file };
        let text =
            read(path).map_err(|e| CliError::Usage(format!("cannot read --from `{path}`: {e}")))?;
        parse_lines(&text, &mut lines)?;
    }
    if lines.is_empty() {
        return Err(CliError::Usage(
            "--from named no tickets; each line is `TICKET` or `TICKET key=value`".to_owned(),
        ));
    }
    Ok(lines)
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
/// Refuse flags a batch cannot honour: per-ticket lease and criteria work stays one ticket at a time.
fn refuse_unbatchable(cmd: &Update) -> Result<(), CliError> {
    let flags = [
        ("--add-scope", !cmd.add_scope.is_empty()),
        ("--add-new-scope", !cmd.add_new_scope.is_empty()),
        ("--remove-scope", !cmd.remove_scope.is_empty()),
        ("--add-acceptance", !cmd.add_acceptance.is_empty()),
        ("--remove-acceptance", !cmd.remove_acceptance.is_empty()),
        ("--clear-acceptance", cmd.clear_acceptance),
    ];
    let used: Vec<&str> = flags
        .iter()
        .filter(|(_, on)| *on)
        .map(|(f, _)| *f)
        .collect();
    if used.is_empty() {
        return Ok(());
    }
    Err(Refusal::new(
        "E-UPDATE-BATCH-FLAG",
        RefusalClass::UsageError,
        format!(
            "{} edit a ticket's scope (its lease) or acceptance criteria one ticket at a time, so a batch update refuses them; use `frob ticket update TICKET` with one ticket for those, and a batch for `--parent`, `--priority`, `--class`, `--points`, `--add-label`, `--remove-label` and `--set`",
            used.join(", ")
        ),
    )
    .into())
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
/// One reindex commit after the batch, when any ticket changed parent or title; the note for the envelope.
fn reindex_once(
    ctx: &Context,
    ledger: &frob_ledger::Ledger,
    moved: bool,
    applied: &[Applied],
) -> Result<Option<String>, CliError> {
    if !moved || ledger.layout() != frob_ledger::Layout::Branch || !local_index_writer(ctx)? {
        return Ok(None);
    }
    let after = applied.iter().rev().find_map(|a| a.events.last().copied());
    Ok(Some(match ledger.reindex_commit(after) {
        Ok(Some(c)) => format!("one reindex commit {c} follows the batch commit"),
        Ok(None) => "ticket files already at their computed paths".to_owned(),
        Err(e) => format!("reindex commit failed ({e}); run `frob ticket reindex`"),
    }))
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
/// Run `cmd` over every named ticket: all lines are checked together, then one commit writes them all.
pub(super) fn run(
    ctx: &Context,
    ledger: &frob_ledger::Ledger,
    cmd: &Update,
) -> CliOutcome<UpdateData> {
    refuse_unbatchable(cmd)?;
    let lines = read_lines(cmd)?;
    let mut problems = Vec::new();
    let mut items = Vec::new();
    for (name, extra) in &lines {
        let id = match resolve(ledger, name) {
            Ok(id) => id,
            Err(e) => {
                problems.push(format!("{name}: {e}"));
                continue;
            }
        };
        match cmd.patch_with(ledger, extra) {
            Ok(patch) => items.push((id, patch)),
            Err(e) => problems.push(format!("{name}: {e}")),
        }
    }
    let applied = ledger.update_batch(&items, &problems).map_err(cli_err)?;
    let changed = applied.iter().filter(|a| !a.already).count();
    tracing::info!(tickets = applied.len(), changed, "ticket update batch");
    let moved = items
        .iter()
        .zip(&applied)
        .any(|((_, p), a)| !a.already && p.sets.iter().any(|(n, _)| n == "parent" || n == "title"));
    let note = reindex_once(ctx, ledger, moved, &applied)?;
    let cover = claim_cover(ctx, ledger);
    let warnings: Vec<String> = items
        .iter()
        .zip(&applied)
        .filter(|(_, a)| !a.already)
        .filter_map(|((id, p), _)| {
            let target = p.sets.iter().find(|(n, _)| n == "parent")?;
            let new = super::write::move_target(target.1.as_ref())?;
            cover.move_warning(*id, new)
        })
        .collect();
    let hidden = warnings.len().saturating_sub(MOVE_WARNINGS_SHOWN);
    let tickets: Vec<ChangeData> = applied.iter().map(ChangeData::from).collect();
    let data = UpdateData {
        change: tickets[0].clone(),
        lost_evidence: Vec::new(),
        tickets,
    };
    let out = gob_cli::Payload::new(data).with_already(changed == 0);
    let out = std::iter::once(format!(
        "{} tickets updated in ONE commit ({changed} changed)",
        applied.len()
    ))
    .chain(warnings.into_iter().take(MOVE_WARNINGS_SHOWN))
    .chain((hidden > 0).then(|| format!("{hidden} more claim-move warnings not shown")))
    .chain(note)
    .fold(out, gob_cli::Payload::with_warning);
    Ok(out)
}
