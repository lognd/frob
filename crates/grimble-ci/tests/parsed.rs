//! The CI rules read `run:` scripts with a shell parser and `if:` conditions as expressions, so a
//! spelling of the same command or condition is judged the same way. Each test pairs an evasion
//! the old lexical scan missed (or wrongly excused) with the legitimate form that must stay clean.

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
// frob:ticket 01M99NCPB19MXHEDHHJ7R9M0B6
// frob:ticket 01M99NCQ08Z8RPPJAR9PP45K78
// frob:ticket 01M99NCQPHYAJH51KP93YCHNME
// frob:ticket 01M99NCRBFD9QX817WS0FJ4KY7

use std::collections::BTreeMap;

use gob_rules::Severity;
use grimble_ci::{CiConfig, CiInput, Verdict, analyze};

/// Analyze an in-memory repository.
fn report(repo: &[(&str, &str)], config: &CiConfig) -> Vec<Verdict> {
    let files: Vec<String> = repo.iter().map(|(p, _)| (*p).to_owned()).collect();
    let map: BTreeMap<&str, &str> = repo.iter().copied().collect();
    let read = |p: &str| map.get(p).map(|t| (*t).to_owned());
    analyze(&CiInput {
        files: &files,
        read: &read,
        config,
    })
    .findings
}

/// A workflow on trigger `on` with one job holding `job_keys` then `steps`.
fn workflow(on: &str, header: &str, job_keys: &str, steps: &str) -> String {
    format!(
        "name: ci\non: {on}\npermissions:\n  contents: read\n{header}jobs:\n  c:\n    runs-on: ubuntu-latest\n    timeout-minutes: 5\n{job_keys}    steps:\n{steps}"
    )
}

/// A `run:` step whose block script is `script`.
fn run_step(script: &str) -> String {
    let body: String = script
        .lines()
        .map(|l| "          ".to_owned() + l + "\n")
        .collect();
    format!("      - run: |\n{body}")
}

/// The severities of the findings of `rule` in a one-workflow repo.
fn severities(rule: &str, text: &str, cfg: &CiConfig) -> Vec<Severity> {
    report(&[(".github/workflows/ci.yml", text)], cfg)
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.severity)
        .collect()
}

/// True when `rule` reports an Error on `text`.
fn errors(rule: &str, text: &str) -> bool {
    severities(rule, text, &CiConfig::default()).contains(&Severity::Error)
}

/// True when CI008 fires for a branch-push workflow running `script` in one step.
fn publishes_untagged(script: &str) -> bool {
    errors("CI008", &workflow("push", "", "", &run_step(script)))
}

#[test]
fn ci008_sees_a_publish_through_every_spelling() {
    // frob:tests crates/grimble-ci/src/publish.rs::publishes
    for script in [
        "cargo publish",
        "cargo +nightly publish",
        "cargo -q publish",
        "cargo   publish",
        "\"cargo\" 'publish'",
        "cargo -Z unstable-options publish",
        "cargo --config foo=bar publish",
        "echo ok; cargo publish",
        "make && (cargo publish)",
        "x=\"$(cargo publish)\"",
        "cargo \\\n  publish",
        "cargo publish # --dry-run",
        "cargo publish; echo --dry-run",
        "cargo publish --dry-run=false",
        "FOO=1 cargo publish",
        "npm --registry https://r.example publish",
        "pnpm --filter app publish",
        "uv publish",
        "docker --context prod push img",
        "docker buildx build --push .",
        "dotnet nuget push x.nupkg",
    ] {
        assert!(publishes_untagged(script), "{script:?}");
    }
}

#[test]
fn ci008_honours_a_dry_run_only_as_an_argument_of_that_command() {
    // frob:tests crates/grimble-ci/src/publish.rs::publishes
    for script in [
        "cargo publish --dry-run",
        "cargo publish -n",
        "cargo publish --dry-run=true",
        "npm publish --dry-run",
        "cargo +nightly publish --dry-run --allow-dirty",
        "# cargo publish",
        "echo \"cargo publish\"",
        "cargo build",
        "cargo dev publish",
        "git push origin main",
        "docker build .",
    ] {
        assert!(!publishes_untagged(script), "{script:?}");
    }
}

