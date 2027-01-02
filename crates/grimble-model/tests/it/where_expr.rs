//! Conditions in `where` (comptime.md 2.4 and 11.4, slice CT4): `and`, `or`, `not`, constants, `in`, several keys,
//! reflection and `has`. The members must equal the pairs for which a reference evaluator of the expression holds.

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3

use std::collections::BTreeSet;
use std::fmt::Write as _;

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

/// (rule, message) of every finding whose rule starts with `prefix`.
fn findings(text: &str, prefix: &str) -> Vec<(String, String)> {
    let files = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    let mut out: Vec<_> = check_model(&files)
        .into_iter()
        .filter(|f| f.rule.to_string().starts_with(prefix))
        .map(|f| (f.rule.to_string(), f.message))
        .collect();
    out.sort();
    out
}

const IFACES: &str = "interface layered {\n  attr layer: int;\n  optional attr stage: str;\n}\ninterface marked {\n}\n";

/// A model of nodes `(name, layer, stage, marked)` with a flow from every node to every other, then the claim.
fn mesh(nodes: &[(String, i64, Option<&str>, bool)], cond: &str) -> String {
    let mut s = format!("grimble = \"2\";\nmodule m;\n{IFACES}");
    for (n, layer, stage, marked) in nodes {
        writeln!(s, "node {n} : trusted {{\n  clearance Secret;\n  implements layered;\n  attr layer = {layer};").unwrap();
        if let Some(st) = stage {
            writeln!(s, "  attr stage = \"{st}\";").unwrap();
        }
        if *marked {
            s.push_str("  implements marked;\n");
        }
        s.push_str("}\n");
    }
    let mut i = 0;
    for (a, ..) in nodes {
        for (b, ..) in nodes {
            if a != b {
                writeln!(s, "flow f{i} : {a} writes {b} {{\n  sends Public;\n}}").unwrap();
                i += 1;
            }
        }
    }
    writeln!(
        s,
        "claim fence {{\n  never A: layered depends on B: layered where {cond};\n}}"
    )
    .unwrap();
    s
}

/// The `(x, y)` of every `` `never x depends on y` `` finding of the claim.
fn members(text: &str) -> BTreeSet<(String, String)> {
    findings(text, "CLAIM")
        .into_iter()
        .filter_map(|(_, m)| {
            let rest = m.strip_prefix("`never ")?;
            let (x, rest) = rest.split_once(" depends on ")?;
            let (y, _) = rest.split_once('`')?;
            Some((x.to_owned(), y.to_owned()))
        })
        .collect()
}

// ----- the reference evaluator -----

