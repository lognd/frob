//! Changelog compile: grouping, validation, idempotency, hand-edit detection, write ordering.
// frob:ticket 01M4069W8ECWEPBH6YPAR7X0X0

use std::fs;
use std::path::Path;

use frob_release::{Mode, Options, ReleaseError, run};

const A: &str = "01M4069W8ECWEPBH6YPAR7X0X0";
const B: &str = "01M4069QWSJEH5KW8K0YR8CA0D";
const C: &str = "01M4065Y4N6DQG30TRSP2QNP8T";

fn resolver(ulid: &str) -> Option<String> {
    [A, B, C]
        .contains(&ulid)
        .then(|| format!("~{}", &ulid[ulid.len() - 7..]))
}

fn frag(root: &Path, name: &str, body: &str) {
    let d = root.join("changelog.d");
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join(name), body).unwrap();
}

fn opts(mode: Mode) -> Options {
    Options {
        version: "0.532.0".into(),
        date: "2026-10-03".into(),
        mode,
    }
}

fn repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    fs::write(
        d.path().join("frob.toml"),
        "[release]\npreview = [\"grimble\"]\nproducts = [\"frob\", \"grimble\"]\ntag = \"{product}-v{version}\"\n",
    )
    .unwrap();
    fs::write(d.path().join("CHANGELOG-v1.md"), "# v1\n").unwrap();
    frag(
        d.path(),
        &format!("{A}.fixed.md"),
        "frob: Fixed the thing.\n",
    );
    frag(
        d.path(),
        &format!("{B}.added.md"),
        "frob: Added a thing.\nSecond line.\n",
    );
    frag(
        d.path(),
        &format!("{C}.added.md"),
        "gob: Added a gob thing.\n",
    );
    d
}

#[test]
fn groups_by_product_type_then_ulid_and_removes_fragments() {
    // frob:tests crates/frob-release/src/lib.rs::run
    let d = repo();
    let out = run(d.path(), &opts(Mode::Write), &resolver).unwrap();
    assert!(out.written);
    let text = fs::read_to_string(d.path().join("CHANGELOG.md")).unwrap();
    let pos = |s: &str| text.find(s).unwrap_or_else(|| panic!("missing {s}"));
    assert!(pos("### frob") < pos("### gob"));
    // grimble is a preview product: its heading says so when it has entries.
    frag(d.path(), &format!("{A}.added.md"), "grimble: Added.\n");
    let dry = run(
        d.path(),
        &Options {
            version: "0.533.0".into(),
            ..opts(Mode::DryRun)
        },
        &resolver,
    )
    .unwrap();
    assert!(dry.section.unwrap().contains("### grimble (preview)"));
    assert!(pos("#### Added") < pos("#### Fixed"));
    assert!(pos("Added a thing. Second line.") < pos("Fixed the thing."));
    assert!(text.contains(&format!("(~{}, {B})", &B[B.len() - 7..])));
    assert!(text.contains("CHANGELOG-v1.md"));
    assert!(
        !d.path()
            .join("changelog.d")
            .join(format!("{A}.fixed.md"))
            .exists()
    );
}

#[test]
fn same_type_entries_sort_by_ulid() {
    // frob:tests crates/frob-release/src/changelog.rs::render_section
    let d = tempfile::tempdir().unwrap();
    frag(d.path(), &format!("{B}.added.md"), "second\n");
    frag(d.path(), &format!("{C}.added.md"), "first\n");
    let out = run(d.path(), &opts(Mode::DryRun), &resolver).unwrap();
    let s = out.section.unwrap();
    assert!(s.find("first").unwrap() < s.find("second").unwrap());
}

#[test]
fn dry_run_touches_nothing() {
    // frob:tests crates/frob-release/src/lib.rs::Mode
    let d = repo();
    let out = run(d.path(), &opts(Mode::DryRun), &resolver).unwrap();
    assert!(out.section.unwrap().starts_with("## 0.532.0 - 2026-10-03"));
    assert!(!d.path().join("CHANGELOG.md").exists());
    assert!(
        d.path()
            .join("changelog.d")
            .join(format!("{A}.fixed.md"))
            .exists()
    );
}

