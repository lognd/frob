//! Language v3 slice 2: `grimble fmt` prints the v3 canonical forms and rewrites the old
//! spellings (`impl S for *`, `impl S for SCENARIO`, `verified_by .. for ..`) when that is lossless.

// frob:ticket 01MA2YSP89QF77NVD780NTVW0K

use grimble_model::dump::u_signature;
use grimble_model::fmt::format_file;
use grimble_model::fold::fold_file;
use grimble_model::parse::parse_file;

const HEAD: &str = "grimble = \"2\";\nmodule m;\n\n";

fn fmt(src: &str) -> String {
    let p = parse_file("m.grmb", src.as_bytes());
    assert!(p.diags.is_empty(), "{:?}", p.diags);
    format_file(&p).expect("formats")
}

fn sig(src: &str) -> String {
    let p = parse_file("m.grmb", src.as_bytes());
    u_signature(&fold_file(&p, "").expect("fold"))
}

/// fmt is a fixed point and reads back as the same model; returns the formatted text.
fn checked(src: &str) -> String {
    let once = fmt(src);
    let twice = fmt(&once);
    if twice != once {
        let a: Vec<&str> = once.lines().collect();
        let b: Vec<&str> = twice.lines().collect();
        let at = (0..a.len().max(b.len()))
            .find(|&i| a.get(i) != b.get(i))
            .unwrap_or(0);
        panic!(
            "fmt is not a fixed point at line {at}:\n once : {:?}\n twice: {:?}",
            &a[at.saturating_sub(2)..(at + 3).min(a.len())],
            &b[at.saturating_sub(2)..(at + 3).min(b.len())]
        );
    }
    let (x, y) = (sig(src), sig(&once));
    if x != y {
        let at = x.chars().zip(y.chars()).take_while(|(a, b)| a == b).count();
        let cut = |t: &str| {
            t.chars()
                .skip(at.saturating_sub(150))
                .take(400)
                .collect::<String>()
        };
        panic!("model differs:\n before: {}\n after : {}", cut(&x), cut(&y));
    }
    once
}

const GROUPED: &str = "system s {\n  step charge {\n    pay : { ok, declined } {\n      handler \"a.py::pay\";\n      ok verified_by \"t.py::ok\";\n      declined verified_by \"t.py::no\", \"t.py::no2\";\n    }\n    refund;\n  }\n}\n";

// frob:tests crates/grimble-model/src/fmt/plan.rs::Printer.step_group
#[test]
fn grouped_step_prints_as_written() {
    let once = checked(&format!("{HEAD}{GROUPED}"));
    let want = "system s {\n  step charge {\n    pay : { ok, declined } {\n      handler \"a.py::pay\";\n      declined verified_by \"t.py::no\", \"t.py::no2\";\n      ok verified_by \"t.py::ok\";\n    }\n\n    refund;\n  }\n}\n";
    assert_eq!(once, format!("{HEAD}{want}"));
}

// frob:tests crates/grimble-model/src/fmt/plan.rs::Regroup.new
#[test]
fn old_impl_for_star_folds_into_the_step() {
    let old = format!(
        "{HEAD}system s {{\n  step charge.pay : {{ ok, declined }};\n  step charge.refund;\n  impl charge.pay for * {{\n    handler \"a.py::pay\";\n    verified_by \"t.py::ok\" for charge.pay.ok;\n    verified_by \"t.py::no\" for charge.pay.declined;\n    verified_by \"t.py::no2\" for charge.pay.declined;\n  }}\n}}\n"
    );
    let once = checked(&old);
    assert!(!once.contains("impl "), "{once}");
    assert!(once.contains("step charge {"), "{once}");
    assert!(
        once.contains("declined verified_by \"t.py::no\", \"t.py::no2\";"),
        "{once}"
    );
    assert!(once.contains("ok verified_by \"t.py::ok\";"), "{once}");
}

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
// frob:tests crates/grimble-model/src/fmt/plan.rs::Printer.plan_item
#[test]
fn top_level_never_uses_prints_and_round_trips() {
    let src = format!(
        "{HEAD}system s {{\n  step system.pay;\n  step system.refund;\n  actor u : human;\n  never u uses system.pay,   system.refund;\n}}\n"
    );
    let once = checked(&src);
    assert!(
        once.contains("never u uses system.pay, system.refund;"),
        "{once}"
    );
}

// frob:tests crates/grimble-model/src/fmt/plan.rs::Printer.step_decl
#[test]
fn old_impl_for_scenario_becomes_in_scenario() {
    let old = format!(
        "{HEAD}system s {{\n  step charge.pay : {{ ok }};\n  scenario sc {{\n    charge.pay -> end ok;\n  }}\n  impl charge.pay for * {{\n    handler \"a.py::pay\";\n  }}\n  impl charge.pay for sc {{\n    handler \"b.py::pay\";\n  }}\n}}\n"
    );
    let once = checked(&old);
    assert!(!once.contains("impl "), "{once}");
    assert!(once.contains("in scenario sc {"), "{once}");
    assert!(once.contains("step charge.pay : { ok } {"), "{once}");
}

