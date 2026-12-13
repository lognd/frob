//! Tests of the `res` scan.

use super::*;

fn found(text: &str) -> Vec<(&'static str, Certainty)> {
    scan(Language::TypeScript, text)
        .expect("scan")
        .into_iter()
        .map(|s| (s.pair, s.certainty))
        .collect()
}

// frob:tests crates/grimble-lints/src/res.rs::scan
#[test]
fn mark_map_set_and_timeout_without_release_each_yield_one_site() {
    assert_eq!(
        found("function f() { performance.mark('a'); }\n"),
        [("performance-mark", Certainty::Certain)]
    );
    assert_eq!(
        found("const cache = new Map();\nfunction f(k) { cache.set(k, 1); }\n"),
        [("map-set", Certainty::Certain)]
    );
    assert_eq!(
        found("function f() { const t = setTimeout(() => {}, 5); }\n"),
        [("set-timeout", Certainty::Certain)]
    );
}

// frob:tests crates/grimble-lints/src/res.rs::scan
#[test]
fn paired_release_in_scope_is_quiet() {
    assert!(
        found("function f() { performance.mark('a'); performance.clearMarks('a'); }\n").is_empty()
    );
    assert!(
        found("class C { m = new Map(); put(k) { this.m.set(k, 1); } drop(k) { this.m.delete(k); } }\n")
            .is_empty()
    );
    assert!(found("function f() { const t = setTimeout(g, 5); clearTimeout(t); }\n").is_empty());
    assert!(
        found(
            "class C { start() { this.t = setTimeout(g, 5); } stop() { clearTimeout(this.t); } }\n"
        )
        .is_empty()
    );
}

// frob:tests crates/grimble-lints/src/res.rs::scan
#[test]
fn release_on_another_receiver_or_in_another_scope_does_not_pair() {
    assert_eq!(
        found(
            "const a = new Map(); const b = new Map();\nfunction f() { a.set(1, 1); b.delete(1); }\n"
        ),
        [("map-set", Certainty::Certain)]
    );
    assert_eq!(
        found("function f() { const t = setTimeout(g, 5); }\nfunction h() { clearTimeout(x); }\n"),
        [("set-timeout", Certainty::Certain)]
    );
}

// frob:tests crates/grimble-lints/src/res.rs::scan
#[test]
fn other_table_rows_fire_unpaired_and_stay_quiet_paired() {
    let cases = [
        (
            "function f() { setInterval(g, 5); }",
            "function f() { const i = setInterval(g, 5); clearInterval(i); }",
            "set-interval",
        ),
        (
            "function f(el) { el.addEventListener('x', g); }",
            "function f(el) { el.addEventListener('x', g); el.removeEventListener('x', g); }",
            "add-event-listener",
        ),
        (
            "function f(b) { return URL.createObjectURL(b); }",
            "function f(b) { const u = URL.createObjectURL(b); URL.revokeObjectURL(u); }",
            "object-url",
        ),
        (
            "function f() { const c = new AbortController(); }",
            "function f() { const c = new AbortController(); c.abort(); }",
            "abort-controller",
        ),
    ];
    for (bad, good, id) in cases {
        assert!(found(bad).iter().any(|(p, _)| *p == id), "{id}: {bad}");
        assert!(found(good).is_empty(), "{id}: {good}");
    }
}

// frob:tests crates/grimble-lints/src/res.rs::scan
#[test]
fn escaping_or_discarded_handles_are_unknown_and_tests_are_exempt() {
    assert_eq!(
        found("function f() { const t = setTimeout(g, 5); return t; }\n"),
        [("set-timeout", Certainty::Unknown)]
    );
    assert_eq!(
        found("function f() { setTimeout(g, 5); }\n"),
        [("set-timeout", Certainty::Unknown)]
    );
    assert!(
        found("it('x', () => { const m = new Map(); m.set(1, 1); performance.mark('a'); });\n")
            .is_empty()
    );
    assert!(
        found("function f(m) { m.set(1, 1); }\n").is_empty(),
        "receiver not built by new Map"
    );
}

// frob:tests crates/grimble-lints/src/res.rs::scan
#[test]
fn javascript_is_scanned_and_other_languages_have_no_sites() {
    assert_eq!(
        scan(Language::JavaScript, "performance.mark('a');\n")
            .expect("scan")
            .len(),
        1
    );
    assert!(
        scan(Language::Python, "performance.mark('a')\n")
            .expect("scan")
            .is_empty()
    );
}

// frob:tests crates/grimble-lints/src/res.rs::scan
#[test]
fn every_adapter_language_scans_and_only_the_js_family_yields_the_site() {
    let src = "performance.mark('a');\n";
    for language in Language::ALL {
        let sites = scan(language, src).expect("scan never errors on a built-in language");
        let js_family = matches!(
            language,
            Language::TypeScript | Language::Tsx | Language::JavaScript | Language::Jsx
        );
        assert_eq!(sites.len(), usize::from(js_family), "{}", language.name());
    }
}

// frob:ticket 01M9R5M31H5VR9155HZFYZDNK1
// frob:tests crates/grimble-lints/src/res.rs::scan
#[test]
fn a_controller_only_read_for_its_signal_is_certain_like_pair001() {
    assert_eq!(
        found(
            "function f(u) { const ctl = new AbortController(); fetch(u, { signal: ctl.signal }); }\n"
        ),
        [("abort-controller", Certainty::Certain)]
    );
    assert_eq!(
        found("function f(u) { const ctl = new AbortController(); keep(ctl); }\n"),
        [("abort-controller", Certainty::Unknown)]
    );
}
