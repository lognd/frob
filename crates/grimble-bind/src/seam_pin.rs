//! FLOW021 `flow-seam-drift` (language-v2.md slice L20, flows-v2.md 5.5).
//!
//! `grimble ack flow/NAME` pins the signature digest of every unit the flow's crossing calls
//! (`[[seam_pin]]` in `grimble.lock`). FLOW021 compares the live seam with the pin: a unit whose
//! parameter or return types changed, a unit the flow now crosses into that the pin lacks, and a
//! pinned unit the flow no longer crosses into are each a seam change the owner of the calling end
//! must re-ack. A unit whose signature names a type that cannot be read, or that is in a language
//! the signature reader does not cover, is a required Unresolved, never clean. A flow with no pin is
//! not examined: the pin is the opt-in.

// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6

use std::collections::{BTreeMap, BTreeSet};

use gob_lock::{LockFile, SeamPin, SeamUnit};
use gob_rules::Severity;
use gob_symbols::{FileSignatures, FnSignature, SigLang, SigType, file_signatures};
use grimble_model::ast::EntityKind;

use crate::eval::{Cx, Output};
use crate::model::{Entity, Model};
use crate::types::Reason;

/// The live seam of one flow.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeamNow {
    /// Digest per crossing unit (its symref), for the units whose signature was read.
    pub units: BTreeMap<String, String>,
    /// Units among `units` whose signature names a type that cannot be read.
    pub opaque: BTreeSet<String>,
    /// Crossing units whose signature cannot be read at all (an unsupported language, no such fn).
    pub unreadable: BTreeSet<String>,
}

impl SeamNow {
    /// The pin this seam would be recorded as.
    // frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
    #[must_use]
    pub fn pin(&self, flow: &str) -> SeamPin {
        SeamPin {
            flow: flow.to_owned(),
            unit: self
                .units
                .iter()
                .map(|(u, d)| SeamUnit {
                    unit: u.clone(),
                    digest: d.clone(),
                })
                .collect(),
        }
    }
}

/// The flows that have two distinct ends.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
fn seam_flows(model: &Model) -> impl Iterator<Item = &Entity> {
    model.entities.values().filter(|f| {
        f.kind == EntityKind::Flow && matches!(&f.ends, Some((Some(a), Some(b))) if a != b)
    })
}

/// Why FLOW021 has no subject, or `None` when a flow has two distinct ends.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
// frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
pub fn flow021_inapplicable(model: &Model, lock: Option<&LockFile>) -> Option<&'static str> {
    (seam_flows(model).next().is_none() && lock.is_none_or(|l| l.seam_pins.is_empty()))
        .then_some("no flow has two distinct ends and no seam pin is recorded")
}

