//! The runner: launch the configured argv, give it the packet, take one strict verdict, and let
//! `gob_lock::judge` say whether it approves. Nothing here writes a row.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use gob_exec::{EnvPolicy, ExecError, Limits, Outcome, Output, Program, Runner, Spec};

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

impl CommandReviewer {
    /// The spec of one launch: the argv without a shell, in the checkout, with `HOME` emptied and
    /// `FROB_REVIEW_CHECKOUT` set; a bare program name is looked up on `PATH`, anything else is a path.
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn spec(&self) -> Result<Spec, String> {
        let (program, args) = self.argv.split_first().ok_or("no runner argv")?;
        let bare = !(program.contains(['/', '\\']) || cfg!(windows) && program.contains(':'));
        let program = if bare {
            Program::Tool {
                name: program.clone(),
            }
        } else {
            Program::Pack {
                path: PathBuf::from(program),
            }
        };
        let checkout = gob_path::exact_text(&self.checkout)
            .ok_or("the exported checkout's path is not UTF-8")?
            .to_owned();
        Ok(Spec {
            program,
            args: args.to_vec(),
            cwd: Some(self.checkout.clone()),
            env: vec![
                ("HOME".to_owned(), String::new()),
                ("FROB_REVIEW_CHECKOUT".to_owned(), checkout),
            ],
            timeout: self.timeout,
            capture: true,
        })
    }
}

/// The verdict text of a finished launch, or why there is none.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn verdict_text(
    out: Result<Output, ExecError>,
    program: &str,
    cap: usize,
    timeout: Duration,
) -> Result<String, String> {
    let out = out.map_err(|e| match e {
        ExecError::OutputCap { .. } => format!("output over {cap} bytes"),
        other => format!("cannot start `{program}`: {other}"),
    })?;
    match out.status {
        Outcome::Exited(0) => {}
        Outcome::TimedOut => return Err(format!("timed out after {}s", timeout.as_secs())),
        Outcome::Exited(code) => return Err(format!("exited with exit code: {code}")),
        Outcome::Signaled => return Err("was killed by a signal".to_owned()),
    }
    if out.stdout_truncated {
        return Err("the runner's output never closed".to_owned());
    }
    if out.stdout_raw.contains('\u{fffd}') {
        return Err("output is not UTF-8".to_owned());
    }
    Ok(out.stdout_raw)
}

impl TryReviewer for CommandReviewer {
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn try_review(&self, rendered_packet: &str) -> Result<String, String> {
        let spec = self.spec()?;
        let runner = Runner::new(Limits { jobs: 1 }).output_cap(self.max_output);
        let env = EnvPolicy::Scrub {
            allow: vec!["PATH".to_owned(), "SystemRoot".to_owned()],
        };
        let out = runner.run_with_input(&spec, &env, rendered_packet.as_bytes());
        verdict_text(out, &spec.program.label(), self.max_output, self.timeout)
    }
}

/// The most a `--verdict` file is read.
const MAX_VERDICT_BYTES: u64 = 16 * 1024 * 1024;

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

