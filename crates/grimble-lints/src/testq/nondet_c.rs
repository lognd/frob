//! `TESTQ002` for C and C++ tests: sleeps, clock reads and unseeded random sources.
//!
//! A call to a function the file itself defines (`rand`, `clock`, `sleep` of a test double) is the
//! file's own and never a hit. `srand` anywhere in the test seeds the generator and quiets `rand`.

// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ

use tree_sitter::Node;

use super::ctx::{Callee, Ctx};
use super::nondet::{Class, Hit, visit};
use crate::syntax::text;

/// The class of a call to `e`, when it is nondeterministic.
fn call_class(e: &[String]) -> Option<Class> {
    let last = e.last()?.as_str();
    if matches!(
        last,
        "sleep"
            | "usleep"
            | "nanosleep"
            | "Sleep"
            | "SleepEx"
            | "thrd_sleep"
            | "sleep_for"
            | "sleep_until"
    ) {
        return Some(Class::Sleep);
    }
    if matches!(
        last,
        "time"
            | "clock"
            | "gettimeofday"
            | "clock_gettime"
            | "timespec_get"
            | "GetTickCount"
            | "GetTickCount64"
            | "QueryPerformanceCounter"
            | "GetSystemTime"
            | "GetSystemTimeAsFileTime"
    ) {
        return Some(Class::Clock);
    }
    let clock_type = e.len() >= 2
        && matches!(
            e[e.len() - 2].as_str(),
            "system_clock" | "steady_clock" | "high_resolution_clock" | "file_clock" | "utc_clock"
        );
    if clock_type && last == "now" {
        return Some(Class::Clock);
    }
    matches!(
        last,
        "rand"
            | "random"
            | "rand_r"
            | "drand48"
            | "lrand48"
            | "mrand48"
            | "arc4random"
            | "arc4random_uniform"
            | "getrandom"
            | "rand_s"
    )
    .then_some(Class::Rng)
}

fn is_seed(e: &[String]) -> bool {
    e.last()
        .is_some_and(|l| matches!(l.as_str(), "srand" | "srandom" | "srand48" | "seed"))
}

/// A delay of zero: a yield, not a wait.
fn zero_delay(cx: &Ctx<'_>, call: Node<'_>) -> bool {
    call.child_by_field_name("arguments")
        .is_some_and(|a| text(a, cx.src).trim_matches(['(', ')', ' ']) == "0")
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// Every call expression under `body` whose callee resolves.
fn callees_in<'t>(cx: &Ctx<'t>, body: Node<'t>) -> Vec<Callee<'t>> {
    let mut calls = Vec::new();
    visit(body, &mut |n| {
        if n.kind() == "call_expression"
            && let Some(c) = cx.callee(n)
        {
            calls.push(c);
        }
    });
    calls
}

/// Every nondeterministic call in the function `func`.
// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
pub(super) fn find<'t>(cx: &Ctx<'t>, func: Node<'t>) -> Vec<Hit<'t>> {
    let Some(body) = func.child_by_field_name("body") else {
        return Vec::new();
    };
    let calls = callees_in(cx, body);
    let seeded = calls.iter().any(|c| is_seed(&c.segs));
    let mut hits = Vec::new();
    for c in &calls {
        if c.method || (c.segs.len() == 1 && cx.defs.contains_key(&c.segs[0])) {
            continue;
        }
        let Some(class) = call_class(&c.segs) else {
            continue;
        };
        let exempt = match class {
            Class::Sleep => zero_delay(cx, c.node),
            Class::Clock => false,
            Class::Rng => seeded,
        };
        if !exempt {
            hits.push(Hit {
                node: c.node,
                detail: c.segs.join("::"),
            });
        }
    }
    hits
}
