//! Tests of the `err` scan.

use super::*;

fn kinds(language: Language, text: &str) -> Vec<(Kind, Certainty)> {
    scan(language, text)
        .expect("scan")
        .into_iter()
        .map(|s| (s.kind, s.certainty))
        .collect()
}

const ONE_EMPTY: &[(Kind, Certainty)] = &[(Kind::EmptyHandler, Certainty::Certain)];

// frob:tests crates/grimble-lints/src/err.rs::scan
#[test]
fn each_language_flags_an_empty_catch_all_once() {
    assert_eq!(
        kinds(Language::Python, "try:\n    f()\nexcept:\n    pass\n"),
        ONE_EMPTY
    );
    assert_eq!(
        kinds(
            Language::Python,
            "try:\n    f()\nexcept Exception as e:\n    ...\n"
        ),
        ONE_EMPTY
    );
    assert_eq!(
        kinds(Language::TypeScript, "try { f(); } catch (e) { }\n"),
        ONE_EMPTY
    );
    assert_eq!(
        kinds(
            Language::CSharp,
            "class A { void M() { try { F(); } catch (Exception) { } } }\n"
        ),
        ONE_EMPTY
    );
    assert_eq!(
        kinds(
            Language::CSharp,
            "class A { void M() { try { F(); } catch { } } }\n"
        ),
        ONE_EMPTY
    );
    assert_eq!(
        kinds(
            Language::Rust,
            "fn f(r: Result<u8, E>) { match r { Ok(_) => {}, Err(_) => {} } }\n"
        ),
        ONE_EMPTY
    );
}

#[test]
fn a_silent_catch_all_with_a_body_is_err003() {
    let silent = &[(Kind::SilentCatchAll, Certainty::Certain)];
    assert_eq!(
        kinds(
            Language::Python,
            "try:\n    f()\nexcept Exception:\n    x = 1\n"
        ),
        silent
    );
    assert_eq!(
        kinds(Language::TypeScript, "try { f(); } catch (e) { x = 1; }\n"),
        silent
    );
    assert_eq!(
        kinds(
            Language::CSharp,
            "class A { void M() { try { F(); } catch (Exception e) { x = 1; } } }\n"
        ),
        silent
    );
}

// frob:ticket 01M9M05EK60ZNEGPC43JAMQ4WK
// frob:tests crates/grimble-lints/src/err.rs::rethrows_or_logs
#[test]
fn a_private_logger_logs_and_login_does_not() {
    let silent = &[(Kind::SilentCatchAll, Certainty::Certain)];
    let private = "try:\n    f()\nexcept Exception as e:\n    self._logger.exception(e)\n";
    assert!(kinds(Language::Python, private).is_empty());
    let login = "try:\n    f()\nexcept Exception:\n    login()\n";
    assert_eq!(kinds(Language::Python, login), silent);
}

#[test]
fn handlers_that_log_rethrow_or_catch_a_specific_type_are_clean() {
    assert!(
        kinds(
            Language::Python,
            "try:\n    f()\nexcept Exception:\n    logger.exception('x')\n"
        )
        .is_empty()
    );
    assert!(kinds(Language::Python, "try:\n    f()\nexcept:\n    raise\n").is_empty());
    assert!(
        kinds(
            Language::Python,
            "try:\n    f()\nexcept KeyError:\n    pass\n"
        )
        .is_empty()
    );
    assert!(
        kinds(
            Language::TypeScript,
            "try { f(); } catch (e) { console.error(e); throw e; }\n"
        )
        .is_empty()
    );
    assert!(kinds(Language::CSharp, "class A { void M() { try { F(); } catch (IOException) { } catch (Exception e) { throw; } } }\n").is_empty());
    assert!(kinds(Language::Rust, "fn f(r: Result<u8, E>) { match r { Ok(_) => {}, Err(e) => { tracing::warn!(?e); } } }\n").is_empty());
}

