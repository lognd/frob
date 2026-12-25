//! The v1 done-report archive: format, predicate, move, read-back, dry run and merge. (folded into the one `it` test binary)
// frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR

use std::io::{Read, Write};

use frob_ledger::archive::{
    ARCHIVE_SUBJECT, DONE_REPORT_HEADING, decode, encode, is_import_done_report,
};
use frob_ledger::event::Event;
use frob_ledger::model::TicketType;
use frob_ledger::ops::NewTicket;
use frob_ledger::{EventId, Ledger, LedgerConfig, TicketId};
use gob_git::{CommitOptions, RelPath, Repo};

fn fresh() -> Ledger {
    let dir = tempfile::tempdir().expect("tempdir").keep();
    let repo = Repo::init(&dir).expect("init");
    std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/main\n").expect("head");
    let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
    std::fs::write(
        repo.git_dir().join("config"),
        format!("{cfg}[user]\n\tname = Test User\n\temail = test@example.com\n"),
    )
    .expect("identity");
    drop(repo);
    let repo = Repo::discover(&dir).expect("discover");
    repo.commit_paths(
        "refs/heads/main",
        &[(
            RelPath::new("README.md").expect("path"),
            Some(b"hi\n".to_vec()),
        )],
        "root",
        &CommitOptions::default(),
    )
    .expect("root commit");
    Ledger::open(
        repo,
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    )
}

/// An event id whose timestamp is `ms` milliseconds, in 2100, after any ticket created now, so the order is ours; one second per step.
fn eid(ms: u64) -> EventId {
    ulid::Ulid::from_parts(4_102_444_800_000 + ms * 1000, 7)
        .to_string()
        .parse()
        .expect("event id")
}

/// A `comment` event written as `actor` at event-id time `ms`.
fn comment(actor: &str, ms: u64, body: &str) -> Event {
    let text = format!(
        "kind = \"comment\"\nsubtype = \"decision\"\nbody = {body:?}\nat = \"2100-01-01T00:00:0{ms}Z\"\nactor = \"{actor}\"\nrev = 1\n"
    );
    Event::parse(eid(ms), &text).expect("comment")
}

fn report(ms: u64, text: &str) -> Event {
    comment("import", ms, &format!("{DONE_REPORT_HEADING}\n\n{text}"))
}

fn push_event(ledger: &Ledger, id: TicketId, event: &Event) {
    let path = format!("tickets/{id}/events/{}", event.file_name());
    ledger
        .repo()
        .commit_paths(
            "refs/heads/main",
            &[(
                RelPath::new(path).expect("path"),
                Some(event.to_toml().expect("toml").into_bytes()),
            )],
            "test event",
            &CommitOptions::default(),
        )
        .expect("commit event");
    ledger.reconcile(id).expect("reconcile");
}

fn tip(ledger: &Ledger) -> String {
    ledger.tip_hex().expect("tip").expect("some")
}

fn exists(ledger: &Ledger, path: &str) -> bool {
    ledger
        .repo()
        .read_blob_at(&tip(ledger), path)
        .expect("read")
        .is_some()
}

/// A ticket with a done-report, a hand comment by the import actor, and a newer note after them.
fn fixture() -> (Ledger, TicketId, Event, Event, Event) {
    let ledger = fresh();
    let id = ledger
        .new_ticket(NewTicket::new("Old work", TicketType::Task))
        .expect("ticket")
        .ticket
        .front
        .id;
    let done = report(1, &"shipped the thing\n".repeat(200));
    let hand = comment("import", 2, "a triage note with no heading");
    let later = comment("ann", 3, "follow-up by a person");
    for e in [&done, &hand, &later] {
        push_event(&ledger, id, e);
    }
    (ledger, id, done, hand, later)
}

/// Two records, deliberately out of event order, and their encoding.
fn sample() -> (Vec<(EventId, String)>, Vec<u8>) {
    let records = vec![
        (eid(2), "kind = \"x\"\n".to_owned()),
        (eid(1), "kind = \"y\"\nbody = \"multi\\nline\"\n".to_owned()),
    ];
    let bytes = encode(&records).expect("encode");
    (records, bytes)
}

/// The archive format round-trips and is sorted.
#[test]
fn format_round_trips_sorted() {
    let (records, bytes) = sample();
    let back = decode("a.gz", &bytes).expect("decode");
    assert_eq!(back.len(), 2);
    assert_eq!(back[0].0, eid(1), "sorted by event id");
    assert_eq!(back[1].1, records[0].1);
}

/// A truncated gzip and a file that is not gzip at all are rejected.
#[test]
fn format_rejects_truncated_and_plain_files() {
    let (_, bytes) = sample();
    assert!(decode("a.gz", &bytes[..bytes.len() - 6]).is_err());
    assert!(decode("a.gz", b"plain text").is_err());
}

/// A valid gzip whose content was edited after the digest was taken is rejected.
#[test]
fn format_rejects_content_edited_after_the_digest() {
    let (_, bytes) = sample();
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(&bytes[..])
        .read_to_end(&mut raw)
        .expect("inflate");
    let text = String::from_utf8(raw)
        .expect("utf8")
        .replace("\"x\"", "\"z\"");
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(text.as_bytes()).expect("write");
    let err = decode("a.gz", &gz.finish().expect("finish")).expect_err("digest");
    assert!(err.to_string().contains("damaged archive"), "{err}");
}

