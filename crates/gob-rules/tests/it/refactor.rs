//! REFAC001 reads the host's hand-made moves and names the exact command (ticket 01MADZ3SHRASDMFHKCJHR1CP8Y).

// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y

use gob_rules::rules::refac001::Refac001;
use gob_rules::{HandMove, RefactorHost, run_repo};

struct Host(Vec<HandMove>);

impl RefactorHost for Host {
    fn hand_moves(&self) -> &[HandMove] {
        &self.0
    }
}

fn mv(from: &str, to: &str, pure: bool, files: usize) -> HandMove {
    HandMove {
        from: from.into(),
        to: to.into(),
        pure,
        pins: 2,
        files,
    }
}

fn run(moves: Vec<HandMove>) -> Vec<gob_rules::Emitted> {
    run_repo(&Refac001, &Host(moves))
}

#[test]
fn a_pure_file_move_names_the_exact_command() {
    // frob:tests crates/gob-rules/src/rules/refac001.rs::Refac001
    let found = run(vec![mv("src/a.rs", "src/b.rs", true, 1)]);
    assert_eq!(found.len(), 1);
    assert!(
        found[0]
            .message
            .contains("`frob refactor move src/a.rs src/b.rs`")
    );
    assert!(found[0].message.contains("2 pin"));
}

#[test]
fn a_directory_move_says_so() {
    // frob:tests crates/gob-rules/src/rules/refac001.rs::Refac001
    let found = run(vec![mv("src/old", "src/new", true, 3)]);
    assert!(found[0].message.contains("3 files"));
    assert!(
        found[0]
            .message
            .contains("`frob refactor move src/old src/new`")
    );
}

#[test]
fn an_edited_move_is_not_offered_as_a_pure_carry() {
    // frob:tests crates/gob-rules/src/rules/refac001.rs::Refac001
    let found = run(vec![mv("src/a.rs", "src/b.rs", false, 1)]);
    assert!(found[0].message.contains("content changed"));
}

#[test]
fn no_moves_means_no_findings() {
    // frob:tests crates/gob-rules/src/rules/refac001.rs::Refac001
    assert!(run(Vec::new()).is_empty());
}
