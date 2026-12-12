//! Tests for the update verb core: decisions end to end, consent, failure modes, exit mapping.

use std::collections::BTreeMap;
use std::io::{Cursor, Write};
use std::path::Path;

use sha2::{Digest, Sha256};

use super::identity::{Build, Channel};
use super::source::{
    Asset, Catalog, Fetched, PRODUCTS, Product, Release, ReleaseSource, SourceError,
};
use super::{
    Action, Env, InstallError, Installed, Options, Prompter, ReadPrompter, UpdateData, UpdateError,
    execute, refusal, rows_text,
};

const TARGET: &str = "x86_64-pc-windows-msvc";
const HEAD_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OLD_BYTES: &[u8] = b"MZ-the-old-binary";

/// A release source over fixed data, with no network.
#[derive(Default)]
struct Fake {
    releases: Vec<Release>,
    times: BTreeMap<String, i64>,
    files: BTreeMap<String, Vec<u8>>,
    offline: bool,
    corrupt: bool,
}

impl ReleaseSource for Fake {
    fn releases(&self, _etag: Option<&str>) -> Result<Fetched, SourceError> {
        if self.offline {
            return Err(SourceError::Offline("no route".into()));
        }
        Ok(Fetched::Fresh {
            etag: None,
            releases: self.releases.clone(),
        })
    }

    fn commit_time(&self, sha: &str) -> Result<i64, SourceError> {
        self.times
            .iter()
            .find(|(k, _)| k.starts_with(sha) || sha.starts_with(k.as_str()))
            .map(|(_, t)| *t)
            .ok_or_else(|| SourceError::NotFound(sha.into()))
    }

    fn download(&self, url: &str, _max: u64) -> Result<Vec<u8>, SourceError> {
        let mut bytes = self
            .files
            .get(url)
            .cloned()
            .ok_or_else(|| SourceError::NotFound(url.into()))?;
        if self.corrupt {
            bytes.push(0);
        }
        Ok(bytes)
    }
}

/// Answers prompts from a script and records the questions.
struct Script {
    answers: Vec<bool>,
    asked: Vec<String>,
}

impl Prompter for Script {
    fn confirm(&mut self, question: &str) -> bool {
        self.asked.push(question.to_owned());
        self.answers.pop().unwrap_or(false)
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut s, b| {
            write!(s, "{b:02x}").ok();
            s
        })
}

/// The binary a release carries, tagged so it can be told from the old one.
fn new_bytes(tag: &str) -> Vec<u8> {
    format!("MZ-new-{tag}").into_bytes()
}

fn zip_of(name: &str, body: &[u8]) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    {
        let mut w = zip::ZipWriter::new(&mut out);
        w.start_file(name, zip::write::SimpleFileOptions::default())
            .expect("start");
        w.write_all(body).expect("body");
        w.finish().expect("finish");
    }
    out.into_inner()
}

impl Fake {
    /// Publish a release `tag` whose archives are named by `name_of`.
    fn publish(&mut self, tag: &str, prerelease: bool, name_of: impl Fn(&Product) -> String) {
        let mut assets = Vec::new();
        for p in PRODUCTS {
            let archive = zip_of(&format!("{}.exe", p.command), &new_bytes(tag));
            let name = name_of(&p);
            let url = format!("https://example.invalid/{tag}/{name}");
            assets.push(Asset {
                name,
                url: url.clone(),
                size: archive.len() as u64,
                digest: Some(format!("sha256:{}", hex(&archive))),
            });
            self.files.insert(url, archive);
        }
        self.releases.push(Release {
            tag_name: tag.to_owned(),
            name: None,
            prerelease,
            draft: false,
            assets,
        });
    }

    fn with_stable(mut self, version: &str) -> Self {
        let tag = format!("frob-v{version}");
        self.publish(&tag, false, |p| format!("{}-{TARGET}.zip", p.stem));
        self
    }

    fn with_dev(mut self, sha12: &str, time: i64) -> Self {
        self.publish("dev", true, |p| format!("{}-{TARGET}-{sha12}.zip", p.stem));
        self.times.insert(sha12.to_owned(), time);
        self
    }
}