/// A wrong magic line is rejected.
#[test]
fn format_rejects_the_wrong_magic() {
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(b"frob-archive 9\nend 0 00\n").expect("write");
    assert!(decode("a.gz", &gz.finish().expect("finish")).is_err());
}

/// Only an import-actor comment headed `# v1 done-report` is archivable.
#[test]
fn predicate_matches_only_import_done_reports() {
    assert!(is_import_done_report(&report(1, "x")));
    assert!(!is_import_done_report(&comment(
        "ann",
        1,
        &format!("{DONE_REPORT_HEADING}\n\nby a person")
    )));
    assert!(!is_import_done_report(&comment("import", 1, "no heading")));
}

/// The report says what would move and nothing is written.
#[test]
fn dry_run_reports_and_writes_nothing() {
    let (ledger, id, done, ..) = fixture();
    let before = tip(&ledger);
    let r = ledger.archive_import_reports(true).expect("dry run");
    assert!(r.dry_run && r.commit.is_none(), "{r:?}");
    assert_eq!((r.tickets.clone(), r.events), (vec![id], 1));
    assert!(
        r.raw_bytes > 3000 && r.archive_bytes < r.raw_bytes / 4,
        "{r:?}"
    );
    assert_eq!(tip(&ledger), before);
    assert!(exists(
        &ledger,
        &format!("tickets/{id}/events/{}", done.file_name())
    ));
}

/// One commit moves the done-report, keeps the other comments, leaves the ticket folding as before and the doctor clean.
#[test]
fn archive_moves_done_reports_and_stays_clean() {
    let (ledger, id, done, hand, later) = fixture();
    let card_before = ledger
        .read_ticket_at(&tip(&ledger), id)
        .expect("read")
        .expect("ticket");
    let r = ledger.archive_import_reports(false).expect("archive");
    assert_eq!(r.events, 1, "{r:?}");
    assert!(r.skipped.is_empty(), "{r:?}");
    let commit = r.commit.expect("a commit");
    assert_eq!(commit, tip(&ledger));
    let message = ledger
        .repo()
        .first_parent_commits(&commit, 1)
        .expect("log")
        .remove(0)
        .message;
    assert!(message.starts_with(ARCHIVE_SUBJECT), "{message}");

    let dir = format!("tickets/{id}/events");
    assert!(!exists(&ledger, &format!("{dir}/{}", done.file_name())));
    assert!(exists(&ledger, &format!("{dir}/{}", hand.file_name())));
    assert!(exists(&ledger, &format!("{dir}/{}", later.file_name())));
    assert!(exists(&ledger, &format!("tickets/.archive/{id}.events.gz")));

    let card_after = ledger
        .read_ticket_at(&tip(&ledger), id)
        .expect("read")
        .expect("ticket");
    assert_eq!(
        card_after, card_before,
        "the ticket folds exactly as before"
    );
    let doctor = ledger.doctor(false).expect("doctor");
    assert!(doctor.is_clean(), "{doctor:?}");

    // A second run finds nothing and writes nothing.
    let again = ledger.archive_import_reports(false).expect("again");
    assert!(again.commit.is_none() && again.events == 0, "{again:?}");
}

/// The hot read skips the archive; the on-demand read returns the exact event.
#[test]
fn archived_events_read_back_on_demand() {
    let (ledger, id, done, ..) = fixture();
    ledger.archive_import_reports(false).expect("archive");
    let live = ledger.events(id).expect("events");
    assert!(live.iter().all(|e| e.id != done.id), "not in the live read");
    let archived = ledger.archived_events(id).expect("archived");
    assert_eq!(archived, vec![done]);
    let other = ledger
        .new_ticket(NewTicket::new("No archive", TicketType::Task))
        .expect("ticket")
        .ticket
        .front
        .id;
    assert!(ledger.archived_events(other).expect("none").is_empty());
}

/// A later import's done-report joins the ticket's existing archive.
#[test]
fn later_import_merges_into_the_archive() {
    let (ledger, id, done, ..) = fixture();
    ledger.archive_import_reports(false).expect("first");
    let second = report(4, "a second report");
    let newest = comment("ann", 5, "after the second report");
    push_event(&ledger, id, &second);
    push_event(&ledger, id, &newest);
    let r = ledger.archive_import_reports(false).expect("second run");
    assert_eq!(r.events, 1, "{r:?}");
    let archived = ledger.archived_events(id).expect("archived");
    assert_eq!(
        archived.iter().map(|e| e.id).collect::<Vec<_>>(),
        vec![done.id, second.id]
    );
}

/// A done-report that is the newest event would move `updated` when removed: the ticket is skipped, not changed.
#[test]
fn a_report_that_is_the_newest_event_is_skipped() {
    let ledger = fresh();
    let id = ledger
        .new_ticket(NewTicket::new("Just reported", TicketType::Task))
        .expect("ticket")
        .ticket
        .front
        .id;
    let done = report(9, "last word");
    push_event(&ledger, id, &done);
    let before = tip(&ledger);
    let r = ledger.archive_import_reports(false).expect("archive");
    assert_eq!(r.events, 0, "{r:?}");
    assert_eq!(r.skipped.len(), 1, "{r:?}");
    assert!(r.commit.is_none());
    assert_eq!(tip(&ledger), before);
}
