//! `grimble approve flows` (language-v2 L9): a flow added on a branch is judged as absent until a
//! listed reviewer's verdict approves it through the one review path; the row lands in
//! `grimble.lock` and the flow counts again.

// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B

use std::path::Path;
use std::process::Command;

use gob_cli::Presence;
use grimble::ack::Judged;
use grimble::approve_flows::approve_flows;

const BASE: &str = "grimble = \"2\";\nmodule m;\nnode web : authenticated { kind component; owns \"web/**\"; }\nnode api : authenticated { kind component; owns \"api/**\"; }\nnode d : trusted { owns \"design/**\"; }\n";
const FLOW: &str =
    "flow f : web calls api { only \"api/routes.py::*\"; sends Public; returns Public; }\n";
const REASON: &str =
    "web calls api.routes through its route function, which the new flow names alone";

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(dir: &Path, args: &[&str]) {
    let st = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(st.success(), "git {args:?}");
}

/// `main` holds the nodes; branch `feat` adds the flow, authored by `builder`.
fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q", "-b", "main"]);
    git(d, &["config", "user.email", "session@example.com"]);
    git(d, &["config", "user.name", "Session"]);
    write(
        d,
        "frob.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n[evidence]\nreviewer_agents = [\"rev-a\"]\n",
    );
    write(d, "design/m.grmb", BASE);
    write(d, "api/__init__.py", "");
    write(d, "api/routes.py", "def route():\n    return 1\n");
    write(d, "web/__init__.py", "");
    write(
        d,
        "web/run.py",
        "from api.routes import route\n\n\ndef run():\n    return route()\n",
    );
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "base"]);
    git(d, &["switch", "-q", "-c", "feat"]);
    write(d, "design/m.grmb", &format!("{BASE}{FLOW}"));
    git(
        d,
        &[
            "-c",
            "user.name=Builder",
            "-c",
            "user.email=builder@example.com",
            "commit",
            "-q",
            "-am",
            "add the flow",
        ],
    );
    dir
}

fn pending(d: &Path) -> usize {
    grimble_check::bind_repo(d).unwrap().flows.len()
}

/// An approving verdict for `packet`, every flow question answered with a cite into the model.
fn verdict(d: &Path, packet: &str) -> std::path::PathBuf {
    let answers = [
        ("q1_addressed", "no"),
        ("q2_cheaper_fix", "no"),
        ("flow.dependency_intended", "yes"),
        ("flow.narrowest_seam", "yes"),
    ]
    .map(|(q, a)| {
        format!(
            r#"{{"question":"{q}","reply":"{a}","cite":{{"file":"design/m.grmb","line":1,"text":"grimble"}}}}"#
        )
    })
    .join(",");
    let f = d.join("verdict.json");
    std::fs::write(
        &f,
        format!(
            r#"{{"packet":"{packet}","restated":"web may call api.routes","decision":"approved","answers":[{answers}],"probes":{{}},"reasons":"read it"}}"#
        ),
    )
    .unwrap();
    f
}

// frob:tests crates/grimble/src/approve_flows.rs::approve_flows
#[test]
fn a_reviewer_verdict_approves_a_new_flow_and_the_row_lands_in_the_lock() {
    let dir = repo();
    let d = dir.path();
    assert_eq!(pending(d), 1, "the new flow is pending");
    let nobody = Presence::from_parts(false, false, |_| None);
    let dry = approve_flows(d, &nobody, None, REASON, "t", true).unwrap();
    let packet = dry
        .review_packet
        .expect("a packet")
        .lines()
        .find_map(|l| l.strip_prefix("digest: ").map(str::to_owned))
        .expect("digest");
    let j = Judged {
        review: false,
        reviewer: Some("rev-a".to_owned()),
        verdict_file: Some(verdict(d, &packet)),
    };
    let data = approve_flows(d, &nobody, Some(&j), REASON, "2026-12-18T00:00:00Z", false).unwrap();
    assert_eq!(data.reviewer_agent.as_deref(), Some("rev-a"));
    assert!(data.commit.is_some());
    let lock = std::fs::read_to_string(d.join("grimble.lock")).unwrap();
    assert!(lock.contains("class = \"flow\""), "{lock}");
    assert!(lock.contains("flow:web:calls:api"), "{lock}");
    assert_eq!(pending(d), 0, "the approval is live");
}

// frob:tests crates/grimble/src/approve_flows.rs::approve_flows
#[test]
fn an_agent_without_a_verdict_is_refused_as_not_human() {
    let dir = repo();
    let nobody = Presence::from_parts(false, false, |_| None);
    let e = approve_flows(dir.path(), &nobody, None, REASON, "t", false).unwrap_err();
    assert!(e.to_string().contains("E-ATTEST-NOT-HUMAN"), "{e}");
    assert_eq!(pending(dir.path()), 1);
}
