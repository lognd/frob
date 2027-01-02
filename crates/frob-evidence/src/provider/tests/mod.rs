use super::*;

// frob:ticket 01M9R5HBSKNX4YMF36V6G7WBED
// frob:tests crates/frob-evidence/src/provider.rs::run_command
#[test]
fn a_refused_command_tool_logs_no_raw_warn_line_above_the_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let runner = Runner::new(gob_exec::Limits { jobs: 1 });
    let mut refused = false;
    let events = gob_log::testing::capture("warn", || {
        let got = run_command(
            &runner,
            &[],
            dir.path(),
            &["frob-no-such-tool".to_owned()],
            Duration::from_secs(5),
        );
        refused = matches!(got, Err(EvidenceError::ToolNotAllowed { .. }));
    });
    assert!(refused);
    assert!(events.is_empty(), "{events:?}");
}

// frob:tests crates/frob-evidence/src/provider.rs::read_regular_under
// frob:ticket 01M9NBVN0RCRTJ023458R0Q72V
#[test]
fn read_regular_under_reads_a_file_and_reports_missing_and_non_regular() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("a.txt"), b"abc").expect("write");
    std::fs::create_dir(dir.path().join("d")).expect("dir");
    assert_eq!(
        read_regular_under(dir.path(), "a.txt").expect("read"),
        b"abc"
    );
    assert!(matches!(
        read_regular_under(dir.path(), "none.txt"),
        Err(EvidenceError::Io { .. })
    ));
    assert!(matches!(
        read_regular_under(dir.path(), "d"),
        Err(EvidenceError::FileNotCommitted { .. })
    ));
}

fn cargo_failed(transcript: &str) -> Capture {
    Capture {
        exit_code: Some(101),
        passed: false,
        measured: true,
        tests: Vec::new(),
        failed_tests: Vec::new(),
        non_passing: NonPassing::default(),
        transcript: transcript.to_owned(),
    }
}

// frob:ticket 01M9GB77BR3A2CMW2H4JBX8RFB
// frob:tests crates/frob-evidence/src/provider.rs::unknown_package
#[test]
fn a_package_cargo_cannot_find_is_named() {
    let cap = cargo_failed(
        "error: package ID specification `nope` did not match any packages
",
    );
    assert_eq!(unknown_package(&cap).as_deref(), Some("nope"));
    assert!(refuse_unknown_package(&cap).is_err());
}

// frob:ticket 01M9GB77BR3A2CMW2H4JBX8RFB
// frob:tests crates/frob-evidence/src/provider.rs::unknown_package
#[test]
fn an_ordinary_failed_run_names_no_package() {
    let cap = cargo_failed(
        "error: could not compile `frob-cli`
",
    );
    assert_eq!(unknown_package(&cap), None);
    assert!(refuse_unknown_package(&cap).is_ok());
}

// frob:ticket 01M9WV753NNREEGXM6K914BFDZ
// frob:tests crates/frob-evidence/src/provider.rs::build_failure
#[test]
fn a_link_error_is_a_build_failure_not_a_measurement() {
    let cap = cargo_failed(
        "error: linking with `link.exe` failed: exit code: 1181
",
    );
    assert!(build_failure(&cap).is_some());
    assert!(refuse_build_failure(&cap).is_err());
}

// frob:ticket 01M9WV753NNREEGXM6K914BFDZ
// frob:tests crates/frob-evidence/src/provider.rs::build_failure
#[test]
fn a_ran_test_is_not_a_build_failure() {
    let mut cap = cargo_failed(
        "FAIL x
",
    );
    assert!(refuse_build_failure(&cap).is_ok());
    cap.tests = vec!["a".to_owned()];
    cap.transcript = "could not compile".to_owned();
    assert!(build_failure(&cap).is_none());
}

// frob:tests crates/frob-evidence/src/provider.rs::private_run_dir
// frob:ticket 01M8NH6MBVVSJWWP9GBGS21ZFH
#[test]
fn each_run_gets_its_own_fresh_private_directory() {
    let a = private_run_dir("frob-test").expect("first");
    let b = private_run_dir("frob-test").expect("second");
    assert_ne!(a, b);
    assert!(a.is_dir() && b.is_dir());
    assert_eq!(std::fs::read_dir(&a).expect("read").count(), 0);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&a).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
    std::fs::remove_dir_all(&a).expect("clean a");
    std::fs::remove_dir_all(&b).expect("clean b");
}

// frob:tests crates/frob-evidence/src/provider.rs::read_report
// frob:ticket 01M7X35VPCNR2WS06MG6J290GY
#[test]
fn an_unreadable_report_is_an_error_and_an_absent_one_is_empty() {
    let dir = tempfile::tempdir().expect("tempdir");
    assert_eq!(
        read_report(&dir.path().join("gone.xml")).expect("absent"),
        ""
    );
    let good = dir.path().join("good.xml");
    std::fs::write(&good, "<testsuite/>").expect("write");
    assert_eq!(read_report(&good).expect("read"), "<testsuite/>");
    // A directory, and a file that is not UTF-8, both exist yet cannot be read as text.
    let err = read_report(dir.path()).expect_err("a directory is not a report");
    assert!(matches!(err, EvidenceError::Io { .. }), "{err}");
    let binary = dir.path().join("bin.xml");
    std::fs::write(&binary, [0xff, 0xfe]).expect("write");
    assert!(read_report(&binary).is_err(), "not UTF-8 is not zero tests");
}

