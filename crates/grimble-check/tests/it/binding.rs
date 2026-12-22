//! `grimble check` registers the binding rules and fills the document's `bindings`.

// frob:ticket 01M3Z71450ZE377RBK3EG1XSWC

use std::path::Path;

use grimble_check::{CheckOptions, run, sibling_document};

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn the_document_carries_bindings_and_sys_findings() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"src/**\"; owns \"src/gone.rs::x\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    write(dir.path(), "docs/loose.txt", "x\n");
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    let findings: Vec<String> = doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["rule"].as_str().unwrap().to_owned())
        .collect();
    assert!(findings.contains(&"SYS001".to_owned()), "{findings:?}");
    let bindings = doc["bindings"].as_array().unwrap();
    assert!(bindings.iter().any(|b| b["entity"] == "node/a"
        && b["identity"] == "src/lib.rs::run"
        && b["status"] == "must"
        && b["rank"] == 2));
    let rules = doc["rules"].as_array().unwrap();
    assert!(rules.iter().any(|r| r["rule"] == "SYS001"));
}

// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn no_model_means_no_binding_rows() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    assert!(doc["bindings"].as_array().unwrap().is_empty());
    assert!(
        doc["findings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| !f["rule"].as_str().unwrap().starts_with("SYS"))
    );
}

// frob:ticket 01M403Q1W4PMWRM8GXPRS10WX7
// frob:tests crates/grimble-check/src/bind_cache.rs::BindSummary
#[test]
fn a_warm_run_reuses_the_binding_and_an_edit_rebuilds_it() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"src/**\"; }\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    let cold = run(dir.path(), &CheckOptions::default()).unwrap();
    assert!(!cold.bind_cached, "the first run builds the binding");
    let warm = run(dir.path(), &CheckOptions::default()).unwrap();
    assert!(
        warm.bind_cached,
        "an unchanged repository reuses the binding"
    );
    let strip = |r: &grimble_check::GrimbleRun| {
        let mut d = sibling_document(r);
        d.as_object_mut().unwrap().remove("timing");
        d
    };
    assert_eq!(strip(&cold), strip(&warm), "warm output equals cold output");
    write(
        dir.path(),
        "src/lib.rs",
        "pub fn run() {}\npub fn more() {}\n",
    );
    let edited = run(dir.path(), &CheckOptions::default()).unwrap();
    assert!(!edited.bind_cached, "an edit rebuilds the binding");
}

// frob:tests crates/grimble-check/src/bind_cache.rs::BindSummary
#[test]
fn a_summary_survives_its_encoding() {
    use grimble_bind::BindFinding;
    use grimble_check::bind_cache::BindSummary;
    let mut s = BindSummary::default();
    s.bindings.push(serde_json::json!({"entity": "node/a"}));
    s.findings.push(BindFinding {
        rule: "SYS001",
        severity: gob_rules::Severity::Error,
        file: Some("src/a.rs".to_owned()),
        range: Some((1, 4)),
        message: "m".to_owned(),
        reason: Some(grimble_bind::Reason::MayOnlyOwner),
        required: false,
        anchor: "a".to_owned(),
    });
    s.subjects.insert("SYS003", 7);
    s.not_applicable.insert("SYS010", "no claim".to_owned());
    assert_eq!(BindSummary::decode(&s.encode()), Some(s));
    assert_eq!(BindSummary::decode(b"{}"), None);
}

// frob:ticket 01M404FZ1G52F6QMYYGS3AFCP4
// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn rules_without_subjects_are_not_applicable_and_never_zero_subject_rows() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"src/**\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    let na = ["SYS003", "SYS008", "SYS010", "SYS011"];
    let grmb = doc["fidelity"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["language"] == "grmb")
        .unwrap();
    let listed: Vec<&str> = grmb["not_applicable_rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    for rule in na {
        assert!(
            listed.contains(&rule),
            "{rule} in not_applicable_rules: {listed:?}"
        );
        assert!(r.not_applicable.contains_key(rule));
    }
    for row in doc["rules"].as_array().unwrap() {
        let rule = row["rule"].as_str().unwrap();
        assert!(!na.contains(&rule), "{rule} must not appear as a rule row");
        let measured = row["subjects_examined"].as_u64().unwrap() > 0
            || row["findings"].as_u64().unwrap() > 0
            || row["unresolved"].as_u64().unwrap() > 0;
        assert!(measured, "{rule} reported zero subjects");
    }
}