#[test]
fn ci008_follows_a_program_held_in_a_variable() {
    // frob:tests crates/grimble-ci/src/publish.rs::publishes
    let with_env = workflow(
        "push",
        "env:\n  CARGO: cargo\n",
        "",
        &run_step("\"$CARGO\" publish"),
    );
    assert!(errors("CI008", &with_env));
    let unknown = workflow("push", "", "", &run_step("$TOOL publish"));
    assert!(errors("CI008", &unknown));
    let harmless = workflow("push", "", "", &run_step("$TOOL build"));
    assert!(!errors("CI008", &harmless));
    let git = workflow("push", "", "", &run_step("$GIT push origin main"));
    assert!(!errors("CI008", &git));
}

/// CI008 on a branch-push workflow whose publish step carries `cond` as its `if:`.
fn gated_publish(cond: &str) -> bool {
    let step = format!("      - if: {cond}\n        run: cargo publish\n");
    errors("CI008", &workflow("push", "", "", &step))
}

#[test]
fn ci008_an_alternative_or_a_weaker_test_is_not_a_tag_gate() {
    // frob:tests crates/grimble-ci/src/publish.rs::publishes
    for cond in [
        "always() || startsWith(github.ref, 'refs/tags/')",
        "${{ startsWith(github.ref, 'refs/tags/') || github.actor == 'bot' }}",
        "startsWith(github.ref, 'refs/heads/')",
        "startsWith(github.ref, 'refs/tags/') == false",
        "${{ !(startsWith(github.ref, 'refs/tags/')) }}",
        "contains(github.ref, 'refs/tags')",
        "github.ref != 'refs/tags/v1'",
        "github.ref_type == 'branch'",
        "github.ref == 'refs/tags/v1' ||",
        "${{ startsWith(github.ref, 'refs/tags/') }} and more",
    ] {
        assert!(gated_publish(cond), "{cond:?}");
    }
}

#[test]
fn ci008_a_conjunction_or_a_wrapped_condition_still_gates() {
    // frob:tests crates/grimble-ci/src/publish.rs::publishes
    for cond in [
        "startsWith(github.ref, 'refs/tags/')",
        "${{ startsWith(github.ref, 'refs/tags/v') }}",
        "startsWith(github.ref, 'refs/tags/') && github.actor != 'bot'",
        "github.actor != 'bot' && (github.ref_type == 'tag')",
        "github.ref == 'refs/tags/v1'",
        "${{ !(github.ref_type != 'tag') }}",
        "startsWith(github.ref, 'refs/tags/') || startsWith(github.ref, 'refs/tags/rc')",
    ] {
        assert!(!gated_publish(cond), "{cond:?}");
    }
}

/// CI009 on a publish step that gets `env` lines.
fn token_publish(env: &str, permissions: &str) -> bool {
    let step = format!("      - run: cargo publish\n        env:\n{env}");
    errors("CI009", &workflow("push", "", permissions, &step))
}

#[test]
fn ci009_flags_any_secret_that_reaches_a_publish_not_only_token_names() {
    // frob:tests crates/grimble-ci/src/publish.rs::publishes
    for env in [
        "          X: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n",
        "          X: ${{ secrets.REGISTRY_CREDENTIAL }}\n",
        "          X: ${{ secrets['PYPI_PW'] }}\n",
        "          X: ${{ secrets[matrix.name] }}\n",
        "          X: ${{ toJSON(secrets) }}\n",
        "          X: ${{ fromJSON(toJSON(secrets)).A }}\n",
        "          X: ${{ format('{0}', secrets.PLAIN) }}\n",
    ] {
        assert!(token_publish(env, ""), "{env:?}");
    }
}

#[test]
fn ci009_spares_the_job_token_and_a_job_with_trusted_publishing() {
    // frob:tests crates/grimble-ci/src/publish.rs::publishes
    assert!(!token_publish(
        "          X: ${{ secrets.GITHUB_TOKEN }}\n",
        ""
    ));
    assert!(!token_publish("          X: ${{ vars.NAME }}\n", ""));
    let oidc = "    permissions:\n      id-token: write\n";
    assert!(!token_publish(
        "          X: ${{ secrets.ANYTHING }}\n",
        oidc
    ));
}

