//! The runner: launch the configured argv, give it the packet, take one strict verdict, and let
//! `gob_lock::judge` say whether it approves. Nothing here writes a row.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gob_lock::{Judged, Packet, ReviewCheck, ReviewRefusal, Reviewer, Verdict, judge};

use crate::{ReviewConfig, authors_of, export_head, store};

/// A reviewer that can fail to answer at all (a launched process); a plain [`Reviewer`] never does.
pub trait TryReviewer {
    /// The verdict text for the rendered packet, or why there is none.
    ///
    /// # Errors
    ///
    /// A message naming what went wrong (spawn, exit code, timeout, output cap, encoding).
    fn try_review(&self, rendered_packet: &str) -> Result<String, String>;
}

impl<T: Reviewer + ?Sized> TryReviewer for T {
    fn try_review(&self, rendered_packet: &str) -> Result<String, String> {
        Ok(self.review(rendered_packet))
    }
}

/// The configured runner: an argv launched without a shell in the exported checkout.
#[derive(Debug, Clone)]
pub struct CommandReviewer {
    /// Program then arguments.
    pub argv: Vec<String>,
    /// Wall-clock limit.
    pub timeout: Duration,
    /// Output cap in bytes.
    pub max_output: usize,
    /// The exported checkout (`FROB_REVIEW_CHECKOUT`, and the working directory).
    pub checkout: std::path::PathBuf,
}

fn kill_tree(child: &mut Child) {
    #[cfg(windows)]
    let _ = Command::new("taskkill")
        .args(["/T", "/F", "/PID", &child.id().to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
}

impl TryReviewer for CommandReviewer {
    fn try_review(&self, rendered_packet: &str) -> Result<String, String> {
        let (program, args) = self.argv.split_first().ok_or("no runner argv")?;
        let mut cmd = Command::new(program);
        cmd.args(args)
            .env_clear()
            .env("HOME", "")
            .env("FROB_REVIEW_CHECKOUT", &self.checkout)
            .current_dir(&self.checkout)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for key in ["PATH", "SystemRoot"] {
            if let Some(v) = std::env::var_os(key) {
                cmd.env(key, v);
            }
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("cannot start `{program}`: {e}"))?;
        let mut stdin = child.stdin.take().ok_or("no stdin")?;
        let packet = rendered_packet.to_owned();
        std::thread::spawn(move || {
            let _ = stdin.write_all(packet.as_bytes());
        });
        let mut stdout = child.stdout.take().ok_or("no stdout")?;
        let (cap, over) = (self.max_output, Arc::new(AtomicBool::new(false)));
        let flag = Arc::clone(&over);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut buf, mut chunk) = (Vec::new(), [0_u8; 8192]);
            while let Ok(n) = stdout.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > cap {
                    flag.store(true, Ordering::SeqCst);
                    break;
                }
            }
            let _ = tx.send(buf);
        });
        let deadline = Instant::now() + self.timeout;
        let status = loop {
            if over.load(Ordering::SeqCst) {
                kill_tree(&mut child);
                return Err(format!("output over {cap} bytes"));
            }
            match child.try_wait() {
                Ok(Some(st)) => break st,
                Ok(None) if Instant::now() >= deadline => {
                    kill_tree(&mut child);
                    return Err(format!("timed out after {}s", self.timeout.as_secs()));
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Err(e) => return Err(format!("cannot wait for the runner: {e}")),
            }
        };
        let bytes = rx
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| "the runner's output never closed")?;
        if !status.success() {
            return Err(format!("exited with {status}"));
        }
        if bytes.len() > cap {
            return Err(format!("output over {cap} bytes"));
        }
        String::from_utf8(bytes).map_err(|_| "output is not UTF-8".to_owned())
    }
}

/// A packet approved by a verdict that passed `judge`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approved {
    /// The stored verdict document (exactly the bytes whose digest is `verdict`).
    pub document: String,
    /// Its digest: the row's `verdict`.
    pub verdict: String,
    /// The packet's subject digest: the row's `reviewed`.
    pub reviewed: String,
}

fn refusal(code: &'static str, message: String, remedy: &str) -> ReviewRefusal {
    ReviewRefusal::new(code, message, remedy)
}

/// Judge one verdict document against `packet`; `read` reads the exported checkout.
///
/// # Errors
///
/// `E-REVIEW-VERDICT-VOID` (not one whole verdict, or `judge` voided it) or `E-REVIEW-REJECTED`.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
pub fn judge_document(
    packet: &Packet,
    document: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<Approved, ReviewRefusal> {
    let document = document.trim();
    let verdict = Verdict::from_json(document).map_err(|e| {
        refusal(
            "E-REVIEW-VERDICT-VOID",
            format!("the reply is not exactly one verdict document: {e}"),
            "have the reviewer print one JSON verdict and nothing else",
        )
    })?;
    match judge(packet, &verdict, read) {
        Judged::Approved => Ok(Approved {
            document: document.to_owned(),
            verdict: store::digest(document),
            reviewed: packet.subject_digest(),
        }),
        Judged::Void(v) => Err(refusal(
            "E-REVIEW-VERDICT-VOID",
            format!("the verdict counts for nothing ({v:?}); nothing was written"),
            "answer every question with a true cite and every probe",
        )),
        Judged::Rejected(why) | Judged::Escalate(why) => Err(refusal(
            "E-REVIEW-REJECTED",
            format!("the review did not approve: {why}; nothing was written"),
            "fix what the reviewer found, or take it to a human",
        )),
    }
}

/// Show `packet` to `reviewer` and judge the one verdict it returns.
///
/// # Errors
///
/// `E-REVIEW-RUNNER-FAILED` when there is no verdict text, else as [`judge_document`].
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
pub fn run_review(
    packet: &Packet,
    reviewer: &dyn TryReviewer,
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<Approved, ReviewRefusal> {
    let text = reviewer.try_review(&packet.render()).map_err(|why| {
        refusal(
            "E-REVIEW-RUNNER-FAILED",
            format!("the review runner failed: {why}; nothing was written"),
            "run the configured [review] runner by hand and fix it",
        )
    })?;
    judge_document(packet, &text, read)
}

/// Who asks for which packets to be reviewed, and by whom.
#[derive(Debug)]
pub struct Request<'a> {
    /// The repository root.
    pub root: &'a Path,
    /// `[review]` of the base ref.
    pub cfg: &'a ReviewConfig,
    /// The reviewer named (`--reviewer`, else `[review] reviewer`).
    pub name: Option<String>,
    /// The reviewer list of the base ref.
    pub listed: &'a [String],
    /// The ref the list and config were read from.
    pub base_ref: Option<&'a str>,
    /// `--review`: launch the configured runner.
    pub review: bool,
    /// `--verdict`: a verdict document instead of a runner.
    pub verdict_file: Option<&'a Path>,
    /// The ack reason.
    pub reason: Option<&'a str>,
    /// The files under review (their authors may not review).
    pub files: &'a BTreeSet<String>,
    /// Words that carry no review in this product, besides the stock ones.
    pub extra_stock: &'a [&'a str],
}

