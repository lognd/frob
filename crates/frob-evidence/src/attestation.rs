//! The `attestation` provider: a person's statement as evidence no tool can measure.
//!
//! An attestation (design: `tickets.md` section 6, `security.md` 2.3 and 2.10)
//! holds the statement, the attesting identity and the facts it rests on. It
//! is recorded as measured and passed only when [`Presence`] shows a person at
//! a terminal with no agent marker and the identity (git `user.email`) is
//! listed in `[evidence] attesters`; otherwise nothing is written. The record
//! is data with origin `ledger`: every text render shows it through
//! [`Attestation::label`], which escapes it and names it an attestation, never
//! a tool measurement.

// frob:ticket 01M40AKKXBN7K30090V7KQSA8Z

use gob_cli::is_listed_attester;

pub use gob_cli::Presence;

use crate::error::{EvidenceError, Result};
use crate::record::{Attestation, EvidenceRecord, Provider, Status, digest_hex};
use crate::workspace::Workspace;

/// Longest statement shown in a one-line label before it is cut with `...`.
const LABEL_MAX_CHARS: usize = 300;

/// Require a person at a terminal.
///
/// # Errors
///
/// [`EvidenceError::NotHuman`] naming every reason.
fn require_human(presence: &Presence) -> Result<()> {
    let reasons = presence.reasons();
    if reasons.is_empty() {
        return Ok(());
    }
    tracing::warn!(?reasons, "attestation refused: no person at a terminal");
    Err(EvidenceError::NotHuman { reasons })
}

/// What a person asks to attest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The statement text.
    pub statement: String,
    /// URLs, commit ids and ticket handles or ULIDs it rests on.
    pub facts: Vec<String>,
    /// 1-based criteria the attestation is offered for.
    pub accepts: Vec<usize>,
}

// frob:ticket 01M42JTEMYJH8JJFPTGJQB5FA9

/// Escape `text` for one line of terminal output; delegates to `gob_diagnostics::escape_line`.
///
/// The text of an attestation is ledger data (security.md 2.10); this keeps it from forging output.
pub fn escape_line(text: &str) -> String {
    gob_diagnostics::escape_line(text)
}

/// Escape every non-ASCII character of `text` as `\u{..}`; delegates to `gob_diagnostics::escape_non_ascii`.
///
/// Ledger files must be ASCII; captured tool text goes through this before it is written into an event.
pub fn escape_non_ascii(text: &str) -> String {
    gob_diagnostics::escape_non_ascii(text)
}

/// Refuse `text` if it holds a non-ASCII character, naming the first one so the attester can retype it.
///
/// # Errors
///
/// [`EvidenceError::NonAscii`] for the first non-ASCII character of `text`.
pub(crate) fn require_ascii(what: &'static str, text: &str) -> Result<()> {
    match text.chars().enumerate().find(|(_, c)| !c.is_ascii()) {
        None => Ok(()),
        Some((i, c)) => {
            tracing::warn!(
                what,
                position = i + 1,
                "attestation refused: non-ASCII input"
            );
            Err(EvidenceError::NonAscii {
                what,
                position: i + 1,
                escape: format!("\\u{{{:04X}}}", u32::from(c)),
            })
        }
    }
}

impl Attestation {
    /// The visible form: `[attested by X: "statement"]`, escaped and cut to one line.
    pub fn label(&self) -> String {
        let mut statement = escape_line(&self.statement);
        if statement.chars().count() > LABEL_MAX_CHARS {
            statement = statement.chars().take(LABEL_MAX_CHARS).collect::<String>() + "...";
        }
        format!("[attested by {}: \"{}\"]", escape_line(&self.by), statement)
    }
}

impl EvidenceRecord {
    /// The attestation label when this record is one, else `None`.
    pub fn attestation_label(&self) -> Option<String> {
        self.attestation.as_ref().map(Attestation::label)
    }
}

/// The kind of thing a fact names, from its shape alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FactKind {
    Url,
    Commit,
    Ticket,
    /// A design clause anchor `KIND/NAME/verified_by[i]` (grmb-spec 9.1).
    Anchor,
}