#[test]
fn invalid_names_are_refused_with_the_remedy() {
    // frob:tests crates/frob-release/src/error.rs::FragmentError
    // frob:tests crates/frob-lease/src/fragment_kind.rs::FragmentKind.valid_list
    let d = repo();
    frag(d.path(), "notes.md", "x");
    frag(d.path(), &format!("{A}.bugfix.md"), "x");
    let err = run(d.path(), &opts(Mode::Check), &resolver)
        .unwrap_err()
        .to_string();
    assert!(err.contains("changelog.d/notes.md"), "{err}");
    assert!(err.contains("<ulid>.<type>.md"), "{err}");
    assert!(err.contains("unknown type `bugfix`"), "{err}");
    assert!(
        err.contains("notice, added, changed, fixed, removed, deprecated, security"),
        "{err}"
    );
}

#[test]
fn ulid_without_a_ticket_is_refused_naming_the_file() {
    // frob:tests crates/frob-release/src/error.rs::FragmentError
    let d = tempfile::tempdir().unwrap();
    let name = "01ARZ3NDEKTSV4RRFFQ69G5FAV.added.md";
    frag(d.path(), name, "x");
    let err = run(d.path(), &opts(Mode::Write), &resolver).unwrap_err();
    // frob:tests crates/frob-release/src/error.rs::FragmentError.file
    let ReleaseError::Fragments(errors) = &err else {
        panic!("expected fragment errors, got {err}");
    };
    assert_eq!(errors.len(), 1);
    assert_eq!(frob_release::FragmentError::file(&errors[0]), name);
    assert!(err.to_string().contains(name));
    assert!(!d.path().join("CHANGELOG.md").exists());
}

#[test]
fn empty_changelog_d_adds_nothing() {
    // frob:tests crates/frob-release/src/lib.rs::run
    let d = repo();
    run(d.path(), &opts(Mode::Write), &resolver).unwrap();
    let before = fs::read_to_string(d.path().join("CHANGELOG.md")).unwrap();
    let o = Options {
        version: "0.533.0".into(),
        ..opts(Mode::Write)
    };
    let out = run(d.path(), &o, &resolver).unwrap();
    assert!(!out.written && out.section.is_none());
    assert_eq!(
        before,
        fs::read_to_string(d.path().join("CHANGELOG.md")).unwrap()
    );
}

#[test]
fn second_release_goes_above_the_first() {
    // frob:tests crates/frob-release/src/changelog.rs::split
    let d = repo();
    run(d.path(), &opts(Mode::Write), &resolver).unwrap();
    frag(d.path(), &format!("{A}.security.md"), "later\n");
    let o = Options {
        version: "0.533.0".into(),
        ..opts(Mode::Write)
    };
    run(d.path(), &o, &resolver).unwrap();
    let t = fs::read_to_string(d.path().join("CHANGELOG.md")).unwrap();
    assert!(t.find("## 0.533.0").unwrap() < t.find("## 0.532.0").unwrap());
    run(d.path(), &opts(Mode::Check), &resolver).unwrap();
}

#[test]
fn check_detects_a_hand_edit_of_an_older_section() {
    // frob:tests crates/frob-release/src/changelog.rs::verify
    let d = repo();
    run(d.path(), &opts(Mode::Write), &resolver).unwrap();
    run(d.path(), &opts(Mode::Check), &resolver).unwrap();
    let p = d.path().join("CHANGELOG.md");
    let t = fs::read_to_string(&p)
        .unwrap()
        .replace("Fixed the thing.", "Fixed it.");
    fs::write(&p, t).unwrap();
    let err = run(d.path(), &opts(Mode::Check), &resolver).unwrap_err();
    assert!(matches!(err, ReleaseError::Tampered(v) if v == "0.532.0"));
}

