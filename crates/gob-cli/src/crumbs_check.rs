//! Truthfulness of the breadcrumbs: each `next` and `example` names a verb of this CLI with flags it
//! accepts, each `topic` a built tutorial topic, and every verb group has a real one-liner.
//!
//! A product test calls [`Cli::crumb_problems`] with its embedded topics, so a renamed verb, a
//! dropped flag or a removed topic fails the build instead of rotting in `--help`.
// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D

use std::collections::{BTreeMap, BTreeSet};

use crate::Cli;
use crate::crumbs::{Crumbs, GroupDoc};
use crate::tutorial_page::{Status, TopicFile, parse_page};

/// Verb flag table: verb path to the long flags it accepts.
type Table = BTreeMap<String, BTreeSet<String>>;

/// Words a group one-liner uses to say when to reach for it.
const WHEN_CUES: [&str; 3] = ["when ", "before ", "after "];

impl Cli {
    /// Every breadcrumb problem of this CLI, one sentence each; empty when every live verb and every
    /// verb group carries a `next`, `topic` and `example` that resolve, each group a when-line, and
    /// each error code the product raises a `next` and `topic` that resolve.
    ///
    /// `topics` is the product's embedded tutorial table; only `built` topics count.
    pub fn crumb_problems(&self, topics: &[TopicFile]) -> Vec<String> {
        let table = self.verb_flags();
        let built = built_topics(topics);
        let mut problems = Vec::new();
        for v in self.verbs.iter().filter(|v| v.meta.deprecated.is_none()) {
            problems.extend(crumb_problems(
                &table,
                &built,
                self.product,
                v.meta.verb,
                &v.meta.crumbs,
            ));
        }
        problems.extend(self.group_problems(&table, &built));
        problems.extend(error_problems(&table, &built, self.product));
        tracing::debug!(problems = problems.len(), "breadcrumbs checked");
        problems
    }

    /// Problems of the verb groups: a group without a [`GroupDoc`], a doc for a path that is not a
    /// group, a one-liner with no when-cue, and the group's own breadcrumbs.
    fn group_problems(&self, table: &Table, built: &BTreeSet<&str>) -> Vec<String> {
        let groups = self.group_paths();
        let mut problems = Vec::new();
        for path in &groups {
            match self.groups.iter().find(|g| g.path == path) {
                None => problems.push(format!("group `{path}` has no GroupDoc one-liner")),
                Some(doc) => problems.extend(group_doc_problems(table, built, self.product, doc)),
            }
        }
        for doc in self.groups.iter().filter(|g| !groups.contains(g.path)) {
            problems.push(format!("GroupDoc `{}` names no verb group", doc.path));
        }
        problems
    }

    /// Verb paths that only hold deeper verbs: every proper prefix of a live verb path that is not a verb itself.
    pub(crate) fn group_paths(&self) -> BTreeSet<String> {
        let verbs: BTreeSet<&str> = self.verbs.iter().map(|v| v.meta.verb).collect();
        self.verbs
            .iter()
            .filter(|v| v.meta.deprecated.is_none())
            .flat_map(|v| {
                let words: Vec<&str> = v.meta.verb.split(' ').collect();
                (1..words.len()).map(move |n| words[..n].join(" "))
            })
            .filter(|p| !verbs.contains(p.as_str()))
            .collect()
    }
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
/// Problems of the error codes `product` raises: each `next` resolves and each `topic` is built.
fn error_problems(table: &Table, built: &BTreeSet<&str>, product: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for doc in crate::error_doc::error_docs(product) {
        if let Err(why) = resolve(table, product, doc.next) {
            problems.push(format!("error `{}` next `{}`: {why}", doc.code, doc.next));
        }
        if !built.contains(doc.topic) {
            problems.push(format!(
                "error `{}` topic `{}` is not a built `{product} tutorial` topic",
                doc.code, doc.topic
            ));
        }
    }
    problems
}

/// The ids of the topics in `topics` whose page parses and claims `built`.
fn built_topics(topics: &[TopicFile]) -> BTreeSet<&'static str> {
    topics
        .iter()
        .filter(|(_, text)| parse_page(text).is_ok_and(|p| p.front.status == Status::Built))
        .map(|(id, _)| *id)
        .collect()
}

