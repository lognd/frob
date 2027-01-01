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
    /// It is a measured record that failed (rule M5): only a later measured pass replaces it.
    pub failing: bool,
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
pub(crate) fn newest_per_criterion(
    ledger: &Ledger,
    id: TicketId,
) -> EvResult<BTreeMap<usize, Newest>> {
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
            failing: r.class() == EvidenceClass::Measured && r.passed == Some(false),
        };
        for now in ledger
            .criteria_now(id, event, &r.accepts)?
            .into_iter()
            .flatten()
        {
            if !holds_failure(latest.get(&now), &newest) {
                latest.insert(now, newest);
            }
        }
    }
    Ok(latest)
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// Rule M5: a failing measured record stays the newest until a measured pass; a landed or attested one never overrides it.
#[allow(clippy::trivially_copy_pass_by_ref)] // callers hold the records by reference
fn holds_failure(prev: Option<&Newest>, new: &Newest) -> bool {
    let measured_pass = new.class == EvidenceClass::Measured && !new.failing;
    prev.is_some_and(|p| p.failing) && !measured_pass && !new.failing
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

    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    /// Forget the evidence of `criteria` (1-based): deferred records bind nothing, so no class is judged for them yet.
    pub fn skip(&mut self, criteria: &[usize]) {
        for n in criteria {
            self.newest.remove(n);
        }
    }

    // frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
    /// The strictest type and points of the ticket, from its history or else its front matter.
    fn strict_of(&self, front: &frob_ledger::model::Frontmatter) -> Strictest {
        self.strictest.unwrap_or(Strictest {
            ty: front.ty,
            points: front.points.map(frob_ledger::model::Points::get),
        })
    }

    // frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
    /// The criteria (1-based) whose floor a `commit` record (class `landed`) can meet: what host land binds its record to.
    pub fn landed_criteria(&self, front: &frob_ledger::model::Frontmatter) -> Vec<usize> {
        let strict = self.strict_of(front);
        let reachable = |text: &str| {
            let form = form_of(text, front.flavour.as_deref());
            floor(strict, form, self.landed_max_points) <= EvidenceClass::Landed
        };
        (1..=front.acceptance.len())
            .filter(|n| reachable(&front.acceptance[n - 1].text))
            .collect()
    }

    // frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
    /// The criteria (1-based, with their text) whose floor is above `landed`: what a `commit` record cannot meet, with the class each needs.
    pub fn above_landed(
        &self,
        front: &frob_ledger::model::Frontmatter,
    ) -> Vec<(usize, String, EvidenceClass)> {
        let strict = self.strict_of(front);
        let mut out = Vec::new();
        for (i, a) in front.acceptance.iter().enumerate() {
            let form = form_of(&a.text, front.flavour.as_deref());
            let need = floor(strict, form, self.landed_max_points);
            if need > EvidenceClass::Landed {
                out.push((i + 1, a.text.clone(), need));
            }
        }
        out
    }

    // frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
    /// The class criterion `n` (1-based) counts as, or `None` when nothing is bound to it.
    ///
    /// Rule A5: an attestation never meets a numeric criterion's `measured` floor; a reviewer agent's never stands in for `measured` at all; a human's (`by` not `agent:`) does on a non-numeric criterion (tickets.md section 6).
    fn effective(&self, n: usize, form: Form) -> Option<EvidenceClass> {
        let newest = self.newest.get(&n)?;
        if newest.failing {
            return Some(EvidenceClass::Waived);
        }
        let human_attested = newest.class == EvidenceClass::Attested && !newest.reviewer;
        Some(
            if newest.reviewer && form == Form::Numeric && newest.class > EvidenceClass::Landed {
                EvidenceClass::Landed
            } else if human_attested && form != Form::Numeric {
                EvidenceClass::Measured
            } else {
                newest.class
            },
        )
    }

    // frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
    /// Refuse a bound criterion whose class is under its floor, naming each with the class it needs and the command that gets it.
    ///
    /// # Errors
    ///
    /// The [`GuardFailure`] `E-DONE-CLASS-LOW`.
    pub fn check(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        let front = &cx.ticket.front;
        let strict = self.strict_of(front);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn floors(class: EvidenceClass, reviewer: bool) -> ClassFloors {
        ClassFloors {
            newest: BTreeMap::from([(
                1,
                Newest {
                    class,
                    reviewer,
                    failing: false,
                },
            )]),
            strictest: None,
            landed_max_points: 2,
        }
    }

    // frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
    // frob:tests effective
    #[test]
    fn a_human_attestation_meets_measured_on_a_non_numeric_criterion_only() {
        use EvidenceClass::{Attested, Measured};
        let human = floors(Attested, false);
        assert_eq!(human.effective(1, Form::Free), Some(Measured));
        assert_eq!(human.effective(1, Form::Gwt), Some(Measured));
        assert_eq!(human.effective(1, Form::Numeric), Some(Attested));
        assert!(human.effective(1, Form::Numeric) < Some(Measured));
    }

    // frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
    // frob:tests effective
    #[test]
    fn a_reviewer_agent_attestation_never_meets_measured() {
        use EvidenceClass::{Attested, Landed};
        let agent = floors(Attested, true);
        assert_eq!(agent.effective(1, Form::Free), Some(Attested));
        assert_eq!(agent.effective(1, Form::Gwt), Some(Attested));
        assert_eq!(agent.effective(1, Form::Numeric), Some(Landed));
        assert_eq!(agent.effective(2, Form::Free), None);
    }

    // frob:tests crates/frob-evidence/src/class_low.rs::ClassFloors.skip
    #[test]
    fn skip_forgets_only_the_named_criteria() {
        let mut f = floors(EvidenceClass::Measured, false);
        f.newest.insert(
            2,
            Newest {
                class: EvidenceClass::Landed,
                reviewer: false,
                failing: false,
            },
        );
        f.skip(&[1, 9]);
        assert_eq!(f.effective(1, Form::Free), None);
        assert_eq!(f.effective(2, Form::Free), Some(EvidenceClass::Landed));
    }

    // frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
    // frob:tests holds_failure
    #[test]
    fn a_failing_measured_record_holds_against_landed_and_attested_until_a_measured_pass() {
        use EvidenceClass::{Attested, Landed, Measured};
        let new = |class, failing| Newest {
            class,
            reviewer: false,
            failing,
        };
        let failed = new(Measured, true);
        assert!(holds_failure(Some(&failed), &new(Landed, false)));
        assert!(holds_failure(Some(&failed), &new(Attested, false)));
        assert!(!holds_failure(Some(&failed), &new(Measured, false)));
        assert!(!holds_failure(Some(&failed), &new(Measured, true)));
        assert!(!holds_failure(
            Some(&new(Measured, false)),
            &new(Landed, false)
        ));
        assert!(!holds_failure(None, &new(Landed, false)));
    }

    // frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
    // frob:tests effective
    #[test]
    fn a_failing_measured_criterion_is_under_every_floor() {
        let mut f = floors(EvidenceClass::Measured, false);
        f.newest.get_mut(&1).expect("one").failing = true;
        assert_eq!(f.effective(1, Form::Free), Some(EvidenceClass::Waived));
    }

    // frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
    // frob:tests effective
    #[test]
    fn a_landed_floor_is_unchanged() {
        let landed = floors(EvidenceClass::Landed, false);
        assert_eq!(landed.effective(1, Form::Gwt), Some(EvidenceClass::Landed));
    }

    // frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
    // frob:tests effective
    #[test]
    fn a_measured_floor_is_unchanged() {
        let measured = floors(EvidenceClass::Measured, false);
        assert_eq!(
            measured.effective(1, Form::Numeric),
            Some(EvidenceClass::Measured)
        );
    }
}