/// A local setup in `dir`: frob at `version`, and the named siblings at `0.533.0`.
fn env(dir: &Path, version: &str, head: &str, time: &str, siblings: &[&str]) -> Env {
    let exe = dir.join("frob.exe");
    std::fs::write(&exe, OLD_BYTES).expect("write exe");
    let siblings = PRODUCTS
        .iter()
        .filter(|p| siblings.contains(&p.command))
        .map(|p| {
            let path = dir.join(format!("{}.exe", p.command));
            std::fs::write(&path, OLD_BYTES).expect("write sibling");
            Installed {
                product: *p,
                path,
                build: Build::parse("0.533.0", "", "").expect("sibling build"),
                managed: None,
            }
        })
        .collect();
    Env {
        exe,
        build: Build::parse(version, head, time).expect("build"),
        managed: None,
        target: TARGET.to_owned(),
        windows: true,
        siblings,
    }
}

fn opts(channel: Channel) -> Options {
    Options {
        channel,
        check: false,
        dry_run: false,
        yes: false,
        interactive: false,
        refresh: false,
    }
}

fn run(fake: &Fake, env: &Env, opts: &Options) -> Result<UpdateData, UpdateError> {
    let mut catalog = Catalog::open(fake, None, 0);
    let mut prompt = Script {
        answers: Vec::new(),
        asked: Vec::new(),
    };
    execute(env, opts, &mut catalog, fake, &mut prompt, &|_| Ok(()))
}

