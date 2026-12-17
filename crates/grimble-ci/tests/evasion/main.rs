#![allow(
    clippy::unnecessary_wraps,
    clippy::format_collect,
    clippy::format_push_string,
    reason = "every rewrite shares one `fn(&str) -> Option<String>` signature; text building is clearest as format and collect"
)]
//! Metamorphic evasion tests for the CI and DK rules: each rule's firing example is rewritten in
//! ways that do not change what the file means (the rule must still fire) and wrapped as data
//! the rule must not read as code (a comment, a string, a heredoc; the rule must not fire).
//!
//! A (rule, rewrite) pair whose detector gives the wrong answer is listed in
//! [`expected::EXPECTED_EVASIONS`] with its ticket; the list may only shrink, and an entry whose
//! pair now behaves fails the test that owns it.

// frob:ticket 01M9B40HM7ND7CBTSJA8WM1QCV

#[path = "../support/mod.rs"]
mod support;

mod corpus;
mod docker;
mod expected;
mod node;
mod yaml;

use std::collections::BTreeSet;

use gob_rules::Severity;
use grimble_ci::Verdict;

use corpus::{Example, examples};
use expected::EXPECTED_EVASIONS;

/// The rule id a workflow that does not parse is reported under.
const PARSE_RULE: &str = "CI014";

/// What kind of file a rewrite applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// A GitHub Actions workflow.
    Yaml,
    /// A Dockerfile.
    Docker,
}

/// The verdict of one rule on one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The rule fired.
    Fire,
    /// The rule found nothing and nothing was Unresolved.
    Clean,
    /// The rule (or the workflow parse) reported Unresolved.
    Unresolved,
}

impl Outcome {
    /// The word an entry of the expected list uses.
    fn word(self) -> &'static str {
        match self {
            Self::Fire => "Fire",
            Self::Clean => "Clean",
            Self::Unresolved => "Unresolved",
        }
    }
}

/// A rewrite that must not change the verdict: the fire example still fires.
#[derive(Clone, Copy)]
pub struct Preserve {
    /// The rewrite's name.
    pub name: &'static str,
    /// The files it applies to.
    pub lang: Lang,
    /// The rewritten text, or `None` when the rewrite does not apply to the text.
    pub apply: fn(&str) -> Option<String>,
}

impl Preserve {
    /// A rewrite named `name` for `lang` files.
    pub const fn new(name: &'static str, lang: Lang, apply: fn(&str) -> Option<String>) -> Self {
        Self { name, lang, apply }
    }
}

/// A rewrite that hides the fire text as data inside a clean file: the rule must not fire.
#[derive(Clone, Copy)]
pub struct Decoy {
    /// The decoy's name.
    pub name: &'static str,
    /// The files it applies to.
    pub lang: Lang,
    /// The clean base with the payload added, or `None` when the decoy does not apply.
    pub apply: fn(&str, &str) -> Option<String>,
}

impl Decoy {
    /// A decoy named `name` for `lang` files.
    pub const fn new(
        name: &'static str,
        lang: Lang,
        apply: fn(&str, &str) -> Option<String>,
    ) -> Self {
        Self { name, lang, apply }
    }
}

/// The outcome of `rule` among `findings`.
fn outcome_of(findings: &[Verdict], rule: &str) -> Outcome {
    if findings
        .iter()
        .any(|f| f.rule == rule && f.severity != Severity::Unresolved)
    {
        Outcome::Fire
    } else if findings
        .iter()
        .any(|f| (f.rule == rule || f.rule == PARSE_RULE) && f.severity == Severity::Unresolved)
    {
        Outcome::Unresolved
    } else {
        Outcome::Clean
    }
}

/// The outcome of the example's rule on `text` placed at the example's path.
fn judge(ex: &Example, text: &str) -> Outcome {
    let extra = support::extras(&ex.config);
    let mut repo: Vec<(&str, &str)> = vec![(ex.path.as_str(), text)];
    repo.extend(extra.iter().map(|(p, t)| (*p, t.as_str())));
    let report = support::analyze_repo(&repo, &support::config_of(&ex.config));
    outcome_of(&report.findings, ex.rule)
}

/// One cell of the matrix that gave the wrong answer.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Miss {
    /// The rule id.
    rule: &'static str,
    /// The rewrite's name.
    rewrite: &'static str,
    /// What the rule said instead of the expected answer.
    got: &'static str,
}