// frob:ticket 01M404FZ1G52F6QMYYGS3AFCP4
// frob:tests crates/grimble-check/src/sibling.rs::sibling_document
#[test]
fn an_applicable_rule_wired_to_no_subject_stays_a_zero_subject_row() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    // Every fact is present: a flow end, a claim above L1, a vmodel ref and a lock entry.
    write(
        dir.path(),
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"src/**\"; }\nnode d : trusted { owns \"design/**\"; owns \"docs/**\"; }\nflow f : a writes d { }\nclaim c { never a flows to d; verified_by \"src/lib.rs::run\"; }\nartifact r : requirements { ref \"docs/s.md#intro\"; }\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    write(dir.path(), "docs/s.md", "# Intro\n");
    let mut r = run(dir.path(), &CheckOptions::default()).unwrap();
    for rule in ["SYS003", "SYS010", "SYS011"] {
        assert!(!r.not_applicable.contains_key(rule), "{rule} applies here");
    }
    // Simulate the wiring bug: the rules receive no subject although their facts exist.
    for rule in ["SYS003", "SYS010", "SYS011"] {
        r.report.subjects_examined.insert(rule.to_owned(), 0);
    }
    r.report
        .findings
        .retain(|f| !["SYS003", "SYS010", "SYS011"].contains(&f.rule.as_str()));
    let doc = sibling_document(&r);
    let rows = doc["rules"].as_array().unwrap();
    for rule in ["SYS003", "SYS010", "SYS011"] {
        let row = rows.iter().find(|x| x["rule"] == rule).unwrap_or_else(|| {
            panic!("{rule} must stay a rule row so frob warns of zero subjects")
        });
        assert_eq!(row["subjects_examined"], 0);
        assert_eq!(row["findings"], 0);
        assert_eq!(row["unresolved"], 0);
    }
    let grmb = doc["fidelity"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["language"] == "grmb")
        .unwrap();
    assert!(!grmb["not_applicable_rules"].to_string().contains("SYS010"));
}

// frob:ticket 01M405B09EW2M0NDNTXKHXV2X7
// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn a_repository_with_no_model_entity_lists_the_ownership_rules_not_applicable() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    let na = ["SYS001", "SYS002", "SYS004"];
    let grmb = doc["fidelity"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["language"] == "grmb")
        .unwrap();
    let listed = grmb["not_applicable_rules"].to_string();
    for rule in na {
        assert!(listed.contains(rule), "{rule} in {listed}");
        assert!(r.not_applicable.get(rule).is_some_and(|w| !w.is_empty()));
    }
    for row in doc["rules"].as_array().unwrap() {
        let rule = row["rule"].as_str().unwrap();
        assert!(!na.contains(&rule), "{rule} must not be a rule row");
    }
}

// frob:ticket 01M405B09EW2M0NDNTXKHXV2X7
// frob:ticket 01M41H9Y7TTWDN6DAQ5C06R6B7
// frob:tests crates/grimble-check/src/sibling.rs::sibling_document
#[test]
fn ownership_rules_wired_to_no_subject_stay_zero_subject_rows() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"src/**\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    let mut r = run(dir.path(), &CheckOptions::default()).unwrap();
    let rules = ["SYS001", "SYS002", "SYS004"];
    for rule in rules {
        assert!(!r.not_applicable.contains_key(rule), "{rule} applies here");
        r.report.subjects_examined.insert(rule.to_owned(), 0);
    }
    r.report
        .findings
        .retain(|f| !rules.contains(&f.rule.as_str()));
    let doc = sibling_document(&r);
    let rows = doc["rules"].as_array().unwrap();
    for rule in rules {
        let row = rows
            .iter()
            .find(|x| x["rule"] == rule)
            .unwrap_or_else(|| panic!("{rule} must stay a rule row"));
        assert_eq!(row["subjects_examined"], 0);
        assert_eq!(row["findings"], 0);
    }
    let grmb = doc["fidelity"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["language"] == "grmb")
        .unwrap();
    assert!(!grmb["not_applicable_rules"].to_string().contains("SYS001"));
}

// frob:tests crates/grimble-check/src/config.rs::ledger_dir
#[test]
fn the_configured_ledger_dir_is_frob_owned_and_nothing_else_moves() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "frob.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n[tickets]\ndir = \"work/items\"\n",
    );
    write(
        dir.path(),
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"src/**\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    write(dir.path(), "work/items/01ABC/ticket.md", "x\n");
    write(dir.path(), "tickets/01ABC/ticket.md", "x\n");
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    let anchors: Vec<String> = doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["rule"] == "SYS001")
        .map(|f| f["message"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(anchors.len(), 1, "{anchors:?}");
    assert!(
        anchors.iter().any(|m| m.contains("`tickets/")),
        "{anchors:?}"
    );
    assert!(
        !anchors.iter().any(|m| m.contains("work/items")),
        "{anchors:?}"
    );
}

const CAP_SRC: &str = "import subprocess\n\ndef go():\n    subprocess.run([\"ls\"])\n";

fn cap_run(node_body: &str) -> serde_json::Value {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\naccept_max_days = 400000\n",
    );
    write(
        dir.path(),
        "design/m.grmb",
        &format!(
            "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n{node_body}}}\n"
        ),
    );
    write(dir.path(), "src/x.py", CAP_SRC);
    // frob:ticket 01MAFTQS7YYWNVBWGPFHAM5YEM
    // the ticket every fixture accept names is open in the fixture's ledger, or the accept would lapse
    write(
        dir.path(),
        &format!("tickets/{ACCEPT_TICKET}/ticket.md"),
        "+++\nid = \"01MAF60DWFK002AVR9411QE91E\"\ncategory = \"todo\"\n+++\n",
    );
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    sibling_document(&r)
}