#[test]
fn a_discarded_result_is_certain_when_known_and_unknown_otherwise() {
    let known = "fn save() -> Result<(), E> { Ok(()) }\nfn f() { let _ = save(); }\n";
    assert_eq!(
        kinds(Language::Rust, known),
        [(Kind::DiscardedResult, Certainty::Certain)]
    );
}

#[test]
fn a_discarded_result_is_certain_when_known_and_unknown_otherwise_part_2() {
    let std = "fn f(tx: Tx) { let _ = tx.send(1); }\n";
    assert_eq!(
        kinds(Language::Rust, std),
        [(Kind::DiscardedResult, Certainty::Certain)]
    );
}

#[test]
fn a_discarded_result_is_certain_when_known_and_unknown_otherwise_part_3() {
    let unknown = "fn f() { let _ = mystery(); }\n";
    assert_eq!(
        kinds(Language::Rust, unknown),
        [(Kind::DiscardedResult, Certainty::Unknown)]
    );
}

#[test]
fn a_discarded_result_is_certain_when_known_and_unknown_otherwise_part_4() {
    let plain = "fn count() -> u8 { 1 }\nfn f() { let _ = count(); let _ = value; }\n";
    assert!(kinds(Language::Rust, plain).is_empty());
}

// frob:tests crates/grimble-lints/src/err.rs::scan
#[test]
fn a_discarded_method_and_macro_call_are_certain() {
    let certain = [(Kind::DiscardedResult, Certainty::Certain)];
    let method = "struct S;\nimpl S { fn save(&self) -> Result<(), E> { Ok(()) } }\nfn f(s: S) { let _ = s.save(); }\n";
    assert_eq!(kinds(Language::Rust, method), certain);
    let mac = "fn f(w: W) { let _ = writeln!(w, \"x\"); }\n";
    assert_eq!(kinds(Language::Rust, mac), certain);
}

// frob:tests crates/grimble-lints/src/err.rs::scan
#[test]
fn a_discarded_awaited_call_is_unknown() {
    let unknown = [(Kind::DiscardedResult, Certainty::Unknown)];
    let awaited = "async fn f() { let _ = mystery().await; }\n";
    assert_eq!(kinds(Language::Rust, awaited), unknown);
}

// frob:tests crates/grimble-lints/src/err.rs::scan
#[test]
fn a_qualified_call_is_certain_and_a_propagated_one_is_not_flagged() {
    let qualified = "fn f() { let _ = std::fs::remove_file(p); }\n";
    assert_eq!(
        kinds(Language::Rust, qualified),
        [(Kind::DiscardedResult, Certainty::Certain)]
    );
    let propagated = "fn f() -> Result<(), E> { let _ = mystery()?; Ok(()) }\n";
    assert!(kinds(Language::Rust, propagated).is_empty());
}

// frob:tests crates/grimble-lints/src/err.rs::scan
#[test]
fn an_empty_if_let_err_is_flagged_and_one_with_an_else_is_not() {
    assert_eq!(
        kinds(Language::Rust, "fn f(r: R) { if let Err(_) = r { } }\n"),
        ONE_EMPTY
    );
    assert!(
        kinds(
            Language::Rust,
            "fn f(r: R) { if let Err(_) = r { } else { g(); } }\n"
        )
        .is_empty()
    );
}

// frob:ticket 01M9R5JN9S39DFBHPX9P9DKTGQ
// frob:tests crates/grimble-lints/src/err.rs::scan
#[test]
fn every_spelling_of_an_empty_err_handler_is_flagged() {
    for src in [
        "fn f(r: R) { if let Err(_e) = r {} }\n",
        "fn f(r: R) { if let Err(_) = r {} }\n",
        "fn f(r: R) { if let Err(_e) = r { } }\n",
        "fn f(r: R) { match r { Ok(_) => {}, Result::Err(_) => {} } }\n",
        "fn f(r: R) { match r { Ok(_) => {}, std::result::Result::Err(_) => {} } }\n",
        "fn f(r: R) { match r { Ok(_) => {}, Err(_) => { /* nothing */ } } }\n",
        "fn f(r: R) { match r { Ok(_) => {}, Err(_) => { // nothing\n } } }\n",
        "fn f(r: R) { if let Err(_) = r { /* ignored */ } }\n",
        "fn f(r: R) { match r { Ok(_) => {}, Err(_) | Err(_) => {} } }\n",
    ] {
        assert_eq!(kinds(Language::Rust, src), ONE_EMPTY, "{src}");
    }
}

