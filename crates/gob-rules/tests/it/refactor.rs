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

// frob:ticket 01MB70B006HKQDTQ9NW9RRJ8WG
// frob:tests crates/gob-rules/src/refactor.rs::RefactorHost.hand_moves
#[test]
fn the_host_hands_over_its_moves_in_order_and_an_empty_host_reports_none() {
    let host = Host(vec![
        mv("src/a.rs", "src/b.rs", true, 1),
        mv("src/old", "src/new", false, 3),
    ]);
    let dynamic: &dyn RefactorHost = &host;
    let seen: Vec<(&str, &str)> = dynamic
        .hand_moves()
        .iter()
        .map(|m| (m.from.as_str(), m.to.as_str()))
        .collect();
    assert_eq!(seen, [("src/a.rs", "src/b.rs"), ("src/old", "src/new")]);
    assert!(Host(Vec::new()).hand_moves().is_empty());
    assert!(run(Vec::new()).is_empty());
}
