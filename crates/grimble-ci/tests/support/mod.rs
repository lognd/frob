//! Helpers the rules corpus and the metamorphic evasion tests share: an in-memory repository run
//! and the config words of an mdtest block.

// frob:ticket 01M3Z7157776CWEKRPG8886VJ4

use std::collections::BTreeMap;

use grimble_ci::{CiConfig, CiInput, analyze};

/// Analyze an in-memory repository of `(path, text)` pairs.
pub fn analyze_repo(repo: &[(&str, &str)], config: &CiConfig) -> grimble_ci::CiReport {
    let files: Vec<String> = repo.iter().map(|(p, _)| (*p).to_owned()).collect();
    let map: BTreeMap<&str, &str> = repo.iter().copied().collect();
    let read = |p: &str| map.get(p).map(|t| (*t).to_owned());
    analyze(&CiInput {
        files: &files,
        read: &read,
        config,
    })
}

/// The extra repository files an example's config words ask for.
pub fn extras(words: &str) -> Vec<(&'static str, String)> {
    let has = |w: &str| words.split_whitespace().any(|x| x == w);
    let value = |k: &str| {
        words
            .split_whitespace()
            .find_map(|x| x.strip_prefix(k).and_then(|v| v.strip_prefix('=')))
            .map(str::to_owned)
    };
    let mut out = Vec::new();
    if let Some(pin) = value("pin") {
        out.push((
            "rust-toolchain.toml",
            format!("[toolchain]\nchannel = \"{pin}\"\n"),
        ));
    }
    if has("cargo") || value("msrv").is_some() {
        let rv = value("msrv")
            .map(|v| format!("rust-version = \"{v}\"\n"))
            .unwrap_or_default();
        out.push((
            "Cargo.toml",
            format!("[package]\nname = \"x\"\nversion = \"0.1.0\"\n{rv}"),
        ));
    }
    if has("dependabot") {
        out.push((
            ".github/dependabot.yml",
            "version: 2\nupdates:\n  - package-ecosystem: cargo\n    directory: /\n  - package-ecosystem: github-actions\n    directory: /\n".to_owned(),
        ));
    }
    if has("dependabot-cargo-only") {
        out.push((
            ".github/dependabot.yml",
            "version: 2\nupdates:\n  - package-ecosystem: cargo\n    directory: /\n".to_owned(),
        ));
    }
    if has("renovate") {
        out.push(("renovate.json", "{}".to_owned()));
    }
    if has("owners-ok") {
        out.push(("CODEOWNERS", "/.github/ @org/maintainers\n".to_owned()));
    }
    if has("owners-missing") {
        out.push(("CODEOWNERS", "docs/ @org/docs\n".to_owned()));
    }
    out
}

/// The rule knobs an example's config words ask for.
pub fn config_of(words: &str) -> CiConfig {
    let has = |w: &str| words.split_whitespace().any(|x| x == w);
    let mut config = CiConfig {
        require_digest: has("require-digest"),
        ..CiConfig::default()
    };
    config.allow_tag_pins_for.extend(
        words
            .split_whitespace()
            .filter_map(|x| x.strip_prefix("allow-tag-pins="))
            .map(str::to_owned),
    );
    config.contexts.extend(
        words
            .split_whitespace()
            .filter_map(|x| x.strip_prefix("context="))
            .map(str::to_owned),
    );
    if let Some(host) = words
        .split_whitespace()
        .find_map(|x| x.strip_prefix("allow="))
    {
        config.allow_pipe_hosts.push(host.to_owned());
    }
    config
}