type Node = (String, i64, Option<&'static str>, bool);

/// An expression of the random grammar, with its text and its meaning written twice, independently.
#[derive(Clone, Debug)]
enum Ex {
    Lit(bool),
    /// `attr layer of V op K`, op one of `<`, `<=`, `=`, `!=`.
    LayerConst(usize, &'static str, i64),
    /// `attr layer of A op attr layer of B` (or the reverse).
    LayerLayer(&'static str, bool),
    /// `name of V = "n"`.
    NameIs(usize, usize),
    /// `name of V in ["a", "b"]`.
    NameIn(usize, Vec<usize>),
    Has(usize),
    /// `has attr stage of V and attr stage of V = "s"`.
    StageIs(usize, &'static str),
    Marked(usize),
    Not(Box<Ex>),
    And(Box<Ex>, Box<Ex>),
    Or(Box<Ex>, Box<Ex>),
}

const VARS: [&str; 2] = ["A", "B"];
const NAMES: [&str; 5] = ["n0", "n1", "n2", "n3", "n4"];
const STAGES: [&str; 2] = ["alpha", "beta"];
const OPS: [&str; 4] = ["<", "<=", "=", "!="];

impl Ex {
    fn text(&self) -> String {
        match self {
            Self::Lit(b) => b.to_string(),
            Self::LayerConst(v, op, k) => format!("attr layer of {} {op} {k}", VARS[*v]),
            Self::LayerLayer(op, rev) => {
                let (l, r) = if *rev { ("B", "A") } else { ("A", "B") };
                format!("attr layer of {l} {op} attr layer of {r}")
            }
            Self::NameIs(v, n) => format!("name of {} = \"{}\"", VARS[*v], NAMES[*n]),
            Self::NameIn(v, ns) => format!(
                "name of {} in [{}]",
                VARS[*v],
                ns.iter()
                    .map(|n| format!("\"{}\"", NAMES[*n]))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Has(v) => format!("has attr stage of {}", VARS[*v]),
            Self::StageIs(v, s) => format!(
                "(has attr stage of {v} and attr stage of {v} = \"{s}\")",
                v = VARS[*v]
            ),
            Self::Marked(v) => format!("{} is marked", VARS[*v]),
            Self::Not(e) => format!("not ({})", e.text()),
            Self::And(l, r) => format!("({}) and ({})", l.text(), r.text()),
            Self::Or(l, r) => format!("({}) or ({})", l.text(), r.text()),
        }
    }

    /// Whether the pair `(a, b)` satisfies the expression.
    fn holds(&self, pair: (&Node, &Node)) -> bool {
        let pick = |v: usize| if v == 0 { pair.0 } else { pair.1 };
        let cmp = |op: &str, l: i64, r: i64| match op {
            "<" => l < r,
            "<=" => l <= r,
            "=" => l == r,
            _ => l != r,
        };
        match self {
            Self::Lit(b) => *b,
            Self::LayerConst(v, op, k) => cmp(op, pick(*v).1, *k),
            Self::LayerLayer(op, rev) => {
                let (l, r) = if *rev {
                    (pair.1.1, pair.0.1)
                } else {
                    (pair.0.1, pair.1.1)
                };
                cmp(op, l, r)
            }
            Self::NameIs(v, n) => pick(*v).0 == NAMES[*n],
            Self::NameIn(v, ns) => ns.iter().any(|n| pick(*v).0 == NAMES[*n]),
            Self::Has(v) => pick(*v).2.is_some(),
            Self::StageIs(v, s) => pick(*v).2 == Some(*s),
            Self::Marked(v) => pick(*v).3,
            Self::Not(e) => !e.holds(pair),
            Self::And(l, r) => l.holds(pair) && r.holds(pair),
            Self::Or(l, r) => l.holds(pair) || r.holds(pair),
        }
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n).unwrap()).unwrap()
    }

    fn expr(&mut self, depth: usize) -> Ex {
        let k = if depth == 0 {
            self.next(9)
        } else {
            self.next(13)
        };
        let v = self.next(2);
        match k {
            0 => Ex::Lit(self.next(2) == 0),
            1 | 2 => Ex::LayerConst(v, OPS[self.next(4)], i64::try_from(self.next(4)).unwrap()),
            3 => Ex::LayerLayer(OPS[self.next(4)], self.next(2) == 0),
            4 => Ex::NameIs(v, self.next(5)),
            5 => Ex::NameIn(v, (0..=self.next(3)).map(|_| self.next(5)).collect()),
            6 => Ex::Has(v),
            7 => Ex::StageIs(v, STAGES[self.next(2)]),
            8 => Ex::Marked(v),
            9 | 10 => Ex::Not(Box::new(self.expr(depth - 1))),
            11 => Ex::And(
                Box::new(self.expr(depth - 1)),
                Box::new(self.expr(depth - 1)),
            ),
            _ => Ex::Or(
                Box::new(self.expr(depth - 1)),
                Box::new(self.expr(depth - 1)),
            ),
        }
    }
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower_expr
#[test]
fn members_equal_the_pairs_of_the_reference_evaluator() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut nonempty = 0;
    for round in 0..60 {
        let count = 3 + rng.next(3);
        let nodes: Vec<Node> = (0..count)
            .map(|i| {
                let stage = [None, Some(STAGES[0]), Some(STAGES[1])][rng.next(3)];
                (
                    NAMES[i].to_owned(),
                    i64::try_from(rng.next(4)).unwrap(),
                    stage,
                    rng.next(2) == 0,
                )
            })
            .collect();
        let ex = rng.expr(3);
        let want: BTreeSet<(String, String)> = nodes
            .iter()
            .flat_map(|a| nodes.iter().map(move |b| (a, b)))
            .filter(|(a, b)| a.0 != b.0 && ex.holds((a, b)))
            .map(|(a, b)| (a.0.clone(), b.0.clone()))
            .collect();
        let text = mesh(&nodes, &ex.text());
        let loads = findings(&text, "DECL")
            .into_iter()
            .chain(findings(&text, "MDL"))
            .collect::<Vec<_>>();
        let loads: Vec<_> = loads
            .into_iter()
            .filter(|(_, m)| !m.starts_with("where-vacuous"))
            .collect();
        assert!(
            loads.is_empty(),
            "round {round}: {} gave {loads:?}",
            ex.text()
        );
        let got = members(&text);
        if want.is_empty() {
            // a vacuous claim says so with MDL009 and has no members
            assert!(got.is_empty(), "round {round}: {} {got:?}", ex.text());
        } else {
            nonempty += 1;
            assert_eq!(got, want, "round {round}: {}", ex.text());
        }
    }
    assert!(
        nonempty > 20,
        "the random conditions were too often empty: {nonempty}"
    );
}

// ----- parse and format -----

/// The formatted text of `src`.
fn fmt(src: &str) -> String {
    format_file(&parse_file("design/model.grmb", src.as_bytes())).expect("formats")
}

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

fn claim(cond: &str) -> String {
    format!("{HEAD}claim c {{\n  never A depends on B where {cond};\n}}\n")
}

// frob:tests crates/grimble-model/src/expr.rs::written
#[test]
fn a_condition_formats_canonically_and_is_a_fixed_point() {
    for (given, want) in [
        (
            "not kind of A = \"x\" or B is marked and true",
            "not kind of A = \"x\" or B is marked and true",
        ),
        (
            "(A is marked or B is marked) and not (name of A = \"n\")",
            "(A is marked or B is marked) and not name of A = \"n\"",
        ),
        ("(((true)))", "true"),
        (
            "name of A in [ \"a\" ,\"b\" ]",
            "name of A in [\"a\", \"b\"]",
        ),
        (
            "not (A is marked and B is marked)",
            "not (A is marked and B is marked)",
        ),
        (
            "attr layer of A < 3 and (true or false)",
            "attr layer of A < 3 and (true or false)",
        ),
        (
            "has attr stage of A and attr stage of A != \"x\"",
            "has attr stage of A and attr stage of A != \"x\"",
        ),
    ] {
        let once = fmt(&claim(given));
        assert!(
            once.contains(&format!("where {want};")),
            "{given} -> {once}"
        );
        assert_eq!(fmt(&once), once, "{given}");
    }
}

#[test]
fn a_single_comparison_of_one_key_keeps_the_legacy_shape() {
    let text = claim("attr layer of A <= attr layer of B");
    let once = fmt(&text);
    assert!(
        once.contains("where attr layer of A <= attr layer of B;"),
        "{once}"
    );
    let parsed = parse_file("design/model.grmb", text.as_bytes());
    assert!(parsed.diags.is_empty(), "{:?}", parsed.diags);
}

#[test]
fn deferred_forms_are_refused_with_their_slice() {
    for (cond, word) in [("some X in nodes", "some"), ("count of A", "count")] {
        let parsed = parse_file("design/model.grmb", claim(cond).as_bytes());
        assert!(
            parsed
                .diags
                .iter()
                .any(|d| d.message.contains(word) || d.message.contains("not built")),
            "{cond}: {:?}",
            parsed.diags
        );
    }
    let ranged = parse_file(
        "design/model.grmb",
        claim("attr layer of A in 0..=3").as_bytes(),
    );
    assert!(!ranged.diags.is_empty());
}

// ----- DECL006 -----

const LAYERED: &str = "interface layered {\n  attr layer: int;\n  optional attr stage: str;\n}\n";

fn typed(cond: &str) -> String {
    format!(
        "{HEAD}{LAYERED}claim c {{\n  never A: layered depends on B: layered where {cond};\n}}\n"
    )
}

// frob:tests crates/grimble-model/src/check/where_expr.rs::where_expr_sound
#[test]
fn m12_golden_a_where_that_is_not_a_bool() {
    let got = findings(&typed("attr layer of A"), "DECL006");
    assert_eq!(got.len(), 1, "{got:?}");
    let want = "claim `c` has a `where` that is an int, not a bool\n  here    never A: layered depends on B: layered where attr layer of A;\n                                                       ^^^^^^^^^^^^^^^\n  wants   a condition that is true or false\n  got     `attr layer of A` is an int\n  fix     compare it: `attr layer of A = ...`\n  see     frob explain DECL006";
    assert_eq!(got[0].1, want, "{}", got[0].1);
}

// frob:tests crates/grimble-model/src/check/where_expr.rs::where_expr_sound
#[test]
fn decl006_names_each_wrong_operator() {
    for (cond, needle) in [
        ("attr layer of A < \"x\"", "orders a str"),
        ("attr layer of A = \"x\"", "compares an int with a str"),
        ("name of A < name of B", "orders a str"),
        ("attr layer of A and true", "gives `and` an int"),
        ("not attr layer of A", "gives `not` an int"),
        ("attr layer of A in [\"x\"]", "tests an int against a str"),
    ] {
        let got = findings(&typed(cond), "DECL006");
        assert!(
            got.iter().any(|(_, m)| m.contains(needle)
                && m.contains("wants")
                && m.contains("got")
                && m.contains("fix")
                && m.contains("see")),
            "{cond}: {got:?}"
        );
    }
}

// frob:tests crates/grimble-model/src/check/where_expr.rs::where_expr_sound
#[test]
fn a_typed_condition_raises_nothing() {
    for cond in [
        "attr layer of A < attr layer of B and not A is B",
        "attr layer of A = 1 or attr layer of B != 2",
        "name of A = \"x\" and kind of B = \"node\"",
        "attr layer of A in [1, 2, 3]",
        "true",
    ] {
        let got: Vec<_> = findings(&typed(cond), "DECL")
            .into_iter()
            .chain(findings(&typed(cond), "MDL"))
            .filter(|(_, m)| !m.starts_with("where-vacuous"))
            .collect();
        assert!(got.is_empty(), "{cond}: {got:?}");
    }
}

// frob:ticket 01MBB329DC7KY9J2BJBGXCRCR2
#[test]
fn an_undeclared_key_is_decl002() {
    let got = findings(&typed("attr layr of A < 3"), "DECL002");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].1.contains("layr"), "{got:?}");
}

// frob:ticket 01MBB329DC7KY9J2BJBGXCRCR2
#[test]
fn an_unknown_node_is_mdl006() {
    let got = findings(&typed("A = nowhere.node"), "MDL006");
    assert_eq!(got.len(), 1, "{got:?}");
}

// ----- DECL017 -----

// frob:tests crates/grimble-model/src/check/where_expr.rs::guards
#[test]
fn m12_golden_an_unguarded_optional_read() {
    let got = findings(&typed("attr stage of A = \"alpha\""), "DECL017");
    assert_eq!(got.len(), 1, "{got:?}");
    let want = "claim `c` reads `attr stage` of `A`, which may have no `stage`\n  here    never A: layered depends on B: layered where attr stage of A = \"alpha\";\n                                                       ^^^^^^^^^^^^^^^\n  wants   every node `A` can be to have `attr stage`\n  got     `layered` does not require `attr stage`\n  fix     guard the read: `has attr stage of A and ...` before it\n  or      make the member required: `interface I { attr stage: TYPE; }` on the bound interface\n  see     frob explain DECL017";
    assert_eq!(got[0].1, want, "{}", got[0].1);
}

// frob:tests crates/grimble-model/src/check/where_expr.rs::guards
#[test]
fn guards_hold_through_and_or_and_not() {
    let clean = [
        "has attr stage of A and attr stage of A = \"x\"",
        "not has attr stage of A or attr stage of A = \"x\"",
        "not (not has attr stage of A or attr stage of A = \"x\") or true and (has attr stage of B and attr stage of B = \"y\")",
        "attr layer of A = 1",
        "has attr stage of A and has attr stage of B and attr stage of A = attr stage of B",
    ];
    for cond in clean {
        assert!(findings(&typed(cond), "DECL017").is_empty(), "{cond}");
    }
    let dirty = [
        "attr stage of A = \"x\" and has attr stage of A",
        "has attr stage of A or attr stage of A = \"x\"",
        "not has attr stage of A and attr stage of A = \"x\"",
        "has attr stage of A and attr stage of B = \"x\"",
        "(has attr stage of A or true) and attr stage of A = \"x\"",
    ];
    for cond in dirty {
        assert_eq!(findings(&typed(cond), "DECL017").len(), 1, "{cond}");
    }
}

#[test]
fn a_variable_bound_to_an_unread_interface_needs_no_guard_for_reflection() {
    let text =
        format!("{HEAD}{LAYERED}claim c {{\n  never A depends on B where name of A = \"x\";\n}}\n");
    assert!(findings(&text, "DECL").is_empty());
}
