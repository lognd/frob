//! React effect cleanup (PAIR001 React vocabulary): `effect::scan` against real component text.

// frob:ticket 01M4D95REZP3PP4F2WD7ASNXV3

use gob_languages::Language;
use grimble_lints::effect::{Reason, Site, scan};
use grimble_lints::res::Certainty;

fn sites(src: &str) -> Vec<Site> {
    scan(Language::Tsx, src).expect("fixture parses")
}

fn reasons(src: &str) -> Vec<(&'static str, Certainty, Reason)> {
    sites(src)
        .iter()
        .map(|s| (s.pair, s.certainty, s.reason))
        .collect()
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn effect_interval_without_cleanup_fires() {
    let src = "function C() { useEffect(() => { const id = setInterval(tick, 1000); }, []); }";
    assert_eq!(
        reasons(src),
        [("set-interval", Certainty::Certain, Reason::NoCleanup)]
    );
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn returned_cleanup_clearing_interval_is_clean() {
    let src = "function C() { useEffect(() => { const id = setInterval(tick, 1000); \
               return () => clearInterval(id); }, []); }";
    assert!(sites(src).is_empty());
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn cleanup_returned_from_nested_function_does_not_count() {
    let src = "function C() { useEffect(() => { const id = setInterval(tick, 1); \
               const helper = () => { return () => clearInterval(id); }; }, []); }";
    assert_eq!(
        reasons(src),
        [("set-interval", Certainty::Certain, Reason::NoCleanup)]
    );
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn cleanup_clearing_a_different_handle_fires() {
    let src = "function C() { useEffect(() => { const a = setInterval(f, 1); const b = setInterval(g, 1); \
               return () => clearInterval(b); }, []); }";
    assert_eq!(
        reasons(src),
        [(
            "set-interval",
            Certainty::Certain,
            Reason::CleanupMissesAcquire
        )]
    );
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn conditional_return_is_unknown() {
    let src = "function C() { useEffect(() => { const id = setInterval(f, 1); \
               if (on) { return () => clearInterval(id); } }, []); }";
    assert_eq!(
        reasons(src),
        [(
            "set-interval",
            Certainty::Unknown,
            Reason::ConditionalCleanup
        )]
    );
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn async_effect_fires() {
    let src = "function C() { useEffect(async () => { const r = await fetch(u); }, []); }";
    assert_eq!(
        reasons(src),
        [("fetch", Certainty::Certain, Reason::AsyncEffect)]
    );
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn listener_removed_with_different_handler_fires() {
    let src = "function C() { useEffect(() => { window.addEventListener('resize', onA); \
               return () => window.removeEventListener('resize', onB); }, []); }";
    assert_eq!(
        reasons(src),
        [(
            "add-event-listener",
            Certainty::Certain,
            Reason::CleanupMissesAcquire
        )]
    );
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn listener_removed_with_same_handler_is_clean() {
    let src = "function C() { useEffect(() => { document.addEventListener('keydown', onKey); \
               return () => document.removeEventListener('keydown', onKey); }, []); }";
    assert!(sites(src).is_empty());
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn fetch_with_abort_or_ignore_flag_is_clean() {
    let abort = "function C() { useEffect(() => { const ctl = new AbortController(); \
                 fetch(u, { signal: ctl.signal }); return () => ctl.abort(); }, []); }";
    let flag = "function C() { useEffect(() => { let ignore = false; fetch(u); \
                return () => { ignore = true; }; }, []); }";
    assert!(sites(abort).is_empty());
    assert!(sites(flag).is_empty());
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn subscription_returned_directly_is_clean() {
    let src = "function C() { useEffect(() => { const unsub = store.subscribe(f); \
               return unsub; }, []); }";
    assert!(sites(src).is_empty());
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn unreadable_returned_cleanup_is_unknown() {
    let src = "function C() { useEffect(() => { const id = setInterval(f, 1); \
               return makeCleanup(id); }, []); }";
    assert_eq!(
        reasons(src),
        [("set-interval", Certainty::Unknown, Reason::OpaqueCleanup)]
    );
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn other_languages_yield_no_sites() {
    assert!(
        scan(Language::Python, "setInterval(f, 1)")
            .expect("ok")
            .is_empty()
    );
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn every_adapter_language_scans_without_error() {
    let src = "function C() { useEffect(() => { setInterval(f, 1); }, []); }";
    for language in Language::ALL {
        let found = scan(language, src).expect("scan never fails on parsable text");
        let js_family = matches!(
            language,
            Language::TypeScript | Language::Tsx | Language::JavaScript | Language::Jsx
        );
        if !js_family {
            assert!(found.is_empty(), "{language:?} must yield no sites");
        }
    }
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn js_family_languages_agree_on_a_leaking_interval() {
    let src = "function C() { useEffect(() => { setInterval(f, 1); }, []); }";
    for language in [Language::TypeScript, Language::JavaScript] {
        let found = scan(language, src).expect("parses");
        assert_eq!(found.len(), 1, "{language:?}");
        assert_eq!(found[0].pair, "set-interval");
    }
}

// frob:tests crates/grimble-lints/src/effect.rs::scan
#[test]
fn qualified_react_hook_and_unrelated_calls_are_discovered_correctly() {
    let leak = "function C() { React.useEffect(() => { setInterval(f, 1); }, []); }";
    assert_eq!(sites(leak).len(), 1);
    let outside = "function C() { setInterval(f, 1); useEffect(() => {}, []); }";
    assert!(sites(outside).is_empty());
}

// frob:ticket 01M9R5M31H5VR9155HZFYZDNK1
// frob:tests crates/grimble-lints/src/effect.rs::pair_of
#[test]
fn global_qualified_timers_in_an_effect_fire_like_bare_ones() {
    for q in ["window", "globalThis", "self"] {
        let src = format!(
            "function C() {{ useEffect(() => {{ const id = {q}.setInterval(tick, 10); }}, []); }}"
        );
        assert_eq!(
            reasons(&src),
            [("set-interval", Certainty::Certain, Reason::NoCleanup)],
            "{q}"
        );
    }
    let clean = "function C() { useEffect(() => { const id = window.setTimeout(f, 1); \
                 return () => window.clearTimeout(id); }, []); }";
    assert!(sites(clean).is_empty());
}

// frob:ticket 01M9R5M31H5VR9155HZFYZDNK1
// frob:tests crates/grimble-lints/src/effect.rs::effect_callback
#[test]
fn an_effect_passed_by_name_is_judged_like_an_inline_one() {
    let leaky = "function C() { const eff = () => { const id = setInterval(tick, 10); }; \
                 useEffect(eff, []); }";
    assert_eq!(
        reasons(leaky),
        [("set-interval", Certainty::Certain, Reason::NoCleanup)]
    );
    let clean = "function C() { const eff = () => { const id = setInterval(tick, 10); \
                 return () => clearInterval(id); }; useEffect(eff, []); }";
    assert!(sites(clean).is_empty());
}