#[test]
fn a_crlf_checkout_of_the_changelog_still_verifies() {
    // frob:ticket 01M9735DC4MZ8PAFHY2F4MEHKE
    // frob:tests crates/frob-release/src/changelog.rs::digest
    let d = repo();
    run(d.path(), &opts(Mode::Write), &resolver).unwrap();
    let p = d.path().join("CHANGELOG.md");
    let lf = fs::read_to_string(&p).unwrap();
    fs::write(&p, lf.replace('\n', "\r\n")).unwrap();
    assert!(run(d.path(), &opts(Mode::Check), &resolver).is_ok());
}

#[test]
fn existing_version_is_refused() {
    // frob:tests crates/frob-release/src/error.rs::ReleaseError
    let d = repo();
    run(d.path(), &opts(Mode::Write), &resolver).unwrap();
    frag(d.path(), &format!("{A}.added.md"), "again\n");
    let err = run(d.path(), &opts(Mode::Write), &resolver).unwrap_err();
    assert!(matches!(err, ReleaseError::VersionExists(_)));
}

#[test]
fn fragments_survive_a_failed_write() {
    // frob:tests crates/frob-release/src/lib.rs::run
    let d = repo();
    // A directory at the target makes the final rename fail after staging succeeds.
    let target = d.path().join("CHANGELOG.md");
    fs::remove_file(&target).ok();
    fs::create_dir(&target).unwrap();
    let err = run(d.path(), &opts(Mode::Write), &resolver).unwrap_err();
    assert!(matches!(err, ReleaseError::Io { .. }));
    assert!(
        d.path()
            .join("changelog.d")
            .join(format!("{A}.fixed.md"))
            .exists()
    );
    assert!(target.is_dir(), "target untouched");
}

#[test]
fn bad_version_and_non_ascii_are_refused() {
    // frob:tests crates/frob-release/src/error.rs::ReleaseError
    let d = repo();
    let o = Options {
        version: "v1".into(),
        ..opts(Mode::Check)
    };
    assert!(matches!(
        run(d.path(), &o, &resolver),
        Err(ReleaseError::InvalidVersion(_))
    ));
    frag(d.path(), &format!("{A}.added.md"), "caf\u{e9}\n");
    let err = run(d.path(), &opts(Mode::Check), &resolver)
        .unwrap_err()
        .to_string();
    assert!(err.contains("non-ASCII"), "{err}");
}

#[test]
fn a_fragment_with_conflict_markers_is_refused() {
    // frob:ticket 01M9735H9DPGBMP6PNA50GNXD7
    // frob:tests crates/frob-release/src/fragment.rs::has_conflict_markers
    let d = repo();
    frag(
        d.path(),
        &format!("{A}.added.md"),
        "<<<<<<< HEAD\nAlice sentence.\n=======\nBob sentence.\n>>>>>>> abc123\n",
    );
    let err = run(d.path(), &opts(Mode::Check), &resolver)
        .unwrap_err()
        .to_string();
    assert!(err.contains("merge-conflict markers"), "{err}");
}

#[test]
fn a_notice_that_would_read_as_a_heading_is_refused() {
    // frob:tests crates/frob-release/src/fragment.rs::read_all
    let d = repo();
    frag(
        d.path(),
        &format!("{A}.notice.md"),
        "## 9.9.9 - 2026-01-01\n",
    );
    let err = run(d.path(), &opts(Mode::Check), &resolver)
        .unwrap_err()
        .to_string();
    assert!(err.contains("heading or marker"), "{err}");
}

#[test]
fn an_oversized_fragment_is_refused_not_read() {
    // frob:tests crates/frob-release/src/fragment.rs::read_all
    let d = repo();
    frag(d.path(), &format!("{A}.fixed.md"), &"a".repeat(70_000));
    let err = run(d.path(), &opts(Mode::Check), &resolver)
        .unwrap_err()
        .to_string();
    assert!(err.contains("read cap"), "{err}");
}