/// The shape of a fact: a URL, a design clause anchor, a `~handle` ticket, a ULID ticket, or a hex commit; `None` when malformed.
fn classify(fact: &str) -> Option<FactKind> {
    if let Some(rest) = fact
        .strip_prefix("https://")
        .or_else(|| fact.strip_prefix("http://"))
    {
        url_kind(fact, rest)
    } else if frob_ledger::design::row_anchor_parts(fact).is_some() {
        Some(FactKind::Anchor)
    } else if let Some(h) = fact.strip_prefix('~') {
        (h.len() >= 4 && h.chars().all(|c| c.is_ascii_alphanumeric())).then_some(FactKind::Ticket)
    } else {
        bare_kind(fact)
    }
}

/// A URL fact (`rest` is the text after the scheme): needs a host and no whitespace or control characters.
fn url_kind(fact: &str, rest: &str) -> Option<FactKind> {
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let clean = !fact.chars().any(|c| c.is_whitespace() || c.is_control());
    (!host.is_empty() && clean).then_some(FactKind::Url)
}

// frob:ticket 01M93FXZFX89F9PVN8FCQAHY81
/// A scheme-less fact: a commit id if it is hex, else a ticket id if it is a ULID.
fn bare_kind(fact: &str) -> Option<FactKind> {
    if is_commit_id(fact) {
        Some(FactKind::Commit)
    } else if is_ulid(fact) {
        Some(FactKind::Ticket)
    } else {
        None
    }
}

// frob:ticket 01M93FXZFX89F9PVN8FCQAHY81
/// 7 to 64 hex digits: a SHA-1 or SHA-256 id or an abbreviation of one.
fn is_commit_id(fact: &str) -> bool {
    (7..=64).contains(&fact.len()) && fact.chars().all(|c| c.is_ascii_hexdigit())
}

// frob:ticket 01M93FXZFX89F9PVN8FCQAHY81
// frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
/// A canonical ULID (strictly parsed, as the ledger does): a ticket id.
fn is_ulid(fact: &str) -> bool {
    frob_ledger::id::parse_ulid(fact).is_some()
}

/// Validate each fact's shape and, for commits and tickets, that it exists; returns them trimmed.
///
/// # Errors
///
/// [`EvidenceError::NonAscii`] for a non-ASCII fact, [`EvidenceError::BadFact`] for a malformed fact, [`EvidenceError::MissingFact`] for a commit or ticket that does not exist.
pub fn validate_facts(ws: &Workspace, facts: &[String]) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for raw in facts {
        require_ascii("fact", raw)?;
        let fact = raw.trim();
        let Some(kind) = classify(fact) else {
            tracing::warn!(fact, "attestation fact has no recognised shape");
            return Err(EvidenceError::BadFact {
                fact: escape_line(fact),
            });
        };
        match kind {
            FactKind::Url => {}
            // Existence is judged against `grimble graph show --json` by the overlay, never on shape alone.
            FactKind::Anchor => tracing::debug!(fact, "design clause anchor accepted on shape"),
            FactKind::Commit => {
                if ws
                    .ledger
                    .repo()
                    .rev_parse(&format!("{}^{{commit}}", fact.to_ascii_lowercase()))
                    .is_err()
                {
                    tracing::warn!(fact, "attestation names a missing commit");
                    return Err(EvidenceError::MissingFact {
                        kind: "commit",
                        fact: fact.to_owned(),
                    });
                }
            }
            FactKind::Ticket => {
                if ws.ledger.resolve(fact).is_err() {
                    tracing::warn!(fact, "attestation names a missing ticket");
                    return Err(EvidenceError::MissingFact {
                        kind: "ticket",
                        fact: fact.to_owned(),
                    });
                }
            }
        }
        out.push(fact.to_owned());
    }
    Ok(out)
}