// frob:ticket 01M9R5JN9S39DFBHPX9P9DKTGQ
// frob:tests crates/grimble-lints/src/err.rs::scan
#[test]
fn an_err_handler_with_a_statement_or_a_non_err_pattern_stays_clean() {
    for src in [
        "fn f(r: R) { match r { Ok(_) => {}, Result::Err(e) => { g(e); } } }\n",
        "fn f(r: R) { match r { Ok(_) => {}, Err(_) | Ok(_) => {} } }\n",
        "fn f(r: R) { match r { Ok(_) => {}, MyErr(_) => {} } }\n",
        "fn f(r: R) { if let Err(_e) = r { /* x */ g(); } }\n",
    ] {
        assert!(kinds(Language::Rust, src).is_empty(), "{src}");
    }
}

#[test]
fn an_unsupported_language_has_no_sites() {
    assert!(kinds(Language::Markdown, "# x\n").is_empty());
}

// frob:tests crates/grimble-lints/src/err.rs::Kind.rule_id
#[test]
fn rule_ids_follow_kinds() {
    assert_eq!(Kind::EmptyHandler.rule_id(), "ERR001");
    assert_eq!(Kind::DiscardedResult.rule_id(), "ERR002");
    assert_eq!(Kind::SilentCatchAll.rule_id(), "ERR003");
}

// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
// frob:tests crates/grimble-lints/src/err.rs::handler_site
#[test]
fn a_log_word_inside_a_python_comment_does_not_make_a_handler_clean() {
    let py = "try:\n    f()\nexcept Exception:\n    # logger.error(e)\n    pass\n";
    assert_eq!(kinds(Language::Python, py), ONE_EMPTY);
}

// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
// frob:tests crates/grimble-lints/src/err.rs::handler_site
#[test]
fn a_throw_inside_a_typescript_comment_does_not_make_a_handler_clean() {
    let ts = "try { f(); } catch (e) { /* throw e */ }\n";
    assert_eq!(kinds(Language::TypeScript, ts), ONE_EMPTY);
}

// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
// frob:tests crates/grimble-lints/src/err.rs::catch_all
#[test]
fn a_csharp_filter_makes_a_handler_specific() {
    let src = "class A { void M() { try { F(); } catch (Exception e) when (e.Ok) { } } }\n";
    assert!(kinds(Language::CSharp, src).is_empty());
}

// frob:tests crates/grimble-lints/src/err.rs::discarded_let
#[test]
fn a_discarded_command_run_is_certain() {
    let certain = [(Kind::DiscardedResult, Certainty::Certain)];
    for src in [
        "fn f() { let _ = Command::new(\"git\").arg(\"x\").output(); }\n",
        "fn f() { let _ = std::PROC::Command::new(\"git\").status(); }\n",
        "async fn f() { let _ = tokio::PROC::Command::new(\"git\").spawn(); }\n",
    ] {
        let src = src.replace("PROC", "process");
        assert_eq!(kinds(Language::Rust, &src), certain, "{src}");
    }
}

// frob:tests crates/grimble-lints/src/err.rs::discarded_let
#[test]
fn an_output_call_not_on_a_command_is_not_certain() {
    for src in [
        "fn f(b: B) { let _ = b.output(); }\n",
        "fn f() { let _ = Builder::new().output(); }\n",
        "fn f() { let _ = Command::new(\"git\").arg(\"x\"); }\n",
    ] {
        let got = kinds(Language::Rust, src);
        assert!(
            !got.iter().any(|k| k.1 == Certainty::Certain),
            "{src}: {got:?}"
        );
    }
}