// frob:tests crates/frob-evidence/src/provider.rs::read_report
#[test]
fn a_report_over_the_cap_is_an_error_not_a_read() {
    let dir = tempfile::tempdir().expect("tempdir");
    let big = dir.path().join("big.xml");
    let f = std::fs::File::create(&big).expect("create");
    f.set_len(MAX_REPORT_BYTES + 1).expect("sparse");
    let err = read_report(&big).expect_err("over the cap");
    assert!(matches!(err, EvidenceError::Io { .. }), "{err}");
}

// frob:ticket 01M3DG64CNAZ8K50HQ046VKHER
fn control_cap(tests: &[&str], transcript: &str) -> Capture {
    Capture {
        exit_code: Some(0),
        passed: true,
        measured: true,
        tests: tests.iter().map(|t| (*t).to_owned()).collect(),
        failed_tests: Vec::new(),
        non_passing: NonPassing::default(),
        transcript: transcript.to_owned(),
    }
}

// frob:ticket 01M5B4R6YPM1D0A41AX7MRCHXP
#[test]
fn a_command_with_a_report_field_must_have_executed_tests() {
    // frob:tests crates/frob-evidence/src/provider.rs::command_executed
    // frob:tests crates/frob-evidence/src/provider.rs::report_count
    let fields = std::collections::BTreeMap::from([("jest".to_owned(), "run.total".to_owned())]);
    let argv = vec!["jest".to_owned()];
    let green = control_cap(&[], r#"{"run":{"total":3}}"#);
    assert_eq!(
        command_executed(&fields, &argv, &green, "jest").expect("ok"),
        Some(3)
    );
    let zero = control_cap(
        &[],
        r#"noise
{"run":{"total":0}}"#,
    );
    assert!(matches!(
        command_executed(&fields, &argv, &zero, "jest"),
        Err(EvidenceError::NotExecuted { .. })
    ));
    let absent = control_cap(&[], "no json here");
    assert!(matches!(
        command_executed(&fields, &argv, &absent, "jest"),
        Err(EvidenceError::NotExecuted { .. })
    ));
}

// frob:ticket 01M5B4R6YPM1D0A41AX7MRCHXP
#[test]
fn a_command_without_a_report_field_is_unmeasured_for_granular_evidence() {
    // frob:tests crates/frob-evidence/src/provider.rs::command_executed
    let fields = std::collections::BTreeMap::new();
    let cap = control_cap(&[], "ok");
    assert_eq!(
        command_executed(&fields, &["git".to_owned()], &cap, "git status").expect("ok"),
        None
    );
}

// frob:ticket 01M3DG64CNAZ8K50HQ046VKHER
#[test]
fn a_matching_run_is_recorded() {
    // frob:tests crates/frob-evidence/src/provider.rs::refuse_empty
    let cap = control_cap(&["t::a"], "Tests 1 passed (1)");
    assert!(refuse_empty(&cap, false, "x", "-t a").is_ok());
}

// frob:ticket 01M3DG64CNAZ8K50HQ046VKHER
#[test]
fn a_skipped_only_green_run_is_not_executed() {
    // frob:tests crates/frob-evidence/src/provider.rs::refuse_empty
    let cap = control_cap(&[], "noise\n Tests  1 skipped (1)\n");
    let err = refuse_empty(&cap, false, "x", "-t a").unwrap_err();
    let EvidenceError::NotExecuted { summary, .. } = err else {
        panic!("expected NotExecuted");
    };
    assert_eq!(summary, "Tests  1 skipped (1)".trim());
}

// frob:ticket 01M3DG64CNAZ8K50HQ046VKHER
#[test]
fn a_filter_matching_nothing_is_refused() {
    // frob:tests crates/frob-evidence/src/provider.rs::refuse_empty
    let cap = control_cap(&[], "");
    assert!(matches!(
        refuse_empty(&cap, true, "x", "-t a"),
        Err(EvidenceError::NoTestsMatched { .. })
    ));
    assert!(matches!(
        refuse_empty(&cap, false, "x", "-t a"),
        Err(EvidenceError::NotExecuted { .. })
    ));
}

#[test]
fn split_args_honours_quotes() {
    let got = split_args(r#"-p frob-ledger -E 'test(=a) | test(=b)' "x y""#).unwrap();
    assert_eq!(
        got,
        ["-p", "frob-ledger", "-E", "test(=a) | test(=b)", "x y"]
    );
    assert!(split_args("a 'b").is_err());
    assert!(split_args("   ").unwrap().is_empty());
    assert_eq!(split_args("a '' b").unwrap(), ["a", "", "b"]);
}

// frob:ticket 01M40P6CWYKN4V9HEBRXR3342F
#[test]
fn split_args_follows_posix_escapes_and_expands_nothing() {
    assert_eq!(split_args(r"a\ b c").unwrap(), ["a b", "c"]);
    assert_eq!(split_args(r#""a\"b" 'c\d'"#).unwrap(), ["a\"b", "c\\d"]);
    assert_eq!(split_args(r#""a\qb""#).unwrap(), ["a\\qb"]);
    assert_eq!(split_args(r#"x"y z"w"#).unwrap(), ["xy zw"]);
    assert_eq!(split_args("a\\\nb").unwrap(), ["ab"]);
    assert_eq!(
        split_args("$HOME | ; * #x").unwrap(),
        ["$HOME", "|", ";", "*", "#x"]
    );
    for bad in ["a 'b", "a \"b", "a\\", "\"a\\"] {
        let e = split_args(bad).unwrap_err().to_string();
        assert!(
            e.contains("unterminated quote") || e.contains("trailing backslash"),
            "{bad}: {e}"
        );
    }
}

#[test]
fn zero_matched_tests_is_told_apart_from_a_failed_build() {
    let cap = |code, text: &str| Capture {
        exit_code: Some(code),
        passed: false,
        measured: true,
        tests: Vec::new(),
        failed_tests: Vec::new(),
        non_passing: NonPassing::default(),
        transcript: text.to_owned(),
    };
    assert!(matched_no_tests(&cap(4, "")));
    assert!(matched_no_tests(&cap(1, "error: no tests to run")));
    assert!(!matched_no_tests(&cap(
        101,
        "error[E0425]: cannot find value"
    )));
    let mut ran = cap(4, "");
    ran.tests.push("t".to_owned());
    assert!(!matched_no_tests(&ran));
}

#[test]
fn libtest_json_events_become_names() {
    let out = concat!(
        "{\"type\":\"suite\",\"event\":\"started\",\"test_count\":2}\n",
        "{\"type\":\"test\",\"event\":\"started\",\"name\":\"c::bin/c$tests::a\"}\n",
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"c::bin/c$tests::a\"}\n",
        "{\"type\":\"test\",\"event\":\"failed\",\"name\":\"c::bin/c$tests::b\"}\n",
        "not json\n",
    );
    let parsed = parse_libtest_json(out);
    assert_eq!(parsed.tests, ["tests::a", "tests::b"]);
    assert_eq!(parsed.failed, ["tests::b"]);
}

#[test]
fn human_lines_become_names() {
    let out = "        PASS [   0.004s] frob-tests tests::one\n        FAIL [   0.004s] frob-tests tests::two\n     Summary [   0.01s] 2 tests run: 1 passed, 1 failed\n";
    let parsed = parse_human(out);
    assert_eq!(parsed.tests, ["tests::one", "tests::two"]);
    assert_eq!(parsed.failed, ["tests::two"]);
}

#[test]
fn human_lines_become_names_part_2() {
    let timeout =
        "     TIMEOUT [  60.0s] pkg tests::slow\n        FAIL [   0.1s] pkg tests::slow\n";
    assert_eq!(parse_human(timeout).failed, ["tests::slow"]);
    assert_eq!(parse_human("nothing here"), Parsed::default());
}

#[test]
fn junit_cases_become_node_ids() {
    let xml = concat!(
        "<testsuites><testsuite>",
        "<testcase classname=\"tests.test_m\" name=\"test_a\" file=\"tests/test_m.py\" line=\"1\" time=\"0.0\" />",
        "<testcase classname=\"tests.test_m\" name=\"test_p[a&lt;b]\" file=\"tests/test_m.py\" />",
        "<testcase classname=\"tests.test_m\" name=\"test_f\" file=\"tests/test_m.py\"><failure message=\"x &lt;y&gt;\">E &lt;boom&gt;</failure></testcase>",
        "<testcase classname=\"tests.test_m\" name=\"test_s\" file=\"tests/test_m.py\"><skipped type=\"pytest.skip\" message=\"m\">t</skipped></testcase>",
        "<testcase classname=\"tests.test_m.TestC\" name=\"test_e\" file=\"tests/test_m.py\"><error message=\"e\">t</error></testcase>",
        "<testcase classname=\"\" name=\"tests.test_bad\"><error message=\"collect\">t</error></testcase>",
        "</testsuite></testsuites>",
    );
    let parsed = parse_junit(xml);
    assert_eq!(
        parsed.tests,
        [
            "tests/test_m.py::test_a",
            "tests/test_m.py::test_p[a<b]",
            "tests/test_m.py::test_f",
            "tests/test_m.py::TestC::test_e",
            "tests.test_bad"
        ]
    );
    assert_eq!(
        parsed.failed,
        [
            "tests/test_m.py::test_f",
            "tests/test_m.py::TestC::test_e",
            "tests.test_bad"
        ]
    );
    assert_eq!(parse_junit("not xml"), Parsed::default());
}

#[test]
// frob:ticket 01M1T07NW78MGWRF7HZQMPSRAV
fn skip_xfail_and_xpass_never_satisfy_evidence_and_are_counted_apart() {
    // frob:tests crates/frob-evidence/src/provider.rs::parse_junit
    let xml = concat!(
        "<testsuite>",
        "<testcase classname=\"t.m\" name=\"a\" file=\"t/m.py\" />",
        "<testcase classname=\"t.m\" name=\"s\" file=\"t/m.py\"><skipped type=\"pytest.skip\" message=\"m\">x</skipped></testcase>",
        "<testcase classname=\"t.m\" name=\"x\" file=\"t/m.py\"><skipped type=\"pytest.xfail\" message=\"m\">x</skipped></testcase>",
        "<testcase classname=\"t.m\" name=\"p\" file=\"t/m.py\" />",
        "</testsuite>",
    );
    let mut parsed = parse_junit(xml);
    assert_eq!(parsed.tests, ["t/m.py::a", "t/m.py::p"]);
    assert_eq!(parsed.non_passing.skipped, ["t/m.py::s"]);
    assert_eq!(parsed.non_passing.xfailed, ["t/m.py::x"]);
    demote_xpass(&mut parsed, "XPASS t/m.py::p - why\n", "");
    assert_eq!(parsed.tests, ["t/m.py::a"]);
    assert_eq!(parsed.non_passing.xpassed, ["t/m.py::p"]);
    assert_eq!(parsed.non_passing.count(), 3);
}

#[test]
// frob:ticket 01M4CTTYH76JQASEJJQC02YD0F
fn a_module_that_failed_to_collect_keeps_its_file_as_the_node_id() {
    // frob:tests crates/frob-evidence/src/provider.rs::parse_junit_under
    let xml = concat!(
        "<testsuite>",
        "<testcase classname=\"\" name=\"tests.test_mul\" file=\"tests/test_mul.py\"><error message=\"collection failure\">ModuleNotFoundError</error></testcase>",
        "<testcase classname=\"tests.test_ok\" name=\"test_a\" file=\"tests/test_ok.py\" />",
        "</testsuite>",
    );
    let parsed = parse_junit_under(xml, "py");
    assert_eq!(parsed.failed, ["py/tests/test_mul.py"]);
    assert_eq!(
        parsed.tests,
        ["py/tests/test_mul.py", "py/tests/test_ok.py::test_a"]
    );
    assert_eq!(parse_junit(xml).failed, ["tests/test_mul.py"]);
}

#[test]
// frob:ticket 01M44J072TEWFTCB1AFVTN9C8B
fn junit_windows_file_separators_give_portable_node_ids() {
    let xml = concat!(
        "<testsuite>",
        "<testcase classname=\"tests.test_probe.TestK\" name=\"test_bad\" file=\"tests\\test_probe.py\"><failure message=\"x\">t</failure></testcase>",
        "<testcase classname=\"tests.test_probe\" name=\"test_ok\" file=\"tests\\test_probe.py\" />",
        "</testsuite>",
    );
    let parsed = parse_junit(xml);
    assert_eq!(
        parsed.tests,
        [
            "tests/test_probe.py::TestK::test_bad",
            "tests/test_probe.py::test_ok"
        ]
    );
    assert_eq!(parsed.failed, ["tests/test_probe.py::TestK::test_bad"]);
}

#[test]
// frob:ticket 01M4GKBEBGBTA03VFB90SDR858
fn a_rootdir_below_the_repository_prefixes_the_node_ids() {
    let root = tempfile::tempdir().unwrap();
    let sub = root.path().join("py/sub");
    std::fs::create_dir_all(&sub).unwrap();
    let header = format!(
        "============ test session starts ============\nrootdir: {}, configfile: pytest.ini\n",
        Shown::with_home(&sub, None)
    );
    let prefix = rootdir_prefix(&header, root.path());
    assert_eq!(prefix, "py/sub");
    let xml =
        "<testcase classname=\"tests.test_m.TestC\" name=\"test_e\" file=\"tests/test_m.py\" />";
    assert_eq!(
        parse_junit_under(xml, &prefix).tests,
        ["py/sub/tests/test_m.py::TestC::test_e"]
    );
    assert_eq!(rootdir_prefix(&header, &sub), "", "rootdir is the root");
    assert_eq!(rootdir_prefix("no header\n", root.path()), "");
}

#[test]
fn xml_entities_decode() {
    assert_eq!(
        xml_unescape("a&lt;b&amp;&#10;&#x41;&bogus;"),
        "a<b&\nA&bogus;"
    );
}

#[test]
fn pytest_needs_its_allowlist_entry_and_no_collection_is_not_a_failure() {
    let runner = Runner::new(gob_exec::Limits { jobs: 1 });
    let err = run_pytest(
        &runner,
        &["cargo".to_owned()],
        Path::new("."),
        "",
        &[],
        Duration::from_secs(5),
    )
    .unwrap_err();
    assert!(matches!(err, EvidenceError::ToolNotAllowed { .. }), "{err}");
    let cap = |code| Capture {
        exit_code: Some(code),
        passed: false,
        measured: true,
        tests: Vec::new(),
        failed_tests: Vec::new(),
        non_passing: NonPassing::default(),
        transcript: String::new(),
    };
    assert!(pytest_matched_no_tests(&cap(5)));
    assert!(!pytest_matched_no_tests(&cap(1)));
}
// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
#[test]
fn a_js_report_names_tests_as_the_units_they_came_from() {
    // frob:tests crates/frob-evidence/src/provider.rs::parse_js_json
    let json = r#"{"testResults":[
      {"name":"/w/apps/a/src/x.test.ts","status":"failed","assertionResults":[
        {"ancestorTitles":["user api"],"title":"fetches","status":"passed"},
        {"ancestorTitles":["user api"],"title":"fetches","status":"failed"},
        {"ancestorTitles":[],"title":"is skipped","status":"skipped"},
        {"ancestorTitles":[],"title":"todo","status":"todo"}]},
      {"name":"/w/apps/a/src/broken.test.ts","status":"failed","assertionResults":[]}]}"#;
    let got = parse_js_json(json, Path::new("/w/apps/a"), "apps/a");
    assert_eq!(
        got.tests,
        [
            "apps/a/src/x.test.ts::suite$user_api::test$fetches",
            "apps/a/src/x.test.ts::suite$user_api::test$fetches[dup2]",
            "apps/a/src/broken.test.ts"
        ]
    );
    assert_eq!(
        got.failed,
        [
            "apps/a/src/x.test.ts::suite$user_api::test$fetches[dup2]",
            "apps/a/src/broken.test.ts"
        ]
    );
    assert!(
        parse_js_json("not json", Path::new("/w"), "")
            .tests
            .is_empty()
    );
    assert_eq!(
        got.non_passing.skipped,
        [
            "apps/a/src/x.test.ts::test$is_skipped",
            "apps/a/src/x.test.ts::test$todo"
        ]
    );
}

// frob:ticket 01M5B28YM1QJJ5PCZ7SJ5VX9W8
#[test]
fn non_passing_kinds_satisfy_evidence_only_when_opted_in() {
    // frob:tests crates/frob-evidence/src/provider.rs::Capture.admit_non_passing
    let mut cap = Capture {
        exit_code: Some(0),
        passed: true,
        measured: true,
        tests: vec!["a".to_owned()],
        failed_tests: Vec::new(),
        non_passing: NonPassing {
            skipped: vec!["s".to_owned()],
            xfailed: vec!["x".to_owned()],
            xpassed: vec!["p".to_owned()],
        },
        transcript: String::new(),
    };
    cap.admit_non_passing(&[]);
    assert_eq!(cap.tests, ["a"], "default admits nothing");
    cap.admit_non_passing(&["xfailed".to_owned(), "bogus".to_owned()]);
    assert_eq!(cap.tests, ["a", "x"]);
    assert_eq!(cap.non_passing.count(), 3, "counts are kept apart");
    let c = cap.non_passing.counts();
    assert_eq!((c.skipped, c.xfailed, c.xpassed), (1, 1, 1));
    assert!(!c.is_zero());
    assert!(crate::record::NonPassingCounts::default().is_zero());
}

// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
#[test]
fn js_runs_are_refused_with_a_named_reason_never_skipped() {
    // frob:tests crates/frob-evidence/src/provider.rs::run_js_tests
    let runner = Runner::new(gob_exec::Limits { jobs: 1 });
    let dir = tempfile::tempdir().unwrap();
    let allowed = ["vitest".to_owned()];
    let run = |provider, allowed: &[String], node: &str, root: &Path| {
        run_js_tests(
            &runner,
            &JsRun {
                provider,
                allowed,
                node,
                root,
                member: "",
                args: &[],
                timeout: Duration::from_secs(5),
            },
        )
    };
    let err = run(Provider::Vitest, &[], NODE_PROGRAM, dir.path()).unwrap_err();
    assert!(matches!(err, EvidenceError::ToolNotAllowed { .. }), "{err}");
    let err = run(
        Provider::Vitest,
        &allowed,
        "frob-no-such-node-xyz",
        dir.path(),
    )
    .unwrap_err();
    assert!(
        matches!(&err, EvidenceError::RunnerMissing { missing, runner } if missing == "frob-no-such-node-xyz" && runner == "vitest"),
        "{err}"
    );
    assert!(
        err.to_string().contains("E-EVIDENCE-RUNNER-MISSING"),
        "{err}"
    );
    // The runner lookup finds a bin in an ancestor's node_modules and names a missing one as None.
    assert_eq!(
        find_js_runner(dir.path(), dir.path(), "frob-no-such-runner-xyz"),
        None
    );
    let bin = dir.path().join("node_modules/.bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("vitest"), "").unwrap();
    let deep = dir.path().join("apps/a");
    assert_eq!(
        find_js_runner(dir.path(), &deep, "vitest"),
        Some(bin.join("vitest"))
    );
    let err = run(Provider::Command, &allowed, "sh", dir.path()).unwrap_err();
    assert!(matches!(err, EvidenceError::BadReference(_)), "{err}");
}

// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
#[cfg(unix)]
#[test]
fn a_js_runner_in_the_members_node_modules_is_run_and_its_report_parsed() {
    // frob:tests crates/frob-evidence/src/provider.rs::run_js_tests
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("apps/a/node_modules/.bin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = bin.join("jest");
    std::fs::write(
        &script,
        "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in --outputFile=*) out=\"${a#--outputFile=}\";; esac; done\nprintf '{\"testResults\":[{\"name\":\"x.test.ts\",\"status\":\"passed\",\"assertionResults\":[{\"ancestorTitles\":[],\"title\":\"adds\",\"status\":\"passed\"}]}]}' > \"$out\"\necho \"ran $*\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let runner = Runner::new(gob_exec::Limits { jobs: 1 });
    let allowed = ["jest".to_owned()];
    let cap = run_js_tests(
        &runner,
        &JsRun {
            provider: Provider::Jest,
            allowed: &allowed,
            node: "sh",
            root: dir.path(),
            member: "apps/a",
            args: &["x.test.ts".to_owned()],
            timeout: Duration::from_secs(30),
        },
    )
    .unwrap();
    assert!(cap.passed, "{cap:?}");
    assert_eq!(cap.tests, ["apps/a/x.test.ts::test$adds"]);
    assert!(cap.transcript.contains("--ci --json"), "{}", cap.transcript);
    assert!(cap.transcript.contains("x.test.ts"), "{}", cap.transcript);
    assert!(!js_matched_no_tests(&cap));
}

// frob:ticket 01M9GMGTSD29YP7J7KC7JC8H7J
#[test]
fn a_bare_interpreter_name_on_path_runs_by_path_without_an_allowlist_entry() {
    // frob:tests crates/frob-evidence/src/provider.rs::pytest_runner
    let dir = tempfile::tempdir().expect("tempdir");
    let found = pytest_runner(dir.path(), "cargo");
    assert_eq!(found.label(), "cargo -m pytest");
    assert!(matches!(found.program, Program::Hook { .. }));
}

// frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
#[test]
fn pytest_runs_through_the_project_interpreter_when_there_is_one() {
    // frob:tests crates/frob-evidence/src/provider.rs::pytest_runner
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    assert_eq!(pytest_runner(root, "").label(), "pytest");
    std::fs::create_dir_all(root.join(".venv/bin")).expect("venv");
    std::fs::write(root.join(".venv/bin/python"), "").expect("python");
    let venv = pytest_runner(root, "");
    assert_eq!(venv.label(), ".venv/bin/python -m pytest");
    // frob:tests crates/frob-evidence/src/provider.rs::PytestRunner.into_parts
    let (program, prefix) = venv.clone().into_parts();
    assert_eq!(
        (program, prefix),
        (venv.program.clone(), venv.prefix.clone())
    );
    assert_eq!(venv.prefix, ["-m", "pytest"]);
    assert!(matches!(venv.program, Program::Hook { .. }));
    // A name no machine has on PATH, so the answer does not depend on the host's interpreters.
    let named = pytest_runner(root, "frob-no-such-python");
    assert_eq!(named.label(), "frob-no-such-python -m pytest");
    assert!(matches!(named.program, Program::Tool { .. }));
    let pathed = pytest_runner(root, "tools/py");
    assert_eq!(pathed.label(), "tools/py -m pytest");
}

// frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
#[test]
fn collection_errors_are_named_by_file_path_never_module() {
    // frob:tests crates/frob-evidence/src/provider.rs::collection_error_files
    let out = "_____ ERROR collecting tests/test_m.py _____\nImportError\n=== short test summary info ===\nERROR tests/test_m.py - ImportError: no module\nERROR tests/sub/test_n.py::TestK - boom\n";
    assert_eq!(
        collection_error_files(out),
        ["tests/test_m.py", "tests/sub/test_n.py"]
    );
    assert!(collection_error_files("1 passed").is_empty());
}

// frob:ticket 01M9735HSDZDK67JJMN0Z07R5Z
#[test]
fn a_collection_error_shows_pytests_own_cause() {
    // frob:tests crates/frob-evidence/src/provider.rs::runner_error
    // frob:tests crates/frob-evidence/src/provider.rs::pytest_error_lines
    let out = "_____ ERROR collecting tests/test_add.py _____\ntests/test_add.py:1: in <module>\n    from app import add\nE   ModuleNotFoundError: No module named 'app'\n";
    let EvidenceError::RunnerError { files, .. } = runner_error(2, out) else {
        panic!("expected a runner error");
    };
    assert!(files.contains("tests/test_add.py"), "{files}");
    assert!(
        files.contains("ModuleNotFoundError: No module named 'app'"),
        "{files}"
    );
}

fn argv(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_owned).collect()
}

fn denied_flag(tool: &str, line: &str) -> Option<String> {
    match check_denied_flags(tool, &argv(line)) {
        Err(EvidenceError::FlagDenied { flag, .. }) => Some(flag),
        Err(e) => panic!("unexpected {e}"),
        Ok(()) => None,
    }
}

// frob:ticket 01M9PY6WNNRGHJFCWZS9MBXCX7
// frob:tests crates/frob-evidence/src/provider.rs::check_denied_flags
#[test]
fn python_dash_c_refusal_says_to_run_a_committed_script() {
    let err = check_denied_flags("python3", &argv("-c print(1)")).expect_err("denied");
    let msg = err.to_string();
    assert!(msg.contains("committed script"), "{msg}");
    assert!(msg.contains("python path/to/script.py"), "{msg}");
}

// frob:ticket 01M7Y5ZP89J1XC63S4448HACSB
#[test]
fn denied_flags_are_refused_in_every_spelling_naming_the_flag() {
    // frob:tests crates/frob-evidence/src/provider.rs::check_denied_flags
    // frob:tests crates/frob-evidence/src/provider.rs::flag_tail
    let cases = [
        ("git", "-c core.sshCommand=calc fetch", "-c"),
        ("git", "--no-pager -c core.pager=x log", "-c"),
        ("git", "-C sub -c a=b status", "-c"),
        ("git", "--config-env=core.x=VAR log", "--config-env"),
        ("git", "--config-env core.x=VAR log", "--config-env"),
        ("git", "--exec-path=/tmp/x status", "--exec-path"),
        (
            "git",
            "ls-remote --upload-pack=calc origin",
            "--upload-pack",
        ),
        ("git", "fetch --upload-pack calc origin", "--upload-pack"),
        ("git", "fetch --receive-pack=calc origin", "--receive-pack"),
        ("git", "rebase --exec=calc main", "--exec"),
        ("git", "difftool --extcmd=calc", "--extcmd"),
        (
            "git",
            "grep --open-files-in-pager=calc x",
            "--open-files-in-pager",
        ),
        ("git", "ls-remote --upload-p=calc origin", "--upload-pack"),
        ("cargo", "--config build.rustc=calc build", "--config"),
        ("cargo", "build --config=build.rustc=calc", "--config"),
        ("python3", "-c print(1)", "-c"),
        ("python3", "-Ic print(1)", "-c"),
        ("python3", "-X dev -c print(1)", "-c"),
        ("python3", "-m http.server", "-m"),
        ("python3", "-mpip install x", "-m"),
        ("python3", "-m", "-m"),
        ("python3.12", "-c x", "-c"),
        ("PYTHON3.EXE", "-c x", "-c"),
        // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
        ("git", "grep -Ocalc x", "-O"),
        ("git", "diff -O calc", "-O"),
        ("git", "ls-files -x calc", "-x"),
        ("git", "ls-files -xcalc", "-x"),
        ("git", "ls-files -u", "-u"),
        ("git", "diff --output=out.txt", "--output"),
        ("git", "diff --output out.txt", "--output"),
        ("git", "diff --outp=out.txt", "--output"),
        ("/usr/bin/git", "-c a=b log", "-c"),
        ("git", "bisect run calc", "bisect"),
        ("git", "submodule foreach calc", "submodule"),
        ("git", "filter-branch --tree-filter calc", "filter-branch"),
        ("git", "rebase main", "rebase"),
        ("git", "branch topic", "branch"),
        ("git", "tag v1", "tag"),
        ("git", "-C sub checkout main", "checkout"),
        // frob:ticket 01M8MR4YF97H8206VC83NRBAMB
        ("git", "diff --no-index a b", "--no-index"),
        ("git", "diff --no-index /etc/passwd b", "--no-index"),
        ("git", "blame --contents f x", "--contents"),
        ("git", "diff --ext-diff", "--ext-diff"),
        ("git", "show --textconv HEAD:f", "--textconv"),
        ("git", "diff /etc/passwd x", "/etc/passwd"),
        ("git", "log -- /etc/passwd", "/etc/passwd"),
        ("git", "show ../secret", "../secret"),
        ("git", "log -- a/../../b", "a/../../b"),
        ("git", "log --file=../x", "--file=../x"),
    ];
    for (tool, line, flag) in cases {
        assert_eq!(
            denied_flag(tool, line).as_deref(),
            Some(flag),
            "{tool} {line}"
        );
    }
    let err = check_denied_flags("git", &argv("-c a=b log")).unwrap_err();
    assert!(err.to_string().starts_with("E-EVIDENCE-FLAG:"), "{err}");
    assert!(err.to_string().contains("`-c`"), "{err}");
}

// frob:ticket 01M7Y5ZP89J1XC63S4448HACSB
#[test]
fn denied_flags_are_refused_for_a_windows_program_path() {
    // frob:tests crates/frob-evidence/src/provider.rs::check_denied_flags
    let program = format!(r"{}\Program Files\Git\cmd\git.exe", "C:");
    assert_eq!(
        denied_flag(&program, "diff --output=x").as_deref(),
        Some("--output")
    );
}

// frob:ticket 01M7Y5ZP89J1XC63S4448HACSB
#[test]
fn denied_flags_are_refused_for_a_windows_path_argument() {
    // frob:tests crates/frob-evidence/src/provider.rs::check_denied_flags
    let arg = format!(r"{}\Users\x", "C:");
    assert_eq!(
        denied_flag("git", &format!("diff {arg}")).as_deref(),
        Some(arg.as_str())
    );
}

// frob:ticket 01M9PSW0Z6292Q9FEE6N6WJ8VE
#[test]
fn cargo_evidence_is_limited_to_build_and_test_subcommands_inside_the_repo() {
    // frob:tests crates/frob-evidence/src/provider.rs::check_cargo
    for line in [
        "install ripgrep",
        "run",
        "publish",
        "test --path .",
        "build --manifest-path ../x/Cargo.toml",
        "build --manifest-path=../x/Cargo.toml",
        "check --git https://example.com/x",
        "test --target-dir ../out",
        "build --target-dir=/tmp/out",
        "test -p ../crate",
    ] {
        assert!(
            matches!(
                check_denied_flags("cargo", &argv(line)),
                Err(EvidenceError::FlagDenied { .. })
            ),
            "{line}"
        );
    }
}

// frob:ticket 01M9PSW0Z6292Q9FEE6N6WJ8VE
#[test]
fn cargo_evidence_twin_ordinary_subcommands_pass() {
    // frob:tests crates/frob-evidence/src/provider.rs::check_cargo
    for line in [
        "test -p frob-evidence",
        "check --all-targets",
        "build --release --target-dir target/ev",
        "clippy --all-targets -- -D warnings",
        "nextest run --no-fail-fast",
        "test -- --manifest-path ../ignored",
        "--version",
        "--color always test",
    ] {
        assert_eq!(denied_flag("cargo", line), None, "{line}");
    }
}

// frob:ticket 01M9PSW3G2TGV1TB0JPY8GT86A
#[test]
fn git_short_options_with_attached_paths_are_checked_for_escape() {
    // frob:tests crates/frob-evidence/src/provider.rs::check_git_paths
    // frob:tests crates/frob-evidence/src/provider.rs::flag_tail
    for line in [
        "grep -f../pats needle",
        "grep -f/etc/passwd needle",
        "grep -nf../pats needle",
        "log -fC:/secret",
    ] {
        assert!(
            matches!(
                check_denied_flags("git", &argv(line)),
                Err(EvidenceError::FlagDenied { .. })
            ),
            "{line}"
        );
    }
}

// frob:ticket 01M9PSW3G2TGV1TB0JPY8GT86A
#[test]
fn git_short_option_twin_inside_paths_pass_and_x_in_a_path_is_not_the_x_flag() {
    // frob:tests crates/frob-evidence/src/provider.rs::check_git_paths
    // frob:tests crates/frob-evidence/src/provider.rs::flag_tail
    for line in [
        "grep -fpats needle",
        "grep -nfpats.txt needle",
        "log -1 -n5",
    ] {
        assert_eq!(denied_flag("git", line), None, "{line}");
    }
    // The `x` in `.txt` must be reported as the path escape it is, not as the denied `-x` flag.
    assert_eq!(
        denied_flag("git", "grep -f../outside.txt needle"),
        Some("-f../outside.txt".to_owned())
    );
    assert!(check_git_paths("git", &argv("grep -f../outside.txt needle")).is_err());
    assert_eq!(denied_flag("git", "grep -nx needle"), Some("-x".to_owned()));
}

// frob:ticket 01M7Y5ZP89J1XC63S4448HACSB
#[test]
fn ordinary_invocations_pass_the_flag_check() {
    // frob:tests crates/frob-evidence/src/provider.rs::check_denied_flags
    // frob:tests crates/frob-evidence/src/provider.rs::flag_tail
    let ok = [
        ("git", "log -1 --format=%B"),
        ("git", "-C sub status"),
        ("git", "log -c"),
        ("git", "diff -- -c"),
        ("git", "--git-dir=.git status"),
        ("cargo", "test -p frob-evidence"),
        ("cargo", "nextest run --no-fail-fast"),
        ("cargo", "test -- --config"),
        ("python3", "script.py -c arg"),
        ("python3", "-m pytest -c pytest.ini"),
        ("python3", "-m unittest -v"),
        ("python3", "-mpytest tests"),
        ("python3", "-W error script.py"),
        ("python3", "-Wdefault script.py"),
        ("python3", "-B -I tools/check.py"),
        ("pytest", "-c pytest.ini"),
        ("goway", "-c anything"),
        ("git", "branch --list"),
        ("git", "tag -l v1*"),
        ("git", "ls-files -- -u"),
        ("git", "-C sub rev-parse HEAD"),
        ("git", "--version"),
        ("/usr/bin/git", "log -1"),
        ("git", "log HEAD~1..HEAD"),
        ("git", "diff main...topic -- src/a.rs"),
        ("git", "show HEAD:src/a.rs"),
    ];
    for (tool, line) in ok {
        assert_eq!(denied_flag(tool, line), None, "{tool} {line}");
    }
}

// frob:tests crates/frob-evidence/src/provider.rs::trx_definitions
// frob:ticket 01M92Y1G59CK31VS904AEHWKWC
#[test]
fn a_unittest_close_tag_inside_the_opening_tag_does_not_panic() {
    let xml =
        "<UnitTest </UnitTest><UnitTestResult testName=\"T.a\" outcome=\"Passed\" duration=\"0\"/>";
    assert!(trx_definitions(xml).is_empty());
    assert_eq!(parse_trx(xml).parsed.tests, ["T.a"]);
}

// frob:tests crates/frob-evidence/src/provider.rs::unity_project_dir
// frob:ticket 01M92Y1GM8SCCDKZA9K1X5GN3J
#[test]
fn an_asmdef_path_outside_the_repository_selects_the_repository_root() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let root = tmp.path().join("repo");
    std::fs::create_dir_all(root.join("game/ProjectSettings")).expect("project");
    std::fs::create_dir_all(tmp.path().join("outside/ProjectSettings")).expect("outside");
    assert_eq!(
        unity_project_dir(&root, "game/Assets/a.asmdef"),
        root.join("game")
    );
    assert_eq!(unity_project_dir(&root, "../outside/a.asmdef"), root);
    let absolute = tmp.path().join("outside/a.asmdef");
    let absolute = Shown::with_home(&absolute, None).to_string();
    assert_eq!(unity_project_dir(&root, &absolute), root);
}

// frob:tests crates/frob-evidence/src/provider.rs::demote_xpass
// frob:ticket 01M92Y1H7SRK1BS7NMEBRC94RD
#[test]
fn an_xpass_moves_once_and_keeps_the_order_of_the_rest() {
    let mut seen = Parsed::default();
    for name in ["a", "b", "c", "b"] {
        seen.note(name, false);
    }
    assert_eq!(seen.tests, ["a", "b", "c"]);
    demote_xpass(&mut seen, "XPASS b\nXPASS b - why\nXPASS a\nXPASS zz\n", "");
    assert_eq!(seen.tests, ["c"]);
    assert_eq!(seen.non_passing.xpassed, ["b", "a"]);
}

// frob:tests crates/frob-evidence/src/provider.rs::xml_unescape
// frob:ticket 01M92Y1HQ84PWG07W9MZB69V06
#[test]
fn an_ampersand_without_a_near_semicolon_stays_literal() {
    let far = format!("&{};", "x".repeat(40));
    assert_eq!(xml_unescape(&far), far);
}

// frob:tests crates/frob-evidence/src/provider.rs::xml_unescape
// frob:ticket 01M92Y1HQ84PWG07W9MZB69V06
#[test]
fn a_long_run_of_ampersands_decodes_only_the_last_entity() {
    let many = format!("{}&amp;", "&".repeat(2000));
    assert_eq!(xml_unescape(&many), format!("{}&", "&".repeat(2000)));
}

// frob:tests crates/frob-evidence/src/provider.rs::xml_unescape
// frob:ticket 01M92Y1HQ84PWG07W9MZB69V06
#[test]
fn named_and_numeric_entities_still_decode() {
    assert_eq!(xml_unescape("a &amp; b &#x41;&#66; &lt;"), "a & b AB <");
}
