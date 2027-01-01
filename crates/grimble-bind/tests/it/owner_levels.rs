//! Owner levels (evidence-strength.md 2.1, slice 5): a goal under an actor owes nothing of its own, a
//! scenario arm is owned by the scenario, an outcome-map entry by its waypoint, and `status --view vmodel`
//! shows each owner's required level.

// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N

use std::collections::BTreeSet;

use grimble_bind::vmodel_status::{EvState, NodeStatus, VInput, VNode, VReport, report};
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const PAY: (&str, &str) = (
    "pay.py",
    "def charge(order):\n    return order\n\ndef lands():\n    return 1\n",
);

const TESTS: (&str, &str) = (
    "test_pay.py",
    "from pay import charge\n\ndef test_a():\n    assert charge(\"o\") == \"o\"\n\ndef test_none():\n    charge(\"o\")\n",
);

/// The model with the goal `buy` body, the scenario, impl and waypoint extra clauses spliced in.
#[derive(Default)]
struct Spec {
    buy: &'static str,
    sc: &'static str,
    imp: &'static str,
    wp: &'static str,
}

impl Spec {
    fn source(&self) -> String {
        let buy = if self.buy.is_empty() {
            "buy;".to_owned()
        } else {
            format!("buy {{ {} }}", self.buy)
        };
        format!(
            "grimble = \"2\";
module m;

system s {{
  actor customer : human;
  goal customer {{ attr dimension = action; {buy} browse; }}
  goal customer.browse {{ attr dimension = action; fast; }}
  step customer.lands;
  step system.pays : {{ ok, declined }};
  scenario sc satisfies customer.buy fails with {{ declined }} {{
    customer.lands -> system.pays -!> end ok;
    verified_by \"test_pay.py::test_a\";
    {sc}
  }}
  scenario look satisfies customer.browse.fast {{
    customer.lands -> end ok;
    verified_by \"test_pay.py::test_a\";
  }}
  impl customer.lands for * {{ handler \"pay.py::lands\"; verified_by \"test_pay.py::test_a\"; }}
  impl system.pays for sc {{
    handler \"pay.py::charge\";
    chain {{
      call c \"pay.py::charge\" {{ CardDeclined => declined; {wp} }}
    }}
    verified_by \"test_pay.py::test_a\";
    {imp}
  }}
}}
",
            sc = self.sc,
            wp = self.wp,
            imp = self.imp,
        )
    }

    fn bind(&self) -> (Binding, ModelFiles, BTreeSet<String>) {
        let dir = tempfile::tempdir().expect("tempdir");
        for (rel, text) in [PAY, TESTS] {
            std::fs::write(dir.path().join(rel), text).expect("write");
        }
        let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
        let model = ModelFiles::new().with_file("model.grmb", self.source().into_bytes());
        let b = grimble_bind::bind(&BindInput {
            root: dir.path(),
            entries: &walked.files,
            model: &model,
            modeled: &[],
            strict: false,
            rename_min_tokens: 12,
            ledger_dir: "tickets",
        });
        let walk = walked.files.iter().map(|e| e.path.clone()).collect();
        (b, model, walk)
    }

    fn findings(&self) -> Vec<(String, String, String)> {
        let (b, _, _) = self.bind();
        b.findings
            .iter()
            .map(|f| (f.rule.to_owned(), f.anchor.clone(), f.message.clone()))
            .collect()
    }

    fn status(&self) -> VReport {
        let (b, model, walk) = self.bind();
        let read = |_: &str| None;
        report(&VInput {
            model: &model,
            binding: &b,
            walk: &walk,
            read: &read,
            default_status: NodeStatus::Accepted,
            task_id_pattern: None,
            narrow_via_children: false,
            runners: None,
            verdicts: &std::collections::BTreeMap::new(),
        })
    }
}

fn has(f: &[(String, String, String)], rule: &str, anchor_end: &str, text: &str) -> bool {
    f.iter()
        .any(|(r, a, m)| r == rule && a.ends_with(anchor_end) && m.contains(text))
}

const DECLINED: &str = "verified_by \"test_pay.py::test_a\" for system.pays.declined;";

// frob:tests crates/grimble-bind/src/plan.rs::goal_unverified
#[test]
fn a_goal_under_an_actor_with_no_evidence_is_silent() {
    let f = Spec::default().findings();
    assert!(!has(&f, "PLAN005", "customer.buy", ""), "{f:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::goal_unverified
#[test]
fn a_goal_under_a_goal_with_no_evidence_fires_plan005() {
    let f = Spec::default().findings();
    assert!(has(&f, "PLAN005", "customer.browse.fast", ""), "{f:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::goal_unverified
#[test]
fn optional_evidence_on_an_actor_goal_that_does_not_count_still_fires() {
    let spec = Spec {
        buy: "verified_by \"test_pay.py::test_none\";",
        ..Spec::default()
    };
    let f = spec.findings();
    assert!(has(&f, "PLAN005", "customer.buy", "test_none"), "{f:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::goal_unverified
#[test]
fn optional_evidence_on_an_actor_goal_that_counts_is_silent() {
    let ok = Spec {
        buy: "verified_by \"test_pay.py::test_a\";",
        ..Spec::default()
    };
    let f = ok.findings();
    assert!(!has(&f, "PLAN005", "customer.buy", ""), "{f:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::count_subjects
#[test]
fn an_actor_goal_is_no_plan005_subject_and_a_map_entry_is_a_plan006_subject() {
    let (b, _, _) = Spec::default().bind();
    // scenario sc, scenario look, two impls, the nested goal leaf: the actor goal leaf is not counted.
    assert_eq!(b.subjects.get("PLAN005"), Some(&5), "{:?}", b.subjects);
    // sc collects one pair (pays.declined); the waypoint maps to one variant.
    assert_eq!(b.subjects.get("PLAN006"), Some(&2), "{:?}", b.subjects);
}

// frob:tests crates/grimble-bind/src/plan.rs::covering_evidence
#[test]
fn impl_arm_evidence_moves_the_arm_obligation_to_the_impl() {
    let spec = Spec {
        imp: DECLINED,
        ..Spec::default()
    };
    let f = spec.findings();
    // Language v3: the arm is the impl's obligation once an impl writes arm evidence; the
    // scenario no longer owes it, and the impl still owes the outcome it does not cover.
    assert!(
        !has(&f, "PLAN006", "scenario/s.sc", "pays.declined"),
        "{f:?}"
    );
    assert!(
        has(&f, "PLAN006", "impl/s.sc.system.pays", "pays.ok"),
        "{f:?}"
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::covering_evidence
#[test]
fn waypoint_evidence_no_longer_covers_a_scenario_arm() {
    let spec = Spec {
        wp: DECLINED,
        ..Spec::default()
    };
    let f = spec.findings();
    assert!(
        has(&f, "PLAN006", "scenario/s.sc", "pays.declined"),
        "{f:?}"
    );
    // the waypoint's own entry is covered by it
    assert!(!has(&f, "PLAN006", "wp[c]", ""), "{f:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::uncovered_map_entries
#[test]
fn scenario_evidence_covers_its_arm_but_not_a_waypoint_entry() {
    let spec = Spec {
        sc: DECLINED,
        ..Spec::default()
    };
    let f = spec.findings();
    assert!(!has(&f, "PLAN006", "scenario/s.sc", ""), "{f:?}");
    assert!(
        has(&f, "PLAN006", "wp[c]", "outcome-map entry => declined"),
        "{f:?}"
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::uncovered_map_entries
#[test]
fn a_waypoint_entry_whose_test_asserts_nothing_stays_owed() {
    let spec = Spec {
        wp: "verified_by \"test_pay.py::test_none\" for system.pays.declined;",
        ..Spec::default()
    };
    let f = spec.findings();
    assert!(has(&f, "PLAN006", "wp[c]", "test_none"), "{f:?}");
}

// frob:tests crates/grimble-bind/src/plan.rs::unowed_waypoint_pairs
#[test]
fn a_waypoint_for_that_names_no_entry_of_it_is_unbound() {
    let spec = Spec {
        wp: "verified_by \"test_pay.py::test_a\" for system.pays.ok;",
        ..Spec::default()
    };
    let f = spec.findings();
    assert!(
        has(&f, "PLAN006", "wp[c]", "names no outcome-map entry"),
        "{f:?}"
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::unowed_waypoint_pairs
#[test]
fn a_waypoint_for_that_names_an_entry_of_it_is_bound() {
    let named = Spec {
        wp: DECLINED,
        ..Spec::default()
    };
    let f = named.findings();
    assert!(
        !has(&f, "PLAN006", "wp[c]", "names no outcome-map entry"),
        "{f:?}"
    );
}

// frob:tests crates/grimble-bind/src/plan.rs::waypoint_not_evidence
#[test]
fn a_waypoint_clause_citing_a_handler_is_vmod014() {
    let spec = Spec {
        wp: "verified_by \"pay.py::charge\" for system.pays.declined;",
        ..Spec::default()
    };
    let f = spec.findings();
    assert!(has(&f, "VMOD014", "wp[c]", "pay.py::charge"), "{f:?}");
    assert!(has(&f, "PLAN006", "wp[c]", "outcome-map entry"), "{f:?}");
    let ok = Spec {
        wp: DECLINED,
        ..Spec::default()
    };
    assert!(!has(&ok.findings(), "VMOD014", "wp[c]", ""));
}

fn node<'a>(r: &'a VReport, end: &str) -> &'a VNode {
    r.nodes
        .iter()
        .find(|n| n.id.ends_with(end))
        .unwrap_or_else(|| {
            panic!(
                "no node {end}: {:?}",
                r.nodes.iter().map(|n| &n.id).collect::<Vec<_>>()
            )
        })
}

// frob:tests crates/grimble-bind/src/vmodel_status.rs::owed_at
// frob:tests crates/grimble-bind/src/vmodel_status.rs::report
#[test]
fn status_shows_each_owners_required_level() {
    let r = Spec::default().status();
    assert_eq!(node(&r, "customer.buy").owed.reach, "none");
    assert_eq!(node(&r, "customer.buy").owed.test_level, "customer_test");
    assert_eq!(node(&r, "customer.browse.fast").owed.reach, "acceptance");
    assert_eq!(node(&r, "scenario/s.sc").owed.reach, "system");
    assert_eq!(node(&r, "impl/s.sc.system.pays").owed.reach, "component");
    let wp = node(&r, "wp[c]");
    assert_eq!(wp.level, "waypoint");
    assert_eq!(wp.owed.level, "component_design");
}

// frob:tests crates/grimble-bind/src/vmodel_status.rs::collect_waypoints
#[test]
fn an_unevidenced_map_entry_makes_its_waypoint_and_impl_missing() {
    let r = Spec::default().status();
    let wp = node(&r, "wp[c]");
    assert_eq!(wp.state, EvState::Missing, "{wp:?}");
    assert!(
        wp.evidence
            .iter()
            .any(|e| e.item == "for s.system.pays.declined"
                || e.item.ends_with("system.pays.declined")),
        "{wp:?}"
    );
    let imp = node(&r, "impl/s.sc.system.pays");
    assert!(imp.children.iter().any(|c| c.ends_with("wp[c]")), "{imp:?}");
    assert_eq!(imp.state, EvState::Missing, "{imp:?}");
}

// frob:tests crates/grimble-bind/src/vmodel_status.rs::collect_waypoints
#[test]
fn an_evidenced_map_entry_binds_its_waypoint_and_impl() {
    let covered = Spec {
        wp: DECLINED,
        ..Spec::default()
    }
    .status();
    assert_eq!(node(&covered, "wp[c]").state, EvState::Bound);
    assert_eq!(
        node(&covered, "impl/s.sc.system.pays").state,
        EvState::Bound
    );
}

// frob:tests crates/grimble-bind/src/vmodel_status.rs::collect_planning
#[test]
fn a_nested_goal_is_a_child_of_the_goal_it_refines() {
    let r = Spec::default().status();
    let browse = node(&r, "customer.browse");
    assert!(
        browse
            .children
            .iter()
            .any(|c| c.ends_with("customer.browse.fast")),
        "{browse:?}"
    );
}

// frob:tests crates/grimble-bind/src/vmodel_status.rs::collect_planning
#[test]
fn an_impls_own_evidence_does_not_include_its_waypoints_clauses() {
    let covered = Spec {
        wp: DECLINED,
        ..Spec::default()
    }
    .status();
    let imp = node(&covered, "impl/s.sc.system.pays");
    assert_eq!(imp.evidence.len(), 1, "{imp:?}");
}
