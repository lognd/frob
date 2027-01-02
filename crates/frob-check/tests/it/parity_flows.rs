//! The `model.flows` side relation: its rows equal the flows the native kernel judges, and a GRL
//! rule over it runs through the example runner. This is the row source the GRL twin of a `where`
//! claim (claim-compaction S8) is held on.

// frob:ticket 01MADYTK8PXCMRECGB0WGDSH79

use grimble_model::ModelFiles;
use grimble_model::kernel::examined_flows;
use grimble_model::model::{Index, load_roots};

const BODY: &str = "node a { kind component; }\nnode b { kind component; }\nnode c { kind component; }\n\
flow f1 : a writes b {\n  sends Public;\n}\nflow f2 : b reads c {\n  returns Internal;\n}\n\
flow ghost : a writes nowhere {\n  sends Public;\n}\n";

const RULE: &str = r#"rule FLOWS901 "public-flow" {
  lang -
  severity error
  scope repo
  reads model

  find f: model.flows
  where f.label == "Public"
  report f "flow from {f.from} to {f.to} sends Public"

  example fire {
    model """
      node a { kind component; }
      node b { kind component; }
      flow f1 : a writes b {
        sends Public;
      }
    """
  }
  example clean {
    model """
      node a { kind component; }
      node b { kind component; }
      flow f1 : a reads b {
        returns Internal;
      }
    """
  }
  explain """
    A test rule over the flows side relation.
  """
}
"#;

fn source(body: &str) -> String {
    format!("grimble = \"2\";\nmodule m;\n{body}")
}

// frob:tests crates/grimble-check/src/example_model.rs::read_example_flows
#[test]
fn flow_rows_are_the_native_examined_flows() {
    let rows = grimble_check::example_model::read_example_flows(&source(BODY)).expect("reads");
    let files = ModelFiles::new().with_file("design/model.grmb", source(BODY).into_bytes());
    let native: usize = load_roots(&files)
        .iter()
        .map(|root| examined_flows(&Index::build(root)).len())
        .sum();
    assert_eq!(rows.len(), native, "{rows:?}");
    let pairs: Vec<(&str, &str, &str)> = rows
        .iter()
        .map(|r| (r.from.as_str(), r.to.as_str(), r.label.as_str()))
        .collect();
    assert_eq!(pairs, [("a", "b", "Public"), ("b", "c", "Internal")]);
}

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn a_rule_over_model_flows_passes_its_examples() {
    gob_plan::examples::install_model_reader(grimble_check::example_model::read_example_model);
    gob_plan::examples::install_flow_reader(grimble_check::example_model::read_example_flows);
    let parsed = gob_plan::grl::parse(gob_text::FileInterner::new().intern("FLOWS901.grl"), RULE);
    assert!(parsed.is_ok(), "{:?}", parsed.errors);
    let rule = &parsed.file.rules[0];
    for (i, e) in rule.examples.iter().enumerate() {
        let r = gob_plan::examples::run_example(rule, e).unwrap_or_else(|err| panic!("{i}: {err}"));
        assert!(r.passed, "example {i}: {}", r.diff);
    }
}