/// The attesting identity: git `user.email`, which must be listed in `[evidence] attesters`.
fn attester_of(ws: &Workspace) -> Result<String> {
    let identity = ws.ledger.repo().config_user().map(|(_, email)| email);
    let listed = &ws.evidence.attesters;
    match identity {
        Some(email) if is_listed_attester(&email, listed) => Ok(email),
        other => {
            tracing::warn!(identity = ?other, listed = ?listed, "attestation refused: not an attester");
            Err(EvidenceError::NotAttester {
                identity: other,
                listed: listed.clone(),
            })
        }
    }
}

/// Record a person's attestation: presence, statement, identity and facts are all checked before a record exists.
///
/// # Errors
///
/// [`EvidenceError::NotHuman`], [`EvidenceError::EmptyStatement`], [`EvidenceError::NonAscii`], [`EvidenceError::NotAttester`], [`EvidenceError::BadFact`] or [`EvidenceError::MissingFact`]; nothing is written for any of them.
pub fn attest(ws: &Workspace, presence: &Presence, req: &Request) -> Result<EvidenceRecord> {
    require_human(presence)?;
    if req.statement.trim().is_empty() {
        tracing::warn!("attestation refused: empty statement");
        return Err(EvidenceError::EmptyStatement);
    }
    require_ascii("statement", &req.statement)?;
    let by = attester_of(ws)?;
    let facts = validate_facts(ws, &req.facts)?;
    Ok(record_of(ws, by, req, facts))
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// The passing attestation record of `by` for `req` with already validated `facts`; shared by the human and the reviewer-agent paths.
pub(crate) fn record_of(
    ws: &Workspace,
    by: String,
    req: &Request,
    facts: Vec<String>,
) -> EvidenceRecord {
    let digest = digest_hex(req.statement.as_bytes());
    tracing::info!(by, facts = facts.len(), "attestation accepted");
    let mut record = EvidenceRecord {
        provider: Provider::Attestation,
        reference: format!("statement:{}", &digest[..12]),
        digest,
        uri: None,
        status: Status::Measured,
        captured_at: ws.ledger.clock().now().seconds(),
        accepts: req.accepts.clone(),
        passed: Some(true),
        exit_code: None,
        tests: Vec::new(),
        test_count: None,
        tests_digest: None,
        failed_tests: Vec::new(),
        non_passing: crate::record::NonPassingCounts::default(),
        inline: None,
        size: req.statement.len() as u64,
        attestation: Some(Attestation {
            by,
            statement: req.statement.clone(),
            facts,
        }),
        head: None,
        dirty: false,
        coverage: None,
        design: Vec::new(),
        commit: None,
        summary: None,
        regression: None,
        deferred: false,
    };
    stamp_fact_designs(ws, &mut record);
    record
}

// frob:ticket 01M6C5CMTKAAN38SR012V265H6

/// Stamp on an attestation the design digests of every ticket its facts name, so milestone attestations carry them like `evidence add`.
fn stamp_fact_designs(ws: &Workspace, record: &mut EvidenceRecord) {
    let tickets: Vec<_> = record
        .attestation
        .iter()
        .flat_map(|a| &a.facts)
        .filter(|f| classify(f) == Some(FactKind::Ticket))
        .filter_map(|f| ws.ledger.resolve(f).ok())
        .collect();
    for id in tickets {
        let mut scratch = record.clone();
        crate::design::stamp(ws, id, &mut scratch);
        for d in scratch.design {
            if !record.design.contains(&d) {
                tracing::debug!(ticket = %id, entity = %d.entity, "design digest stamped from attestation fact");
                record.design.push(d);
            }
        }
    }
}

// frob:ticket 01M6BYM5XMG4WD49JAQXZR3S4S
/// The design clause anchors among a passed attestation's facts: what the overlay reads as manual row verdicts.
pub fn anchor_facts(attestation: &Attestation) -> Vec<String> {
    attestation
        .facts
        .iter()
        .filter(|f| classify(f) == Some(FactKind::Anchor))
        .cloned()
        .collect()
}

// frob:ticket 01M9KJCV0VE5JP3JQZBY2JJYMA
/// Re-verify every attestation event of one ticket on read, as `ticket doctor` does: the write-time checks in `attest` cannot stop a hand-written event.
///
/// One `E-DOCTOR-ATTESTATION` issue per event that names the attestation provider (or carries an `[attestation]` table) yet lacks the table, a verdict or a statement matching its digest, or whose `by` is not in `attesters` now. It reports and never rejects, so history written before an attester left the list still folds.
pub fn attestation_issues(
    ticket: frob_ledger::TicketId,
    events: &[frob_ledger::event::Event],
    attesters: &[String],
    reviewer_agents: &[String],
) -> Vec<frob_ledger::doctor::Issue> {
    let text = |t: &toml::Table, k: &str| {
        t.get(k)
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let mut issues = Vec::new();
    for event in events {
        let frob_ledger::event::EventBody::Evidence(data) = &event.body else {
            continue;
        };
        let record = &data.record;
        let named = text(record, "provider") == "attestation";
        let block = record.get("attestation").and_then(toml::Value::as_table);
        if !named && block.is_none() {
            continue;
        }
        let problem = match block {
            _ if !named => Some("an attestation table on a non-attestation record".to_owned()),
            None => Some("no [attestation] table".to_owned()),
            Some(_) if record.get("passed").is_none() => Some("no verdict".to_owned()),
            Some(b) if text(record, "digest") != digest_hex(text(b, "statement").as_bytes()) => {
                Some("a statement that does not match its digest".to_owned())
            }
            Some(b) if !listed(&text(b, "by"), attesters, reviewer_agents) => Some(format!(
                "`{}`, who is not listed in [evidence] attesters or reviewer_agents",
                text(b, "by")
            )),
            Some(_) => None,
        };
        if let Some(problem) = problem {
            tracing::warn!(event = %event.id, %problem, "attestation failed re-verification");
            issues.push(frob_ledger::doctor::Issue {
                code: "E-DOCTOR-ATTESTATION".to_owned(),
                ticket,
                message: format!(
                    "attestation event {} carries {problem}; `evidence add --provider attestation` never writes that, so it was hand-written or its attester was removed",
                    event.id
                ),
            });
        }
    }
    issues
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// Whether `by` may stand on an attestation: a listed human, or `agent:NAME` with NAME in `reviewer_agents`.
fn listed(by: &str, attesters: &[String], reviewer_agents: &[String]) -> bool {
    match by.strip_prefix("agent:") {
        Some(name) => reviewer_agents.iter().any(|r| r.eq_ignore_ascii_case(name)),
        None => is_listed_attester(by, attesters),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evidence_event(record: &str) -> frob_ledger::event::Event {
        frob_ledger::event::Event::new(
            gob_time::Stamp::from_unix(1_800_000_000),
            "x",
            frob_ledger::event::EventBody::Evidence(frob_ledger::event::EvidenceData {
                accepts: vec![1],
                record: record.parse().expect("toml"),
            }),
        )
    }

    fn attestation_text(by: &str, digest: &str) -> String {
        format!(
            "provider = \"attestation\"\nstatus = \"measured\"\npassed = true\nref = \"statement:x\"\ndigest = \"{digest}\"\n[attestation]\nby = \"{by}\"\nstatement = \"s\"\n"
        )
    }

    // frob:ticket 01M9KJCV0VE5JP3JQZBY2JJYMA
    // frob:tests crates/frob-evidence/src/attestation.rs::attestation_issues
    #[test]
    fn a_hand_written_attestation_is_reported_on_read() {
        let id = frob_ledger::TicketId::mint();
        let listed = vec!["a@b.c".to_owned()];
        let good = evidence_event(&attestation_text("a@b.c", &digest_hex(b"s")));
        assert!(attestation_issues(id, &[good], &listed, &[]).is_empty());
        let stranger = evidence_event(&attestation_text("z@b.c", &digest_hex(b"s")));
        let bad_digest = evidence_event(&attestation_text("a@b.c", "00"));
        let no_block =
            evidence_event("provider = \"attestation\"\nstatus = \"measured\"\npassed = true\n");
        let issues = attestation_issues(id, &[stranger, bad_digest, no_block], &listed, &[]);
        assert_eq!(issues.len(), 3);
        assert!(issues.iter().all(|i| i.code == "E-DOCTOR-ATTESTATION"));
    }

    // frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
    // frob:tests crates/frob-evidence/src/attestation.rs::listed
    #[test]
    fn a_reviewer_agent_is_listed_by_reviewer_agents_not_attesters() {
        let id = frob_ledger::TicketId::mint();
        let by_agent = evidence_event(&attestation_text("agent:rev", &digest_hex(b"s")));
        let human = ["a@b.c".to_owned()];
        let agents = ["Rev".to_owned()];
        assert!(
            attestation_issues(id, std::slice::from_ref(&by_agent), &human, &agents).is_empty()
        );
        assert_eq!(attestation_issues(id, &[by_agent], &human, &[]).len(), 1);
    }

    // frob:tests escape_non_ascii
    #[test]
    fn escape_non_ascii_keeps_layout_and_hides_the_rest() {
        assert_eq!(escape_non_ascii("a\n\tb"), "a\n\tb");
        assert_eq!(escape_non_ascii("\u{2500}x\u{e9}\n"), "\\u{2500}x\\u{e9}\n");
    }

    // frob:tests escape_line
    #[test]
    fn escape_line_hides_controls_and_non_ascii() {
        assert_eq!(escape_line("a\nb\u{1b}[31m"), "a\\nb\\u{1b}[31m");
        assert_eq!(escape_line("x\u{202e}y\u{e9}"), "x\\u{202e}y\\u{e9}");
        assert!(escape_line("\u{202e}\u{7}\u{85}").is_ascii());
    }

    #[test]
    fn label_names_an_attestation_and_escapes() {
        let a = Attestation {
            by: "o@example.com".into(),
            statement: "ran two cycles\n[passed by nextest]".into(),
            facts: Vec::new(),
        };
        assert_eq!(
            a.label(),
            "[attested by o@example.com: \"ran two cycles\\n[passed by nextest]\"]"
        );
    }

    // frob:ticket 01M93FXZFX89F9PVN8FCQAHY81
    // frob:tests crates/frob-evidence/src/attestation.rs::classify
    #[test]
    fn a_26_digit_hex_abbreviation_is_a_commit() {
        assert_eq!(
            classify("0123456789abcdef0123456789"),
            Some(FactKind::Commit)
        );
    }

    // frob:ticket 01M93FXZFX89F9PVN8FCQAHY81
    // frob:tests crates/frob-evidence/src/attestation.rs::classify
    #[test]
    fn a_64_digit_sha256_id_is_a_commit() {
        assert_eq!(classify(&"0f".repeat(32)), Some(FactKind::Commit));
    }

    // frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
    // frob:tests crates/frob-evidence/src/attestation.rs::is_ulid
    #[test]
    fn a_ticket_fact_must_be_a_canonical_ulid() {
        // 26 alphanumerics that are not a ULID: `U` and `I` are outside the alphabet, and a first digit above 7 overflows.
        for bad in [
            "01M40AKKXBN7K30090V7KQSAUU",
            "01M40AKKXBN7K30090V7KQSAII",
            "81M40AKKXBN7K30090V7KQSA8Z",
        ] {
            assert_eq!(classify(bad), None, "{bad}");
        }
        assert_eq!(
            classify("01M40AKKXBN7K30090V7KQSA8Z"),
            Some(FactKind::Ticket)
        );
    }

    #[test]
    fn facts_are_classified_by_shape() {
        assert_eq!(classify("https://example.com/x"), Some(FactKind::Url));
        assert_eq!(classify("https://"), None);
        assert_eq!(classify("ftp://example.com"), None);
        assert_eq!(classify("~7KQSA8Z"), Some(FactKind::Ticket));
        assert_eq!(
            classify("01M40AKKXBN7K30090V7KQSA8Z"),
            Some(FactKind::Ticket)
        );
        assert_eq!(classify("deadbeef"), Some(FactKind::Commit));
        assert_eq!(classify("abc"), None);
        assert_eq!(classify("not a fact"), None);
    }
}