// frob:tests crates/grimble-model/src/fmt/plan.rs::foldable
#[test]
fn impls_that_cannot_move_losslessly_print_unchanged() {
    for body in [
        // a comment would be lost
        "step a.b;\n  // keep\n  impl a.b for * {\n    handler \"x.py::f\";\n  }\n",
        // `attr` would change owner inside a step body
        "step a.b;\n  impl a.b for * {\n    handler \"x.py::f\";\n    attr k = 1;\n  }\n",
        // an empty impl is an impl, an empty body is not
        "step a.b;\n  impl a.b for * { }\n",
        // the step is not in this list
        "impl a.b for * {\n    handler \"x.py::f\";\n  }\n",
        // two impls for one target
        "step a.b;\n  impl a.b for * {\n    handler \"x.py::f\";\n  }\n  impl a.b for * {\n    handler \"y.py::f\";\n  }\n",
        // a one-segment step has no body spelling
        "step solo;\n  impl solo for * {\n    handler \"x.py::f\";\n  }\n",
    ] {
        let once = checked(&format!("{HEAD}system s {{\n  {body}}}\n"));
        assert!(once.contains("impl "), "{once}");
    }
}

// frob:tests crates/grimble-model/src/fmt/plan.rs::chain_text
#[test]
fn terminal_evidence_joins_with_commas() {
    let src = format!(
        "{HEAD}system s {{\n  step system.pay;\n  scenario sc {{\n    system.pay -> end ok verified_by \"t.py::a\", planned \"t.py::b\";\n  }}\n}}\n"
    );
    let once = checked(&src);
    assert!(
        once.contains("end ok verified_by \"t.py::a\", planned \"t.py::b\";"),
        "{once}"
    );
}

// frob:tests crates/grimble-model/src/fmt/plan.rs::pclause_text
#[test]
fn never_uses_survives_and_assumed_print() {
    let src = format!(
        "{HEAD}system s {{\n  assumed clock \"clocks agree\" because=\"ntp\" owner=\"ops\" until=\"2027-01-01\";\n  step system.pay;\n  actor u : human {{\n    never uses system.pay;\n  }}\n  goal g {{\n    v {{ survives f.a, f.b; }}\n  }}\n}}\n"
    );
    let once = checked(&src);
    for want in [
        "never uses system.pay;",
        "survives f.a, f.b;",
        "assumed clock \"clocks agree\"",
    ] {
        assert!(once.contains(want), "{want}\n{once}");
    }
}

// frob:tests crates/grimble-model/src/fmt/plan.rs::Printer.step_decl
#[test]
fn split_file_impl_and_property_evidence_round_trip() {
    let src = format!(
        "{HEAD}system s {{\n  step system.charge idempotent;\n  impl system.charge {{\n    handler \"pay.py::charge\";\n    idempotent verified_by \"t.py::i\";\n  }}\n}}\n"
    );
    let once = checked(&src);
    assert!(
        once.contains("idempotent verified_by \"t.py::i\";"),
        "{once}"
    );
}

// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
fn comments_on_grouped_steps_stay_with_their_step() {
    let src = format!(
        "{HEAD}system s {{\n  step charge {{\n    /// pays\n    pay : {{ ok }} {{\n      handler \"a.py::pay\";\n    }}\n    // refunds\n    refund;\n  }}\n}}\n"
    );
    let once = checked(&src);
    assert!(once.contains("/// pays\n"), "{once}");
    assert!(once.contains("// refunds\n"), "{once}");
}

/// The v3 examples of the design page, cut to what the parser builds.
fn example(f: &str) -> String {
    let path = format!(
        "{}/../../docs/design/grimble/examples/{f}",
        env!("CARGO_MANIFEST_DIR")
    );
    let src = std::fs::read_to_string(path).expect("example exists");
    let mut out = String::new();
    for line in src.lines() {
        let t = line.trim_start();
        if t.starts_with("grimble =") {
            out.push_str("grimble = \"2\";\n");
        } else if !["within ", "atomic ", "approval ", "bound ", "channel "]
            .iter()
            .any(|w| t.starts_with(w))
        {
            let mut l = line.to_owned();
            if let Some(i) = l.find("verified_by sorry") {
                let end = l[i..].find(';').map_or(l.len(), |j| i + j);
                l.replace_range(i..end, "verified_by \"tests/x.py::t\"");
            }
            let l = l
                .replace(" within 3 s", "")
                .replace(" within 5 s", "")
                .replace(" assuming spring_return_valve", "");
            out.push_str(&l);
            out.push('\n');
        }
    }
    out
}

// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
// frob:ticket 01MB95NAMP35YSKWEDN63324RF
fn v3_examples_format_to_a_fixed_point_with_the_same_model() {
    for f in ["crunk-v3.grmb.draft", "irrigator-v3.grmb.draft"] {
        let src = example(f);
        let p = parse_file(f, src.as_bytes());
        assert!(p.diags.is_empty(), "{f}: {:?}", p.diags.first());
        // the examples are not in canonical order, which moves floating banners: check from the
        // canonical text on
        let once = checked(&fmt(&src));
        assert!(
            once.lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .all(|l| !l.contains(" for *")),
            "{f}\n{once}"
        );
    }
}

// frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
// frob:tests crates/grimble-model/src/fmt/plan.rs::pclause_text
#[test]
fn channel_clause_prints_canonically_and_idempotently() {
    let src =
        format!("{HEAD}system s {{\n  actor u : human {{\n    channel   cli ,ui;\n  }}\n}}\n");
    let once = checked(&src);
    assert!(once.contains("channel cli, ui;"), "{once}");
}

// frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
// frob:tests crates/grimble-model/src/fmt/plan.rs::pclause_text
#[test]
fn goal_bound_formats_and_is_a_fixed_point() {
    let out = checked(&format!(
        "{HEAD}system s {{\n  goal g {{\n    v {{ bound   latency <= 200 ms; critical; }}\n  }}\n}}\n"
    ));
    assert!(out.contains("bound latency <= 200 ms;"), "{out}");
}
