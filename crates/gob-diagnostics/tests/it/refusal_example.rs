//! `Refusal::with_example`: a usage error's example is its text and, unless a closer command is
//! already named, its next command (docs/design/shared/cli-contract.md section 1.2).
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9

use gob_diagnostics::{Refusal, RefusalClass, RemedyCommand};

fn usage() -> Refusal {
    Refusal::new("E-USAGE", RefusalClass::UsageError, "missing <id>")
}

// frob:tests crates/gob-diagnostics/src/refusal.rs::Refusal.with_example
#[test]
fn an_example_is_the_text_and_the_next_command() {
    let r = usage().with_example(
        "p show <id>".to_owned(),
        Some(RemedyCommand::new("p", "show").arg("<id>")),
    );
    assert_eq!(r.example.as_deref(), Some("p show <id>"));
    assert_eq!(
        r.next_command.map(|c| c.render()).as_deref(),
        Some("p show <id>")
    );
}

// frob:tests crates/gob-diagnostics/src/refusal.rs::Refusal.with_example
#[test]
fn a_named_command_outranks_the_example() {
    let r = usage()
        .with_command(RemedyCommand::new("p", "export"))
        .with_example(
            "p show <id>".to_owned(),
            Some(RemedyCommand::new("p", "show")),
        );
    assert_eq!(
        r.next_command.map(|c| c.render()).as_deref(),
        Some("p export")
    );
}