fn tmp() -> tempfile::TempDir {
    tempfile::tempdir().expect("tempdir")
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).expect("read")
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::execute
#[test]
#[allow(clippy::type_complexity)]
fn stable_channel_decisions_never_downgrade() {
    // (name, installed version, installed head, commit time, stable releases, action, reason)
    let cases: &[(&str, &str, &str, &str, &[&str], Action, &str)] = &[
        (
            "older stable upgrades",
            "0.533.3",
            "",
            "",
            &["0.533.4"],
            Action::Updated,
            "newer-release",
        ),
        (
            "equal stable is a no-op",
            "0.533.4",
            "",
            "",
            &["0.533.4"],
            Action::Current,
            "up-to-date",
        ),
        (
            "unreleased stable is a no-op",
            "0.533.5",
            "",
            "",
            &["0.533.4"],
            Action::Current,
            "ahead-of-stable",
        ),
        (
            "dev newer than stable is kept",
            "0.533.5-dev+aaaaaaaaa",
            HEAD_A,
            "2000",
            &["0.533.4"],
            Action::Current,
            "dev-ahead-of-stable",
        ),
        (
            "dev from the stable base is kept",
            "0.533.4-dev+aaaaaaaaa",
            HEAD_A,
            "2000",
            &["0.533.4"],
            Action::Current,
            "dev-ahead-of-stable",
        ),
        (
            "dev older than a newer stable upgrades",
            "0.533.3-dev+aaaaaaaaa",
            HEAD_A,
            "2000",
            &["0.533.4"],
            Action::Updated,
            "newer-release",
        ),
        (
            "newest of several stables wins",
            "0.533.3",
            "",
            "",
            &["0.533.2", "0.533.4", "0.533.1"],
            Action::Updated,
            "newer-release",
        ),
    ];
    for (name, version, head, time, stables, action, reason) in cases {
        let dir = tmp();
        let mut fake = Fake::default();
        for s in *stables {
            fake = fake.with_stable(s);
        }
        let e = env(dir.path(), version, head, time, &[]);
        let data = run(&fake, &e, &opts(Channel::Stable)).expect(name);
        assert_eq!(data.tools[0].action, *action, "{name}");
        assert_eq!(data.tools[0].reason, *reason, "{name}");
        let expect = if *action == Action::Updated {
            new_bytes("frob-v0.533.4")
        } else {
            OLD_BYTES.to_vec()
        };
        assert_eq!(read(&e.exe), expect, "{name}: binary on disk");
    }
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::execute
#[test]
fn nightly_channel_decisions_order_by_commit_time() {
    let dev = "bbbbbbbbbbbb";
    // (name, installed version, head, time, dev release time, action, reason)
    let cases: &[(&str, &str, &str, &str, i64, Action, &str)] = &[
        (
            "older dev upgrades",
            "0.533.4-dev+aaaaaaaaa",
            HEAD_A,
            "1000",
            2000,
            Action::Updated,
            "newer-release",
        ),
        (
            "newer dev is kept",
            "0.533.4-dev+aaaaaaaaa",
            HEAD_A,
            "3000",
            2000,
            Action::Current,
            "dev-not-newer",
        ),
        (
            "stable older than the dev release upgrades",
            "0.533.4",
            HEAD_A,
            "1000",
            2000,
            Action::Updated,
            "newer-release",
        ),
        (
            "stable newer than the dev release is up to date",
            "0.533.4",
            HEAD_A,
            "3000",
            2000,
            Action::Current,
            "dev-not-newer",
        ),
        (
            "same commit is up to date",
            "0.533.4-dev+bbbbbbbbb",
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "1000",
            2000,
            Action::Current,
            "same-commit",
        ),
        (
            "no installed timestamp is unknown, not a guess",
            "0.533.4-dev+aaaaaaaaa",
            HEAD_A,
            "",
            2000,
            Action::Unknown,
            "no-timestamp",
        ),
    ];
    for (name, version, head, time, dev_time, action, reason) in cases {
        let dir = tmp();
        let fake = Fake::default()
            .with_stable("0.533.4")
            .with_dev(dev, *dev_time);
        let e = env(dir.path(), version, head, time, &[]);
        let data = run(&fake, &e, &opts(Channel::Nightly)).expect(name);
        assert_eq!(data.tools[0].action, *action, "{name}");
        assert_eq!(data.tools[0].reason, *reason, "{name}");
    }
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::execute
#[test]
fn pinned_version_installs_exactly_that_release_even_older() {
    let dir = tmp();
    let fake = Fake::default()
        .with_stable("0.533.2")
        .with_stable("0.533.4");
    let e = env(dir.path(), "0.533.4", "", "", &[]);
    let v = semver::Version::parse("0.533.2").expect("version");
    let data = run(&fake, &e, &opts(Channel::Pinned(v))).expect("pinned");
    assert_eq!(data.tools[0].action, Action::Updated);
    assert_eq!(read(&e.exe), new_bytes("frob-v0.533.2"));
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::execute
#[test]
fn an_install_replaces_the_binary_and_records_how_it_was_verified() {
    let dir = tmp();
    let fake = Fake::default().with_stable("0.533.4");
    let e = env(dir.path(), "0.533.3", "", "", &[]);
    let data = run(&fake, &e, &opts(Channel::Stable)).expect("update");
    let row = &data.tools[0];
    assert_eq!(row.action, Action::Updated);
    assert_eq!(row.verified, vec!["API digest".to_owned()]);
    assert_eq!(row.sha256.as_ref().map(String::len), Some(64));
    assert!(data.updated && !data.available);
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::execute
#[test]
fn check_and_dry_run_report_an_update_and_change_nothing() {
    for (check, dry_run, action, mode) in [
        (true, false, Action::Available, "check"),
        (false, true, Action::WouldUpdate, "dry-run"),
    ] {
        let dir = tmp();
        let fake = Fake::default().with_stable("0.533.4");
        let e = env(dir.path(), "0.533.3", "", "", &["grimble"]);
        let mut o = opts(Channel::Stable);
        o.check = check;
        o.dry_run = dry_run;
        o.yes = true;
        let data = run(&fake, &e, &o).expect("report");
        assert!(data.tools.iter().all(|r| r.action == action), "{mode}");
        assert!(data.available && !data.updated, "{mode}");
        assert_eq!(data.mode, mode);
        assert_eq!(read(&e.exe), OLD_BYTES, "{mode}: frob untouched");
        assert_eq!(
            read(&e.siblings[0].path),
            OLD_BYTES,
            "{mode}: sibling untouched"
        );
    }
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::consent
#[test]
fn sibling_consent_follows_yes_prompt_and_terminal() {
    // (name, yes, interactive, answer, expected action, binary replaced, asked)
    let cases: &[(&str, bool, bool, bool, Action, bool, usize)] = &[
        (
            "--yes installs without asking",
            true,
            false,
            false,
            Action::Updated,
            true,
            0,
        ),
        (
            "--yes beats a prompt",
            true,
            true,
            false,
            Action::Updated,
            true,
            0,
        ),
        (
            "a person who agrees installs",
            false,
            true,
            true,
            Action::Updated,
            true,
            1,
        ),
        (
            "a person who declines keeps the old build",
            false,
            true,
            false,
            Action::Declined,
            false,
            1,
        ),
        (
            "no terminal reports only",
            false,
            false,
            true,
            Action::Available,
            false,
            0,
        ),
    ];
    for (name, yes, interactive, answer, action, replaced, asked) in cases {
        let dir = tmp();
        let fake = Fake::default().with_stable("0.533.4");
        let e = env(dir.path(), "0.533.4", "", "", &["grimble"]);
        let mut o = opts(Channel::Stable);
        o.yes = *yes;
        o.interactive = *interactive;
        let mut catalog = Catalog::open(&fake, None, 0);
        let mut prompt = Script {
            answers: vec![*answer],
            asked: Vec::new(),
        };
        let data = execute(&e, &o, &mut catalog, &fake, &mut prompt, &|_| Ok(())).expect(name);
        let row = &data.tools[1];
        assert_eq!(row.tool, "grimble", "{name}");
        assert_eq!(row.action, *action, "{name}");
        assert_eq!(prompt.asked.len(), *asked, "{name}: prompts");
        let want = if *replaced {
            new_bytes("frob-v0.533.4")
        } else {
            OLD_BYTES.to_vec()
        };
        assert_eq!(read(&e.siblings[0].path), want, "{name}: sibling binary");
        if *action == Action::Available {
            assert!(
                row.note.as_deref().unwrap_or("").contains("--yes"),
                "{name}: remedy"
            );
            assert!(data.available, "{name}: exit 1 signal");
        }
        if *action == Action::Declined {
            assert!(
                !data.available,
                "{name}: declining is not an outstanding update"
            );
        }
    }
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::execute
#[test]
fn a_tool_that_is_not_installed_is_never_offered() {
    let dir = tmp();
    let fake = Fake::default().with_stable("0.533.4");
    let e = env(dir.path(), "0.533.3", "", "", &["crunk"]);
    let mut o = opts(Channel::Stable);
    o.yes = true;
    let data = run(&fake, &e, &o).expect("update");
    let tools: Vec<&str> = data.tools.iter().map(|r| r.tool.as_str()).collect();
    assert_eq!(tools, ["frob", "crunk"]);
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::execute
#[test]
fn a_package_managed_frob_is_refused_with_its_remedy() {
    let dir = tmp();
    let fake = Fake::default().with_stable("0.533.4");
    let mut e = env(dir.path(), "0.533.3", "", "", &[]);
    e.managed = Some(super::Managed::Cargo);
    let err = run(&fake, &e, &opts(Channel::Stable)).expect_err("managed");
    assert!(
        err.to_string()
            .contains("cargo install frob-cli --locked --force"),
        "{err}"
    );
    assert_eq!(read(&e.exe), OLD_BYTES);
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::execute
#[test]
fn a_package_managed_sibling_is_left_alone_and_named() {
    let dir = tmp();
    let fake = Fake::default().with_stable("0.533.4");
    let mut e = env(dir.path(), "0.533.3", "", "", &["grimble"]);
    e.siblings[0].managed = Some(super::Managed::Brew);
    let mut o = opts(Channel::Stable);
    o.yes = true;
    let data = run(&fake, &e, &o).expect("update");
    assert_eq!(data.tools[1].action, Action::Managed);
    assert_eq!(read(&e.siblings[0].path), OLD_BYTES);
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::execute
#[test]
fn failures_leave_the_installed_binary_untouched() {
    // (name, source, expected error substring)
    let dir = tmp();
    let e = env(dir.path(), "0.533.3", "", "", &[]);
    let offline = Fake {
        offline: true,
        ..Fake::default()
    };
    let err = run(&offline, &e, &opts(Channel::Stable)).expect_err("offline");
    assert!(
        matches!(err, UpdateError::Source(SourceError::Offline(_))),
        "{err}"
    );

    let none = Fake::default();
    let err = run(&none, &e, &opts(Channel::Stable)).expect_err("no release");
    assert!(matches!(err, UpdateError::NoRelease(..)), "{err}");

    let mut other_platform = Fake::default().with_stable("0.533.4");
    other_platform.releases[0].assets.clear();
    let err = run(&other_platform, &e, &opts(Channel::Stable)).expect_err("asset missing");
    assert!(err.to_string().contains(TARGET), "{err}");

    let corrupt = Fake {
        corrupt: true,
        ..Fake::default().with_stable("0.533.4")
    };
    let data = run(&corrupt, &e, &opts(Channel::Stable)).expect("row, not error");
    assert_eq!(data.tools[0].action, Action::Failed);

    assert_eq!(read(&e.exe), OLD_BYTES, "no failure left a partial install");
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::refusal
#[test]
fn errors_map_to_a_code_and_a_remedy() {
    let cases: Vec<(UpdateError, &str)> = vec![
        (SourceError::Offline("x".into()).into(), "E-UPDATE-OFFLINE"),
        (SourceError::RateLimited(403).into(), "E-UPDATE-RATE-LIMIT"),
        (
            SourceError::NotFound("u".into()).into(),
            "E-UPDATE-NOT-FOUND",
        ),
        (InstallError::Managed("m".into()).into(), "E-UPDATE-MANAGED"),
        (
            InstallError::NoChecksum("a".into()).into(),
            "E-UPDATE-NO-CHECKSUM",
        ),
        (
            UpdateError::NoRelease("stable".into(), "t".into()),
            "E-UPDATE-NO-ASSET",
        ),
        (UpdateError::BadVersion("x".into()), "E-UPDATE-VERSION"),
    ];
    for (err, code) in cases {
        assert_eq!(refusal(&err).code, code, "{err}");
    }
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::rows_text
#[test]
fn the_report_names_each_tool_and_its_note() {
    let dir = tmp();
    let fake = Fake::default().with_stable("0.533.4");
    let e = env(dir.path(), "0.533.3", "", "", &["grimble"]);
    let data = run(&fake, &e, &opts(Channel::Stable)).expect("report");
    let text = rows_text(&data).join("\n");
    assert!(text.contains("frob") && text.contains("updated"), "{text}");
    assert!(text.contains("grimble") && text.contains("--yes"), "{text}");
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::ReadPrompter
#[test]
fn the_terminal_prompt_accepts_only_an_explicit_yes() {
    for (input, want) in [
        ("y\n", true),
        ("YES\n", true),
        ("n\n", false),
        ("\n", false),
        ("", false),
        ("maybe\n", false),
    ] {
        let mut out = Vec::new();
        let mut p = ReadPrompter::new(Cursor::new(input.as_bytes()), &mut out);
        assert_eq!(p.confirm("Update?"), want, "{input:?}");
        assert!(String::from_utf8_lossy(&out).contains("Update? [y/N]"));
    }
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::UpdateVerb
#[test]
fn the_verb_is_registered_with_its_flags() {
    use gob_cli::Command as _;
    use gob_cli::clap::Command as ClapCommand;
    let cmd = super::UpdateVerb::configure(ClapCommand::new("update"));
    let flags: Vec<String> = cmd
        .get_arguments()
        .filter_map(|a| a.get_long().map(str::to_owned))
        .collect();
    for want in ["check", "nightly", "version", "yes", "no-prompt", "refresh"] {
        assert!(
            flags.iter().any(|f| f == want),
            "missing --{want} in {flags:?}"
        );
    }
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::previous_backup_of
#[test]
fn only_windows_has_a_backup_to_sweep() {
    let exe = Some(std::path::PathBuf::from("bin/frob.exe"));
    assert_eq!(
        super::previous_backup_of(true, exe.clone()),
        exe.into_iter().collect::<Vec<_>>()
    );
    assert!(super::previous_backup_of(false, Some("bin/frob".into())).is_empty());
    assert!(super::previous_backup_of(true, None).is_empty());
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::sweep_previous
#[test]
fn sweeping_the_previous_backup_leaves_the_running_executable() {
    super::sweep_previous();
    assert!(std::env::current_exe().expect("exe").exists());
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:tests crates/frob/src/update/mod.rs::LogOut
#[test]
fn the_log_writer_accepts_every_byte() {
    let mut out = super::LogOut;
    assert_eq!(out.write(b"Update? [y/N] ").expect("write"), 14);
    out.flush().expect("flush");
}
