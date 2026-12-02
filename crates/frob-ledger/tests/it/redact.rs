//! The redaction engine: local rules parse, match, replace and report without ever echoing a term.
// frob:ticket 01M42EZ8J63P84XFKTR2GXRW72

use frob_ledger::redact::{RuleSet, tick005};

const TERM: &str = "zorblax-7";

fn rules(extra: &str) -> RuleSet {
    RuleSet::from_toml(
        &format!("[[rule]]\npattern = \"{TERM}\"\nreplace = \"<private-host>\"\n{extra}"),
        "test",
    )
    .expect("rules")
}

/// A literal rule matches exactly, replaces with its label, and reports label and hash only.
// frob:tests crates/frob-ledger/src/redact.rs::RuleSet.first_private_hit
// frob:tests crates/frob-ledger/src/redact.rs::RuleSet.apply_private
#[test]
fn literal_rule_matches_and_replaces() {
    let r = rules("");
    let hit = r
        .first_private_hit(&format!("ran on {TERM} today"))
        .expect("hit");
    assert_eq!(hit.label, "<private-host>");
    assert_eq!(hit.hash.len(), 12);
    assert!(!hit.to_string().contains(TERM));
    assert!(r.first_private_hit("ran on ZORBLAX-7").is_none());
    assert_eq!(
        r.apply_private(&format!("a {TERM} b {TERM}")),
        "a <private-host> b <private-host>"
    );
}

/// Case-insensitive and regex rules work, and a literal's regex metacharacters are escaped.
// frob:tests crates/frob-ledger/src/redact.rs::RuleSet.from_toml
#[test]
fn flags_and_regex() {
    let ci = rules("case_sensitive = false\n");
    assert!(ci.first_private_hit("ZORBLAX-7").is_some());
    let re = RuleSet::from_toml(
        "[[rule]]\npattern = 'node-[0-9]+'\nreplace = \"<node>\"\nregex = true\n",
        "t",
    )
    .expect("re");
    assert_eq!(
        re.apply_private("on node-42 and node-7"),
        "on <node> and <node>"
    );
    let lit =
        RuleSet::from_toml("[[rule]]\npattern = \"a.c\"\nreplace = \"<x>\"\n", "t").expect("lit");
    assert!(lit.first_private_hit("abc").is_none());
}

/// Bad files fail without quoting any pattern, and a label that matches its own pattern is refused.
// frob:tests crates/frob-ledger/src/redact.rs::RuleSet.from_toml
#[test]
fn errors_never_echo_the_pattern() {
    let bad_regex = RuleSet::from_toml(
        "[[rule]]\npattern = 'zorblax-(7'\nreplace = \"<x>\"\nregex = true\n",
        "t",
    )
    .expect_err("regex");
    let bad_toml =
        RuleSet::from_toml("[[rule]]\npattern = \"zorblax-7\nreplace", "t").expect_err("toml");
    let selfy = RuleSet::from_toml(
        "[[rule]]\npattern = \"zorblax\"\nreplace = \"zorblax-x\"\n",
        "t",
    )
    .expect_err("self");
    let empty =
        RuleSet::from_toml("[[rule]]\npattern = \"\"\nreplace = \"x\"\n", "t").expect_err("empty");
    for e in [bad_regex, bad_toml, selfy, empty] {
        assert!(!e.to_string().contains("zorblax"), "{e}");
    }
}

/// Debug output of a rule set carries labels and hashes, never a term.
// frob:tests crates/frob-ledger/src/redact.rs::Rule
#[test]
fn debug_hides_terms() {
    let r = rules("");
    assert!(!format!("{r:?}").contains(TERM));
}

/// The built-in home-path rule shares detection with private rules and does not count as private.
// frob:tests crates/frob-ledger/src/redact.rs::RuleSet.with_home_path
#[test]
fn home_path_is_a_built_in_rule() {
    let r = RuleSet::empty().with_home_path();
    assert!(r.no_private());
    let hits = r.hits(b"in /home/ann/x");
    assert_eq!(hits.len(), 1);
    assert!(hits[0].builtin);
    assert!(r.first_private_hit("in /home/ann/x").is_none());
    assert_eq!(r.fingerprint(), "");
}