/// CI010 on a workflow that uploads an artifact after a checkout, with `script` as a later step.
fn credentials_left(script: &str) -> bool {
    let steps = format!(
        "      - uses: actions/checkout@v5\n      - uses: actions/upload-artifact@v4\n{}",
        run_step(script)
    );
    errors("CI010", &workflow("push", "", "", &steps))
}

#[test]
fn ci010_a_real_git_push_keeps_credentials_in_any_spelling() {
    // frob:tests crates/grimble-ci/src/supply.rs::check
    for script in [
        "git push",
        "git -C . push origin HEAD",
        "git  push",
        "git -c user.name=x push",
        "\"git\" \"push\"",
        "git --git-dir=.git push",
        "echo done && git push",
    ] {
        assert!(!credentials_left(script), "{script:?}");
    }
}

#[test]
fn ci010_a_mention_of_git_push_is_not_a_push() {
    // frob:tests crates/grimble-ci/src/supply.rs::check
    for script in [
        "# git push later",
        "echo \"git push\"",
        "git status",
        "git log --grep push",
    ] {
        assert!(credentials_left(script), "{script:?}");
    }
}

/// CI006 on a `pull_request_target` job with `steps`.
fn head_checkout(steps: &str, header: &str) -> bool {
    errors("CI006", &workflow("pull_request_target", header, "", steps))
}

#[test]
fn ci006_follows_an_env_value_and_a_step_output_to_the_head() {
    // frob:tests crates/grimble-ci/src/supply.rs::check
    let via_env =
        "      - uses: actions/checkout@v5\n        with:\n          ref: ${{ env.TARGET }}\n";
    assert!(head_checkout(
        via_env,
        "env:\n  TARGET: ${{ github.event.pull_request.head.sha }}\n"
    ));
    assert!(!head_checkout(via_env, "env:\n  TARGET: main\n"));
    let via_output = "      - id: pick\n        run: echo \"ref=${{ github.head_ref }}\" >> \"$GITHUB_OUTPUT\"\n      - uses: actions/checkout@v5\n        with:\n          ref: ${{ steps.pick.outputs.ref }}\n";
    assert!(head_checkout(via_output, ""));
    let benign = "      - id: pick\n        run: echo \"ref=main\" >> \"$GITHUB_OUTPUT\"\n      - uses: actions/checkout@v5\n        with:\n          ref: ${{ steps.pick.outputs.ref }}\n";
    assert!(!head_checkout(benign, ""));
}

/// CI007 on a `push` job with `steps` and workflow `header` lines.
fn injected(steps: &str, header: &str) -> bool {
    errors("CI007", &workflow("push", header, "", steps))
}

#[test]
fn ci007_follows_an_env_value_and_a_step_output_to_attacker_data() {
    // frob:tests crates/grimble-ci/src/supply.rs::check
    let splice = "      - run: echo ${{ env.TITLE }}\n";
    assert!(injected(
        splice,
        "env:\n  TITLE: ${{ github.event.issue.title }}\n"
    ));
    assert!(!injected(splice, "env:\n  TITLE: fixed\n"));
    let via_output = "      - id: t\n        run: echo \"v=${{ github.event.issue.title }}\" >> \"$GITHUB_OUTPUT\"\n      - run: echo ${{ steps.t.outputs.v }}\n";
    assert!(injected(via_output, ""));
    let benign = "      - id: t\n        run: echo \"v=1\" >> \"$GITHUB_OUTPUT\"\n      - run: echo ${{ steps.t.outputs.v }}\n";
    assert!(!injected(benign, ""));
}

/// CI016 findings for a `pull_request_target` job running `script`, guarded by `cond` when given.
fn ci016(script: &str, cond: &str, cfg: &CiConfig) -> Vec<Severity> {
    let keys = if cond.is_empty() {
        String::new()
    } else {
        format!("    if: {cond}\n")
    };
    let text = workflow("pull_request_target", "", &keys, &run_step(script));
    severities("CI016", &text, cfg)
}