fn rule_ids(doc: &serde_json::Value, key: &str) -> Vec<String> {
    doc[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["rule"].as_str().unwrap().to_owned())
        .collect()
}

// frob:ticket 01M4FGXX1F6W7Z1K22NFSW5067
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn cap_rules_are_listed_fire_and_are_writable_in_accept() {
    let doc = cap_run("");
    let rules = rule_ids(&doc, "rules");
    assert!(rules.contains(&"CAP001".to_owned()) && rules.contains(&"CAP002".to_owned()));
    assert!(rule_ids(&doc, "findings").contains(&"CAP001".to_owned()));
}

// frob:ticket 01M4FGXX1F6W7Z1K22NFSW5067
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
// frob:tests crates/grimble-check/src/model_view.rs::ModelView.bound
#[test]
fn cap_rules_are_listed_fire_and_are_writable_in_accept_part_2() {
    let doc = cap_run(
        "  may fs.write;\n  accept CAP001 for process.spawn at \"src/x.py\" owner=lognd until=2035-01-01 ticket=\"01MAF60DWFK002AVR9411QE91E\" because=\"audited\";\n  accept CAP002 for fs.write owner=lognd until=2035-01-01 ticket=\"01MAF60DWFK002AVR9411QE91E\" because=\"reserved\";\n",
    );
    let findings = rule_ids(&doc, "findings");
    assert!(!findings.contains(&"MDL013".to_owned()), "{findings:?}");
    assert!(!findings.contains(&"CAP001".to_owned()), "{findings:?}");
    assert!(!findings.contains(&"CAP002".to_owned()), "{findings:?}");
    assert_eq!(
        rule_ids(&doc, "exceptions").len(),
        2,
        "{}",
        doc["exceptions"]
    );
}

// frob:ticket 01M4FGXTB8T0F8AHNN604XCAZV
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn core_effects_atoms_resolve_and_a_misspelt_env_is_unknown() {
    let doc = cap_run("  may process.spawn;\n  may fs;\n  may process.env;\n  may exec;\n");
    let findings = rule_ids(&doc, "findings");
    assert!(!findings.contains(&"MDL016".to_owned()), "{findings:?}");
}

// frob:ticket 01M4FGXTB8T0F8AHNN604XCAZV
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn core_effects_atoms_resolve_and_a_misspelt_env_is_unknown_part_2() {
    let doc = cap_run("  may net;\n  may env;\n  may stdio;\n");
    assert!(
        !rule_ids(&doc, "findings").contains(&"MDL016".to_owned()),
        "parent atoms resolve"
    );
}

// frob:ticket 01M4FGXTB8T0F8AHNN604XCAZV
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn core_effects_atoms_resolve_and_a_misspelt_env_is_unknown_part_3() {
    let doc = cap_run("  may env.reed;\n");
    let hit = doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["rule"] == "MDL016")
        .expect("MDL016 for a misspelt env");
    assert!(
        hit["message"].as_str().unwrap().contains("`env.reed`"),
        "{hit}"
    );
}

// frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
// frob:tests crates/grimble-check/src/product.rs::after_exceptions
#[test]
fn an_accept_of_another_rule_that_parks_nothing_is_cap009() {
    let doc = cap_run(
        "  accept SYS004 owner=lognd until=2035-01-01 because=\"never fires\";\n  may process.spawn;\n",
    );
    let findings = rule_ids(&doc, "findings");
    assert!(findings.contains(&"CAP009".to_owned()), "{findings:?}");
}

// frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
// frob:tests crates/grimble-check/src/weaken.rs::collect
#[test]
fn a_weakened_run_names_it_in_a_header_warning_and_the_json_array() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\nprofile = \"test\"\n",
    );
    write(
        dir.path(),
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"src/**\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    assert!(
        r.warnings
            .first()
            .is_some_and(|w| w.starts_with("policy is weakened outside the model")),
        "{:?}",
        r.warnings
    );
    let doc = sibling_document(&r);
    assert_eq!(
        doc["weakened_by_config"].as_array().map(Vec::len),
        Some(1),
        "{doc}"
    );
}

// frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
// frob:tests crates/grimble-check/src/weaken.rs::collect
#[test]
fn an_unweakened_run_has_no_header_and_no_array() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"src/**\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn run() {}\n");
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    if std::env::var_os("GRIMBLE_PROFILE").is_none() {
        assert!(
            r.warnings.iter().all(|w| !w.contains("weakened")),
            "{:?}",
            r.warnings
        );
        assert!(sibling_document(&r).get("weakened_by_config").is_none());
    }
}

// frob:tests crates/grimble-check/src/bind_cache.rs::BindSummary.decode
#[test]
fn a_finding_without_its_required_flag_is_not_decoded() {
    use grimble_bind::BindFinding;
    use grimble_check::bind_cache::BindSummary;
    let mut s = BindSummary::default();
    s.findings.push(BindFinding {
        rule: "SYS001",
        severity: gob_rules::Severity::Error,
        file: None,
        range: None,
        message: "m".to_owned(),
        reason: None,
        required: true,
        anchor: "a".to_owned(),
    });
    let mut doc: serde_json::Value = serde_json::from_slice(&s.encode()).unwrap();
    doc["findings"][0]
        .as_object_mut()
        .unwrap()
        .remove("required");
    let bytes = serde_json::to_vec(&doc).unwrap();
    assert_eq!(BindSummary::decode(&bytes), None);
}

// frob:ticket 01MA4SS904F5QZ6DRCWEV5XSD7
// frob:tests crates/grimble-check/src/bind_cache.rs::BindSummary.decode
// frob:tests crates/grimble-check/src/bind_cache.rs::digest
/// A model whose binding reports SYS015 (declared by the model crate) is served from the cache on an unchanged rerun, and a changed file, model or `[grimble]` knob misses.
#[test]
fn a_model_with_steps_hits_the_binding_cache_and_any_input_change_misses() {
    let dir = tempfile::tempdir().unwrap();
    let model = "grimble = \"2\";\nmodule fw;\n\nsystem thermostat {\n  actor tick : timer;\n  actor temp_sensor : device { node adc; }\n  goal tick as job { control_loop; }\n  step tick.fires;\n  step temp_sensor.signals_sample;\n  step system.computes_duty;\n  scenario control_loop satisfies tick.control_loop {\n    tick.fires -> temp_sensor.signals_sample -> system.computes_duty -> end ok;\n  }\n  impl tick.fires for * { isr \"fw/src/timer.rs::tim2_irq\"; }\n  impl temp_sensor.signals_sample for * { isr \"fw/src/adc.rs::adc_irq\"; }\n  impl system.computes_duty for control_loop {\n    handler \"fw/src/control.rs::compute_duty\";\n    in node core;\n  }\n}\n\nnode adc  : trusted { owns \"fw/src/adc.rs\"; }\nnode core : trusted { owns \"fw/src/control.rs\"; owns \"fw/src/timer.rs\"; }\nflow f_adc_core : adc writes core { sends Internal; }\n";
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    write(dir.path(), "design/m.grmb", model);
    write(dir.path(), "fw/src/adc.rs", "pub fn adc_irq() {}\n");
    write(
        dir.path(),
        "fw/src/control.rs",
        "pub fn compute_duty() {}\n",
    );
    write(dir.path(), "fw/src/timer.rs", "pub fn tim2_irq() {}\n");
    let opts = CheckOptions::default();
    assert!(!run(dir.path(), &opts).unwrap().bind_cached);
    assert!(
        run(dir.path(), &opts).unwrap().bind_cached,
        "an unchanged repository serves the binding from the cache"
    );
    write(
        dir.path(),
        "fw/src/adc.rs",
        "pub fn adc_irq() { let _ = 1; }\n",
    );
    assert!(
        !run(dir.path(), &opts).unwrap().bind_cached,
        "a changed source file misses"
    );
    assert!(run(dir.path(), &opts).unwrap().bind_cached);
    write(
        dir.path(),
        "design/m.grmb",
        &model.replace("sends Internal", "sends Internal; sends Internal2"),
    );
    assert!(
        !run(dir.path(), &opts).unwrap().bind_cached,
        "a changed model misses"
    );
    assert!(run(dir.path(), &opts).unwrap().bind_cached);
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\nrename_min_tokens = 9\n",
    );
    assert!(
        !run(dir.path(), &opts).unwrap().bind_cached,
        "a changed [grimble] knob misses"
    );
}

const ACCEPT_TICKET: &str = "01MAF60DWFK002AVR9411QE91E";
