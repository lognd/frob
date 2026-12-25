//! Evidence floors: the least class each criterion needs (evidence-classes.md section 3.3).
//!
//! The floor is a table of ticket type by criterion form. The type and the points it reads are the strictest the ticket has had since it left triage, so retyping or re-pointing a ticket lowers nothing.
// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C

use frob_ledger::event::EventBody;
use frob_ledger::model::{Category, TicketType};

use crate::record::EvidenceClass;

/// The shape of a criterion, which picks the column of the floor table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Plain prose.
    Free,
    /// Given/When/Then.
    Gwt,
    /// A comparison with a number: only a measurement answers it.
    Numeric,
}

impl Form {
    /// The name shown in refusals.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Free => "free-form",
            Self::Gwt => "Given/When/Then",
            Self::Numeric => "numeric",
        }
    }
}

/// Flavour of a ticket whose every criterion is a measured target (PM025).
const OBJECTIVE_FLAVOUR: &str = "quality_objective";

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// The form of criterion `text`; every criterion of a quality objective is numeric.
pub fn form_of(text: &str, objective_flavour: Option<&str>) -> Form {
    if objective_flavour == Some(OBJECTIVE_FLAVOUR) || states_number(text) {
        Form::Numeric
    } else if crate::done::is_gwt(text) {
        Form::Gwt
    } else {
        Form::Free
    }
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// Whether `text` compares something with a number: `<=`, `>=`, `<`, `>`, "at most", "at least", "within" before a digit, or a percentage.
pub fn states_number(text: &str) -> bool {
    let lower = text.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let digit_after = |from: usize| {
        chars
            .get(from..)
            .unwrap_or_default()
            .iter()
            .find(|c| !c.is_whitespace())
            .is_some_and(char::is_ascii_digit)
    };
    let operator = chars
        .iter()
        .enumerate()
        .any(|(i, c)| matches!(c, '<' | '>') && (digit_after(i + 1) || digit_after(i + 2)));
    let percent = chars
        .windows(2)
        .any(|w| w[0].is_ascii_digit() && w[1] == '%');
    let phrase = ["at most", "at least", "within"].iter().any(|p| {
        lower
            .match_indices(p)
            .any(|(at, _)| digit_after(lower[..at].chars().count() + p.chars().count()))
    });
    operator || percent || phrase
}

/// The strictest type and points a ticket has had since triage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strictest {
    /// The type with the lowest tier held since triage.
    pub ty: TicketType,
    /// The largest points held since triage; `None` when it never had any.
    pub points: Option<u8>,
}

/// The floor tier of a type: 0 bug-like, 1 story, 2 task-like, 3 the rest (lower is stricter).
const fn tier(ty: TicketType) -> u8 {
    match ty {
        TicketType::Bug | TicketType::Incident | TicketType::Security => 0,
        TicketType::Story => 1,
        TicketType::Task | TicketType::Invariant => 2,
        _ => 3,
    }
}

impl Strictest {
    fn fold_type(&mut self, ty: TicketType) {
        if tier(ty) < tier(self.ty) {
            self.ty = ty;
        }
    }