#[test]
fn the_unknown_product_error_lists_this_repositorys_products() {
    // frob:ticket 01M9BV3411DHTHVDDC2X7M780D
    // frob:tests crates/frob-release/src/fragment.rs::split_product
    let d = tempfile::tempdir().unwrap();
    fs::write(
        d.path().join("frob.toml"),
        "[release]\nproducts = [\"alpha\", \"beta\"]\ntag = \"{product}-v{version}\"\n",
    )
    .unwrap();
    frag(d.path(), &format!("{A}.added.md"), "alpa: typo\n");
    let err = run(d.path(), &opts(Mode::Check), &resolver)
        .unwrap_err()
        .to_string();
    assert!(err.contains("did you mean `alpha:`?"), "{err}");
    assert!(err.contains("(products: alpha, beta;"), "{err}");
    assert!(!err.contains("crunk"), "{err}");
}

#[test]
fn near_miss_product_prefix_is_refused_with_a_suggestion_but_plain_words_pass() {
    // frob:tests crates/frob-release/src/fragment.rs::read_all
    let d = tempfile::tempdir().unwrap();
    fs::write(
        d.path().join("frob.toml"),
        "[release]\nproducts = [\"frob\", \"grimble\"]\ntag = \"{product}-v{version}\"\n",
    )
    .unwrap();
    frag(d.path(), &format!("{A}.added.md"), "grimbel: typo\n");
    let err = run(d.path(), &opts(Mode::Check), &resolver)
        .unwrap_err()
        .to_string();
    assert!(err.contains(&format!("changelog.d/{A}.added.md")), "{err}");
    assert!(err.contains("did you mean `grimble:`?"), "{err}");
    frag(
        d.path(),
        &format!("{A}.added.md"),
        "Note: this is plain text\n",
    );
    let out = run(d.path(), &opts(Mode::DryRun), &resolver).unwrap();
    let s = out.section.unwrap();
    assert!(
        s.contains("### frob") && s.contains("Note: this is plain text"),
        "{s}"
    );
    assert!(!s.contains("](") && !s.contains("tickets/"), "{s}");
}

#[test]
fn a_single_product_has_no_product_heading_and_no_v1_link() {
    // frob:ticket 01M413T4PVDKZ014X3WB5DF7DD
    // frob:ticket 01M9BTV974G2R96YAMKGD2M6H6
    // frob:tests crates/frob-release/src/changelog.rs::render_section
    let d = tempfile::tempdir().unwrap();
    frag(d.path(), &format!("{B}.added.md"), "frob: Added a thing.\n");
    frag(
        d.path(),
        &format!("{C}.fixed.md"),
        "gob: Fixed a gob thing.\n",
    );
    run(d.path(), &opts(Mode::Write), &resolver).unwrap();
    let text = fs::read_to_string(d.path().join("CHANGELOG.md")).unwrap();
    // No product heading (the spec's `### frob`), and the type groups sit one level under `##`,
    // not two: `##` then `####` skipped a level, which screen readers announce as a gap.
    assert!(
        !text.contains("### frob") && !text.contains("### gob"),
        "{text}"
    );
    assert!(!text.contains("####"), "{text}");
    assert!(
        text.contains("\n### Added\n") && text.contains("\n### Fixed\n"),
        "{text}"
    );
    assert!(text.contains("Added a thing.") && text.contains("Fixed a gob thing."));
    assert!(!text.contains("CHANGELOG-v1.md"), "{text}");
}

