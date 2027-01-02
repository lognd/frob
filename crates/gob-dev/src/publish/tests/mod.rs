use std::cell::RefCell;
use std::collections::BTreeSet;

use super::*;

/// Metadata JSON for packages `(name, publish_false, [path deps])`, all at 1.2.3.
fn metadata(pkgs: &[(&str, bool, &[&str])]) -> String {
    let items: Vec<String> = pkgs
        .iter()
        .map(|(name, nopub, deps)| {
            let mut deps: Vec<String> = deps
                .iter()
                .map(|d| format!(r#"{{"name":"{d}","path":"/x/{d}","kind":null}}"#))
                .collect();
            deps.push(r#"{"name":"serde","path":null}"#.to_owned());
            let publish = if *nopub { "[]" } else { "null" };
            format!(
                r#"{{"name":"{name}","version":"1.2.3","publish":{publish},"dependencies":[{}]}}"#,
                deps.join(",")
            )
        })
        .collect();
    format!(r#"{{"packages":[{}]}}"#, items.join(","))
}

#[derive(Default)]
struct Fake {
    on_index: RefCell<BTreeSet<String>>,
    published: RefCell<Vec<String>>,
    fail_on: Option<&'static str>,
    /// Index checks that answer "absent" after a publish before it shows up.
    lag: RefCell<u32>,
    lag_len: u32,
    /// Crates whose next publish or reserve answers 429, with the wait it names.
    limits: RefCell<Vec<(&'static str, Duration)>>,
    reserved: RefCell<Vec<String>>,
}

impl Fake {
    fn limit(&self, krate: &Crate) -> Result<(), PublishError> {
        let mut limits = self.limits.borrow_mut();
        if let Some(i) = limits.iter().position(|(n, _)| *n == krate.name) {
            let (_, wait) = limits.remove(i);
            return Err(PublishError::RateLimited {
                krate: krate.name.clone(),
                version: krate.version.clone(),
                wait,
                retry_at: "2026-10-04T04:00:00Z".to_owned(),
            });
        }
        Ok(())
    }
}

impl Registry for Fake {
    fn has_version(&self, name: &str, version: &str) -> Result<bool, PublishError> {
        let key = format!("{name}@{version}");
        if self.published.borrow().iter().any(|p| p == name) && *self.lag.borrow() > 0 {
            *self.lag.borrow_mut() -= 1;
            return Ok(false);
        }
        Ok(self.on_index.borrow().contains(&key))
    }

    fn has_crate(&self, name: &str) -> Result<bool, PublishError> {
        let prefix = format!("{name}@");
        Ok(self.reserved.borrow().iter().any(|r| r == name)
            || self
                .on_index
                .borrow()
                .iter()
                .any(|k| k.starts_with(&prefix)))
    }
}

impl CargoRunner for Fake {
    fn reserve(&self, krate: &Crate) -> Result<(), PublishError> {
        self.limit(krate)?;
        self.reserved.borrow_mut().push(krate.name.clone());
        Ok(())
    }

    fn publish(&self, krate: &Crate) -> Result<(), PublishError> {
        self.limit(krate)?;
        if self.fail_on == Some(krate.name.as_str()) {
            return Err(PublishError::Cargo {
                krate: krate.name.clone(),
                version: krate.version.clone(),
                reason: "boom".to_owned(),
            });
        }
        self.published.borrow_mut().push(krate.name.clone());
        *self.lag.borrow_mut() = self.lag_len;
        self.on_index
            .borrow_mut()
            .insert(format!("{}@{}", krate.name, krate.version));
        Ok(())
    }
}

// frob:ticket 01M9637FENADCTS15W5A47JRHC
// frob:tests crates/gob-dev/src/publish.rs::publish_args
#[test]
fn the_real_publish_skips_the_verify_build() {
    let args = publish_args("some-crate");
    assert_eq!(
        args,
        ["publish", "-p", "some-crate", "--locked", "--no-verify"]
    );
}

// frob:ticket 01M9637FENADCTS15W5A47JRHC
// frob:tests crates/gob-dev/src/publish.rs::publish_spec
#[test]
fn the_token_is_an_explicit_addition_and_never_inherited() {
    let spec = publish_spec(
        std::path::Path::new("."),
        &["publish"],
        Some("tok".to_owned()),
    );
    assert_eq!(spec.env, [(TOKEN_ENV.to_owned(), "tok".to_owned())]);
    assert!(
        publish_spec(std::path::Path::new("."), &["publish"], None)
            .env
            .is_empty()
    );
}

// frob:ticket 01M96QZRZFV86E4CAGGVB1TGKD
// frob:tests crates/gob-dev/src/publish.rs::publish_env
#[test]
fn the_scrubbed_policy_lets_no_secret_shaped_name_through() {
    // Whatever the parent holds, the scrubbed policy lets no secret-shaped name through.
    let os = |s: &str| std::ffi::OsString::from(s);
    let parent = [
        (TOKEN_ENV, "tok"),
        ("GITHUB_TOKEN", "gh"),
        ("ACTIONS_ID_TOKEN_REQUEST_TOKEN", "oidc"),
        ("CARGO_HOME", "/cargo"),
        ("PATH", "/bin"),
    ]
    .map(|(k, v)| (os(k), os(v)));
    let kept = publish_env().resolve(parent).expect("scrubbed policy");
    let names: Vec<String> = kept
        .iter()
        .filter_map(|(k, _)| gob_path::exact_text(k).map(str::to_owned))
        .collect();
    assert!(names.iter().any(|n| n == "PATH" || n == "CARGO_HOME"));
    assert!(
        names.iter().all(|n| !gob_exec::is_secret_shaped(n)),
        "{names:?}"
    );
    assert!(!names.iter().any(|n| n == TOKEN_ENV || n == "GITHUB_TOKEN"));
}

fn names(order: &[Crate]) -> Vec<&str> {
    order.iter().map(|c| c.name.as_str()).collect()
}

fn five() -> Vec<Crate> {
    // Declared out of order on purpose; e depends on d depends on c ... a is the leaf.
    plan(&metadata(&[
        ("e", false, &["d"]),
        ("d", false, &["c"]),
        ("c", false, &["a", "b"]),
        ("b", false, &["a"]),
        ("a", false, &[]),
    ]))
    .expect("plans")
}

fn go(order: &[Crate], fake: &Fake, opts: &Options) -> (Result<Report, PublishError>, Vec<String>) {
    let mut lines = Vec::new();
    let r = publish_all(
        order,
        fake,
        fake,
        opts,
        &mut |l| lines.push(l.to_owned()),
        &|_| {},
    );
    (r, lines)
}

#[test]
fn orders_dependencies_first_and_leaves_out_publish_false() {
    let order = plan(&metadata(&[
        ("zed", false, &["mid"]),
        ("mid", false, &["leaf", "private"]),
        ("leaf", false, &[]),
        ("private", true, &[]),
    ]))
    .unwrap();
    assert_eq!(names(&order), ["leaf", "mid", "zed"]);
    assert!(order[1].deps.contains("leaf") && !order[1].deps.contains("private"));
}

// frob:ticket 01M4172YE3SZDG17J1CAZS0RRT
#[test]
fn path_only_dev_dependencies_do_not_order_or_cycle_but_versioned_ones_do() {
    let json = r#"{"packages":[
        {"name":"a","version":"1","publish":null,"dependencies":[{"name":"b","path":"/x/b","kind":"dev","req":"*"}]},
        {"name":"b","version":"1","publish":null,"dependencies":[{"name":"a","path":"/x/a","kind":null,"req":"^1"}]}]}"#;
    assert_eq!(names(&plan(json).unwrap()), ["a", "b"]);
    let versioned = json.replace(r#""kind":"dev","req":"*""#, r#""kind":"dev","req":"^1""#);
    assert!(matches!(plan(&versioned), Err(PublishError::Cycle(_))));
}

#[test]
fn cycles_are_an_error_naming_the_stuck_crates() {
    let err = plan(&metadata(&[("a", false, &["b"]), ("b", false, &["a"])])).unwrap_err();
    assert_eq!(err, PublishError::Cycle(vec!["a".into(), "b".into()]));
}

#[test]
fn this_workspace_reads_and_plans_without_a_cycle() {
    let root = crate::workspace_root().unwrap();
    let json = read_metadata(&root).unwrap();
    let order = plan(&json).unwrap();
    let seen: BTreeSet<&str> = order.iter().map(|c| c.name.as_str()).collect();
    for (i, c) in order.iter().enumerate() {
        let before: BTreeSet<&str> = order[..i].iter().map(|c| c.name.as_str()).collect();
        assert!(
            c.deps.iter().all(|d| before.contains(d.as_str())),
            "{}",
            c.name
        );
        assert!(seen.contains(c.name.as_str()));
    }
}

// frob:ticket 01M4CTE3SNV3X0PD1DA6995F8R
// frob:ticket 01M7EXZ20VEG1WPQJP5TY499D4
// frob:tests crates/gob-dev/src/publish.rs::plan
#[test]
fn crates_with_no_consumer_are_skipped_and_no_published_crate_needs_a_skipped_one() {
    let root = crate::workspace_root().unwrap();
    let json = read_metadata(&root).unwrap();
    let order = plan(&json).unwrap();
    let planned: BTreeSet<&str> = order.iter().map(|c| c.name.as_str()).collect();
    assert!(!planned.contains("frob-gh"), "frob-gh must not publish");
    let meta: serde_json::Value = serde_json::from_str(&json).unwrap();
    let pkgs = meta["packages"].as_array().unwrap();
    let unpublished: BTreeSet<&str> = pkgs
        .iter()
        .filter(|p| p["publish"].as_array().is_some_and(Vec::is_empty))
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    for p in pkgs
        .iter()
        .filter(|p| planned.contains(p["name"].as_str().unwrap()))
    {
        for d in p["dependencies"].as_array().unwrap() {
            let (n, kind) = (d["name"].as_str().unwrap(), &d["kind"]);
            let normal = kind.is_null() || kind == "build";
            assert!(
                !(normal && unpublished.contains(n)),
                "{} depends on unpublished {n}",
                p["name"]
            );
        }
    }
}

#[test]
fn unreadable_metadata_is_an_error() {
    assert!(matches!(plan("nope"), Err(PublishError::Metadata(_))));
}

// frob:tests publish_starts_at_the_first_unpublished_crate
#[test]
fn publish_starts_at_the_first_unpublished_crate() {
    let order = five();
    assert_eq!(names(&order), ["a", "b", "c", "d", "e"]);
    let fake = Fake::default();
    for c in &order[..3] {
        fake.on_index
            .borrow_mut()
            .insert(format!("{}@{}", c.name, c.version));
    }
    let (r, lines) = go(&order, &fake, &Options::default());
    let report = r.unwrap();
    assert_eq!(*fake.published.borrow(), ["d", "e"]);
    assert_eq!(report.skipped, ["a", "b", "c"]);
    assert_eq!(report.published, ["d", "e"]);
    assert!(lines[0].starts_with("skip a "));
    assert!(lines[3].starts_with("publish d "));
}

#[test]
fn a_different_version_on_the_index_does_not_count() {
    let order = five();
    let fake = Fake::default();
    fake.on_index.borrow_mut().insert("a@1.2.2".to_owned());
    let (r, _) = go(&order, &fake, &Options::default());
    r.unwrap();
    assert_eq!(fake.published.borrow().len(), 5);
}

#[test]
fn a_failure_stops_the_run_and_a_rerun_resumes_at_the_failed_crate() {
    let order = five();
    let mut fake = Fake {
        fail_on: Some("c"),
        ..Fake::default()
    };
    let (r, _) = go(&order, &fake, &Options::default());
    assert!(matches!(r, Err(PublishError::Cargo { ref krate, .. }) if krate == "c"));
    assert_eq!(*fake.published.borrow(), ["a", "b"]);
    fake.fail_on = None;
    fake.published.borrow_mut().clear();
    let (r, _) = go(&order, &fake, &Options::default());
    let report = r.unwrap();
    assert_eq!(*fake.published.borrow(), ["c", "d", "e"]);
    assert_eq!(report.skipped, ["a", "b"]);
}

#[test]
fn waits_for_the_index_between_dependents() {
    assert_eq!(
        sleeps_for_a_full_run(),
        15,
        "three waits after each of five publishes"
    );
}

/// Publish all five crates against a three-poll index lag; how many times the run slept.
fn sleeps_for_a_full_run() -> u32 {
    let order = five();
    let fake = Fake {
        lag_len: 3,
        ..Fake::default()
    };
    let slept = RefCell::new(0u32);
    publish_all(
        &order,
        &fake,
        &fake,
        &Options::default(),
        &mut |_: &str| {},
        &|_| *slept.borrow_mut() += 1,
    )
    .unwrap();

    *slept.borrow()
}

#[test]
fn times_out_if_the_index_never_shows() {
    let order = five();
    let slow = Fake {
        lag_len: 100,
        ..Fake::default()
    };
    let opts = Options {
        index_attempts: 4,
        ..Options::default()
    };
    let (r, _) = go(&order, &slow, &opts);
    assert!(matches!(
        r,
        Err(PublishError::IndexTimeout { attempts: 4, .. })
    ));
    assert_eq!(
        *slow.published.borrow(),
        ["a"],
        "stops before the dependent"
    );
}

// frob:tests dry_run_prints_the_order_and_publishes_nothing
#[test]
fn dry_run_prints_the_order_and_publishes_nothing() {
    let order = five();
    let fake = Fake::default();
    let opts = Options {
        dry_run: true,
        ..Options::default()
    };
    let (r, lines) = go(&order, &fake, &opts);
    assert_eq!(r.unwrap(), Report::default());
    assert!(fake.published.borrow().is_empty());
    let listed: Vec<&str> = lines[1..]
        .iter()
        .map(|l| l.split_whitespace().nth(1).unwrap())
        .collect();
    assert_eq!(listed, ["a", "b", "c", "d", "e"]);
}

#[test]
fn index_paths_follow_the_sparse_layout() {
    assert_eq!(index_path("a"), "1/a");
    assert_eq!(index_path("ab"), "2/ab");
    assert_eq!(index_path("abc"), "3/a/abc");
    assert_eq!(index_path("Frob-Cli"), "fr/ob/frob-cli");
}

#[test]
fn index_lists_matches_the_exact_version_including_yanked() {
    let body = "{\"vers\":\"0.1.0\",\"yanked\":true}\n{\"vers\":\"0.2.0\",\"yanked\":false}\n";
    assert!(index_lists("x", body, "0.1.0").unwrap());
    assert!(!index_lists("x", body, "0.3.0").unwrap());
    assert!(index_lists("x", "garbage", "0.1.0").is_err());
}

/// Run with a recording sleep; returns the result, the say lines and the sleeps.
#[allow(clippy::type_complexity)]
fn go_sleeps(
    order: &[Crate],
    fake: &Fake,
    opts: &Options,
) -> (Result<Report, PublishError>, Vec<String>, Vec<Duration>) {
    let mut lines = Vec::new();
    let sleeps = RefCell::new(Vec::new());
    let r = publish_all(
        order,
        fake,
        fake,
        opts,
        &mut |l| lines.push(l.to_owned()),
        &|d| sleeps.borrow_mut().push(d),
    );
    (r, lines, sleeps.into_inner())
}

fn ts(s: &str) -> jiff::Timestamp {
    s.parse().unwrap()
}

// frob:tests rate_limit_within_the_budget_waits_and_continues
#[test]
fn rate_limit_within_the_budget_waits_and_continues() {
    let order = five();
    let fake = Fake {
        limits: RefCell::new(vec![("c", Duration::from_mins(10))]),
        ..Fake::default()
    };
    let opts = Options {
        index_attempts: 1,
        ..Options::default()
    };
    let (r, lines, sleeps) = go_sleeps(&order, &fake, &opts);
    assert_eq!(r.unwrap().published, ["a", "b", "c", "d", "e"]);
    assert_eq!(sleeps, [Duration::from_mins(10)]);
    assert!(lines.iter().any(|l| l.starts_with("rate limited on c")));
}

// frob:tests rate_limit_past_the_budget_stops_resumably_naming_the_next_crate
#[test]
fn rate_limit_past_the_budget_stops_resumably_naming_the_next_crate() {
    let order = five();
    let fake = Fake {
        limits: RefCell::new(vec![("c", Duration::from_mins(45))]),
        ..Fake::default()
    };
    let (r, _, sleeps) = go_sleeps(&order, &fake, &Options::default());
    let Err(PublishError::RateLimitBudget {
        krate, retry_at, ..
    }) = r
    else {
        panic!("expected the budget error");
    };
    assert_eq!(
        (krate.as_str(), retry_at.as_str()),
        ("c", "2026-10-04T04:00:00Z")
    );
    assert!(sleeps.is_empty());
    assert_eq!(*fake.published.borrow(), ["a", "b"]);
    // The re-run after the retry time resumes at c.
    let (r, _, _) = go_sleeps(&order, &fake, &Options::default());
    assert_eq!(r.unwrap().published, ["c", "d", "e"]);
}

#[test]
fn the_budget_is_shared_across_crates() {
    let order = five();
    let fake = Fake {
        limits: RefCell::new(vec![
            ("a", Duration::from_mins(20)),
            ("b", Duration::from_mins(20)),
        ]),
        ..Fake::default()
    };
    let (r, _, sleeps) = go_sleeps(&order, &fake, &Options::default());
    assert!(matches!(r, Err(PublishError::RateLimitBudget { ref krate, .. }) if krate == "b"));
    assert_eq!(sleeps, [Duration::from_mins(20)]);
}

#[test]
fn retry_time_comes_from_the_message_or_the_header() {
    let now = ts("2026-10-04T03:00:00Z");
    let msg = "error: failed to publish\n\nCaused by:\n  the remote server responded with an error (status 429 Too Many Requests): You have published too many new crates in a short period of time. Please try again after Sun, 04 Oct 2026 03:10:00 GMT or email help@crates.io to have your limit increased.";
    assert_eq!(rate_limit_wait(msg, now), Some(Duration::from_secs(605)));
    assert_eq!(
        rate_limit_wait("HTTP/2 429\nRetry-After: 90\n", now),
        Some(Duration::from_secs(95))
    );
    assert_eq!(
        rate_limit_wait("429\nretry-after: Sun, 04 Oct 2026 03:01:00 GMT", now),
        Some(Duration::from_secs(65))
    );
    assert_eq!(
        rate_limit_wait("status 429", now),
        Some(FALLBACK_WAIT + RETRY_SLACK)
    );
    assert_eq!(
        rate_limit_wait("try again after Sun, 04 Oct 2026 02:00:00 GMT", now),
        Some(RETRY_SLACK),
        "a past time waits only the slack"
    );
    assert_eq!(rate_limit_wait("error: compile failed", now), None);
}

#[test]
fn cargo_output_is_classified_into_success_rate_limit_or_failure() {
    let c = &five()[0];
    let now = ts("2026-10-04T03:00:00Z");
    assert!(publish_outcome(Outcome::Exited(0), "", c, now).is_ok());
    let limited = publish_outcome(Outcome::Exited(101), "status 429. Retry-After: 60", c, now);
    assert!(matches!(
        limited,
        Err(PublishError::RateLimited { wait, ref retry_at, .. })
            if wait == Duration::from_secs(65) && retry_at == "2026-10-04T03:01:05Z"
    ));
    assert!(matches!(
        publish_outcome(Outcome::Exited(101), "error: boom", c, now),
        Err(PublishError::Cargo { .. })
    ));
}

fn reserve_go(
    order: &[Crate],
    fake: &Fake,
    opts: &ReserveOptions,
) -> (
    Result<ReserveReport, PublishError>,
    Vec<String>,
    Vec<Duration>,
) {
    let mut lines = Vec::new();
    let sleeps = RefCell::new(Vec::new());
    let r = reserve_names(
        order,
        fake,
        fake,
        opts,
        &mut |l| lines.push(l.to_owned()),
        &|d| sleeps.borrow_mut().push(d),
    );
    (r, lines, sleeps.into_inner())
}

// frob:tests reserve_without_apply_lists_missing_names_and_the_plan_and_publishes_nothing
#[test]
fn reserve_without_apply_lists_missing_names_and_the_plan_and_publishes_nothing() {
    let order = five();
    let fake = Fake::default();
    fake.reserved.borrow_mut().push("a".to_owned());
    let opts = ReserveOptions {
        burst: 2,
        ..ReserveOptions::default()
    };
    let (r, lines, sleeps) = reserve_go(&order, &fake, &opts);
    let report = r.unwrap();
    assert_eq!(report.missing, ["b", "c", "d", "e"]);
    assert_eq!(report.present, ["a"]);
    assert!(report.reserved.is_empty());
    assert_eq!(*fake.reserved.borrow(), ["a"], "nothing new reserved");
    assert!(fake.published.borrow().is_empty() && sleeps.is_empty());
    let text = lines.join("\n");
    assert!(text.contains("4 names missing"), "{text}");
    assert!(
        text.contains("plan: the first 2 at once, then one every 600s (2 paced"),
        "{text}"
    );
    assert!(text.contains("pass --apply"), "{text}");
}

#[test]
fn reserve_apply_paces_after_the_burst_and_resumes_past_reserved_names() {
    let order = five();
    let fake = Fake::default();
    fake.reserved.borrow_mut().push("a".to_owned());
    let opts = ReserveOptions {
        apply: true,
        burst: 2,
        ..ReserveOptions::default()
    };
    let (r, _, sleeps) = reserve_go(&order, &fake, &opts);
    assert_eq!(r.unwrap().reserved, ["b", "c", "d", "e"]);
    assert_eq!(sleeps, [opts.interval, opts.interval]);
    let (r, _, sleeps) = reserve_go(&order, &fake, &opts);
    assert!(r.unwrap().reserved.is_empty());
    assert!(sleeps.is_empty());
}

#[test]
fn reserve_waits_out_a_rate_limit_and_stops_resumably_past_the_budget() {
    let order = five();
    let fake = Fake {
        limits: RefCell::new(vec![("b", Duration::from_mins(3))]),
        ..Fake::default()
    };
    let opts = ReserveOptions {
        apply: true,
        ..ReserveOptions::default()
    };
    let (r, _, sleeps) = reserve_go(&order, &fake, &opts);
    assert_eq!(r.unwrap().reserved.len(), 5);
    assert_eq!(sleeps, [Duration::from_mins(3)]);

    let slow = Fake {
        limits: RefCell::new(vec![("c", Duration::from_mins(90))]),
        ..Fake::default()
    };
    let (r, _, _) = reserve_go(&order, &slow, &opts);
    assert!(matches!(r, Err(PublishError::RateLimitBudget { ref krate, .. }) if krate == "c"));
    assert_eq!(*slow.reserved.borrow(), ["a", "b"]);
}

#[test]
fn the_placeholder_manifest_has_no_code_and_points_at_the_repository() {
    let c = Crate {
        repository: Some("https://example.org/r".to_owned()),
        license: Some("MIT".to_owned()),
        ..five()[0].clone()
    };
    let m = placeholder_manifest(&c);
    assert!(m.contains("name = \"a\"") && m.contains("version = \"0.0.0\""));
    assert!(m.contains("description = \"Name reservation for a; see https://example.org/r\""));
    assert!(m.contains("license = \"MIT\"") && m.contains("[workspace]"));
    assert!(!m.contains("dependencies"));
}
