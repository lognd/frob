//! The `model.attrs` side relation: its rows equal the `attr` clauses the native checker reads off
//! each node, and its `layer` rows agree with the layer COH003 places a file on. This is the
//! attribute source the GRL twin of a `where` claim (claim-compaction S8) is held on.

// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7

use grimble_check::layers::{FileLayer, LAYER_ATTR, ModelLayers};
use grimble_model::ModelFiles;
use grimble_model::ast::{ClauseKind, EntityKind};
use grimble_model::model::{Index, load_roots};
use grimble_model::text::value_text;

const BODY: &str = "node core {\n  kind component;\n  attr layer = 1;\n  attr owner = \"team a\";\n  attr frozen;\n  owns \"core/**\";\n}\n\
node api {\n  kind component;\n  attr layer = 3;\n  attr layer = 3;\n  owns \"api/**\";\n}\n\
node loose {\n  kind component;\n}\n";

const RULE: &str = r#"rule ATTRS901 "layer-three" {
  lang -
  severity error
  scope repo
  reads model

  find a: model.attrs
  where a.key == "layer" and a.value == "3"
  report a "node {a.node} is on layer 3"

  example fire {
    model """
      node api {
        kind component;
        attr layer = 3;
      }
    """
  }
  example clean {
    model """
      node api {
        kind component;
        attr layer = 2;
      }
    """
  }
  explain """
    A test rule over the attribute side relation.
  """
}
"#;

fn source(body: &str) -> String {
    format!("grimble = \"2\";\nmodule m;\n{body}")
}

// frob:tests crates/grimble-check/src/example_model.rs::read_example_model
#[test]
fn attr_rows_are_the_native_attr_clauses_of_each_node() {
    let rows = grimble_check::example_model::read_example_model(&source(BODY)).expect("reads");
    let got: Vec<(String, String, String)> = rows
        .iter()
        .flat_map(|r| {
            r.attrs
                .iter()
                .map(|(k, v)| (r.name.clone(), k.clone(), v.clone()))
        })
        .collect();
    let files = ModelFiles::new().with_file("design/model.grmb", source(BODY).into_bytes());
    let mut native = Vec::new();
    for root in load_roots(&files) {
        let idx = Index::build(&root);
        for rec in idx
            .entities
            .iter()
            .filter(|r| r.entity.kind == EntityKind::Node)
        {
            let mut seen = Vec::new();
            for c in &rec.entity.clauses {
                if let ClauseKind::Attr { key, value } = &c.kind {
                    let v = value.as_ref().map_or(String::new(), |v| {
                        value_text(&v.value).trim_matches('"').to_owned()
                    });
                    let row = (rec.full.clone(), key.text.clone(), v);
                    if !seen.contains(&row) {
                        seen.push(row);
                    }
                }
            }
            native.extend(seen);
        }
    }
    assert_eq!(got, native);
    assert_eq!(got.len(), 4, "{got:?}");
    let layers = ModelLayers::from_model(&files);
    for (path, node) in [("core/a.rs", "core"), ("api/b.rs", "api")] {
        let row = got
            .iter()
            .find(|(n, k, _)| n == node && k == LAYER_ATTR)
            .expect("layer row");
        assert_eq!(layers.layer_of(path), FileLayer::At(row.2.parse().unwrap()));
    }
}

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn a_rule_over_model_attrs_passes_its_examples() {
    gob_plan::examples::install_model_reader(grimble_check::example_model::read_example_model);
    let parsed = gob_plan::grl::parse(gob_text::FileInterner::new().intern("ATTRS901.grl"), RULE);
    assert!(parsed.is_ok(), "{:?}", parsed.errors);
    let rule = &parsed.file.rules[0];
    for (i, e) in rule.examples.iter().enumerate() {
        let r = gob_plan::examples::run_example(rule, e).unwrap_or_else(|err| panic!("{i}: {err}"));
        assert!(r.passed, "example {i}: {}", r.diff);
    }
}