#[test]
fn a_hand_written_changelog_is_adopted_above_its_first_version_heading() {
    // frob:ticket 01M413T4PVDKZ014X3WB5DF7DD
    // frob:tests crates/frob-release/src/lib.rs::run
    // frob:tests crates/frob-release/src/changelog.rs::split_adopted
    let d = tempfile::tempdir().unwrap();
    let hand = "# Changelog\n\nAll notable changes.\n\n## [Unreleased]\n\n- something pending\n\n## [1.0.0] - 2026-01-01\n\n- first release\n";
    fs::write(d.path().join("CHANGELOG.md"), hand).unwrap();
    frag(d.path(), &format!("{B}.added.md"), "Added a thing.\n");
    run(d.path(), &opts(Mode::Write), &resolver).unwrap();
    let text = fs::read_to_string(d.path().join("CHANGELOG.md")).unwrap();
    let above = "# Changelog\n\nAll notable changes.\n\n## [Unreleased]\n\n- something pending\n\n";
    assert!(text.starts_with(above), "{text}");
    assert!(
        text.ends_with("## [1.0.0] - 2026-01-01\n\n- first release\n"),
        "{text}"
    );
    assert_eq!(text.matches("<!-- frob-section: ").count(), 1, "{text}");
    assert!(text.find("## 0.532.0").unwrap() < text.find("## [1.0.0]").unwrap());
    // A second release adopts the same way and the marked section still verifies.
    frag(d.path(), &format!("{C}.added.md"), "Added another.\n");
    let o = Options {
        version: "0.533.0".into(),
        ..opts(Mode::Write)
    };
    run(d.path(), &o, &resolver).unwrap();
    let again = fs::read_to_string(d.path().join("CHANGELOG.md")).unwrap();
    assert!(again.find("## 0.533.0").unwrap() < again.find("## 0.532.0").unwrap());
    assert!(again.contains("- first release"));
    run(d.path(), &opts(Mode::Check), &resolver).unwrap();
}

#[test]
fn an_adopted_changelog_without_version_headings_gets_the_section_appended() {
    // frob:ticket 01M413T4PVDKZ014X3WB5DF7DD
    // frob:tests crates/frob-release/src/changelog.rs::split_adopted
    let d = tempfile::tempdir().unwrap();
    fs::write(
        d.path().join("CHANGELOG.md"),
        "# Changelog\n\n## Unreleased\n\n- x\n",
    )
    .unwrap();
    frag(d.path(), &format!("{B}.added.md"), "Added a thing.\n");
    run(d.path(), &opts(Mode::Write), &resolver).unwrap();
    let text = fs::read_to_string(d.path().join("CHANGELOG.md")).unwrap();
    assert!(
        text.starts_with("# Changelog\n\n## Unreleased\n\n- x\n\n## 0.532.0"),
        "{text}"
    );
}

#[test]
fn a_notice_leads_the_section_above_the_product_and_type_groups() {
    // frob:ticket 01M41BWB5H544DN5ADDV50ZAVN
    // frob:tests crates/frob-release/src/changelog.rs::render_section
    let d = repo();
    // C's ULID sorts before A and B, yet the notice must still come first as a plain paragraph.
    frag(
        d.path(),
        &format!("{C}.notice.md"),
        "frob: Read this before upgrading.\n",
    );
    let out = run(d.path(), &opts(Mode::DryRun), &resolver).unwrap();
    let section = out.section.unwrap();
    let notice = section.find("Read this before upgrading.").unwrap();
    assert!(
        section.starts_with("## 0.532.0 - 2026-10-03\n\nRead this before upgrading. ("),
        "{section}"
    );
    assert!(notice < section.find("### frob").unwrap(), "{section}");
    assert!(!section.contains("#### Notice"), "{section}");
    assert_eq!(section.matches("Read this before upgrading.").count(), 1);
}

#[test]
fn a_second_notice_is_refused_naming_both_files() {
    // frob:ticket 01M41BWB5H544DN5ADDV50ZAVN
    // frob:tests crates/frob-release/src/fragment.rs::read_all
    let d = repo();
    frag(d.path(), &format!("{A}.notice.md"), "First.\n");
    frag(d.path(), &format!("{B}.notice.md"), "Second.\n");
    let err = run(d.path(), &opts(Mode::Check), &resolver)
        .unwrap_err()
        .to_string();
    // B sorts before A, so B keeps the lead and A is the refused second notice.
    assert!(err.contains(&format!("changelog.d/{A}.notice.md")), "{err}");
    assert!(err.contains("at most one `notice`"), "{err}");
    assert!(
        err.contains(&format!("`{B}.notice.md` is already one")),
        "{err}"
    );
}

