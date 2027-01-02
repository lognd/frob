//! `explain claim NAME`: the members of one `where` claim, read from the model and from the check's findings.
//!
//! The pure page is `grimble_model::explain_view::claim`; this file is the effect that runs the check and turns its
//! member findings into the verdicts the page folds.

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW

use std::path::Path;

use gob_cli::CliError;
use gob_rules::{Finding, Severity};
use grimble_model::explain_view::MemberVerdict;

/// True when the `where` claim anchor `parent` (`claim/layers.crate_fence`) is the claim `name` (full or last segment).
fn is_claim(parent: &str, name: &str) -> bool {
    let full = parent.strip_prefix("claim/").unwrap_or(parent);
    full == name || full.rsplit('.').next() == Some(name)
}

/// The verdict of one member finding of the claim `name`, or `None` when it is no member of that claim.
fn verdict_of(f: &Finding, name: &str, accepted: bool) -> Option<MemberVerdict> {
    let member = f.member.as_ref().filter(|m| is_claim(&m.parent, name))?;
    Some(MemberVerdict {
        name: gob_product::claim_fold::member_name(&member.parent, None, &f.message)?,
        refuted: f.severity == Severity::Error,
        root: member.root.clone(),
        reason: gob_product::claim_fold::reason_of(&f.message),
        accepted,
    })
}

/// The verdicts of every member of the claim `name`: the standing findings, then the ones an `accept` parked.
fn verdicts(run: &grimble_check::GrimbleRun, name: &str) -> Vec<MemberVerdict> {
    let standing = run.report.findings.iter().map(|f| (f, false));
    let parked = run.report.suppressed.iter().map(|(f, _)| (f, true));
    standing
        .chain(parked)
        .filter_map(|(f, accepted)| verdict_of(f, name, accepted))
        .collect()
}

/// True when a removal of members of the claim `name` waits for its `claim:NAME` approval.
fn approval_pending(b: &grimble_bind::Binding, name: &str) -> bool {
    b.flows.iter().any(|p| {
        p.subject
            .strip_prefix(grimble_bind::claim_approval::PREFIX)
            .is_some_and(|s| is_claim(s, name))
    })
}

/// `explain claim NAME`: the page of the `where` claim, or a usage error naming how to find one.
pub(crate) fn rows(root: &Path, name: &str) -> Result<Vec<String>, CliError> {
    let files = grimble_check::read_repo_models(root).map_err(crate::workspace::check_error)?;
    let unknown = || {
        CliError::Usage(format!(
            "no `where` claim named `{name}` in the model; a `where` claim reads `claim NAME {{ never A: I depends on B: I where attr K of A <= attr K of B; }}`, see `grimble explain where`"
        ))
    };
    grimble_model::explain_view::claim(&files, name, &[], false).ok_or_else(unknown)?;
    let options = grimble_check::CheckOptions {
        skip_telemetry: true,
        ..grimble_check::CheckOptions::default()
    };
    let run = grimble_check::run(root, &options).map_err(crate::workspace::check_error)?;
    let bound = grimble_check::bind_repo(root).map_err(crate::workspace::check_error)?;
    grimble_model::explain_view::claim(
        &files,
        name,
        &verdicts(&run, name),
        approval_pending(&bound, name),
    )
    .ok_or_else(unknown)
}
