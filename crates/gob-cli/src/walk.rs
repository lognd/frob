//! The breadcrumb walk: start at the bare product and at every verb page, follow the crumbs its
//! output prints (`Next:` in `--help`, `next_command` in the usage error), and name every page that
//! is a dead end, loops without reaching the product's `next` verb, or whose usage error does not
//! carry its registry example (docs/design/shared/discoverability.md section 5, slice DS8).
//!
//! Known gaps live in a checked-in allowlist ([`WALK_ALLOWLIST`]) that may only shrink:
//! [`Cli::walk_problems`] fails on a gap that is not listed and on a listed gap that is gone.
// frob:ticket 01MA5Z0YRDJNAP2G1JB2SMRCV7

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;

use serde_json::Value;

use crate::Cli;
use crate::next_command::example_command;

/// The checked-in list of breadcrumb gaps the walk tolerates today, one `product | page | gap | reason` per line.
pub const WALK_ALLOWLIST: &str = include_str!("../walk-allowlist.txt");

/// The page name of the bare product (no verb) in gaps and the allowlist.
pub const FRONT_DOOR: &str = "(bare)";

/// The verb every trail must reach: it says what is left, or `nothing to do` when done.
const TERMINAL: &str = "next";

/// A flag no verb declares, so the usage probe fails to parse and never runs a verb.
const PROBE_FLAG: &str = "--ds8-walk-probe";

/// What is wrong with one page's trail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GapKind {
    /// The page prints no next step, or one that names no live verb page.
    DeadEnd,
    /// Following `Next:` from the page cycles without ever reaching the `next` verb.
    Loop,
    /// The page's usage error carries no runnable `next_command`, or one that is not its example.
    Usage,
}

impl GapKind {
    /// The allowlist word for the gap: `dead-end`, `loop` or `usage`.
    pub fn word(self) -> &'static str {
        match self {
            Self::DeadEnd => "dead-end",
            Self::Loop => "loop",
            Self::Usage => "usage",
        }
    }

    /// The gap a word of the allowlist names, `None` for an unknown word.
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::DeadEnd, Self::Loop, Self::Usage]
            .into_iter()
            .find(|k| k.word() == word)
    }
}

/// One page whose trail breaks the contract.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct WalkGap {
    /// The verb or verb-group path, or [`FRONT_DOOR`].
    pub page: String,
    /// What is wrong.
    pub kind: GapKind,
    /// One sentence saying what the output printed.
    pub detail: String,
}

impl Cli {
    // frob:ticket 01MA5Z0YRDJNAP2G1JB2SMRCV7
    /// Walk every page's breadcrumbs and return each gap, sorted by page.
    pub fn crumb_walk(&self) -> Vec<WalkGap> {
        let root = self.build(false);
        let pages = self.walk_pages();
        let mut gaps = Vec::new();
        let mut next = BTreeMap::new();
        for page in &pages {
            match self.help_next(&root, &pages, page) {
                Ok(target) => {
                    next.insert(page.clone(), target);
                }
                Err(detail) => gaps.push(gap(page, GapKind::DeadEnd, detail)),
            }
            if let Err(detail) = self.usage_next(&root, page) {
                gaps.push(gap(page, GapKind::Usage, detail));
            }
        }
        gaps.extend(loop_gaps(&next));
        if let Err(detail) = self.front_door_next(&root) {
            gaps.push(gap(FRONT_DOOR, GapKind::DeadEnd, detail));
        }
        gaps.sort();
        tracing::debug!(
            pages = pages.len(),
            gaps = gaps.len(),
            "breadcrumb walk done"
        );
        gaps
    }

    // frob:ticket 01MA5Z0YRDJNAP2G1JB2SMRCV7
    /// The walk's verdict against `allowlist` (the text of [`WALK_ALLOWLIST`]), one sentence each:
    /// a gap not listed, a listed gap that is gone (delete the line), or a malformed line.
    pub fn walk_problems(&self, allowlist: &str) -> Vec<String> {
        let (listed, mut problems) = parse_allowlist(allowlist, self.product);
        let found: BTreeMap<(String, GapKind), String> = self
            .crumb_walk()
            .into_iter()
            .map(|g| ((g.page, g.kind), g.detail))
            .collect();
        for ((page, kind), detail) in &found {
            if !listed.contains(&(page.clone(), *kind)) {
                problems.push(format!("`{page}` {}: {detail}", kind.word()));
            }
        }
        for (page, kind) in listed.iter().filter(|k| !found.contains_key(*k)) {
            problems.push(format!(
                "allowlist line `{} | {page} | {}` matches no gap any more: delete it",
                self.product,
                kind.word()
            ));
        }
        problems
    }

    /// Every page a reader can land on: each live verb and each verb group.
    fn walk_pages(&self) -> BTreeSet<String> {
        self.verbs
            .iter()
            .filter(|v| v.meta.deprecated.is_none())
            .map(|v| v.meta.verb.to_owned())
            .chain(self.group_paths())
            .collect()
    }

