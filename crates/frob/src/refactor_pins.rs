//! The pin row of `frob refactor list` and the readers that reuse the owners' loaders: `frob.lock` rows and approvals,
//! `frob:doc` bindings and baselines (docs/design/shared/refactoring.md section 3, rows 3, 4, 7 and 9).

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP

use std::path::Path;

use frob_ack::Inputs;
use gob_symbols::Symref;
use schemars::JsonSchema;
use serde::Serialize;

use crate::approve_cmd::split_accept;
use crate::refactor_target::Target;

/// The pin travels with the text or is content-keyed: nothing to do.
pub const FOLLOWS: &str = "follows";
/// A text edit of the pin.
pub const REWRITE: &str = "rewrite";
/// A row moves to a new key with its digests unchanged.
pub const REKEY: &str = "rekey";
/// The content changes beyond the name: a fresh acknowledgement or review.
pub const REAPPROVE: &str = "reapprove";
/// frob will not guess: a person decides.
pub const MANUAL: &str = "manual";

/// One pin a move or rename would break.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Pin {
    /// The row of the pin inventory in docs/design/shared/refactoring.md section 3.
    pub row: u8,
    /// The pin kind: `frob:tests`, `frob:doc`, `lock`, `approval`, `owns`, `accept`, `grant`, `ticket-scope`, `baseline` or `doc-link`.
    pub kind: String,
    /// The file that holds the pin (the ledger for a ticket scope).
    pub file: String,
    /// One-based line, when the pin sits on one.
    pub line: Option<u32>,
    /// The pin's key as written: a symref, a glob, a ticket handle or a rule id.
    pub key: String,
    /// `follows`, `rewrite`, `rekey`, `reapprove` or `manual`.
    pub effect: String,
    /// What to do about it.
    pub fix: String,
    /// The command that does it, when one exists.
    pub fix_command: Option<String>,
}

impl Pin {
    /// A pin with no line and no command; chain [`Pin::at`] and [`Pin::run`].
    pub fn new(row: u8, kind: &str, file: &str, key: &str, effect: &str, fix: &str) -> Self {
        Self {
            row,
            kind: kind.to_owned(),
            file: file.to_owned(),
            line: None,
            key: key.to_owned(),
            effect: effect.to_owned(),
            fix: fix.to_owned(),
            fix_command: None,
        }
    }

    /// The pin sits on `line`.
    #[must_use]
    pub fn at(mut self, line: u32) -> Self {
        self.line = Some(line);
        self
    }

    /// The command that fixes the pin.
    #[must_use]
    pub fn run(mut self, command: &str) -> Self {
        self.fix_command = Some(command.to_owned());
        self
    }
}

/// One-based line of byte `offset` in `text`.
pub fn line_at(text: &str, offset: usize) -> u32 {
    let end = offset.min(text.len());
    let newlines = text
        .bytes()
        .take(end)
        .fold(0, |n, b| n + usize::from(b == b'\n'));
    u32::try_from(newlines + 1).unwrap_or(u32::MAX)
}

