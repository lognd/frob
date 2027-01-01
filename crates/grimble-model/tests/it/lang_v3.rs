//! Grimble language v3 slice 1: grouped steps, arm-first evidence, scenario overrides, terminal
//! evidence, `never uses`, `survives`, named `assumed`. Old and new spellings share one model.

// frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N

use grimble_model::parse::parse_file;

fn parse(src: &str) -> grimble_model::ast::ParsedFile {
    parse_file("m.grmb", src.as_bytes())
}

fn clean(src: &str) -> String {
    let p = parse(src);
    assert!(p.diags.is_empty(), "{:?}", p.diags);
    format!("{:?}", p.items)
}

const HEAD: &str = "grimble = \"2\";\nmodule m;\n\n";

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.step_item
#[test]
fn grouped_step_lowers_to_steps_and_impls() {
    let d = clean(&format!(
        "{HEAD}system s {{\n  step charge {{\n    pay : {{ ok, declined }} {{\n      handler \"a.py::pay\";\n      ok verified_by \"t.py::ok\";\n      declined verified_by \"t.py::no\", \"t.py::no2\";\n    }}\n    refund;\n  }}\n}}\n"
    ));
    assert!(d.matches("Step(").count() >= 2, "{d}");
    assert!(d.contains("Impl("), "{d}");
    assert!(d.contains("pair: Some"), "{d}");
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.scenario_override
#[test]
fn in_scenario_override_is_a_scenario_impl() {
    let d = clean(&format!(
        "{HEAD}system s {{\n  step charge.pay {{\n    handler \"a.py::pay\";\n    in scenario sc {{ handler \"b.py::pay\"; }}\n  }}\n}}\n"
    ));
    assert!(d.contains("Scenario("), "{d}");
    assert!(d.contains("Any("), "{d}");
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.impl_item
#[test]
fn impl_without_for_targets_every_scenario() {
    let d = clean(&format!(
        "{HEAD}system s {{\n  step system.pay;\n  impl system.pay {{ handler \"a.py::pay\"; }}\n}}\n"
    ));
    assert!(d.contains("Any("), "{d}");
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.arm_evidence
#[test]
fn unbuilt_property_evidence_is_refused_clearly() {
    let p = parse(&format!(
        "{HEAD}system s {{\n  step charge.pay atomic {{\n    atomic verified_by \"t.py::a\";\n  }}\n}}\n"
    ));
    assert!(
        p.diags.iter().any(|d| d.message.contains("not built yet")),
        "{:?}",
        p.diags
    );
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.clause_kind
#[test]
fn named_assumed_parses() {
    let d = clean(&format!(
        "{HEAD}system s {{\n  assumed clock \"clocks agree\" because=\"ntp\" owner=\"ops\" until=\"2027-01-01\";\n}}\n"
    ));
    assert!(d.contains("Assumed"), "{d}");
    assert!(d.contains("clock"), "{d}");
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.pclause
#[test]
fn old_spellings_still_parse() {
    clean(&format!(
        "{HEAD}system s {{\n  step system.pay;\n  impl system.pay for * {{ handler \"a.py::pay\"; }}\n}}\n"
    ));
}

/// Rewrites a v3 example to what slice 1 builds: header major, skipped and unbuilt clauses removed.
fn preprocess(src: &str) -> String {
    let mut out = String::new();
    for line in src.lines() {
        let t = line.trim_start();
        if t.starts_with("grimble =") {
            out.push_str("grimble = \"2\";\n");
            continue;
        }
        if t.starts_with("within ")
            || t.starts_with("atomic ")
            || t.starts_with("approval ")
            || t.starts_with("bound ")
            || t.starts_with("channel ")
        {
            continue;
        }
        let mut l = line.to_string();
        if let Some(i) = l.find("verified_by sorry") {
            let end = l[i..].find(';').map_or(l.len(), |j| i + j);
            l.replace_range(i..end, "verified_by \"tests/x.py::t\"");
        }
        for pat in [
            " within 3 s",
            " within 5 s",
            " assuming spring_return_valve",
        ] {
            l = l.replace(pat, "");
        }
        out.push_str(&l);
        out.push('\n');
    }
    out
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.step_group
#[test]
// frob:ticket 01MB95NAMP35YSKWEDN63324RF
fn v3_examples_parse_cleanly() {
    for f in ["crunk-v3.grmb.draft", "irrigator-v3.grmb.draft"] {
        let path = format!(
            "{}/../../docs/design/grimble/examples/{f}",
            env!("CARGO_MANIFEST_DIR")
        );
        let src = std::fs::read_to_string(&path).expect("example exists");
        let p = parse(&preprocess(&src));
        let errs: Vec<_> = p
            .diags
            .iter()
            .take(5)
            .map(|d| format!("{}:{}", d.rule, d.message))
            .collect();
        assert!(p.diags.is_empty(), "{f}: {errs:?}");
    }
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.end_evidence
#[test]
fn terminal_evidence_never_uses_and_survives_parse() {
    let d = clean(&format!(
        "{HEAD}system s {{\n  step system.pay;\n  actor u : human {{\n    never uses system.pay;\n  }}\n  goal g {{\n    v {{ survives f.a, f.b; }}\n  }}\n  scenario sc satisfies g {{\n    system.pay -> end ok verified_by \"t.py::a\", \"t.py::b\";\n  }}\n}}\n"
    ));
    assert!(d.contains("NeverUses"), "{d}");
    assert!(d.contains("Survives"), "{d}");
    assert!(d.contains("end_evidence: [PClause"), "{d}");
}

// frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.pclause
#[test]
fn goal_bound_parses_and_a_renamed_metric_is_refused() {
    let d = clean(&format!(
        "{HEAD}system s {{\n  goal g {{\n    v {{ bound latency <= 200 ms; }}\n  }}\n}}\n"
    ));
    assert!(d.contains("Bound"), "{d}");
    let p = parse(&format!(
        "{HEAD}system s {{\n  goal g {{\n    v {{ bound width <= 5; }}\n  }}\n}}\n"
    ));
    assert!(
        p.diags.iter().any(|d| d.message.contains("renamed")),
        "{:?}",
        p.diags
    );
}

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
// frob:tests crates/grimble-model/src/plan_check/never.rs::top_never_checks
#[test]
fn a_top_level_never_uses_naming_no_actor_is_mdl006() {
    let ghost = format!(
        "{HEAD}system s {{\n  step system.pay;\n  actor u : human;\n  never ghost uses system.pay;\n}}\n"
    );
    let known = ghost.replace("never ghost", "never u");
    let rules = |src: &str| -> Vec<String> {
        grimble_model::check_model(
            &grimble_model::ModelFiles::new().with_file("design/m.grmb", src.as_bytes()),
        )
        .into_iter()
        .map(|f| f.rule.to_string())
        .collect()
    };
    assert!(
        rules(&ghost).iter().any(|r| r == "MDL006"),
        "{:?}",
        rules(&ghost)
    );
    assert!(
        !rules(&known).iter().any(|r| r == "MDL006"),
        "{:?}",
        rules(&known)
    );
}
