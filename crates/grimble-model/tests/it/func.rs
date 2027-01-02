//! CT6: load-time `fn` items, calls against signatures and the goldens M6, M7, M10, M11, M13 (comptime.md 2.4, 6, 11).

// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC

use grimble_model::{ModelFiles, check_model};

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

/// The (rule, message) pairs of every load-time finding of `body` under the module header.
fn run(body: &str) -> Vec<(String, String)> {
    let text = format!("{HEAD}{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| {
            let r = f.rule.to_string();
            r.starts_with("DECL") || r.starts_with("MDL") || r.starts_with("PARSE")
        })
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

const CRATE: &str = "interface crate_node {\n  attr crate: str;\n  attr layer: int in 0..=8;\n}\n";
const BELOW: &str =
    "fn below(a: crate_node, b: crate_node, k: key<int>) -> bool = attr k of a < attr k of b;\n";

/// The one finding of `body`, which must carry `code`.
fn one(body: &str, code: &str) -> String {
    let got = run(body);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, code, "{got:?}");
    got.into_iter().next().unwrap().1
}

fn claim(call: &str) -> String {
    format!("claim c {{ never A: crate_node depends on B: crate_node where {call}; }}\n")
}

// frob:tests crates/grimble-model/src/check/func.rs::Checker.fn_cycles
#[test]
fn m6_two_fns_that_call_each_other_are_one_cycle_error() {
    let body = format!(
        "{CRATE}fn is_core(n: crate_node) -> bool = attr layer of n <= 2 or is_leaf(n);\nfn is_leaf(n: crate_node) -> bool = attr layer of n = 0 and not is_core(n);\n"
    );
    let want = "fn `is_core` and fn `is_leaf` call each other; a load-time fn may not call itself, directly or through others
  here    fn is_core(n: crate_node) -> bool = attr layer of n <= 2 or is_leaf(n);
                                                                      ^^^^^^^^^^
  and     fn is_leaf(n: crate_node) -> bool = attr layer of n = 0 and not is_core(n);
                                                                          ^^^^^^^^^^
  why     a fn that calls itself could run forever, and every load-time fn must finish
  fix     remove one of the two marked calls: write the needed condition out in full instead of calling back
  see     frob explain DECL007";
    assert_eq!(one(&body, "DECL007"), want);
}

// frob:tests crates/grimble-model/src/check/func.rs::Checker.fn_cycles
#[test]
fn a_fn_that_calls_itself_is_a_cycle_and_its_caller_gets_no_second_error() {
    let body = format!(
        "{CRATE}fn deep(n: crate_node) -> bool = deep(n);\n{}",
        claim("deep(A)")
    );
    let m = one(&body, "DECL007");
    assert!(m.starts_with("fn `deep` calls itself"), "{m}");
}

// frob:tests crates/grimble-model/src/check/call.rs::Checker.unknown_call
#[test]
fn m7_a_word_that_reads_the_clock_is_refused_with_the_reason() {
    let body = format!("{CRATE}{}", claim("today() < attr layer of A"));
    let want = "`today()` reads the clock; load-time code may not read the clock, files, the network or the environment
  here    claim c { never A: crate_node depends on B: crate_node where today() < attr layer of A; }
                                                                       ^^^^^^^
  why     a model must give the same result on every machine and every day, so its results can be cached
  fix     there is no \"today\" at load time: delete this rule. To make something lapse on a date, write the date in the model
          as `until=2027-03-01` on an `accept` (a dated exception); frob itself reports an `accept` whose date has passed
  see     frob explain DECL008";
    assert_eq!(one(&body, "DECL008"), want);
}

// frob:tests crates/grimble-model/src/check/call.rs::Checker.unknown_call
#[test]
fn a_call_to_nothing_declared_is_an_unknown_name() {
    let body = format!("{CRATE}{}", claim("layer(A) < layer(B)"));
    let got = run(&body);
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got.iter().all(|(c, _)| c == "DECL001"), "{got:?}");
    assert!(
        got[0]
            .1
            .contains("`layer` is an attr, not a fn: write `attr layer of A`"),
        "{}",
        got[0].1
    );
}