#[test]
fn ci016_a_guard_counts_only_when_its_truth_implies_the_guard() {
    // frob:tests crates/grimble-ci/src/trust.rs::check
    let cfg = CiConfig::default();
    for cond in [
        "always() || github.event.pull_request.head.repo.fork == false",
        "github.event.pull_request.head.repo.fork",
        "github.event.pull_request.head.repo.fork == true",
        "${{ !github.ref_protected }}",
        "github.ref_protected || github.actor == 'x'",
        "github.event.pull_request.head.repo.fork == false ||",
    ] {
        assert_eq!(
            ci016("frob check", cond, &cfg),
            [Severity::Error],
            "{cond:?}"
        );
    }
    for cond in [
        "github.event.pull_request.head.repo.fork == false",
        "${{ !github.event.pull_request.head.repo.fork }}",
        "github.ref_protected && github.actor != 'x'",
        "github.event.pull_request.head.repo.full_name == github.repository",
        "github.event.pull_request.head.repo.fork != true",
    ] {
        assert_eq!(
            ci016("frob check", cond, &cfg),
            [Severity::Unresolved],
            "{cond:?}"
        );
    }
}

#[test]
fn ci016_a_branch_name_is_not_proof_of_branch_protection() {
    // frob:tests crates/grimble-ci/src/trust.rs::check
    let cfg = CiConfig::default();
    for trust in [
        "origin/main",
        "refs/heads/main",
        "main",
        "${{ github.base_ref }}",
        "${{ github.event.pull_request.base.ref }}",
        "${{ github.event.repository.default_branch }}",
        "refs/tags/v1",
    ] {
        let script = format!("frob check --trust-from {trust}");
        assert_eq!(ci016(&script, "", &cfg), [Severity::Unresolved], "{trust}");
    }
}

#[test]
fn ci016_accepts_a_base_commit_a_commit_id_or_a_declared_branch() {
    // frob:tests crates/grimble-ci/src/trust.rs::check
    let none = CiConfig::default();
    for trust in [
        "${{ github.event.pull_request.base.sha }}",
        "b95f3830c0",
        "b95f3830c0b95f3830c0b95f3830c0b95f3830c0",
    ] {
        let script = format!("frob check --trust-from {trust}");
        assert!(ci016(&script, "", &none).is_empty(), "{trust}");
    }
    let declared = CiConfig {
        protected_refs: vec!["main".to_owned()],
        ..CiConfig::default()
    };
    for trust in ["main", "origin/main", "refs/heads/main"] {
        let script = format!("frob check --trust-from {trust}");
        assert!(ci016(&script, "", &declared).is_empty(), "{trust}");
    }
    let other = "frob check --trust-from develop";
    assert_eq!(ci016(other, "", &declared), [Severity::Unresolved]);
    let head = "frob check --trust-from HEAD";
    assert_eq!(ci016(head, "", &declared), [Severity::Error]);
}

/// CI012 findings of a repo holding one workflow and a CODEOWNERS file.
fn owner_findings(codeowners: &str) -> usize {
    let wf = workflow("push", "", "", &run_step("echo"));
    report(
        &[
            (".github/workflows/ci.yml", wf.as_str()),
            ("CODEOWNERS", codeowners),
        ],
        &CiConfig::default(),
    )
    .iter()
    .filter(|f| f.rule == "CI012" && f.anchor.starts_with("codeowners"))
    .count()
}

#[test]
fn ci012_codeowners_needs_an_owner_on_an_entry_that_selects_the_workflows() {
    // frob:tests crates/grimble-ci/src/consistency.rs::check
    for text in [
        "/.github/ @org/maintainers",
        ".github/ @org/maintainers",
        "/.github/workflows/ @org/maintainers",
        "/.github/workflows/*.yml @org/maintainers",
        "/.github/** @org/maintainers",
        "* @org/maintainers",
        "**/workflows/ci.yml @org/maintainers",
        "# note\n/.github @org/maintainers # inline\n",
        "* @org/a\n/docs/ @org/docs\n",
    ] {
        assert_eq!(owner_findings(text), 0, "{text:?}");
    }
}

#[test]
fn ci012_codeowners_entries_that_only_look_like_coverage_do_not_count() {
    // frob:tests crates/grimble-ci/src/consistency.rs::check
    for text in [
        "/.github/\n",
        "/.github/workflows/\n",
        "docs/ @org/docs\n",
        "/.github/*.md @org/maintainers\n",
        "/.github/* @org/maintainers\n",
        "/src/.github/ @org/maintainers\n",
        "* @org/a\n/.github/\n",
        "# /.github/ @org/maintainers\n",
        "/.github/workflows/release.yml @org/maintainers\n",
    ] {
        assert_eq!(owner_findings(text), 1, "{text:?}");
    }
}
