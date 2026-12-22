//! Error facts of C and C++ waypoints (`error_facts::of_waypoints`): a throw is a raise fact, errno and
//! return codes name members, `noexcept` is an unproven claim, and nothing is ever Exact.

// frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5

use gob_ir::Answer;
use gob_ir::error_flow::ErrorFacts;
use grimble_model::ModelFiles;

const WEB_CPP: &str = "struct PaymentDeclined {};\n\nint pay(int n) {\n  if (n < 0) throw PaymentDeclined();\n  return n;\n}\n\nint quiet(int n) { return n; }\n\nvoid held() noexcept { throw PaymentDeclined(); }\n\nint twice(int n) { return n; }\nint twice(long n) { return n; }\n\nvoid opaque() { vendor::go(); }\n";

const WEB_C: &str = "#include <errno.h>\n\nint open_it(const char *p) {\n  if (!p) { errno = EINVAL; return -1; }\n  return 0;\n}\n\nvoid bail(void) { abort(); }\n";

fn plan_model(handler: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\
system s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy {{ }} }}\n  step system.pay : {{ ok, declined }};\n  scenario sc satisfies customer.buy {{\n    system.pay => {{\n      ok => end ok;\n      declined => end ok;\n    }}\n  }}\n}}\n\
impl system.pay for sc {{ handler \"{handler}\"; in node web; chain {{ call c \"{handler}\" {{ PaymentDeclined => declined; }} }} }}\n\
node web : trusted {{ kind component; owns \"web/**\"; }}\n"
    )
}

fn facts_for(handler: &str) -> Vec<ErrorFacts> {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in [("web/run.cpp", WEB_CPP), ("web/run.c", WEB_C)] {
        let p = dir.path().join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
    }
    let mf = ModelFiles::new().with_file("design/m.grmb", plan_model(handler).into_bytes());
    let model = grimble_bind::model::load(&mf);
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let code = grimble_bind::code::Code::build(dir.path(), &walked.files);
    grimble_bind::error_facts::of_waypoints(dir.path(), &walked.files, &code, &model)
        .into_values()
        .collect()
}

fn lo(f: &ErrorFacts) -> Vec<String> {
    f.errors
        .lo()
        .map(|s| s.members.iter().cloned().collect())
        .unwrap_or_default()
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_throwing_cpp_waypoint_carries_a_raise_fact_but_is_not_exact() {
    let got = facts_for("web/run.cpp::pay");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(lo(&got[0]), ["PaymentDeclined"]);
    assert!(!got[0].errors.is_exact(), "{got:?}");
    assert!(
        got[0]
            .reasons
            .iter()
            .any(|r| r == "cpp:throw:PaymentDeclined")
    );
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_cpp_waypoint_that_never_throws_has_no_raise_fact_and_stays_unresolved() {
    let got = facts_for("web/run.cpp::quiet");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(lo(&got[0]).is_empty());
    assert!(!got[0].errors.is_exact(), "an unproven body is never Exact");
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_noexcept_waypoint_is_an_unproven_claim_and_unknown() {
    let got = facts_for("web/run.cpp::held");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].errors, Answer::Unknown);
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn an_unresolved_library_callee_is_a_reasoned_gap() {
    let got = facts_for("web/run.cpp::opaque");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0]
            .reasons
            .iter()
            .any(|r| r.starts_with("cpp:unresolved-call:vendor::go"))
    );
    assert!(got[0].errors.hi().is_some_and(|h| h.open));
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_c_waypoint_names_errno_members_and_a_panic_is_not_one() {
    let got = facts_for("web/run.c::open_it");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(lo(&got[0]), ["errno::EINVAL"]);
    let bail = facts_for("web/run.c::bail");
    assert!(lo(&bail[0]).is_empty());
    assert!(bail[0].reasons.iter().any(|r| r == "c:panic:abort"));
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_missing_selector_has_no_facts_and_an_overload_set_is_unknown() {
    assert!(facts_for("web/run.cpp::missing").is_empty());
    let twice = facts_for("web/run.cpp::twice");
    assert!(
        twice.iter().all(|f| f.errors == Answer::Unknown),
        "an overload set is ambiguous, never guessed: {twice:?}"
    );
}