/// The effect of a lock row for a target: a pure move keeps every digest (so the row is re-keyed), a rename changes the signature digest (so it is re-approved).
pub fn lock_effect(target: &Target) -> &'static str {
    if target.is_symref { REAPPROVE } else { REKEY }
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Row 4: every `frob.lock` row keyed under the target; a row whose symbol no longer resolves is `manual`.
pub fn lock_pins(inputs: &Inputs, target: &Target) -> Vec<Pin> {
    let mut out = Vec::new();
    for key in inputs.lock.entries.keys().filter(|k| target.hits_key(k)) {
        let live = Symref::parse(key).is_ok_and(|s| inputs.graph.get(&s).is_some());
        let pin = if live {
            Pin::new(
                4,
                "lock",
                "frob.lock",
                key,
                lock_effect(target),
                "re-key the row to the new address; a changed digest needs a fresh ack",
            )
            .run("frob ack <NEW-SYMREF> --reason \"<why>\"")
        } else {
            Pin::new(
                4,
                "lock",
                "frob.lock",
                key,
                MANUAL,
                "the row names a symbol that does not resolve today; fix or drop it first",
            )
            .run("frob stale")
        };
        out.push(pin);
    }
    out
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Row 3: every `frob:doc` binding whose annotated symbol or doc section is under the target.
pub fn doc_pins(inputs: &Inputs, target: &Target) -> Vec<Pin> {
    let mut out = Vec::new();
    for d in &inputs.docs {
        let bound = d.symbol.to_string();
        let section = d.target.to_string();
        let line = std::fs::read_to_string(inputs.root.join(&d.file))
            .map(|t| {
                line_at(
                    &t,
                    usize::try_from(u32::from(d.span.range.start())).unwrap_or(0),
                )
            })
            .ok();
        let mut hit = |key: &str, effect: &str, fix: &str| {
            let mut p = Pin::new(3, "frob:doc", &d.file, key, effect, fix);
            p.line = line;
            out.push(p);
        };
        if target.hits_key(&section) {
            if inputs.graph.get(&d.target).is_some() {
                hit(
                    &section,
                    REWRITE,
                    "edit the `frob:doc` target to the new doc path or slug, then `frob doc remap` for the links",
                );
            } else {
                hit(
                    &section,
                    MANUAL,
                    "the doc section does not resolve today; fix the directive first",
                );
            }
        } else if target.hits_key(&bound) {
            hit(
                &bound,
                FOLLOWS,
                "the directive travels with the annotated code; its lock row (row 4) is the key that changes",
            );
        }
    }
    out
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// Row 7 (approvals): `[[approval]]` rows whose subject names the target.
pub fn approval_pins(inputs: &Inputs, target: &Target) -> Vec<Pin> {
    inputs
        .lock
        .approvals
        .iter()
        .filter(|a| {
            a.subject.split(':').any(|part| target.hits_key(part))
                || split_accept(&a.subject).is_some_and(|(path, _)| target.hits_key(path))
        })
        .map(|a| {
            Pin::new(7, "approval", "frob.lock", &a.subject, REKEY, "the approval was for the old subject; re-point the accept, then re-record with `frob approve`")
                .run("frob approve --help")
        })
        .collect()
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Row 9: baseline keys whose recorded subject text names the target, plus how many keys carry no subject text and so cannot be matched.
pub fn baseline_pins(root: &Path, target: &Target) -> (Vec<Pin>, usize) {
    let Ok(baseline) = gob_rules::Baseline::load(root) else {
        return (Vec::new(), 0);
    };
    let file = gob_rules::baseline_file_name(root);
    let mut pins = Vec::new();
    let mut blind = 0;
    for (rule, table) in &baseline.rules {
        for key in &table.findings {
            let Some(subject) = table.subjects.get(key) else {
                blind += 1;
                continue;
            };
            if subject.contains(target.path.as_str())
                && (!target.is_symref || subject.contains(target.text.as_str()))
            {
                pins.push(
                    Pin::new(9, "baseline", &file, &format!("{rule} {key}"), REKEY, "the finding re-fires at the new anchor as new; prune the stale key after the move")
                        .run("frob baseline prune"),
                );
            }
        }
    }
    (pins, blind)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_pins.rs::line_at
    #[test]
    fn line_at_counts_newlines_before_the_offset() {
        assert_eq!(line_at("a\nb\nc", 0), 1);
        assert_eq!(line_at("a\nb\nc", 2), 2);
        assert_eq!(line_at("a\nb\nc", 99), 3);
    }

    // frob:tests crates/frob/src/refactor_pins.rs::lock_effect
    #[test]
    fn a_move_rekeys_and_a_rename_reapproves() {
        let root = Path::new("no-such-root");
        let file = Target::parse("src/a.rs", root).expect("file");
        let sym = Target::parse("src/a.rs::f", root).expect("sym");
        assert_eq!(lock_effect(&file), REKEY);
        assert_eq!(lock_effect(&sym), REAPPROVE);
    }

    // frob:tests crates/frob/src/refactor_pins.rs::Pin.at
    #[test]
    fn a_pin_carries_its_line_and_command() {
        let p = Pin::new(4, "lock", "frob.lock", "k", REKEY, "f")
            .at(3)
            .run("frob stale");
        assert_eq!(
            (p.line, p.fix_command.as_deref()),
            (Some(3), Some("frob stale"))
        );
    }

    // frob:tests crates/frob/src/refactor_pins.rs::Pin.new
    #[test]
    fn a_new_pin_has_no_line_and_no_command() {
        let p = Pin::new(9, "baseline", "f.toml", "k", FOLLOWS, "fix");
        assert_eq!(
            (p.row, p.kind.as_str(), p.effect.as_str()),
            (9, "baseline", FOLLOWS)
        );
        assert_eq!((p.line, p.fix_command), (None, None));
    }

    // frob:tests crates/frob/src/refactor_pins.rs::baseline_pins
    #[test]
    fn a_repo_without_a_baseline_pins_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let t = Target::parse("src/a.rs", dir.path()).expect("target");
        let (pins, blind) = baseline_pins(dir.path(), &t);
        assert!(pins.is_empty());
        assert_eq!(blind, 0);
    }

    // frob:tests crates/frob/src/refactor_pins.rs::lock_pins
    // frob:tests crates/frob/src/refactor_pins.rs::doc_pins
    // frob:tests crates/frob/src/refactor_pins.rs::approval_pins
    #[test]
    fn an_empty_repo_has_no_lock_doc_or_approval_pins() {
        let dir = tempfile::tempdir().expect("tempdir");
        let inputs = Inputs::collect(dir.path()).expect("inputs");
        let t = Target::parse("src/a.rs", dir.path()).expect("target");
        assert!(lock_pins(&inputs, &t).is_empty());
        assert!(doc_pins(&inputs, &t).is_empty());
        assert!(approval_pins(&inputs, &t).is_empty());
    }
}