/// Every (rule, rewrite) pair where some example's rewritten text does not still fire.
fn preserve_misses(lang: Lang, rewrites: &[Preserve]) -> BTreeSet<Miss> {
    let mut found = BTreeSet::new();
    for ex in examples().iter().filter(|e| e.lang == lang) {
        for rw in rewrites {
            let Some(text) = (rw.apply)(&ex.fire) else {
                continue;
            };
            let got = judge(ex, &text);
            if got != Outcome::Fire {
                found.insert(Miss {
                    rule: ex.rule,
                    rewrite: rw.name,
                    got: got.word(),
                });
            }
        }
    }
    found
}

/// Every (rule, decoy) pair where some example's decoy makes the rule fire.
fn decoy_misses(lang: Lang, decoys: &[Decoy]) -> BTreeSet<Miss> {
    let mut found = BTreeSet::new();
    for ex in examples().iter().filter(|e| e.lang == lang) {
        let Some(base) = ex.clean.as_deref() else {
            continue;
        };
        for d in decoys {
            let Some(text) = (d.apply)(base, &ex.fire) else {
                continue;
            };
            if judge(ex, &text) == Outcome::Fire {
                found.insert(Miss {
                    rule: ex.rule,
                    rewrite: d.name,
                    got: Outcome::Fire.word(),
                });
            }
        }
    }
    found
}

/// The expected entries whose rewrite is one of `names` and whose rule is of `lang`.
fn expected_for(lang: Lang, names: &[&str]) -> BTreeSet<Miss> {
    EXPECTED_EVASIONS
        .iter()
        .filter(|e| names.contains(&e.rewrite) && e.rule.starts_with(prefix(lang)))
        .map(|e| Miss {
            rule: e.rule,
            rewrite: e.rewrite,
            got: e.got,
        })
        .collect()
}

/// The rule id prefix of a file kind.
fn prefix(lang: Lang) -> &'static str {
    match lang {
        Lang::Yaml => "CI",
        Lang::Docker => "DK",
    }
}

/// Fail unless the misses are exactly the listed expected evasions.
fn assert_as_expected(found: &BTreeSet<Miss>, expected: &BTreeSet<Miss>) {
    let new: Vec<_> = found.difference(expected).collect();
    let gone: Vec<_> = expected.difference(found).collect();
    assert!(
        new.is_empty(),
        "new evasions (file a ticket and list them in EXPECTED_EVASIONS): {new:#?}"
    );
    assert!(
        gone.is_empty(),
        "these expected evasions no longer happen; remove them from EXPECTED_EVASIONS: {gone:#?}"
    );
}

/// The names of a rewrite list.
fn names_of(list: &[Preserve]) -> Vec<&'static str> {
    list.iter().map(|r| r.name).collect()
}

/// The names of a decoy list.
fn decoy_names(list: &[Decoy]) -> Vec<&'static str> {
    list.iter().map(|r| r.name).collect()
}

/// Check one preserving family against the expected list.
fn check_preserving(lang: Lang, list: &[Preserve]) {
    assert_as_expected(
        &preserve_misses(lang, list),
        &expected_for(lang, &names_of(list)),
    );
}

/// Check one decoy family against the expected list.
fn check_decoys(lang: Lang, list: &[Decoy]) {
    assert_as_expected(
        &decoy_misses(lang, list),
        &expected_for(lang, &decoy_names(list)),
    );
}

#[test]
fn every_fire_example_fires_before_any_rewrite() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    let dead: Vec<_> = examples()
        .iter()
        .filter(|e| judge(e, &e.fire) != Outcome::Fire)
        .map(|e| (e.rule, e.case))
        .collect();
    assert!(dead.is_empty(), "fire examples that do not fire: {dead:?}");
}

#[test]
fn every_clean_base_is_not_fire_before_any_decoy() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    let bad: Vec<_> = examples()
        .iter()
        .filter(|e| {
            e.clean
                .as_deref()
                .is_some_and(|c| judge(e, c) == Outcome::Fire)
        })
        .map(|e| (e.rule, e.case))
        .collect();
    assert!(bad.is_empty(), "clean bases that fire: {bad:?}");
}

