//! The model catalog relations (GRL v2 S3): typed side relations over the grimble model.

use gob_plan::catalog::side_relation;
use gob_plan::check::{Code, check_file};
use gob_plan::exec::Scalar;
use gob_plan::exec::relations::{SideData, SideTable};
use gob_plan::grl::parse;
use gob_text::FileInterner;

const RELATIONS: [&str; 10] = [
    "model.artifacts",
    "model.attr_paths",
    "model.attrs",
    "model.evidence",
    "model.flow_paths",
    "model.flows",
    "model.nodes",
    "model.requirements",
    "model.traces",
    "model.units",
];

fn codes(body: &str) -> Vec<Code> {
    let src = format!(
        "rule NOPE999 \"t\" {{\n  lang -\n  reads model\n{body}\n  example fire \"\"\"\n    x\n  \"\"\"\n  example clean \"\"\"\n    y\n  \"\"\"\n  explain \"\"\"\n    e\n\n    ## Remedy\n    r\n  \"\"\"\n}}\n"
    );
    let parsed = parse(FileInterner::new().intern("t.grl"), &src);
    assert!(parsed.is_ok(), "{:?}\n{src}", parsed.errors);
    check_file(&parsed.file)
        .iter()
        .filter_map(|d| d.code)
        .collect()
}

// frob:ticket 01MADZGZ7EYNRTHZTZS53R1R5B
// frob:tests crates/gob-plan/src/catalog/words.rs::side_relation
#[test]
fn every_model_relation_is_declared_under_the_model_root() {
    for name in RELATIONS {
        let rel = side_relation(name).unwrap_or_else(|| panic!("{name} missing"));
        assert_eq!(rel.reads, "model");
        assert_eq!(rel.source, "grimble-model");
    }
}

// frob:ticket 01MADZGZ7EYNRTHZTZS53R1R5B
#[test]
fn a_requirement_without_a_trace_checks_clean() {
    let body = "  for r: model.requirements\n  forbid some t: model.traces where t.to == r.id\n  report r \"{r.id} has no trace\"";
    assert_eq!(codes(body), Vec::<Code>::new());
}

// frob:ticket 01MADZGZ7EYNRTHZTZS53R1R5B
#[test]
fn a_column_a_model_relation_lacks_is_refused() {
    let body = "  for u: model.units\n  require u.owner == \"x\"\n  report u \"m\"";
    assert!(!codes(body).is_empty());
}

// frob:ticket 01MADZGZ7EYNRTHZTZS53R1R5B
#[test]
fn model_tables_load_with_the_catalog_columns_and_reject_others() {
    let mut side = SideData::new();
    let cols = side_relation("model.traces").unwrap().typed_columns();
    let row = vec![Scalar::Str("R1".into()), Scalar::Str("U1".into())];
    side.insert("model.traces", SideTable::new(cols, vec![row]))
        .unwrap();
    assert_eq!(side.get("model.traces").unwrap().len(), 1);
    let bad = SideTable::new(
        side_relation("model.flows").unwrap().typed_columns(),
        vec![],
    );
    assert!(side.insert("model.traces", bad).is_err());
}