/// What an approving review leaves for the rows and the commit.
#[derive(Debug, Clone, Default)]
pub struct Reviewed {
    /// The principal (`agent:NAME`) to record.
    pub principal: String,
    /// Per packet key: the subject digest (`reviewed`) and the stored verdict's digest (`verdict`).
    pub marks: BTreeMap<String, (String, String)>,
    /// The verdict documents to store, by digest.
    pub docs: BTreeMap<String, String>,
}

/// The one review path: authorize the reviewer, get a verdict per packet (runner or file), judge it.
///
/// # Errors
///
/// `E-REVIEW-NO-RUNNER`, the independence refusals, `E-REVIEW-RUNNER-FAILED`,
/// `E-REVIEW-VERDICT-VOID` or `E-REVIEW-REJECTED`; nothing is written by any of them.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
pub fn review_packets(
    req: &Request<'_>,
    packets: &BTreeMap<String, Packet>,
) -> Result<Reviewed, ReviewRefusal> {
    let cfg = req.cfg;
    if req.review && (req.name.is_none() || cfg.runner.is_empty()) {
        return Err(refusal(
            "E-REVIEW-NO-RUNNER",
            "no review runner is configured: `[review] reviewer` and `[review] runner` are read from the base ref's frob.toml (never the branch's own), so the subject stays unresolved".to_owned(),
            "set `[review] reviewer = \"NAME\"` and `runner = [\"program\", ...]` on the base branch, or pass --reviewer NAME --verdict FILE",
        ));
    }
    let name = req.name.as_deref().ok_or_else(|| {
        refusal(
            "E-REVIEW-NOT-LISTED",
            "--verdict needs --reviewer NAME".to_owned(),
            "name the listed reviewer the verdict is from",
        )
    })?;
    let check = ReviewCheck {
        name,
        reason: req.reason,
        listed: req.listed,
        base_ref: req.base_ref,
        quoted: Some("-"),
        expected: "-",
        noun: "review packet",
        extra_stock: req.extra_stock,
    };
    let principal = gob_lock::authorize(&check, || authors_of(req.root, req.files))?;
    let checkout = export_head(req.root).map_err(|why| {
        refusal(
            "E-REVIEW-RUNNER-FAILED",
            why,
            "check the repository and rerun",
        )
    })?;
    let read = |f: &str| checkout.read(f);
    let mut out = Reviewed {
        principal,
        ..Reviewed::default()
    };
    let mut approve = |key: &str, a: Approved| {
        out.marks
            .insert(key.to_owned(), (a.reviewed, a.verdict.clone()));
        out.docs.insert(a.verdict, a.document);
    };
    if let Some(file) = req.verdict_file {
        let [(key, packet)] = packets.iter().collect::<Vec<_>>()[..] else {
            return Err(refusal(
                "E-REVIEW-DIGEST",
                format!(
                    "one verdict covers one packet, and {} need review",
                    packets.len()
                ),
                "ack one subject at a time with --verdict, or use --review",
            ));
        };
        let text = std::fs::read_to_string(file).map_err(|e| {
            refusal(
                "E-REVIEW-VERDICT-VOID",
                format!(
                    "cannot read the verdict file {}: {e}",
                    gob_path::Shown::of(file).as_str()
                ),
                "pass the reviewer's verdict document",
            )
        })?;
        approve(key, judge_document(packet, &text, &read)?);
    } else {
        let runner = CommandReviewer {
            argv: cfg.runner.clone(),
            timeout: Duration::from_secs(cfg.timeout_secs),
            max_output: cfg.max_output_bytes,
            checkout: checkout.path(),
        };
        for (key, packet) in packets {
            approve(key, run_review(packet, &runner, &read)?);
        }
    }
    Ok(out)
}

/// `E-REVIEW-STALE` unless every packet's subject digest still equals `now` (recomputed after the verdict).
///
/// # Errors
///
/// The refusal naming the subject that moved.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
pub fn recheck(
    packets: &BTreeMap<String, Packet>,
    now: &BTreeMap<String, String>,
) -> Result<(), ReviewRefusal> {
    for (key, packet) in packets {
        if now.get(key) != Some(&packet.subject_digest()) {
            return Err(refusal(
                "E-REVIEW-STALE",
                format!("`{key}` changed while it was under review; nothing was written"),
                "rerun the ack",
            ));
        }
    }
    Ok(())
}
