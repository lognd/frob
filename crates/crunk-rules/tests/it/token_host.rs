//! The TOKEN rules' host plumbing: input gates, subject count, loaded token files and used vars.

// frob:ticket 01M51N0ZN8BWH8C6RYGJBJQ73T

use crunk_rules::CrunkHost;
use crunk_rules::host::{missing_token_inputs, missing_token_style_inputs, token_subjects};
use crunk_rules::token_files::{TokenFacts, used_vars};
use crunk_spec::DesignSpec;

struct Host {
    spec: DesignSpec,
    tokens: Option<TokenFacts>,
}

impl CrunkHost for Host {
    fn spec(&self) -> Option<&DesignSpec> {
        Some(&self.spec)
    }
    fn tokens(&self) -> Option<&TokenFacts> {
        self.tokens.as_ref()
    }
}

fn project(token_files: &[(&str, &str)]) -> (tempfile::TempDir, Host) {
    let dir = tempfile::tempdir().expect("tempdir");
    let tokens_dir = dir.path().join("design/tokens");
    std::fs::create_dir_all(&tokens_dir).expect("mkdir");
    for (name, text) in token_files {
        std::fs::write(tokens_dir.join(name), text).expect("write");
    }
    let spec = crunk_spec::parse_spec(
        crunk_spec::presets::DEFAULT,
        std::path::Path::new("crunk.toml"),
        dir.path(),
    )
    .expect("default preset parses");
    let tokens = Some(TokenFacts::load(&spec));
    (dir, Host { spec, tokens })
}

// frob:tests crates/crunk-rules/src/host.rs::missing_token_inputs
// frob:tests crates/crunk-rules/src/host.rs::missing_token_style_inputs
// frob:tests crates/crunk-rules/src/host.rs::token_subjects
// frob:tests crates/crunk-rules/src/host.rs::CrunkHost.tokens
#[test]
fn token_rules_need_authored_token_files_and_styles() {
    let (_dir, empty) = project(&[]);
    assert_eq!(
        missing_token_inputs(&empty).as_deref(),
        Some("no design/tokens/*.toml files")
    );
    assert_eq!(token_subjects(&empty), 0);
}

// frob:tests crates/crunk-rules/src/host.rs::missing_token_inputs
// frob:tests crates/crunk-rules/src/host.rs::missing_token_style_inputs
// frob:tests crates/crunk-rules/src/host.rs::token_subjects
// frob:tests crates/crunk-rules/src/host.rs::CrunkHost.tokens
#[test]
fn token_rules_need_authored_token_files_and_styles_part_2() {
    let (_dir, host) = project(&[("a.toml", "[color]\nbrand = \"#101010\"\n")]);
    assert_eq!(missing_token_inputs(&host), None);
    assert_eq!(token_subjects(&host), 1);
    assert_eq!(
        missing_token_style_inputs(&host).as_deref(),
        Some("no stylesheets were ingested")
    );
}

// frob:tests crates/crunk-rules/src/token_files.rs::TokenFacts.ok_sets
// frob:tests crates/crunk-rules/src/token_files.rs::TokenFacts.fingerprint
#[test]
fn only_compiling_files_have_sets_and_the_fingerprint_follows_the_text() {
    let (_d1, a) = project(&[
        ("a.toml", "[color]\nbrand = \"#101010\"\n"),
        ("b.toml", "not = [valid"),
    ]);
    let facts = a.tokens().expect("facts");
    assert_eq!(facts.files.len(), 2);
    let ok: Vec<&str> = facts.ok_sets().map(|(f, _)| f.path.as_str()).collect();
    assert_eq!(ok, ["design/tokens/a.toml"]);

    let (_d2, b) = project(&[
        ("a.toml", "[color]\nink = \"#111111\"\n"),
        ("b.toml", "not = [valid"),
    ]);
    let (fa, fb) = (
        a.tokens().unwrap().fingerprint(),
        b.tokens().unwrap().fingerprint(),
    );
    assert_ne!(fa, fb);
    assert_eq!(fa, a.tokens().unwrap().fingerprint());
}

// frob:tests crates/crunk-rules/src/host.rs::CrunkHost.reviews
#[test]
fn a_host_without_reviews_reports_none() {
    let (_dir, host) = project(&[]);
    assert!(host.reviews().is_none());
}

// frob:tests crates/crunk-rules/src/token_files.rs::used_vars
#[test]
fn no_stylesheets_read_no_vars() {
    let styles = crunk_ingest::ProjectStyles::default();
    assert!(used_vars(&styles).is_empty());
}

// frob:ticket 01M8MRHCYFGMK0RF3AEJT6RCJR
// frob:tests crates/crunk-rules/src/rules/token002.rs::Token002
#[test]
fn a_token_file_that_does_not_compile_or_merge_is_a_token002_error() {
    use crunk_rules::rules::token002::Token002;
    let run = |host: &Host| gob_rules::run_repo::<Token002, Host>(&Token002, host);
    let (_d, broken) = project(&[("a.toml", "not = [valid")]);
    assert_eq!(run(&broken).len(), 1);
    // Each file compiles alone, but both define the same token: the export cannot merge them.
    let (_d, clash) = project(&[
        ("a.toml", "[color]\nbrand = \"#101010\"\n"),
        ("b.toml", "[color]\nbrand = \"#202020\"\n"),
    ]);
    let found = run(&clash);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("cannot be merged"), "{found:?}");
    let (_d, fine) = project(&[("a.toml", "[color]\nbrand = \"#101010\"\n")]);
    assert!(run(&fine).is_empty());
}

// frob:ticket 01M92Y5X42AFZPXDJKYZKNJNSK
// frob:tests crates/crunk-rules/src/rules/token009.rs::Token009
#[test]
fn a_token_aliasing_a_deprecated_token_fires_once_and_a_live_target_is_clean() {
    use crunk_rules::rules::token009::Token009;
    let run = |host: &Host| gob_rules::run_repo::<Token009, Host>(&Token009, host);
    let (_d, aliased) = project(&[(
        "a.toml",
        "[color.ink]
value = \"#101820\"
deprecated = \"use color.text\"
[color.body]
value = \"{color.ink}\"
",
    )]);
    let found = run(&aliased);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains("aliases deprecated") && found[0].message.contains("color.text"),
        "{found:?}"
    );
    let (_d, live) = project(&[(
        "a.toml",
        "[color.ink]
value = \"#101820\"
[color.body]
value = \"{color.ink}\"
",
    )]);
    assert!(run(&live).is_empty());
}
