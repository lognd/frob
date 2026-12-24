//! `E-DONE-CLASS-LOW`: a bound criterion whose evidence class is under its floor (evidence-classes.md section 3.3).
// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C

use std::collections::BTreeMap;

use frob_ledger::guards::{CloseContext, GuardFailure};
use frob_ledger::{EventId, Ledger, TicketId};

use crate::error::{EvidenceError, Result as EvResult};
use crate::floor::{Form, Strictest, floor, form_of, strictest_since_triage};
use crate::record::{EvidenceClass, Provider};

/// Stable code of a criterion whose newest evidence is of a lower class than its floor.
pub const CODE_CLASS_LOW: &str = "E-DONE-CLASS-LOW";

/// The newest evidence of one criterion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Newest {
    /// Its class.
    pub class: EvidenceClass,
    /// It is an attestation by a reviewer agent (`agent:NAME`), which never stands in for a measurement (rule A5).
    pub reviewer: bool,
}

/// What `E-DONE-CLASS-LOW` needs to judge one ticket.
#[derive(Debug, Clone)]
pub struct ClassFloors {
    newest: BTreeMap<usize, Newest>,
    strictest: Option<Strictest>,
    landed_max_points: u32,
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// The newest evidence per criterion (1-based, numbered now), read through the acceptance remap.
fn newest_per_criterion(ledger: &Ledger, id: TicketId) -> EvResult<BTreeMap<usize, Newest>> {
    let mut latest = BTreeMap::new();
    for stored in crate::events::list(ledger, id)? {
        let event: EventId = stored
            .event
            .parse()
            .map_err(|e: frob_ledger::id::ParseIdError| EvidenceError::Malformed(e.to_string()))?;
        let r = &stored.record;
        let reviewer = r.provider == Provider::Attestation
            && r.attestation
                .as_ref()
                .is_some_and(|a| a.by.starts_with("agent:"));
        let newest = Newest {
            class: r.class(),
            reviewer,
        };
        for now in ledger
            .criteria_now(id, event, &r.accepts)?
            .into_iter()
            .flatten()
        {
            latest.insert(now, newest);
        }
    }
    Ok(latest)
}

impl ClassFloors {
    // frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
    /// Read the ticket's evidence and its type and points history from `ledger`.
    ///
    /// # Errors
    ///
    /// Ledger, git or format failures.
    pub fn read(ledger: &Ledger, id: TicketId, landed_max_points: u32) -> EvResult<Self> {
        Ok(Self {
            newest: newest_per_criterion(ledger, id)?,
            strictest: strictest_since_triage(&ledger.events(id)?),
            landed_max_points,
        })
    }

    // frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
    /// The class criterion `n` (1-based) counts as, or `None` when nothing is bound to it.
    ///
    /// A reviewer agent's attestation on a numeric criterion counts as `landed` (A5), so it can never meet the `measured` floor even if the table is reconfigured.
    fn effective(&self, n: usize, form: Form) -> Option<EvidenceClass> {
        let newest = self.newest.get(&n)?;
        let demote =
            newest.reviewer && form == Form::Numeric && newest.class > EvidenceClass::Landed;
        Some(if demote {
            EvidenceClass::Landed
        } else {
            newest.class
        })
    }

    // frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
    /// Refuse a bound criterion whose class is under its floor, naming each with the class it needs and the command that gets it.
    ///
    /// # Errors
    ///
    /// The [`GuardFailure`] `E-DONE-CLASS-LOW`.
    pub fn check(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        let front = &cx.ticket.front;
        let strict = self.strictest.unwrap_or(Strictest {
            ty: front.ty,
            points: front.points.map(|p| p.get()),
        });
        let mut low = Vec::new();
        for (i, a) in front.acceptance.iter().enumerate() {
            let form = form_of(&a.text, front.flavour.as_deref());
            let need = floor(strict, form, self.landed_max_points);
            if let Some(have) = self.effective(i + 1, form).filter(|h| *h < need) {
                low.push(Low {
                    n: i + 1,
                    text: a.text.clone(),
                    form,
                    have,
                    need,
                });
            }
        }
        if low.is_empty() {
            return Ok(());
        }
        tracing::warn!(handle = %cx.handle, count = low.len(), "refusing close: evidence class under its floor");
        Err(refusal(cx.handle, strict, &low))
    }
}

/// One criterion under its floor.
struct Low {
    n: usize,
    text: String,
    form: Form,
    have: EvidenceClass,
    need: EvidenceClass,
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// The command that records evidence of class `need` for criterion `n` of `handle`.
fn how_to(handle: &str, need: EvidenceClass, n: usize) -> String {
    match need {
        EvidenceClass::Measured => format!(
            "run the named tests with `frob test run`, then frob ticket evidence add {handle} --provider nextest --ref <test filter> --accepts {n} \
             (a `command` record counts only with an executed-test count from an `[evidence] report_fields` entry)"
        ),
        EvidenceClass::Attested => format!(
            "frob ticket evidence add {handle} --provider attestation --statement <what you checked> --fact <cite> --accepts {n} \
             (a listed human at a terminal, or --review for the listed reviewer agent)"
        ),
        _ => format!("frob ticket evidence add {handle} --provider commit --accepts {n}"),
    }
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
fn refusal(handle: &str, strict: Strictest, low: &[Low]) -> GuardFailure {
    let list: Vec<String> = low
        .iter()
        .map(|l| {
            format!(
                "{}. {} ({} criterion has `{}`, needs `{}`)",
                l.n,
                l.text,
                l.form.as_str(),
                l.have,
                l.need
            )
        })
        .collect();
    let steps: Vec<String> = low.iter().map(|l| how_to(handle, l.need, l.n)).collect();
    let points = strict
        .points
        .map_or("unpointed".to_owned(), |p| format!("{p} points"));
    GuardFailure {
        code: CODE_CLASS_LOW.to_owned(),
        message: format!(
            "closing {handle} needs stronger evidence: the floor reads the strictest type and points since triage ({}, {points}); {}",
            strict.ty.as_str(),
            list.join("; ")
        ),
        remedy: Some(format!(
            "{}; or, audited, frob ticket close {handle} --outcome done --no-evidence --reason <why>; \
             the floors are `[pm.evidence]` in frob.toml (see docs/design/frob/evidence-classes.md section 3.3)",
            steps.join("; ")
        )),
    }
}
