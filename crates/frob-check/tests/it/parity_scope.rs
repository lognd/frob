//! Parity of the native `SCOPE001` (`frob-lease`) with its GRL form under `packs/std/ported` over the same
//! diff, lease and shared-file inputs, through `frob_check::parity` (GRL v2 slice S12, config-table family).

// frob:ticket 01MADZH4C96BHVCPH4Z5YFX2MW

use frob_check::parity::{Observed, diff, grl_side_observed, observe_lines};
use frob_lease::{Holder, Lease, LeaseConfig, LeaseStore, scope001};
use frob_ledger::TicketId;
use gob_git::RelPath;
use gob_plan::catalog::{Column, FieldType};
use gob_plan::exec::Scalar;
use gob_plan::exec::relations::{SideData, SideTable};

use super::parity::ledger_for;

const GRL_SCOPE001: &str = include_str!("../../../../packs/std/ported/SCOPE001.grl");

/// A lease over `globs`, held in a scratch store.
// frob:ticket 01MADZH4C96BHVCPH4Z5YFX2MW
fn lease(globs: &[&str]) -> (tempfile::TempDir, Lease) {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = LeaseStore::open_at(
        &dir.path().join(".git"),
        dir.path().to_path_buf(),
        LeaseConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    )
    .expect("store");
    let holder = Holder {
        actor: "a".to_owned(),
        worktree: dir.path().to_path_buf(),
    };
    let scope: Vec<String> = globs.iter().map(|g| (*g).to_owned()).collect();
    let lease = store
        .acquire(TicketId::mint(), &holder, &scope)
        .expect("acquire")
        .lease;
    (dir, lease)
}

// frob:ticket 01MADZH4C96BHVCPH4Z5YFX2MW
fn text(s: &str) -> Scalar {
    Scalar::Str(s.to_owned())
}

// frob:ticket 01MADZH4C96BHVCPH4Z5YFX2MW
fn col(name: &str) -> Column {
    Column {
        name: name.to_owned(),
        ty: FieldType::Str,
    }
}

/// The side tables the GRL rule reads for `diff`, lease `globs` and `shared` files.
// frob:ticket 01MADZH4C96BHVCPH4Z5YFX2MW
fn side(diff_paths: &[&str], globs: &[&str], shared: &[&str]) -> SideData {
    let rows = |items: &[&str], extra: Option<&str>| -> Vec<Vec<Scalar>> {
        items
            .iter()
            .map(|i| {
                let mut r = vec![text(i)];
                r.extend(extra.map(text));
                r
            })
            .collect()
    };
    let mut side = SideData::new();
    let tables = [
        (
            "diff.changed",
            vec![col("path"), col("status")],
            rows(diff_paths, Some("modified")),
        ),
        ("lease.globs", vec![col("glob")], rows(globs, None)),
        (
            "lease.ticket",
            vec![col("id"), col("handle")],
            vec![vec![text("01TICKET"), text("~T")]],
        ),
        (
            "config.lease.shared_files",
            vec![col("value")],
            rows(shared, None),
        ),
    ];
    for (name, columns, data) in tables {
        side.insert(name, SideTable::new(columns, data))
            .expect("table fits");
    }
    side
}

/// The native observations of `SCOPE001` over a lease on `globs`, the `diff_paths` and `shared` files.
// frob:ticket 01MADZH4C96BHVCPH4Z5YFX2MW
fn native(diff_paths: &[&str], globs: &[&str], shared: &[&str]) -> Vec<Observed> {
    let (_dir, lease) = lease(globs);
    let paths: Vec<RelPath> = diff_paths
        .iter()
        .map(|p| RelPath::new(*p).expect("relpath"))
        .collect();
    let shared: Vec<String> = shared.iter().map(|s| (*s).to_owned()).collect();
    let findings = scope001(&paths, &lease, &shared);
    // A finding carries no span, so the path is the head of its message.
    let found: Vec<(&str, u32)> = findings
        .iter()
        .map(|f| {
            let head = f.message.split(" is outside the scope lease").next();
            (head.expect("message names the path"), 0)
        })
        .collect();
    observe_lines("SCOPE001", &found)
}

/// Assert native and GRL agree on `SCOPE001` for the inputs, and that the native rule fires `fires` times.
// frob:ticket 01MADZH4C96BHVCPH4Z5YFX2MW
fn agree(diff_paths: &[&str], globs: &[&str], shared: &[&str], fires: usize) {
    let n = native(diff_paths, globs, shared);
    let g = grl_side_observed(
        "SCOPE001",
        "SCOPE001.grl",
        GRL_SCOPE001,
        side(diff_paths, globs, shared),
        ("diff.changed", diff_paths),
    )
    .expect("GRL runs");
    assert_eq!(n.len(), fires, "native SCOPE001 findings: {n:?}");
    let sources: Vec<(&str, &str)> = diff_paths.iter().map(|p| (*p, "")).collect();
    diff(&n, &g).assert_agrees(&ledger_for("SCOPE001", &sources));
}

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn scope001_agrees_on_inside_outside_and_shared_paths() {
    agree(
        &["crates/x/src/lib.rs", "crates/y/lib.rs", "Cargo.lock"],
        &["crates/x/**"],
        &["Cargo.lock"],
        1,
    );
}

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn scope001_agrees_when_every_path_is_outside_an_empty_lease() {
    agree(&["a.rs", "b/c.rs"], &[], &[], 2);
}

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn scope001_agrees_when_everything_is_covered_or_shared() {
    agree(
        &["crates/x/a.rs", "crates/x/deep/b.rs", "docs/s.md"],
        &["crates/x/**"],
        &["docs/*.md"],
        0,
    );
}

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn scope001_agrees_on_several_globs_and_brace_sets() {
    agree(
        &["a/1.rs", "b/2.rs", "c/3.rs"],
        &["a/**", "{b,d}/**"],
        &[],
        1,
    );
}

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn the_ported_scope001_passes_its_own_examples() {
    let parsed = gob_plan::grl::parse(
        gob_text::FileInterner::new().intern("SCOPE001.grl"),
        GRL_SCOPE001,
    );
    assert!(parsed.is_ok(), "{:?}", parsed.errors);
    let rule = &parsed.file.rules[0];
    assert!(rule.examples.len() >= 2, "fire and clean examples");
    for (i, e) in rule.examples.iter().enumerate() {
        let r = gob_plan::examples::run_example(rule, e)
            .unwrap_or_else(|err| panic!("example {i}: {err}"));
        assert!(r.passed, "example {i}: {}", r.diff);
    }
}