/// `TICK005` names the label and hash, never the term; no private rules means no finding.
// frob:tests crates/frob-ledger/src/redact.rs::tick005
#[test]
fn tick005_reports_label_not_term() {
    let r = rules("");
    let f = tick005("tickets/X/ticket.md", format!("x {TERM}").as_bytes(), &r);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule.as_str(), "TICK005");
    assert!(!format!("{:?}", f[0]).contains(TERM));
    assert!(tick005("p", TERM.as_bytes(), &RuleSet::empty().with_home_path()).is_empty());
}

/// Local rule files merge from the git common dir; the fingerprint changes with the rules.
// frob:tests crates/frob-ledger/src/redact.rs::RuleSet.load_local
#[test]
fn load_local_reads_the_common_dir_file() {
    let dir = tempfile::tempdir().expect("tmp");
    assert!(
        RuleSet::load_local(dir.path()).expect("none").no_private()
            || std::env::var_os("HOME").is_some()
    );
    std::fs::create_dir_all(dir.path().join("frob")).expect("mkdir");
    std::fs::write(
        dir.path().join("frob").join("privacy.toml"),
        format!("[[rule]]\npattern = \"{TERM}\"\nreplace = \"<h>\"\n"),
    )
    .expect("write");
    let r = RuleSet::load_local(dir.path()).expect("load");
    assert!(r.first_private_hit(TERM).is_some());
    assert!(!r.fingerprint().is_empty());
}

/// Fragment files below a directory are scanned for private terms; a clean set or no rules finds nothing.
// frob:tests crates/frob-ledger/src/redact.rs::fragment_findings
#[test]
fn fragment_findings_flags_private_terms_in_fragment_files() {
    use frob_ledger::redact::fragment_findings;
    let dir = tempfile::tempdir().expect("tempdir");
    let frag = dir.path().join("changes");
    std::fs::create_dir_all(&frag).expect("mkdir");
    std::fs::write(frag.join("a.md"), format!("saw {TERM} here\n")).expect("write");
    std::fs::write(frag.join("b.md"), "all clear\n").expect("write");
    let found = fragment_findings(dir.path(), "changes", &rules(""));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        fragment_findings(dir.path(), "changes", &RuleSet::empty()).is_empty(),
        "no rules, no findings"
    );
    assert!(fragment_findings(dir.path(), "absent", &rules("")).is_empty());
}

/// Logging the local rule files needs only the common dir and never fails.
// frob:tests crates/frob-ledger/src/redact.rs::RuleSet.mention_local_files
#[test]
fn mention_local_files_tolerates_absent_files() {
    let dir = tempfile::tempdir().expect("tempdir");
    RuleSet::mention_local_files(dir.path());
    assert_eq!(std::fs::read_dir(dir.path()).expect("read").count(), 0);
}

/// A fragment past the scan cap is a finding, not a whole-file read.
// frob:tests crates/frob-ledger/src/redact.rs::fragment_findings
#[test]
fn an_oversized_fragment_is_a_finding_not_a_read() {
    use frob_ledger::redact::fragment_findings;
    let dir = tempfile::tempdir().expect("tempdir");
    let frag = dir.path().join("changes");
    std::fs::create_dir_all(&frag).expect("mkdir");
    let big = std::fs::File::create(frag.join("big.md")).expect("create");
    big.set_len(5 * 1024 * 1024).expect("sparse");
    let found = fragment_findings(dir.path(), "changes", &rules(""));
    assert_eq!(found.len(), 1, "{found:?}");
}

/// A private-term rule file past the cap fails closed instead of being read whole.
// frob:tests crates/frob-ledger/src/redact.rs::RuleSet.load_local
#[test]
fn an_oversized_rule_file_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = RuleSet::local_paths(dir.path())
        .into_iter()
        .next_back()
        .expect("a path");
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::File::create(&path)
        .expect("create")
        .set_len(2 * 1024 * 1024)
        .expect("sparse");
    assert!(RuleSet::load_local(dir.path()).is_err());
}
