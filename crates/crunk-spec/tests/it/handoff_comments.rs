//! `load_comments` reads every review file under `design/review`.

// frob:ticket 01M7TCKMBT95HKXRACWVH5VVDY

use crunk_spec::handoff::load_comments;

// frob:tests crates/crunk-spec/src/handoff.rs::load_comments
#[test]
fn comments_load_sorted_by_file_and_a_missing_directory_yields_none() {
    let dir = tempfile::tempdir().expect("tempdir");
    assert!(
        load_comments(dir.path()).0.is_empty(),
        "no review directory"
    );
    let review = dir.path().join("design/review");
    std::fs::create_dir_all(&review).expect("mkdir");
    std::fs::write(
        review.join("b.toml"),
        "[[comment]]\nid = \"c2\"\nscreen = \"home\"\n",
    )
    .expect("write");
    std::fs::write(
        review.join("a.toml"),
        "[[comment]]\nid = \"c1\"\nscreen = \"home\"\nblocking = true\n",
    )
    .expect("write");
    std::fs::write(review.join("bad.toml"), "not = [valid").expect("write");
    std::fs::write(review.join("note.txt"), "ignored").expect("write");
    let (comments, problems) = load_comments(dir.path());
    let ids: Vec<String> = comments.into_iter().map(|c| c.id).collect();
    assert_eq!(
        problems.len(),
        1,
        "the invalid file is reported: {problems:?}"
    );
    assert_eq!(ids, ["c1", "c2"], "sorted by path; non-toml skipped");
}

// frob:tests crates/crunk-spec/src/handoff.rs::load_comments
#[test]
fn a_malformed_review_file_and_a_repeated_id_are_reported_not_dropped() {
    let dir = tempfile::tempdir().expect("tempdir");
    let review = dir.path().join("design/review");
    std::fs::create_dir_all(&review).expect("mkdir");
    std::fs::write(
        review.join("typo.toml"),
        "[[comment]]\nid = \"c1\"\nscreen = \"home\"\nblocking = true\nstatus = \"closed\"\n",
    )
    .expect("write");
    std::fs::write(review.join("bin.toml"), [0xff_u8, 0xfe]).expect("write");
    std::fs::write(
        review.join("x.toml"),
        "[[comment]]\nid = \"d\"\nscreen = \"home\"\n[[comment]]\nid = \"d\"\nscreen = \"home\"\n",
    )
    .expect("write");
    let (_, problems) = load_comments(dir.path());
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(problems.iter().any(|p| p.contains("typo.toml")));
    assert!(problems.iter().any(|p| p.contains("duplicate comment id")));
}

// frob:tests crates/crunk-spec/src/handoff.rs::load_comments
#[test]
fn a_directory_past_the_file_cap_reads_the_first_files_and_reports_the_rest() {
    let dir = tempfile::tempdir().expect("tempdir");
    let review = dir.path().join("design/review");
    std::fs::create_dir_all(&review).expect("mkdir");
    for i in 0..1_003 {
        std::fs::write(
            review.join(format!("f{i:05}.toml")),
            format!("[[comment]]\nid = \"c{i}\"\nscreen = \"home\"\n"),
        )
        .expect("write");
    }
    let (comments, problems) = load_comments(dir.path());
    assert_eq!(comments.len(), 1_000);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("3 more file(s)"), "{problems:?}");
}
