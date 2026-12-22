//! The host relations (GRL v2 S14): `fs`, `digest`, `stage`, `tool` and the extra `diff` tables,
//! and the Unknown a table carries when its source is unavailable.

use gob_ir::{Model, NodeSpec, Operator, Truth};
use gob_plan::catalog::{FieldType, SIDE_ROOTS, side_relation};
use gob_plan::check::{Code, check_file};
use gob_plan::exec::relations::{Relations, SideData, SideError, SideTable};
use gob_plan::exec::{Input, Scalar, Val, run_with};
use gob_plan::grl::parse;
use gob_plan::plan::{CmpOp, Op, Polarity, Read, ReadSet};
use gob_text::FileInterner;

use crate::support::{Doc, PlanBuilder};

const HOST: [&str; 7] = [
    "diff.removed",
    "diff.renamed",
    "digest.files",
    "fs.files",
    "stage.facts",
    "tool.results",
    "model.units",
];

fn scalar(v: &str) -> Scalar {
    Scalar::Str(v.to_owned())
}

fn one_node_model(name: &str) -> Model {
    let mut d = Doc::new("a.rs", "rust");
    let f = d.at_range(
        |loc| NodeSpec::new(Operator::unit("function", "impl"), loc).named(name),
        100,
        105,
        &[],
    );
    d.root(&[f]).0
}

fn input(model: &Model) -> Input<'_> {
    Input {
        model,
        source: None,
    }
}

/// `find p: fs.files` then `p.size > 10`, reporting the row.
fn big_file_plan() -> gob_plan::plan::Plan {
    let mut b = PlanBuilder::new("HOST001", Polarity::Pplus);
    b.reads(ReadSet::of(&[Read::Fs]));
    let p = b.var();
    let table = b.s("fs.files");
    let find = b.op(Op::FindSide {
        var: p,
        need: Read::Fs,
        table,
    });
    b.clause(find);
    let size = b.field(p, "size");
    let ten = gob_plan::plan::Operand::Int(10);
    let c = b.cmp(size, CmpOp::Gt, ten);
    b.clause(c);
    b.report(None, p, "big");
    b.build()
}

fn fs_table(rows: &[(&str, i64)]) -> SideTable {
    let cols = side_relation("fs.files").unwrap().typed_columns();
    let rows = rows
        .iter()
        .map(|(p, s)| vec![scalar(p), Scalar::Int(*s), Scalar::Int(0)])
        .collect();
    SideTable::new(cols, rows)
}

// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
// frob:tests crates/gob-plan/src/catalog/words.rs::side_relation
#[test]
fn every_host_relation_is_declared_under_its_root() {
    for name in HOST {
        let rel = side_relation(name).unwrap_or_else(|| panic!("{name} missing"));
        assert!(SIDE_ROOTS.contains(&rel.reads), "{name}");
        assert!(name.starts_with(rel.reads), "{name}");
    }
    assert_eq!(
        side_relation("fs.files").unwrap().columns[1],
        ("size", FieldType::Int)
    );
}

// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
// frob:tests crates/gob-plan/src/exec/relations/side.rs::SideData.insert
#[test]
fn a_host_table_loads_with_the_catalog_columns_and_rejects_others() {
    let mut side = SideData::new();
    side.insert("fs.files", fs_table(&[("a.md", 3)])).unwrap();
    assert_eq!(side.get("fs.files").unwrap().len(), 1);
    assert!(matches!(
        side.insert("digest.files", fs_table(&[])),
        Err(SideError::WrongColumns { .. })
    ));
}

// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
// frob:tests crates/gob-plan/src/exec/core/mod.rs::run_with
#[test]
fn a_supplied_fs_table_decides_a_size_rule() {
    let m = one_node_model("x");
    let mut side = SideData::new();
    side.insert("fs.files", fs_table(&[("a", 50), ("b", 3), ("c", 11)]))
        .unwrap();
    let out = run_with(
        &big_file_plan(),
        &input(&m),
        &Relations::new().with_side(side),
    )
    .unwrap();
    let rows: Vec<u32> = out
        .rows
        .iter()
        .map(|r| match r.vars[0] {
            Some(Val::Row(row)) => row.index,
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(rows, vec![0, 2]);
    assert!(out.rows.iter().all(|r| r.verdict.truth == Truth::Yes));
}

// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
// frob:tests crates/gob-plan/src/exec/relations/side.rs::SideData.insert_unavailable
#[test]
fn an_unavailable_table_yields_an_unknown_row_not_a_clean_run() {
    let m = one_node_model("x");
    let mut side = SideData::new();
    side.insert_unavailable("fs.files").unwrap();
    assert!(side.is_unavailable("fs.files"));
    let out = run_with(
        &big_file_plan(),
        &input(&m),
        &Relations::new().with_side(side),
    )
    .unwrap();
    assert_eq!(out.rows.len(), 1);
    assert_eq!(out.rows[0].verdict.truth, Truth::Unknown);
}

// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
// frob:tests crates/gob-plan/src/exec/relations/side.rs::SideData.insert_unavailable
#[test]
fn only_a_fixed_relation_can_be_marked_unavailable() {
    let mut side = SideData::new();
    assert!(matches!(
        side.insert_unavailable("config.layers"),
        Err(SideError::UnknownRelation { .. })
    ));
    assert!(!side.is_unavailable("fs.files"));
}

// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
// frob:tests crates/gob-plan/src/exec/core/mod.rs::run_with
#[test]
fn membership_in_an_unavailable_column_is_unknown() {
    let m = one_node_model("x");
    let mut b = PlanBuilder::new("HOST002", Polarity::Pplus);
    b.reads(ReadSet::of(&[Read::Digest]));
    let f = b.find("function");
    let name = b.field(f, "name");
    let table = b.s("digest.files");
    let column = b.s("path");
    let op = b.op(Op::InSide {
        subject: name,
        need: Read::Digest,
        table,
        column,
    });
    b.clause(op);
    b.report(None, f, "x");
    let plan = b.build();
    let mut side = SideData::new();
    side.insert_unavailable("digest.files").unwrap();
    let out = run_with(&plan, &input(&m), &Relations::new().with_side(side)).unwrap();
    assert_eq!(out.rows.len(), 1);
    assert_eq!(out.rows[0].verdict.truth, Truth::Unknown);
}

fn codes(reads: &str, body: &str) -> Vec<Code> {
    let src = format!(
        "rule NOPE999 \"t\" {{\n  lang -\n  reads {reads}\n{body}\n  example fire \"\"\"\n    x\n  \"\"\"\n  example clean \"\"\"\n    y\n  \"\"\"\n  explain \"\"\"\n    e\n\n    ## Remedy\n    r\n  \"\"\"\n}}\n"
    );
    let parsed = parse(FileInterner::new().intern("t.grl"), &src);
    assert!(parsed.is_ok(), "{:?}\n{src}", parsed.errors);
    check_file(&parsed.file)
        .iter()
        .filter_map(|d| d.code)
        .collect()
}

// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
// frob:tests crates/gob-plan/src/check/vocab.rs::fixed_side
#[test]
fn a_rule_reading_a_host_root_checks_clean_and_undeclared_is_refused() {
    let body = "  for f: fs.files\n  forbid f.size > 100\n  report f \"{f.path} is large\"";
    assert_eq!(codes("fs", body), Vec::<Code>::new());
    assert!(!codes("model", body).is_empty());
}

// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
#[test]
fn the_effect_use_kind_checks_clean() {
    let find = "  find u: effect_use\n  report u \"m\"";
    assert_eq!(codes("model", find), Vec::<Code>::new());
}

// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
#[test]
fn the_diff_added_relation_checks_clean() {
    let diff =
        "  for a: diff.added\n  forbid a.line > 100\n  report a \"{a.path} adds a long line\"";
    assert_eq!(codes("diff", diff), Vec::<Code>::new());
}
