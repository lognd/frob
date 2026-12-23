//! `README.md` of the ticket branch: the front door, a dashboard (`docs/design/shared/documentation.md section 11.3.1 and 3.3`).
//!
//! Top to bottom: contents, a status-at-a-glance summary with velocity, one table of epics, one
//! collapsed block of open tickets per epic, the open `_unfiled` tickets, a whole-ledger completed
//! summary and the browse links. Closed tickets are counts only. The full open `_unfiled` list is
//! `indexes/unfiled.md`. A pure function of the tree: no wall clock (velocity is measured back
//! from the "as of" event), stable order.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::layout::UNFILED_DIR;
use crate::model::Category;
use crate::reindex::GenInput;

use super::dashboard::{self, Tally, VELOCITY_WEEKS, count_of};
use super::epic::{self, by_dir, dir_of, status_sections_up, top_of};
use super::indexes::{Row, cell, header, load, ranked};

/// Branch-relative path of the front door.
pub const PATH: &str = "README.md";

/// Branch-relative path of the full list of open `_unfiled` tickets.
pub const UNFILED_PATH: &str = "indexes/unfiled.md";

/// Most open tickets one collapsed block lists before it points at the full page.
const BLOCK_CAP: usize = 100;

/// One epic as the dashboard sees it.
struct EpicView<'a> {
    dir: &'a str,
    title: &'a str,
    handle: &'a str,
    /// Every ticket of the directory except the epic ticket itself.
    members: Vec<&'a Row>,
    tally: Tally,
    recent_points: u64,
}

/// Escape `text` for a table cell or a `<summary>` line.
fn esc(text: &str) -> String {
    cell(text)
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Link text and target for a path written on the front door.
fn href(path: &str) -> String {
    path.replace(' ', "%20")
}

// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
fn epic_views<'a>(rows: &'a [Row], now: Option<i64>) -> Vec<EpicView<'a>> {
    let mut views: Vec<EpicView<'a>> = by_dir(rows)
        .into_iter()
        .map(|(dir, all)| {
            let top = top_of(dir, &all);
            let members: Vec<&Row> = all
                .into_iter()
                .filter(|r| top.is_none_or(|t| t.id != r.id))
                .collect();
            EpicView {
                dir,
                title: top.map_or(dir, |t| t.front.title.as_str()),
                handle: top.map_or("-", |t| t.handle.as_str()),
                tally: dashboard::tally(&members),
                recent_points: dashboard::recent_closed(&members, now).0,
                members,
            }
        })
        .collect();
    views.sort_by(|a, b| {
        b.tally
            .open_points
            .cmp(&a.tally.open_points)
            .then(b.tally.open.cmp(&a.tally.open))
            .then(a.dir.cmp(b.dir))
    });
    views
}

/// A sentence naming done tickets with no close event, which velocity leaves out.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
fn unknown_note(t: &Tally) -> String {
    if t.unknown_date == 0 {
        String::new()
    } else {
        format!(
            " {} have no close event and are left out of velocity.",
            count_of(t.unknown_date, "done ticket")
        )
    }
}

// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
fn summary(rows: &[Row], now: Option<i64>) -> String {
    let all: Vec<&Row> = rows.iter().collect();
    let t = dashboard::tally(&all);
    let (pts, n) = dashboard::recent_closed(&all, now);
    format!(
        "## Summary\n\n| | Tickets | Points |\n|---|--:|--:|\n| Open | {} | {} |\n| Blocked | {} | |\n| Done | {} | {} |\n\n\
         Velocity over the last {VELOCITY_WEEKS} weeks: **{} points/week**, {} tickets/week. \
         Estimated weeks to clear the open points: **{}**.{}\n\n",
        t.open,
        t.open_points,
        t.blocked,
        t.done,
        t.done_points,
        dashboard::per_week(pts),
        dashboard::per_week(n as u64),
        dashboard::weeks_to_clear(t.open_points, pts),
        unknown_note(&t),
    )
}

// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
fn epics_table(views: &[EpicView<'_>]) -> String {
    let mut out = String::from(
        "## Epics\n\nOpen points first. Velocity is points closed per week over the last weeks.\n\n\
         | Epic | Handle | Open | Open pts | Done | Done pts | Done % | Pts/wk |\n|---|---|--:|--:|--:|--:|--:|--:|\n",
    );
    for v in views {
        writeln!(
            out,
            "| [{}]({}/{}) | {} | {} | {} | {} | {} | {} | {} |",
            esc(v.title),
            href(v.dir),
            epic::PAGE,
            v.handle,
            v.tally.open,
            v.tally.open_points,
            v.tally.done,
            v.tally.done_points,
            dashboard::percent(&v.tally),
            dashboard::per_week(v.recent_points),
        )
        .ok();
    }
    out.push('\n');
    out
}

/// Status of a row for display: the category, flagged when an open blocker waits on it.
fn status_of(r: &Row) -> String {
    if r.blockers.is_empty() {
        r.front.category.as_str().to_owned()
    } else {
        format!("{} (blocked)", r.front.category.as_str())
    }
}

/// Compact open-ticket table, best first, at most `cap` rows.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
fn open_table(rows: &[&Row], cap: usize) -> String {
    let mut open: Vec<&Row> = rows
        .iter()
        .copied()
        .filter(|r| !r.front.category.is_terminal())
        .collect();
    open.sort_by_key(|r| ranked(r));
    let mut out =
        String::from("| Ticket | Title | Priority | Pts | Status |\n|---|---|---|--:|---|\n");
    for r in open.iter().take(cap) {
        writeln!(
            out,
            "| [{}]({}) | {} | {} | {} | {} |",
            r.handle,
            href(&r.path),
            esc(&r.front.title),
            r.front.priority,
            r.front
                .points
                .map_or_else(|| "-".to_owned(), |p| p.get().to_string()),
            status_of(r),
        )
        .ok();
    }
    if open.len() > cap {
        writeln!(
            out,
            "\n{} more on the epic page.",
            count_of(open.len() - cap, "open ticket")
        )
        .ok();
    }
    out
}

// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
fn epic_blocks(views: &[EpicView<'_>]) -> String {
    let mut out = String::from("## Open tickets by epic\n\n");
    for v in views.iter().filter(|v| v.tally.open > 0) {
        write!(
            out,
            "<details>\n<summary><b>{}</b> ({}): {} open, {} pts</summary>\n\n{}\n[{} done and the full list]({}/{})\n\n</details>\n\n",
            esc(v.title),
            v.handle,
            v.tally.open,
            v.tally.open_points,
            open_table(&v.members, BLOCK_CAP),
            v.tally.done,
            href(v.dir),
            epic::PAGE,
        )
        .ok();
    }
    out
}

/// Open `_unfiled` tickets of one category.
fn in_category<'a>(rows: &[&'a Row], c: Category) -> Vec<&'a Row> {
    rows.iter()
        .copied()
        .filter(|r| r.front.category == c)
        .collect()
}

// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
fn unfiled_section(unfiled: &[&Row]) -> String {
    let t = dashboard::tally(unfiled);
    let mut out = format!(
        "## Unfiled\n\n**{} {} no epic.** Fix with `frob ticket doctor`, then parent them \
         (`frob ticket update TICKET --parent EPIC`) or mark them `--standalone`. {} closed ones are counted only. \
         Full open list: [indexes/unfiled.md](indexes/unfiled.md).\n\n",
        count_of(t.open, "open ticket"),
        if t.open == 1 { "has" } else { "have" },
        t.done
    );
    let counts: Vec<String> = Category::ALL
        .iter()
        .filter(|c| !c.is_terminal())
        .map(|c| format!("{} {}", in_category(unfiled, *c).len(), c.as_str()))
        .collect();
    write!(
        out,
        "<details>\n<summary><b>{UNFILED_DIR}</b>: {} open ({}), {} done</summary>\n\n",
        t.open,
        counts.join(", "),
        t.done
    )
    .ok();
    for c in Category::ALL.iter().filter(|c| !c.is_terminal()) {
        let list = in_category(unfiled, *c);
        if !list.is_empty() {
            write!(
                out,
                "### {} ({})\n\n{}\n",
                c.as_str(),
                list.len(),
                open_table(&list, BLOCK_CAP)
            )
            .ok();
        }
    }
    out.push_str("</details>\n\n");
    out
}

// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
fn completed_section(rows: &[Row]) -> String {
    let mut months: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.front.category.is_terminal()) {
        let e = months.entry(dashboard::close_month(r)).or_default();
        e.0 += 1;
        e.1 += r.front.points.map_or(0, |p| u64::from(p.get()));
    }
    let mut out = String::from(
        "## Completed\n\nClosed tickets are not listed here.\n\n| Month | Tickets | Points |\n|---|--:|--:|\n",
    );
    for (m, (n, p)) in months.iter().rev() {
        writeln!(out, "| [{m}](indexes/done/{m}.md) | {n} | {p} |").ok();
    }
    out.push('\n');
    out
}

const CONTENTS: &str = "**Contents:** [Summary](#summary) | [Epics](#epics) | [Open tickets by epic](#open-tickets-by-epic) | [Unfiled](#unfiled) | [Completed](#completed) | [Browse](#browse)\n\n";

const BROWSE: &str = "## Browse\n\n[Ready](indexes/ready.md) | [Blocked](indexes/blocked.md) | [Good first](indexes/good-first.md) | [By status](indexes/by-status.md) | [By milestone](indexes/by-milestone.md) | [By component](indexes/by-component.md) | [Recent](indexes/recent.md) | [All indexes](indexes/README.md) | [Look up an id](indexes/by-id/) | [Glossary](GLOSSARY.md) | [Tour](TOUR.md) | [Guide](guide/README.md)\n";

/// Render the front door and the full open `_unfiled` page.
#[must_use]
pub fn render(input: &GenInput<'_>) -> Vec<(String, Vec<u8>)> {
    let rows = load(input);
    let now = dashboard::now_secs(input.as_of);
    let unfiled: Vec<&Row> = rows
        .iter()
        .filter(|r| dir_of(&r.path) == Some(UNFILED_DIR))
        .collect();
    let views = epic_views(&rows, now);
    let mut page = header(
        input,
        "Tickets",
        "Start with [GLOSSARY](GLOSSARY.md) for the vocabulary and [indexes](indexes/README.md) for lists.",
    );
    page.push_str(CONTENTS);
    page.push_str(&summary(&rows, now));
    page.push_str(&epics_table(&views));
    page.push_str(&epic_blocks(&views));
    page.push_str(&unfiled_section(&unfiled));
    page.push_str(&completed_section(&rows));
    page.push_str(BROWSE);
    vec![
        (PATH.to_owned(), page.into_bytes()),
        (
            UNFILED_PATH.to_owned(),
            unfiled_page(input, &unfiled).into_bytes(),
        ),
    ]
}

// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
fn unfiled_page(input: &GenInput<'_>, unfiled: &[&Row]) -> String {
    let open: Vec<&Row> = unfiled
        .iter()
        .copied()
        .filter(|r| !r.front.category.is_terminal())
        .collect();
    let intro = format!(
        "{} {} no epic: run `frob ticket doctor`, then parent them or mark them `--standalone`. [Back to the front door](../README.md).",
        count_of(open.len(), "open ticket"),
        if open.len() == 1 { "has" } else { "have" }
    );
    format!(
        "{}{}",
        header(input, "Open unfiled tickets", &intro),
        status_sections_up(&open, None, "##", "../")
    )
}
