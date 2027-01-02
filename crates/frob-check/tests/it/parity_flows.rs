//! The `model.flows` side relation: its rows equal the flows the native kernel judges, and a GRL
//! rule over it runs through the example runner. This is the row source the GRL twin of a `where`
//! claim (claim-compaction S8) is held on.

// frob:ticket 01MADYTK8PXCMRECGB0WGDSH79

use grimble_model::ModelFiles;
use grimble_model::kernel::examined_flows;
use grimble_model::model::{Index, load_roots};
use std::fmt::Write as _;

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

/// A small pseudo-random model: `n` nodes and a flow from `i` to `j` when the mixed seed says so.
// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
fn random_body(seed: u64, n: usize) -> String {
    let mut body = String::new();
    for i in 0..n {
        writeln!(body, "node n{i} {{ kind component; }}").expect("string write");
    }
    let mut state = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    let mut k = 0;
    for i in 0..n {
        for j in 0..n {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            if i != j && (state >> 33) % 100 < 22 {
                write!(
                    body,
                    "flow f{k} : n{i} writes n{j} {{\n  sends Public;\n}}\n"
                )
                .expect("string write");
                k += 1;
            }
        }
    }
    body
}

/// One `never x depends on y` claim for every ordered pair of distinct nodes among `n`.
// frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
fn all_pair_claims(n: usize) -> String {
    let mut claims = String::new();
    for x in 0..n {
        for y in (0..n).filter(|&y| y != x) {
            write!(
                claims,
                "claim c_{x}_{y} {{\n  never n{x} depends on n{y};\n}}\n"
            )
            .expect("string write");
        }
    }
    claims
}

/// The `(x, y)` pair a refuted-claim message `` `never x depends on y` ... `` names, if it is one.
// frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
fn refuted_pair_of(message: &str) -> Option<(String, String)> {
    let rest = message.strip_prefix("`never ")?;
    let (x, rest) = rest.split_once(" depends on ")?;
    let (y, _) = rest.split_once('`')?;
    Some((x.to_owned(), y.to_owned()))
}

/// The ordered pairs `(x, y)` whose claim `never x depends on y` the native model checker refutes.
// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
fn refuted_pairs(body: &str, n: usize) -> Vec<(String, String)> {
    let files = ModelFiles::new().with_file(
        "design/model.grmb",
        source(&format!("{body}{}", all_pair_claims(n))).into_bytes(),
    );
    let mut out: Vec<(String, String)> = grimble_model::check_model(&files)
        .into_iter()
        .filter(|f| f.rule.to_string() == "CLAIM001")
        .filter_map(|f| refuted_pair_of(&f.message))
        .collect();
    out.sort();
    out
}

// frob:tests crates/gob-plan/src/examples/paths.rs::flow_paths
#[test]
fn flow_path_rows_equal_the_pairs_the_native_dependency_claim_refutes() {
    let mut any = false;
    for seed in 0..12 {
        let n = 3 + (seed % 4) as usize;
        let body = random_body(seed, n);
        let text = source(&body);
        let rows = grimble_check::example_model::read_example_flows(&text).expect("reads");
        let ends: Vec<(&str, &str)> = rows
            .iter()
            .map(|r| (r.from.as_str(), r.to.as_str()))
            .collect();
        let mut got = gob_plan::examples::flow_paths(&ends);
        got.sort();
        let want = refuted_pairs(&body, n);
        any |= !want.is_empty();
        assert_eq!(got, want, "seed {seed}\n{body}");
    }
    assert!(any, "no random model had a path");
}

const PATHS_RULE: &str = r#"rule FLOWS902 "transitive-flow" {
  lang -
  severity error
  scope repo
  reads model

  find p: model.flow_paths
  where p.from == "a" and p.to == "c"
  report p "a reaches c"

  example fire {
    model """
      node a { kind component; }
      node b { kind component; }
      node c { kind component; }
      flow f1 : a writes b {
        sends Public;
      }
      flow f2 : b writes c {
        sends Public;
      }
    """
  }
  example clean {
    model """
      node a { kind component; }
      node b { kind component; }
      node c { kind component; }
      flow f1 : a writes b {
        sends Public;
      }
      flow f2 : c writes b {
        sends Public;
      }
    """
  }
  explain """
    A test rule over the flow paths side relation.
  """
}
"#;

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn a_rule_over_model_flow_paths_sees_a_transitive_flow() {
    gob_plan::examples::install_model_reader(grimble_check::example_model::read_example_model);
    gob_plan::examples::install_flow_reader(grimble_check::example_model::read_example_flows);
    let parsed = gob_plan::grl::parse(
        gob_text::FileInterner::new().intern("FLOWS902.grl"),
        PATHS_RULE,
    );
    assert!(parsed.is_ok(), "{:?}", parsed.errors);
    let rule = &parsed.file.rules[0];
    for (i, e) in rule.examples.iter().enumerate() {
        let r = gob_plan::examples::run_example(rule, e).unwrap_or_else(|err| panic!("{i}: {err}"));
        assert!(r.passed, "example {i}: {}", r.diff);
    }
}