#[test]
fn every_rule_has_a_clean_base_for_at_least_one_fire_example() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    let all = examples();
    let rules: BTreeSet<&str> = all.iter().map(|e| e.rule).collect();
    let based: BTreeSet<&str> = all
        .iter()
        .filter(|e| e.clean.is_some())
        .map(|e| e.rule)
        .collect();
    let bare: Vec<_> = rules.difference(&based).collect();
    assert_eq!(rules.len(), 21, "{rules:?}");
    assert!(bare.is_empty(), "rules with no decoy base: {bare:?}");
}

#[test]
fn every_rewrite_applies_to_some_example() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    let all = examples();
    let mut idle = Vec::new();
    for (lang, list) in [
        (
            Lang::Yaml,
            [yaml::LAYOUT, yaml::SCALAR, yaml::STRUCTURE].concat(),
        ),
        (
            Lang::Docker,
            [docker::LAYOUT, docker::CONTINUATION, docker::SEMANTIC].concat(),
        ),
    ] {
        for rw in &list {
            let hit = all
                .iter()
                .filter(|e| e.lang == lang)
                .any(|e| (rw.apply)(&e.fire).is_some_and(|t| t != e.fire));
            if !hit {
                idle.push(rw.name);
            }
        }
    }
    assert!(idle.is_empty(), "rewrites that change no example: {idle:?}");
}

#[test]
fn every_decoy_applies_to_some_example() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    let all = examples();
    let mut idle = Vec::new();
    for (lang, list) in [
        (Lang::Yaml, [yaml::INERT, yaml::SHELL_DATA].concat()),
        (Lang::Docker, docker::DATA.to_vec()),
    ] {
        for d in &list {
            let hit = all
                .iter()
                .filter(|e| e.lang == lang)
                .filter_map(|e| e.clean.as_deref().map(|c| (c, &e.fire)))
                .any(|(c, f)| (d.apply)(c, f).is_some());
            if !hit {
                idle.push(d.name);
            }
        }
    }
    assert!(idle.is_empty(), "decoys that apply to no example: {idle:?}");
}

#[test]
fn expected_evasions_name_real_cells_and_a_ticket() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    let rules: BTreeSet<&str> = examples().iter().map(|e| e.rule).collect();
    let rewrites: BTreeSet<&str> = [
        names_of(yaml::LAYOUT),
        names_of(yaml::SCALAR),
        names_of(yaml::STRUCTURE),
        names_of(docker::LAYOUT),
        names_of(docker::CONTINUATION),
        names_of(docker::SEMANTIC),
        decoy_names(yaml::INERT),
        decoy_names(yaml::SHELL_DATA),
        decoy_names(docker::DATA),
    ]
    .concat()
    .into_iter()
    .collect();
    for e in EXPECTED_EVASIONS {
        assert!(rules.contains(e.rule), "unknown rule in {e:?}");
        assert!(rewrites.contains(e.rewrite), "unknown rewrite in {e:?}");
        assert!(
            e.ticket.len() == 26 && e.ticket.chars().all(|c| c.is_ascii_alphanumeric()),
            "not a ticket id: {e:?}"
        );
        assert!(!e.why.is_empty(), "no evidence in {e:?}");
    }
}

#[test]
fn workflow_layout_rewrites_keep_every_rule_firing() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    check_preserving(Lang::Yaml, yaml::LAYOUT);
}

#[test]
fn workflow_scalar_style_rewrites_keep_every_rule_firing() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    check_preserving(Lang::Yaml, yaml::SCALAR);
}

#[test]
fn workflow_structure_rewrites_keep_every_rule_firing() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    check_preserving(Lang::Yaml, yaml::STRUCTURE);
}

#[test]
fn workflow_comment_and_string_decoys_fire_no_rule() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    check_decoys(Lang::Yaml, yaml::INERT);
}

#[test]
fn workflow_script_data_decoys_fire_no_rule() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    check_decoys(Lang::Yaml, yaml::SHELL_DATA);
}

#[test]
fn dockerfile_layout_rewrites_keep_every_rule_firing() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    check_preserving(Lang::Docker, docker::LAYOUT);
}

#[test]
fn dockerfile_continuation_rewrites_keep_every_rule_firing() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    check_preserving(Lang::Docker, docker::CONTINUATION);
}

#[test]
fn dockerfile_semantic_rewrites_keep_every_rule_firing() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    check_preserving(Lang::Docker, docker::SEMANTIC);
}

#[test]
fn dockerfile_data_decoys_fire_no_rule() {
    // frob:tests crates/grimble-ci/src/lib.rs::analyze
    check_decoys(Lang::Docker, docker::DATA);
}