    /// The page the `Next:` line of `page`'s `--help` names.
    ///
    /// # Errors
    /// Says what the help printed when it names no next step or no live page.
    fn help_next(
        &self,
        root: &clap::Command,
        pages: &BTreeSet<String>,
        page: &str,
    ) -> Result<String, String> {
        let help = help_text(root, &argv(self.product, page, &["--help"]));
        let prefix = format!("Next: {} ", self.product);
        let line = help
            .lines()
            .find_map(|l| l.trim().strip_prefix(&prefix))
            .ok_or_else(|| "`--help` prints no `Next:` line".to_owned())?;
        let target = example_command(root, self.product, line)
            .map(|c| c.verb_path())
            .ok_or_else(|| format!("`Next: {line}` is not a command of this product"))?;
        if pages.contains(&target) {
            Ok(target)
        } else {
            Err(format!(
                "`Next: {line}` names `{target}`, not a live verb page"
            ))
        }
    }

    /// Check that the usage error of `page` (an unknown flag) carries a runnable `next_command`
    /// that is the page's registry example.
    ///
    /// # Errors
    /// Says what the usage error carried instead.
    fn usage_next(&self, root: &clap::Command, page: &str) -> Result<(), String> {
        let command = self.probe_next_command(root, &self.usage_probe(root, page))?;
        self.check_remedy(&command)
            .map_err(|why| format!("usage `next_command` `{}`: {why}", command.render()))?;
        let example = self
            .example_of(page)
            .ok_or_else(|| "declares no `example` for its usage error".to_owned())?;
        match example.command {
            Some(want) if want == command => Ok(()),
            _ => Err(format!(
                "usage `next_command` is `{}`, not the example `{}`",
                command.render(),
                example.text
            )),
        }
    }

    /// The argv whose usage error stands for `page`: the unknown flag after the verb words, as a
    /// typo is typed, or before them when the verb takes hyphenated words as values (`explain`).
    fn usage_probe(&self, root: &clap::Command, page: &str) -> Vec<OsString> {
        let after = argv(self.product, page, &[PROBE_FLAG, "--json"]);
        if root.clone().try_get_matches_from(&after).is_err() {
            return after;
        }
        tracing::debug!(
            page,
            "unknown flag taken as a value; probing before the verb"
        );
        let mut before = argv(self.product, page, &["--json"]);
        before.insert(1, OsString::from(PROBE_FLAG));
        before
    }

    /// Check that the bare product's refusal points at a live `next` verb.
    ///
    /// # Errors
    /// Says what the refusal carried instead.
    fn front_door_next(&self, root: &clap::Command) -> Result<(), String> {
        let command = self.probe_next_command(root, &argv(self.product, "", &["--json"]))?;
        self.check_remedy(&command)
            .map_err(|why| format!("`next_command` `{}`: {why}", command.render()))?;
        let path = command.verb_path();
        if path == TERMINAL {
            Ok(())
        } else {
            Err(format!("`next_command` is `{path}`, not `{TERMINAL}`"))
        }
    }

    /// Parse `full` (which must fail to parse) and read the `next_command` of the rendered refusal.
    ///
    /// # Errors
    /// Says when `full` parsed or the refusal carries no `next_command`.
    fn probe_next_command(
        &self,
        root: &clap::Command,
        full: &[OsString],
    ) -> Result<gob_diagnostics::RemedyCommand, String> {
        let e = match root.clone().try_get_matches_from(full) {
            Ok(_) => return Err("the probe parsed, so its usage error is unseen".to_owned()),
            Err(e) => e,
        };
        let exec = self.parse_failure(&e, full, false);
        let envelope: Value = serde_json::from_str(&exec.stdout)
            .map_err(|e| format!("the refusal is not a JSON envelope: {e}"))?;
        remedy_of(self.product, &envelope["error"]["next_command"])
            .ok_or_else(|| "the refusal carries no `next_command`".to_owned())
    }
}

/// A gap of `kind` at `page`.
fn gap(page: &str, kind: GapKind, detail: String) -> WalkGap {
    WalkGap {
        page: page.to_owned(),
        kind,
        detail,
    }
}

/// `product`, the words of `page`, then `tail`, as an argv.
fn argv(product: &str, page: &str, tail: &[&str]) -> Vec<OsString> {
    std::iter::once(product)
        .chain(page.split_whitespace())
        .chain(tail.iter().copied())
        .map(OsString::from)
        .collect()
}

/// The `--help` text clap prints for `full` (empty when it parses or fails otherwise).
fn help_text(root: &clap::Command, full: &[OsString]) -> String {
    match root.clone().try_get_matches_from(full) {
        Err(e) if e.kind() == clap::error::ErrorKind::DisplayHelp => e.to_string(),
        _ => String::new(),
    }
}

