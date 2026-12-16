//! Happy path and fail-closed input for `workflow_uses_sites`, `read_tailwind_v3` and
//! `shell_script`: an unparseable (here: over the size limit) input is an explicit error or a note,
//! never a silently empty-but-ok result.

// frob:ticket 01M9YK619THMZSDVHRR5ZYEHAN

use std::collections::BTreeMap;

use gob_symbols::{read_tailwind_v3, shell_script, workflow_uses_sites};

/// Larger than the parser's default 2 MiB input cap.
fn oversized() -> String {
    "a".repeat(3 * 1024 * 1024)
}

// frob:ticket 01M9YK619THMZSDVHRR5ZYEHAN
#[test]
fn workflow_uses_sites_reads_steps_and_fails_closed() {
    let text = "jobs:\n  b:\n    steps:\n      - uses: actions/checkout@v4 # pin\n";
    let sites = workflow_uses_sites(text).expect("parses");
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].value, "actions/checkout@v4");
    assert_eq!(sites[0].comment.as_deref(), Some("pin"));
    assert!(workflow_uses_sites(&oversized()).is_err());
}

// frob:ticket 01M9YK619THMZSDVHRR5ZYEHAN
#[test]
fn read_tailwind_v3_reads_theme_and_notes_unparseable() {
    let src = "export default { theme: { extend: { colors: { brand: '#fff' } } } };";
    let read = read_tailwind_v3(src, None, &|_| None);
    assert_eq!(read.theme().get("brand").map(String::as_str), Some("#fff"));
    assert!(read.note.is_none());
    let bad = read_tailwind_v3(&oversized(), None, &|_| None);
    assert!(bad.entries.is_empty());
    assert!(bad.note.is_some(), "an unreadable config must say why");
}

// frob:ticket 01M9YK619THMZSDVHRR5ZYEHAN
#[test]
fn shell_script_reads_commands_and_fails_closed() {
    let script = shell_script("echo hi | cat", &BTreeMap::default()).expect("parses");
    assert!(
        script
            .commands
            .contains(&vec!["echo".to_owned(), "hi".to_owned()])
    );
    assert!(shell_script(&oversized(), &BTreeMap::default()).is_err());
}
