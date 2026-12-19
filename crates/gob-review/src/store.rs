//! The verdict store: each stored verdict document is a file named by its own digest, committed
//! beside the lock, so a row's `verdict` can be checked by hashing what it names.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

/// The directory (repo-relative) holding verdict documents.
pub const DIR: &str = "frob.reviews";

/// The digest of a verdict document (blake3 hex of its exact bytes).
#[must_use]
pub fn digest(document: &str) -> String {
    blake3::hash(document.as_bytes()).to_hex().to_string()
}

/// Where the document with this digest lives, repo-relative.
#[must_use]
pub fn rel_path(digest: &str) -> String {
    format!("{DIR}/{digest}.json")
}

/// Why the stored verdict named by `verdict` does not stand, or `Ok` when it does: the document is
/// kept at [`rel_path`], hashes to `verdict`, parses as a verdict (no unknown field) and approves.
/// `read` reads a repo-relative file of the tree being judged.
///
/// Full re-judgement (cites, probes against a re-exported checkout) is the audit lane, not part of
/// every check; the packet digest a verdict echoes is not the row's `reviewed` subject digest, so
/// the binding to the subject is the row, which a changed subject stales (DRIFT001/CAP005).
///
/// # Errors
///
/// What is missing or wrong, for a message.
// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
pub fn verdict_stands(verdict: &str, read: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    let doc = read(&rel_path(verdict))
        .ok_or_else(|| format!("the stored verdict {} is missing", rel_path(verdict)))?;
    if digest(doc.trim()) != verdict && digest(&doc) != verdict {
        return Err(format!(
            "{} does not hash to the verdict digest the row names",
            rel_path(verdict)
        ));
    }
    let parsed = gob_lock::Verdict::from_json(&doc)
        .map_err(|e| format!("the stored verdict is not a verdict document: {e}"))?;
    if parsed.decision != gob_lock::Decision::Approved {
        return Err("the stored verdict does not approve".to_owned());
    }
    Ok(())
}

/// The decision of the stored verdict named by `verdict`, when it is kept, hashes to `verdict` and
/// parses; `None` otherwise. A `dual` subject reads a stored rejection as a vote against.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
#[must_use]
pub fn stored_decision(
    verdict: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Option<gob_lock::Decision> {
    let doc = read(&rel_path(verdict))?;
    if digest(doc.trim()) != verdict && digest(&doc) != verdict {
        return None;
    }
    gob_lock::Verdict::from_json(&doc).ok().map(|v| v.decision)
}

/// Whether a row meets tier `review` by an agent: the one liveness check frob-ack (DRIFT006), grimble
/// (CAP005) and `frob land` (through the check) share.
///
/// `reviewer` must be `agent:NAME` with NAME in `listed` (the base ref's list), `subject` (the row's `reviewed` digest) must be
/// set, and `verdict` must name a stored approving document. With `require_verdict` off, a row with
/// no `verdict` is the legacy digest-only row and still meets the tier.
///
/// # Errors
///
/// What is missing, for a message.
// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
pub fn row_meets_review(
    reviewer: Option<&str>,
    subject: Option<&str>,
    verdict: Option<&str>,
    listed: &[String],
    require_verdict: bool,
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<(), String> {
    let name = reviewer
        .and_then(|r| r.strip_prefix(gob_lock::AGENT_PREFIX))
        .ok_or_else(|| {
            "the row records no reviewer: a self-ack does not meet tier `review`".to_owned()
        })?;
    if !listed.iter().any(|n| n == name) {
        return Err(format!("`{name}` is not a listed reviewer agent"));
    }
    if subject.is_none_or(str::is_empty) {
        return Err("the row records no reviewed digest".to_owned());
    }
    match verdict.filter(|v| !v.is_empty()) {
        Some(v) => verdict_stands(v, read),
        None if require_verdict => Err(
            "the row has no stored verdict (a digest-only review); rerun `frob ack ... --review` or `--reviewer NAME --verdict FILE`"
                .to_owned(),
        ),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = r#"{"packet":"p","restated":"r","decision":"approved","answers":[]}"#;

    /// The stored-verdict reader for `doc` under its own digest.
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn stored(doc: &str) -> impl Fn(&str) -> Option<String> + '_ {
        let d = digest(doc);
        move |p: &str| (p == rel_path(&d)).then(|| doc.to_owned())
    }

    /// Whether a row by the listed `agent:rev` with verdict `v` meets review.
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn meets(v: Option<&str>, required: bool, read: &dyn Fn(&str) -> Option<String>) -> bool {
        let listed = vec!["rev".to_owned()];
        row_meets_review(Some("agent:rev"), Some("s"), v, &listed, required, read).is_ok()
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-review/src/store.rs::row_meets_review
    #[test]
    fn a_verdict_row_meets_review_and_a_digest_only_row_does_not_when_required() {
        let d = digest(DOC);
        let read = stored(DOC);
        assert!(meets(Some(&d), true, &read));
        assert!(!meets(None, true, &read));
        assert!(meets(None, false, &read));
        assert!(!meets(Some(&d), true, &|_: &str| None));
        assert!(!meets(Some("0000"), true, &read));
    }

    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    // frob:tests crates/gob-review/src/store.rs::stored_decision
    #[test]
    fn a_stored_decision_is_read_only_from_a_document_that_hashes_to_its_name() {
        let rejected = DOC.replace("approved", "rejected");
        let d = digest(&rejected);
        assert_eq!(
            stored_decision(&d, &stored(&rejected)),
            Some(gob_lock::Decision::Rejected)
        );
        assert_eq!(stored_decision(&d, &stored(DOC)), None);
        assert_eq!(stored_decision(&d, &|_: &str| None), None);
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-review/src/store.rs::row_meets_review
    #[test]
    fn a_stored_rejection_does_not_meet_review() {
        let rejected = DOC.replace("approved", "rejected");
        assert!(!meets(Some(&digest(&rejected)), true, &stored(&rejected)));
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-review/src/store.rs::row_meets_review
    #[test]
    fn a_row_without_a_listed_reviewer_does_not_meet_review() {
        let listed = vec!["rev".to_owned()];
        let d = digest(DOC);
        let read = stored(DOC);
        for who in [None, Some("agent:other")] {
            let r = row_meets_review(who, Some("s"), Some(&d), &listed, true, &read);
            assert!(r.is_err(), "{who:?}");
        }
    }
}