// frob:tests crates/grimble-model/src/check/func.rs::Checker.shadow_check
#[test]
fn m10_a_parameter_named_like_a_node_is_ambiguous() {
    let body = format!(
        "{CRATE}node io : trusted {{\n  clearance Secret;\n  implements crate_node;\n  attr crate = \"x\";\n  attr layer = 1;\n}}\nfn low(io: crate_node) -> bool = attr layer of io <= 1;\n"
    );
    let want = "parameter `io` has the same name as node `io`, so `attr layer of io` is ambiguous
  here    fn low(io: crate_node) -> bool = attr layer of io <= 1;
                 ^^
  fix     rename the parameter: `fn low(n: crate_node) -> bool = attr layer of n <= 1;`
  see     frob explain DECL012";
    assert_eq!(one(&body, "DECL012"), want);
}

// frob:tests crates/grimble-model/src/check/call.rs::Checker.arity
#[test]
fn m11_a_call_with_too_few_arguments_shows_the_signature_and_the_completed_call() {
    let body = format!("{CRATE}{BELOW}{}", claim("below(A, B)"));
    let want = "fn `below` takes 3 arguments, but 2 were given
  here    claim c { never A: crate_node depends on B: crate_node where below(A, B); }
                                                                       ^^^^^^^^^^^
  wants   below(a: crate_node, b: crate_node, k: key<int>)   (design/model.grmb:7:1)
  missing k: the name of an int attr, e.g. `layer`
  fix     below(A, B, layer)
  see     frob explain DECL005";
    assert_eq!(one(&body, "DECL005"), want);
}

// frob:tests crates/grimble-model/src/check/call.rs::Checker.arity
#[test]
fn a_call_with_too_many_arguments_says_which_to_remove() {
    let body = format!("{CRATE}{BELOW}{}", claim("below(A, B, layer, layer)"));
    let m = one(&body, "DECL005");
    assert!(m.contains("takes 3 arguments, but 4 were given"), "{m}");
    assert!(
        m.contains("fix     remove the extra argument: `below(A, B, layer)`"),
        "{m}"
    );
}

// frob:tests crates/grimble-model/src/check/call.rs::Checker.argument
#[test]
fn m13_a_key_of_the_wrong_type_is_reported_at_the_call_with_no_body_frame() {
    let body = format!("{CRATE}{BELOW}{}", claim("below(A, B, crate)"));
    let want = "argument 3 of `below` must name an int attr, but `crate` is declared str
  here    claim c { never A: crate_node depends on B: crate_node where below(A, B, crate); }
                                                                                   ^^^^^
  wants   k: key<int>   (fn below, design/model.grmb:7:40)
  got     crate, declared `attr crate: str;` (interface crate_node, design/model.grmb:4:3)
  fix     pass an int attr of crate_node, such as `layer`
  see     frob explain DECL009";
    assert_eq!(one(&body, "DECL009"), want);
}

// frob:tests crates/grimble-model/src/check/call.rs::Checker.argument
#[test]
fn a_value_argument_of_the_wrong_type_is_refused() {
    let body = format!(
        "{CRATE}fn cap(n: crate_node, max: int) -> bool = attr layer of n <= max;\n{}",
        claim("cap(A, \"x\")")
    );
    let m = one(&body, "DECL009");
    assert!(m.contains("argument 2 of `cap` must be an int"), "{m}");
}

// frob:tests crates/grimble-model/src/check/call.rs::Checker.argument
#[test]
fn an_argument_that_is_not_the_interface_is_refused() {
    let body = format!(
        "{CRATE}interface other {{\n  attr z: int;\n}}\nfn low(n: other) -> bool = attr z of n <= 1;\n{}",
        claim("low(A)")
    );
    let m = one(&body, "DECL009");
    assert!(m.contains("must be a node that implements other"), "{m}");
}

// frob:tests crates/grimble-model/src/check/func.rs::Checker.check_fn
#[test]
fn a_body_that_breaks_its_result_type_is_reported_once_with_zero_callers() {
    let body = format!("{CRATE}fn bad(n: crate_node) -> bool = attr layer of n;\n");
    let m = one(&body, "DECL006");
    assert!(
        m.contains("fn `bad` is declared to give a bool, but its body is an int"),
        "{m}"
    );
}