/// Judge one verdict document against `packet`: the judged document with `None` when it approves,
/// or with the reason when it rejects or escalates. `read` reads the exported checkout.
///
/// # Errors
///
/// `E-REVIEW-VERDICT-VOID` (not one whole verdict, or `judge` voided it).
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
pub fn judge_verdict(
    packet: &Packet,
    document: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<(Approved, Option<String>), ReviewRefusal> {
    let document = document.trim();
    let verdict = Verdict::from_json(document).map_err(|e| {
        refusal(
            "E-REVIEW-VERDICT-VOID",
            format!("the reply is not exactly one verdict document: {e}"),
            "have the reviewer print one JSON verdict and nothing else",
        )
    })?;
    let kept = Approved {
        document: document.to_owned(),
        verdict: store::digest(document),
        reviewed: packet.subject_digest(),
    };
    match judge(packet, &verdict, read) {
        Judged::Approved => Ok((kept, None)),
        Judged::Void(v) => Err(refusal(
            "E-REVIEW-VERDICT-VOID",
            format!("the verdict counts for nothing ({v:?}); nothing was written"),
            "answer every question with a true cite and every probe",
        )),
        Judged::Rejected(why) | Judged::Escalate(why) => Ok((kept, Some(why))),
    }
}

/// The refusal of a review that did not approve.
fn rejected(why: &str) -> ReviewRefusal {
    refusal(
        "E-REVIEW-REJECTED",
        format!("the review did not approve: {why}; nothing was written"),
        "fix what the reviewer found, or take it to a human",
    )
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
    match judge_verdict(packet, document, read)? {
        (a, None) => Ok(a),
        (_, Some(why)) => Err(rejected(&why)),
    }
}

/// The verdict text `reviewer` gives for `packet`.
fn runner_text(packet: &Packet, reviewer: &dyn TryReviewer) -> Result<String, ReviewRefusal> {
    reviewer.try_review(&packet.render()).map_err(|why| {
        refusal(
            "E-REVIEW-RUNNER-FAILED",
            format!("the review runner failed: {why}; nothing was written"),
            "run the configured [review] runner by hand and fix it",
        )
    })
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
    judge_document(packet, &runner_text(packet, reviewer)?, read)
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
    /// Keep a judged rejection or escalation in [`Reviewed::rejected`] instead of refusing, so a
    /// `dual` subject can record the disagreement (a void verdict still refuses).
    pub keep_rejected: bool,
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
    /// Per packet key, with `keep_rejected`: the marks of a judged verdict that did not approve,
    /// and why (its document is in `docs` too).
    pub rejected: BTreeMap<String, ((String, String), String)>,
}

/// The one review path: authorize the reviewer, get a verdict per packet (runner or file), judge it.
///
/// # Errors
///
/// `E-REVIEW-NO-RUNNER`, the independence refusals, `E-REVIEW-RUNNER-FAILED`,
/// `E-REVIEW-VERDICT-VOID` or `E-REVIEW-REJECTED`; nothing is written by any of them.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub fn review_packets(
    req: &Request<'_>,
    packets: &BTreeMap<String, Packet>,
) -> Result<Reviewed, ReviewRefusal> {
    let cfg = req.cfg;
    require_runner(req.review, req.name.as_deref(), cfg)?;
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
        let text = verdict_file_text(file)?;
        keep(&mut out, key, judge_verdict(packet, &text, &read)?, req)?;
    } else {
        let runner = CommandReviewer {
            argv: cfg.runner.clone(),
            timeout: Duration::from_secs(cfg.timeout_secs),
            max_output: cfg.max_output_bytes,
            checkout: checkout.path(),
        };
        for (key, packet) in packets {
            let text = runner_text(packet, &runner)?;
            keep(&mut out, key, judge_verdict(packet, &text, &read)?, req)?;
        }
    }
    Ok(out)
}

// frob:ticket 01MBAGQFYMXX6WD8404GM1R757
/// `E-REVIEW-NO-RUNNER` when a runner review (`review`) has no reviewer name or no configured runner.
///
/// Callers that do costly work before [`review_packets`] (a diff of the ticket's commits) call this first so an unconfigured repository refuses at once.
///
/// # Errors
///
/// `E-REVIEW-NO-RUNNER`.
pub fn require_runner(
    review: bool,
    name: Option<&str>,
    cfg: &ReviewConfig,
) -> Result<(), ReviewRefusal> {
    if review && (name.is_none() || cfg.runner.is_empty()) {
        return Err(refusal(
            "E-REVIEW-NO-RUNNER",
            "no review runner is configured: `[review] reviewer` and `[review] runner` are read from the base ref's frob.toml (never the branch's own), so the subject stays unresolved".to_owned(),
            "set `[review] reviewer = \"NAME\"` and `runner = [\"program\", ...]` on the base branch, or pass --reviewer NAME --verdict FILE",
        ));
    }
    Ok(())
}

/// Record one judged verdict in `out`: an approval in `marks`, a rejection in `rejected` when the
/// request keeps them; otherwise a rejection refuses.
fn keep(
    out: &mut Reviewed,
    key: &str,
    judged: (Approved, Option<String>),
    req: &Request<'_>,
) -> Result<(), ReviewRefusal> {
    let (a, why) = judged;
    match why {
        None => {
            out.marks
                .insert(key.to_owned(), (a.reviewed, a.verdict.clone()));
        }
        Some(why) if req.keep_rejected => {
            out.rejected
                .insert(key.to_owned(), ((a.reviewed, a.verdict.clone()), why));
        }
        Some(why) => return Err(rejected(&why)),
    }
    out.docs.insert(a.verdict, a.document);
    Ok(())
}

/// The text of a `--verdict` file, capped.
fn verdict_file_text(file: &Path) -> Result<String, ReviewRefusal> {
    let unreadable = |why: String| {
        refusal(
            "E-REVIEW-VERDICT-VOID",
            format!(
                "cannot read the verdict file {}: {why}",
                gob_path::Shown::of(file).as_str()
            ),
            "pass the reviewer's verdict document",
        )
    };
    gob_fs::read_regular_capped(file, MAX_VERDICT_BYTES)
        .map_err(|e| unreadable(e.to_string()))?
        .ok_or_else(|| unreadable("no such file".to_owned()))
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