#[test]
fn the_v2_notice_fragment_is_a_lead_notice() {
    // frob:ticket 01M41BWB5H544DN5ADDV50ZAVN
    // frob:tests crates/frob-release/src/fragment.rs::parse_name
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    let name = "01M4069YE7SYCYT7YGT2FCV344.notice.md";
    fs::write(dir.join(name), "frob: 0.532.0 is the v2 Rust rewrite.\n").unwrap();
    let (ulid, kind) = frob_release::parse_name(name).unwrap();
    assert_eq!(kind, frob_release::Kind::Notice);
    let text = fs::read_to_string(dir.join(format!("{ulid}.notice.md"))).unwrap();
    assert!(text.contains("0.532.0 is the v2 Rust rewrite"));
    assert!(!dir.join(format!("{ulid}.added.md")).exists());
}

#[test]
fn rules_first_shipped_in_a_release_are_listed_in_its_notes_only() {
    // frob:tests crates/frob-release/src/changelog.rs::newly_live
    // frob:tests crates/frob-release/src/changelog.rs::render_section
    let d = tempfile::tempdir().unwrap();
    frag(d.path(), &format!("{B}.added.md"), "x\n");
    let s = run(d.path(), &opts(Mode::DryRun), &resolver)
        .unwrap()
        .section
        .unwrap();
    assert!(s.contains("### Newly live rules"), "{s}");
    assert!(s.contains("- CFG001 "), "{s}");
    let mut later = opts(Mode::DryRun);
    later.version = "0.533.0-dev".into();
    let s = run(d.path(), &later, &resolver).unwrap().section.unwrap();
    assert!(!s.contains("Newly live rules"), "{s}");
}

#[test]
fn capability_atoms_first_shipped_in_a_release_are_listed_in_its_notes_only() {
    // frob:tests crates/frob-release/src/changelog.rs::newly_live_atoms
    // frob:tests crates/frob-release/src/changelog.rs::render_section
    let d = tempfile::tempdir().unwrap();
    frag(d.path(), &format!("{B}.added.md"), "x\n");
    let s = run(d.path(), &opts(Mode::DryRun), &resolver)
        .unwrap()
        .section
        .unwrap();
    assert!(s.contains("### Newly live capabilities"), "{s}");
    assert!(s.contains("- resolve_ref\n"), "{s}");
    let mut later = opts(Mode::DryRun);
    later.version = "0.533.0-dev".into();
    let s = run(d.path(), &later, &resolver).unwrap().section.unwrap();
    assert!(!s.contains("Newly live capabilities"), "{s}");
}

#[test]
fn an_impossible_date_or_a_zero_padded_version_is_refused() {
    // frob:tests crates/frob-release/src/error.rs::ReleaseError
    let d = repo();
    let bad_date = Options {
        date: "2026-13-45".into(),
        ..opts(Mode::Check)
    };
    assert!(matches!(
        run(d.path(), &bad_date, &resolver),
        Err(ReleaseError::InvalidDate(_))
    ));
    let padded = Options {
        version: "01.2.3".into(),
        ..opts(Mode::Check)
    };
    assert!(matches!(
        run(d.path(), &padded, &resolver),
        Err(ReleaseError::InvalidVersion(_))
    ));
}

#[test]
fn impossible_calendar_dates_are_refused_and_real_ones_pass() {
    // frob:ticket 01M9PXTJ9XBY7T2TTWWCBSHRFZ
    // frob:tests crates/frob-release/src/lib.rs::valid_date
    let d = repo();
    for bad in ["2025-02-31", "2025-04-31", "2023-02-29", "2026-13-01"] {
        let o = Options {
            date: bad.into(),
            ..opts(Mode::Check)
        };
        assert!(
            matches!(
                run(d.path(), &o, &resolver),
                Err(ReleaseError::InvalidDate(_))
            ),
            "{bad} must be refused"
        );
    }
    for good in ["2024-02-29", "2025-04-30", "2025-12-31"] {
        let o = Options {
            date: good.into(),
            ..opts(Mode::Check)
        };
        assert!(
            !matches!(
                run(d.path(), &o, &resolver),
                Err(ReleaseError::InvalidDate(_))
            ),
            "{good} must pass the date check"
        );
    }
}