// frob:tests crates/grimble-model/src/check/func.rs::Checker.collect_fns
#[test]
fn a_caller_of_a_broken_fn_gets_no_second_error() {
    let body = format!(
        "{CRATE}fn bad(n: crate_node) -> bool = attr layer of n;\n{}",
        claim("bad(A)")
    );
    let m = one(&body, "DECL006");
    assert!(m.contains("fn `bad`"), "{m}");
}

// frob:tests crates/grimble-model/src/check/func.rs::Checker.collect_fns
#[test]
fn a_good_fn_and_a_good_call_are_clean() {
    let body = format!("{CRATE}{BELOW}{}", claim("below(A, B, layer)"));
    assert!(run(&body).iter().all(|(c, _)| !c.starts_with("DECL")));
}

/// Every finding of a module of four layered nodes with flows, under the claim `c`.
// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
fn judged(defs: &str, cond: &str) -> Vec<(String, String)> {
    let nodes: Vec<String> = [("pa", 2), ("pb", 1), ("pc", 1), ("pd", 0)]
        .iter()
        .map(|(n, l)| {
            format!(
                "node {n} : trusted {{\n  clearance Secret;\n  implements layered;\n  attr layer = {l};\n}}\n"
            )
        })
        .collect();
    let flows: Vec<String> = [("pa", "pb"), ("pb", "pc"), ("pd", "pa")]
        .iter()
        .enumerate()
        .map(|(i, (x, y))| format!("flow f{i} : {x} writes {y} {{\n  sends Public;\n}}\n"))
        .collect();
    let s = format!(
        "grimble = \"2\";\nmodule m;\ninterface layered {{\n  attr layer: int;\n}}\n{defs}{}{}claim c {{ never A: layered depends on B: layered where {cond}; }}\n",
        nodes.concat(),
        flows.concat()
    );
    let model = ModelFiles::new().with_file("design/model.grmb", s.as_bytes());
    let mut out: Vec<_> = check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string().starts_with("CLAIM"))
        .map(|f| (f.rule.to_string(), f.message))
        .collect();
    out.sort();
    out
}

// frob:tests crates/grimble-model/src/expr.rs::Eval.call
#[test]
fn a_call_decides_the_claim_as_its_inlined_condition_does() {
    let defs = "fn below(a: layered, b: layered, k: key<int>) -> bool = attr k of a <= attr k of b;\n\
                fn low(n: layered) -> bool = attr layer of n <= 1;\n";
    let pairs = [
        ("below(A, B, layer)", "attr layer of A <= attr layer of B"),
        (
            "below(A, B, layer) and low(A)",
            "attr layer of A <= attr layer of B and attr layer of A <= 1",
        ),
        ("not low(B)", "not attr layer of B <= 1"),
    ];
    for (call, inline) in pairs {
        let (with_fn, plain) = (judged(defs, call), judged("", inline));
        assert!(!plain.is_empty(), "{inline}: the claim judges something");
        let strip = |v: &[(String, String)]| -> Vec<String> {
            v.iter()
                .map(|(c, m)| format!("{c} {}", m.split(" (").next().unwrap_or(m)))
                .collect()
        };
        assert_eq!(strip(&with_fn), strip(&plain), "{call}");
    }
}

// frob:tests crates/grimble-model/src/check/func.rs::Checker.fn_twice
#[test]
fn a_fn_declared_twice_is_a_duplicate() {
    let body = format!("{CRATE}{BELOW}{BELOW}");
    let m = one(&body, "DECL014");
    assert!(m.contains("fn `below` is declared twice"), "{m}");
}

// frob:tests crates/grimble-model/src/check/func.rs::Checker.check_fn
#[test]
fn a_param_naming_no_interface_is_an_unknown_interface() {
    let body = "fn f(n: nothing) -> bool = true;\n";
    let got = run(body);
    assert!(got.iter().any(|(c, _)| c == "MDL006"), "{got:?}");
}