/// A group doc's problems: the when-cue of its one-liner, then its breadcrumbs.
fn group_doc_problems(
    table: &Table,
    built: &BTreeSet<&str>,
    product: &str,
    doc: &GroupDoc,
) -> Vec<String> {
    let mut problems = Vec::new();
    let lower = doc.summary.to_lowercase();
    if !WHEN_CUES.iter().any(|cue| lower.contains(cue)) {
        problems.push(format!(
            "group `{}`: one-liner says no when (use `when`, `before` or `after`): {}",
            doc.path, doc.summary
        ));
    }
    problems.extend(crumb_problems(table, built, product, doc.path, &doc.crumbs));
    problems
}

/// The problems of one page's breadcrumbs: each field present, commands that resolve, a built topic.
fn crumb_problems(
    table: &Table,
    built: &BTreeSet<&str>,
    product: &str,
    path: &str,
    crumbs: &Crumbs,
) -> Vec<String> {
    let mut problems = Vec::new();
    for (field, value) in [("next", crumbs.next), ("example", crumbs.example)] {
        match value {
            None => problems.push(format!("`{path}` declares no `{field}`")),
            Some(text) => {
                if let Err(why) = resolve(table, product, text) {
                    problems.push(format!("`{path}` {field} `{text}`: {why}"));
                }
            }
        }
    }
    match crumbs.topic {
        None => problems.push(format!("`{path}` declares no `topic`")),
        Some(t) if !built.contains(t) => {
            problems.push(format!(
                "`{path}` topic `{t}` is not a built `{product} tutorial` topic"
            ));
        }
        Some(_) => {}
    }
    problems
}

/// Check that `text` (a command without the product word) starts with a verb path of `table` and
/// that every `--flag` before a bare `--` is one that verb accepts.
///
/// # Errors
/// Names the missing verb, the unknown flag, or a leading product word.
pub(crate) fn resolve(table: &Table, product: &str, text: &str) -> Result<(), String> {
    let words = command_words(text);
    if words.first().is_some_and(|w| w == product) {
        return Err(format!(
            "drop the leading `{product}`; the epilogue adds it"
        ));
    }
    let Some((path, rest)) = (1..=words.len()).rev().find_map(|n| {
        let path = words[..n].join(" ");
        table.contains_key(&path).then(|| (path, &words[n..]))
    }) else {
        return Err("names no verb of this product".to_owned());
    };
    let flags = &table[&path];
    match rest
        .iter()
        .take_while(|w| *w != "--")
        .filter_map(|w| w.strip_prefix("--"))
        .map(|f| f.split('=').next().unwrap_or(f))
        .find(|f| !flags.contains(*f))
    {
        Some(flag) => Err(format!("`{path}` has no flag --{flag}")),
        None => Ok(()),
    }
}

/// Split a command on whitespace; a double-quoted run is one word, quotes dropped.
pub(crate) fn command_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut started = false;
    for c in text.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            c if c.is_whitespace() && !quoted => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            c => {
                word.push(c);
                started = true;
            }
        }
    }
    if started {
        words.push(word);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Table {
        let mut t = Table::new();
        t.insert(
            "ticket show".to_owned(),
            ["events", "json"].map(str::to_owned).into(),
        );
        t.insert("check".to_owned(), ["ticket"].map(str::to_owned).into());
        t
    }

    #[test]
    fn a_verb_with_known_flags_resolves() {
        assert_eq!(
            resolve(&table(), "frob", "ticket show <ticket> --events"),
            Ok(())
        );
        assert_eq!(resolve(&table(), "frob", "check --ticket=<ticket>"), Ok(()));
    }

    #[test]
    fn an_unknown_verb_or_flag_is_named() {
        assert_eq!(
            resolve(&table(), "frob", "ticket shew <ticket>"),
            Err("names no verb of this product".to_owned())
        );
        assert_eq!(
            resolve(&table(), "frob", "check --tickets x"),
            Err("`check` has no flag --tickets".to_owned())
        );
    }

    #[test]
    fn the_product_word_is_refused() {
        assert!(resolve(&table(), "frob", "frob check").is_err());
    }

    #[test]
    fn words_after_a_bare_double_dash_are_not_flags_and_a_quoted_run_is_one_word() {
        assert_eq!(resolve(&table(), "frob", "check -- --anything"), Ok(()));
        assert_eq!(
            command_words(r#"ticket new --title "fix --the bug""#),
            ["ticket", "new", "--title", "fix --the bug"]
        );
    }
}
