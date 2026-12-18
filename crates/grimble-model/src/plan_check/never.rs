//! The top-level `never ACTOR uses STEP, ...;` item (language-v3-exploration.md 4).
//!
//! It says what the actor-body clause `never uses STEP;` says, with the actor named. The plan
//! index adds its steps to the actor, so PLAN071 and PLAN073 judge both spellings alike; what is
//! left here is the actor, which no actor body names: an actor that resolves to nothing is
//! MDL006, so a prohibition that binds nobody never passes silently.

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2

use super::{Tables, find};

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
/// MDL006 for each top-level `never` whose actor is not declared (silent when the model is degraded).
pub(super) fn top_never_checks(t: &mut Tables<'_>, degraded: bool) {
    if degraded {
        return;
    }
    let items = std::mem::take(&mut t.top_never_list);
    for (rec, n) in &items {
        if find(&t.actors, &rec.ctx, &n.actor).is_none() {
            let msg = format!("`{}` does not resolve to an actor", n.actor.written());
            t.raise("MDL006", rec, n.actor.span, msg);
        }
    }
    t.top_never_list = items;
}