    fn fold_points(&mut self, points: Option<u8>) {
        self.points = self.points.max(points);
    }
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// The strictest type and points in `events` from the moment the ticket left triage (from creation when it never sat there), or `None` without a `create` event.
pub fn strictest_since_triage(events: &[frob_ledger::event::Event]) -> Option<Strictest> {
    let mut cur: Option<Strictest> = None;
    let mut now: Option<(TicketType, Option<u8>)> = None;
    let mut open = false;
    for event in events {
        match &event.body {
            EventBody::Create(c) => {
                now = Some((c.ty, c.points.map(frob_ledger::model::Points::get)));
                open = c.category != Category::Triage;
            }
            EventBody::Transition(t) if t.from == Category::Triage => open = true,
            EventBody::Field(f) => {
                let Some((ty, pts)) = now.as_mut() else {
                    continue;
                };
                match f.field.as_str() {
                    "type" => {
                        *ty = f
                            .new
                            .as_ref()
                            .and_then(toml::Value::as_str)
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(*ty);
                    }
                    "points" => {
                        *pts = f
                            .new
                            .as_ref()
                            .and_then(toml::Value::as_integer)
                            .and_then(|n| u8::try_from(n).ok());
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        if let (true, Some((ty, pts))) = (open, now) {
            let s = cur.get_or_insert(Strictest { ty, points: None });
            s.fold_type(ty);
            s.fold_points(pts);
        }
    }
    tracing::debug!(strictest = ?cur, "strictest type and points since triage");
    cur
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
/// The least class a `form` criterion of a ticket whose strictest state is `s` needs; `landed_max_points` is `[pm.evidence] landed_max_points`.
pub fn floor(s: Strictest, form: Form, landed_max_points: u32) -> EvidenceClass {
    use EvidenceClass::{Attested, Landed, Measured};
    if form == Form::Numeric {
        return Measured;
    }
    let small = s.points.is_some_and(|p| u32::from(p) <= landed_max_points);
    match (tier(s.ty), form, small) {
        (0, _, _) | (1, Form::Gwt, _) | (2, Form::Gwt, false) => Measured,
        (1, _, _) | (2, Form::Free, false) | (2, Form::Gwt, true) => Attested,
        _ => Landed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(ty: TicketType, points: Option<u8>) -> Strictest {
        Strictest { ty, points }
    }

    #[test]
    fn the_table_is_four_rows_by_three_columns() {
        use EvidenceClass::{Attested as A, Landed as L, Measured as M};
        let bug = s(TicketType::Bug, Some(1));
        let story = s(TicketType::Story, Some(1));
        let small = s(TicketType::Task, Some(2));
        let big = s(TicketType::Invariant, Some(3));
        let unpointed = s(TicketType::Task, None);
        let chore = s(TicketType::Chore, None);
        let rows = [
            (bug, [M, M, M]),
            (story, [A, M, M]),
            (small, [L, A, M]),
            (big, [A, M, M]),
            (unpointed, [A, M, M]),
            (chore, [L, L, M]),
        ];
        for (st, want) in rows {
            let got = [Form::Free, Form::Gwt, Form::Numeric].map(|f| floor(st, f, 2));
            assert_eq!(got, want, "{st:?}");
        }
        assert_eq!(
            floor(small, Form::Free, 0),
            A,
            "0 lets no task close on landed"
        );
    }

    #[test]
    fn numbers_are_spotted_by_operator_phrase_and_percentage() {
        for yes in [
            "p99 <= 50ms",
            "latency < 3 s",
            "at most 5 retries",
            "within 10 ms",
            "coverage 90%",
            "a > 2",
        ] {
            assert!(states_number(yes), "{yes}");
        }
        for no in [
            "the widget works",
            "a -> b",
            "at least one test",
            "given x when y then z",
        ] {
            assert!(!states_number(no), "{no}");
        }
        assert_eq!(form_of("x", Some("quality_objective")), Form::Numeric);
        assert_eq!(form_of("Given a, when b, then c", None), Form::Gwt);
    }

    fn event(body: EventBody) -> frob_ledger::event::Event {
        let at = "2026-11-01T00:00:00Z".parse().expect("stamp");
        frob_ledger::event::Event::new(at, "t", body)
    }

    fn create(ty: TicketType, cat: Category, points: u8) -> EventBody {
        use frob_ledger::event::CreateData;
        EventBody::Create(Box::new(CreateData {
            title: "t".into(),
            ty,
            category: cat,
            priority: frob_ledger::model::Priority::Medium,
            class: frob_ledger::model::Class::Standard,
            due: None,
            flavour: None,
            points: Some(frob_ledger::model::Points::new(points).expect("points")),
            parent: None,
            assignee: None,
            persona: None,
            capability: None,
            outcome_text: None,
            idempotency_key: None,
            aliases: vec![],
            implements: vec![],
            labels: vec![],
            scope: vec![],
            acceptance: vec![],
            body: String::new(),
            links: vec![],
        }))
    }

    fn field(name: &str, new: toml::Value) -> EventBody {
        EventBody::Field(frob_ledger::event::FieldChange {
            field: name.into(),
            old: None,
            new: Some(new),
            reason: None,
            moved: None,
        })
    }

    #[test]
    fn retyping_and_re_pointing_after_triage_lowers_nothing() {
        let events = [
            event(create(TicketType::Bug, Category::Todo, 5)),
            event(field("type", "chore".into())),
            event(field("points", 1.into())),
        ];
        let got = strictest_since_triage(&events).expect("create seen");
        assert_eq!(got, s(TicketType::Bug, Some(5)));
    }

    #[test]
    fn changes_made_while_in_triage_do_not_count() {
        let left = frob_ledger::event::TransitionData {
            from: Category::Triage,
            to: Category::Todo,
            outcome: None,
            reason: None,
        };
        let events = [
            event(create(TicketType::Bug, Category::Triage, 8)),
            event(field("type", "task".into())),
            event(field("points", 2.into())),
            event(EventBody::Transition(left)),
            event(field("points", 1.into())),
        ];
        let got = strictest_since_triage(&events).expect("create seen");
        assert_eq!(got, s(TicketType::Task, Some(2)));
    }
}