/// A [`RemedyCommand`](gob_diagnostics::RemedyCommand) of `product` read back from its JSON form.
fn remedy_of(product: &str, value: &Value) -> Option<gob_diagnostics::RemedyCommand> {
    let words: Vec<&str> = value["verb"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let mut command = gob_diagnostics::RemedyCommand::new(product, &words.join(" "));
    for arg in value["args"].as_array().into_iter().flatten() {
        command = command.arg(arg.as_str().unwrap_or_default());
    }
    for flag in value["flags"].as_array().into_iter().flatten() {
        let name = flag["name"].as_str().unwrap_or_default();
        command = match flag["value"].as_str() {
            Some(v) => command.flag(name, v),
            None => command.switch(name),
        };
    }
    Some(command)
}

/// Each page on a `Next:` cycle that never passes through the `next` verb, named with its cycle.
fn loop_gaps(next: &BTreeMap<String, String>) -> Vec<WalkGap> {
    let mut members: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for start in next.keys() {
        if let Some(cycle) = cycle_from(next, start) {
            for page in &cycle {
                members.entry(page.clone()).or_insert_with(|| cycle.clone());
            }
        }
    }
    members
        .into_iter()
        .map(|(page, cycle)| {
            let detail = format!(
                "`Next:` cycles `{}` and never reaches `{TERMINAL}`",
                cycle.join(" -> ")
            );
            gap(&page, GapKind::Loop, detail)
        })
        .collect()
}

/// The cycle the `Next:` chain from `start` falls into, unless it reaches the terminal or a dead end.
fn cycle_from(next: &BTreeMap<String, String>, start: &str) -> Option<Vec<String>> {
    let mut seen: Vec<String> = Vec::new();
    let mut at = start.to_owned();
    loop {
        if at == TERMINAL {
            return None;
        }
        if let Some(i) = seen.iter().position(|p| *p == at) {
            let mut cycle = seen.split_off(i);
            cycle.push(at);
            return Some(cycle);
        }
        let to = next.get(&at)?.clone();
        seen.push(std::mem::replace(&mut at, to));
    }
}

/// The `(page, gap)` pairs `allowlist` lists for `product`, and a sentence per malformed line.
fn parse_allowlist(allowlist: &str, product: &str) -> (BTreeSet<(String, GapKind)>, Vec<String>) {
    let mut listed = BTreeSet::new();
    let mut problems = Vec::new();
    for (n, line) in allowlist.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match allowlist_entry(line) {
            Err(why) => problems.push(format!("allowlist line {}: {why}", n + 1)),
            Ok((p, _, _)) if p != product => {}
            Ok((_, page, kind)) => {
                if !listed.insert((page.to_owned(), kind)) {
                    problems.push(format!("allowlist line {}: `{page}` listed twice", n + 1));
                }
            }
        }
    }
    (listed, problems)
}

/// One allowlist line split into `(product, page, gap)`; it must carry a reason.
///
/// # Errors
/// Names the missing field or the unknown gap word.
fn allowlist_entry(line: &str) -> Result<(&str, &str, GapKind), String> {
    let fields: Vec<&str> = line.splitn(4, '|').map(str::trim).collect();
    let [product, page, word, reason] = fields[..] else {
        return Err("want `product | page | gap | reason`".to_owned());
    };
    if reason.is_empty() {
        return Err("gives no reason".to_owned());
    }
    let kind = GapKind::from_word(word)
        .ok_or_else(|| format!("unknown gap `{word}` (dead-end, loop or usage)"))?;
    Ok((product, page, kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect()
    }

    // frob:tests crates/gob-cli/src/walk.rs::cycle_from
    #[test]
    fn a_chain_that_reaches_next_has_no_cycle() {
        let next = chain(&[("land", "status"), ("status", "next"), ("next", "check")]);
        assert_eq!(cycle_from(&next, "land"), None);
    }

    // frob:tests crates/gob-cli/src/walk.rs::cycle_from
    #[test]
    fn a_chain_that_cycles_names_the_cycle_only() {
        let next = chain(&[("a", "b"), ("b", "c"), ("c", "b")]);
        assert_eq!(
            cycle_from(&next, "a"),
            Some(vec!["b".to_owned(), "c".to_owned(), "b".to_owned()])
        );
    }

    // frob:tests crates/gob-cli/src/walk.rs::allowlist_entry
    #[test]
    fn an_allowlist_line_needs_four_fields_a_known_gap_and_a_reason() {
        assert_eq!(
            allowlist_entry("frob | land | usage | example has a short flag"),
            Ok(("frob", "land", GapKind::Usage))
        );
        assert!(allowlist_entry("frob | land | usage").is_err());
        assert!(allowlist_entry("frob | land | usage | ").is_err());
        assert!(allowlist_entry("frob | land | nope | why").is_err());
    }

    // frob:tests crates/gob-cli/src/walk.rs::GapKind.from_word
    #[test]
    fn every_gap_word_round_trips() {
        for kind in [GapKind::DeadEnd, GapKind::Loop, GapKind::Usage] {
            assert_eq!(GapKind::from_word(kind.word()), Some(kind));
        }
    }
}
