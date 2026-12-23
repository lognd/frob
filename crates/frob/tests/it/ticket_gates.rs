//! `ticket new` needs criteria and a parent, and `work` needs a ready ticket, with `FROB_TICKET_GATES=off` as the escape.
// frob:ticket 01MA2P3MG9DJQ2G7W84P5191G9

use std::path::Path;
use std::process::Output;

use crate::common;

const GATES: &str = "FROB_TICKET_GATES";

fn repo() -> tempfile::TempDir {
    let dir = common::git_repo();
    common::seed_trunk(dir.path());
    let init = common::frob_command()
        .current_dir(dir.path())
        .args(["--json", "init"])
        .output()
        .expect("init");
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );
    common::commit_all(dir.path());
    dir
}

/// Run frob with the gates on (the harness turns them off by default).
fn gated(dir: &Path, args: &[&str]) -> Output {
    common::frob_command()
        .current_dir(dir)
        .env_remove(GATES)
        .args(args)
        .output()
        .expect("run frob")
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn id_of(out: &Output) -> String {
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    v["data"]["id"].as_str().expect("id").to_owned()
}

// frob:tests crates/frob/src/ticket/write.rs::New
#[test]
fn ticket_new_refuses_a_task_without_criteria_or_a_parent_and_accepts_the_escapes() {
    let dir = repo();
    let bare = gated(dir.path(), &["--json", "ticket", "new", "--title", "bare"]);
    assert!(!bare.status.success(), "{}", text(&bare));
    let t = text(&bare);
    assert!(t.contains("E-TICKET-NEW-INCOMPLETE"), "{t}");
    assert!(t.contains("--no-parent --reason"), "{t}");

    let no_reason = gated(
        dir.path(),
        &[
            "--json",
            "ticket",
            "new",
            "--title",
            "x",
            "--acceptance",
            "a",
            "--standalone",
        ],
    );
    assert!(!no_reason.status.success(), "{}", text(&no_reason));

    let standalone = gated(
        dir.path(),
        &[
            "--json",
            "ticket",
            "new",
            "--title",
            "alone",
            "--acceptance",
            "it works",
            "--no-parent",
            "--reason",
            "a one-off",
        ],
    );
    assert!(standalone.status.success(), "{}", text(&standalone));

    let epic = gated(
        dir.path(),
        &[
            "--json", "ticket", "new", "--title", "root", "--type", "epic",
        ],
    );
    assert!(epic.status.success(), "an epic is a root: {}", text(&epic));
    let child = gated(
        dir.path(),
        &[
            "--json",
            "ticket",
            "new",
            "--title",
            "kid",
            "--acceptance",
            "done well",
            "--parent",
            &id_of(&epic),
        ],
    );
    assert!(child.status.success(), "{}", text(&child));

    let off = common::frob_command()
        .current_dir(dir.path())
        .args(["--json", "ticket", "new", "--title", "legacy"])
        .output()
        .expect("run");
    assert!(off.status.success(), "the escape allows it: {}", text(&off));
}

// frob:tests crates/frob-worktree/src/ready_gate.rs::check
#[test]
fn work_refuses_a_ticket_that_is_not_ready_even_outside_a_cycle() {
    let dir = repo();
    let made = common::frob_command()
        .current_dir(dir.path())
        .args([
            "--json",
            "ticket",
            "new",
            "--title",
            "unready",
            "--label",
            "no-criteria",
        ])
        .output()
        .expect("new");
    assert!(made.status.success(), "{}", text(&made));
    let id = id_of(&made);
    let refused = gated(dir.path(), &["--json", "work", "--here", &id]);
    assert!(!refused.status.success(), "{}", text(&refused));
    let t = text(&refused);
    assert!(t.contains("E-TICKET-NOT-READY"), "{t}");
    for name in ["points", "scope", "parent"] {
        assert!(t.contains(name), "{t}");
    }
    let escaped = common::frob_command()
        .current_dir(dir.path())
        .args(["--json", "work", "--here", &id])
        .output()
        .expect("work");
    assert!(escaped.status.success(), "{}", text(&escaped));
}

// frob:ticket 01MAFYZ5XWEB8NX5R6QM80FFM1
// frob:tests crates/frob/src/ticket/doctor_cmd.rs::TicketDoctor
#[test]
fn ticket_doctor_reports_an_open_unparented_ticket_and_the_ratchet_holds_it() {
    let dir = repo();
    let made = common::frob_command()
        .current_dir(dir.path())
        .args([
            "--json",
            "ticket",
            "new",
            "--title",
            "loose",
            "--acceptance",
            "a",
        ])
        .output()
        .expect("new");
    assert!(made.status.success(), "{}", text(&made));
    let doctor = common::frob_command()
        .current_dir(dir.path())
        .args(["--json", "ticket", "doctor"])
        .output()
        .expect("doctor");
    let t = text(&doctor);
    assert!(t.contains("E-DOCTOR-UNPARENTED"), "{t}");
    let base = common::frob_command()
        .current_dir(dir.path())
        .args(["--json", "ticket", "doctor", "--update-baseline"])
        .output()
        .expect("baseline");
    assert!(base.status.success(), "{}", text(&base));
    let held = common::frob_command()
        .current_dir(dir.path())
        .args(["--json", "ticket", "doctor", "--ratchet"])
        .output()
        .expect("ratchet");
    assert!(held.status.success(), "{}", text(&held));
    let more = common::frob_command()
        .current_dir(dir.path())
        .args([
            "--json",
            "ticket",
            "new",
            "--title",
            "loose2",
            "--acceptance",
            "a",
        ])
        .output()
        .expect("new2");
    assert!(more.status.success(), "{}", text(&more));
    let grown = common::frob_command()
        .current_dir(dir.path())
        .args(["--json", "ticket", "doctor", "--ratchet"])
        .output()
        .expect("ratchet2");
    assert!(!grown.status.success(), "{}", text(&grown));
    assert!(text(&grown).contains("E-DOCTOR-UNPARENTED"));
}