/// The canonical text of a signature (parameter types, return type, return shape and whether the
/// unit is `async`) and whether it names a type that cannot be read.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
fn canonical(f: &FnSignature) -> (String, bool) {
    let mut opaque = false;
    let mut part = |l: &[SigType]| -> String {
        l.iter()
            .map(|t| match t {
                SigType::Named(n) => n.clone(),
                SigType::Opaque(why) => {
                    opaque = true;
                    format!("?{why}")
                }
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let params = part(&f.params);
    let ret = part(&f.ret);
    // A sync unit keeps its old text, so existing pins stay valid; an async one is a new text.
    let suffix = if f.is_async { " async" } else { "" };
    (
        format!("({params})->({ret}) {:?}{suffix}", f.ret_shape),
        opaque,
    )
}

/// The live seam of every flow with two distinct ends, by flow anchor.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
// frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
pub(crate) fn now(cx: &Cx<'_>) -> BTreeMap<String, SeamNow> {
    let flows: Vec<&Entity> = seam_flows(cx.model).collect();
    if flows.is_empty() {
        return BTreeMap::new();
    }
    let table = cx.crossing_table();
    let mut files: BTreeMap<String, Option<FileSignatures>> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for f in flows {
        let mut seam = SeamNow::default();
        for to in crate::flow_double::flow_callees(table, f) {
            let key = to.to_string();
            let sigs = files.entry(to.path().to_owned()).or_insert_with(|| {
                let lang = SigLang::of_path(to.path())?;
                let src = cx
                    .code
                    .file(to.path())
                    .and_then(crate::code::CodeFile::source)?;
                file_signatures(lang, &src)
            });
            let Some(sig) = sigs
                .as_ref()
                .and_then(|s| s.fns.iter().find(|g| g.qual == to.segments()))
            else {
                seam.unreadable.insert(key);
                continue;
            };
            let (text, opaque) = canonical(sig);
            if opaque {
                seam.opaque.insert(key.clone());
            }
            seam.units.insert(key, SeamUnit::digest_of(&text));
        }
        out.insert(f.anchor.clone(), seam);
    }
    out
}

/// Evaluate FLOW021 over every flow that has a pin; `lock` is the loaded `grimble.lock`.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
// frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
pub(crate) fn evaluate(
    cx: &Cx<'_>,
    lock: Result<&LockFile, &str>,
    seams: &BTreeMap<String, SeamNow>,
    out: &mut Output,
) {
    let Ok(lock) = lock else { return };
    for pin in &lock.seam_pins {
        let (Some(f), Some(seam)) = (cx.model.entities.get(&pin.flow), seams.get(&pin.flow)) else {
            orphan(&pin.flow, out);
            continue;
        };
        out.count("FLOW021", 1);
        judge(f, pin, seam, out);
    }
}

/// FLOW021 on a pin whose flow is gone from the model or no longer has two distinct ends.
// frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
fn orphan(anchor: &str, out: &mut Output) {
    let bare = anchor.strip_prefix("flow/").unwrap_or(anchor);
    out.count("FLOW021", 1);
    out.fire(
        "FLOW021",
        Severity::Error,
        format!(
            "seam pin for flow `{bare}` is orphaned: the model has no such flow with two distinct ends. Drop it with `grimble ack flow/{bare} --reason \"...\"` (or `grimble ack --all`). See `grimble explain FLOW021`."
        ),
        &format!("{anchor}|seam|orphan"),
        None,
    );
}

/// The verdict on one pinned flow.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
fn judge(f: &Entity, pin: &SeamPin, seam: &SeamNow, out: &mut Output) {
    let site = Some((f.file.as_str(), (f.span.start, f.span.end)));
    let bare = f.anchor.strip_prefix("flow/").unwrap_or(&f.anchor);
    let pinned: BTreeMap<&str, &str> = pin
        .unit
        .iter()
        .map(|u| (u.unit.as_str(), u.digest.as_str()))
        .collect();
    let mut moved: Vec<String> = Vec::new();
    for (unit, digest) in &seam.units {
        match pinned.get(unit.as_str()) {
            None => moved.push(format!("`{unit}` is crossed now and was not pinned")),
            Some(d) if *d != digest => {
                moved.push(format!("`{unit}` changed its parameter or return types"));
            }
            Some(_) => {}
        }
    }
    for unit in pinned.keys() {
        if !seam.units.contains_key(*unit) && !seam.unreadable.contains(*unit) {
            moved.push(format!("`{unit}` is no longer crossed or no longer exists"));
        }
    }
    if !moved.is_empty() {
        out.fire(
            "FLOW021",
            Severity::Error,
            format!(
                "flow `{bare}` seam drift since it was acked: {}. If the change is meant, run `grimble ack flow/{bare} --reason \"...\"`. See `grimble explain FLOW021`.",
                moved.join("; ")
            ),
            &format!("{}|seam", f.anchor),
            site,
        );
        return;
    }
    for (why, set) in [
        ("type-unresolved", &seam.opaque),
        ("fidelity", &seam.unreadable),
    ] {
        if set.is_empty() {
            continue;
        }
        let list: Vec<&str> = set.iter().map(String::as_str).collect();
        let detail = if why == "fidelity" {
            "a signature in a language the reader does not cover, or no such unit"
        } else {
            "a signature that names a type the reader cannot place"
        };
        out.unresolved_required(
            "FLOW021",
            if why == "fidelity" {
                Reason::Fidelity
            } else {
                Reason::UnresolvedArgument
            },
            &format!(
                "flow `{bare}` seam drift cannot be ruled out, {why}: {detail} ({}). See `grimble explain FLOW021`.",
                list.join(", ")
            ),
            &format!("{}|seam|{why}", f.anchor),
            site,
        );
    }
}
