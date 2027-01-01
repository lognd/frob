//! Folding "this rule has no detector for this language" rows into one text line per language.

use std::collections::{BTreeMap, BTreeSet};

use gob_diagnostics::FindingRecord;

// frob:ticket 01M9R5HAQ73KNRBMSQHTRKC7M7
/// The `(rule, language)` of an unresolved "RULE has no LANG detector, so PATH cannot be judged"
/// or "PATH has no X roles, so RULE cannot be decided" row; `None` for any other finding.
pub(crate) fn pair_of(severity: &str, message: &str) -> Option<(String, String)> {
    if severity != "unresolved" {
        return None;
    }
    let (subject, rest) = message.split_once(" has no ")?;
    if let Some((language, tail)) = rest.split_once(" detector, so ") {
        return tail
            .ends_with(" cannot be judged")
            .then(|| (subject.to_owned(), language.to_owned()));
    }
    let (_, tail) = rest.split_once(" roles, so ")?;
    let rule = tail.strip_suffix(" cannot be decided")?;
    let extension = subject.rsplit_once('.').map_or(subject, |(_, e)| e);
    Some((rule.to_owned(), extension.to_owned()))
}

/// Rule and file sets per language, filled by [`NoDetector::take`].
#[derive(Debug, Default)]
pub(crate) struct NoDetector {
    by_language: BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)>,
}

impl NoDetector {
    // frob:ticket 01M9R5HAQ73KNRBMSQHTRKC7M7
    /// Absorb `record` when it is a no-detector row the gate does not require; say whether it was.
    pub(crate) fn take(&mut self, record: &FindingRecord) -> bool {
        if record.required.is_some() {
            return false;
        }
        let Some((rule, language)) = pair_of(&record.severity, &record.message) else {
            return false;
        };
        let (rules, files) = self.by_language.entry(language).or_default();
        rules.insert(rule);
        if let Some(file) = &record.file {
            files.insert(file.as_str().to_owned());
        }
        true
    }

    // frob:ticket 01M9R5HAQ73KNRBMSQHTRKC7M7
    /// One summary line per language; the JSON document still lists every row.
    pub(crate) fn lines(&self) -> Vec<String> {
        self.by_language
            .iter()
            .map(|(language, (rules, files))| {
                format!(
                    "unresolved: {} rule(s) cannot judge {language} files ({} file(s) not judged by them); `frob check --json` lists each",
                    rules.len(),
                    files.len()
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_diagnostics::TextOrigin;

    fn record(rule: &str, file: &str, message: &str) -> FindingRecord {
        FindingRecord {
            rule: rule.to_owned(),
            slug: None,
            severity: "unresolved".to_owned(),
            file: Some(gob_path::RelPath::new(file).expect("rel")),
            line: Some(1),
            column: Some(1),
            message: message.to_owned(),
            message_origin: TextOrigin::Host,
            fingerprint: String::new(),
            fix: None,
            fixes: Vec::new(),
            required: None,
            reason: None,
            nature: None,
            waivable_by: None,
            parent: None,
            root: None,
        }
    }

    // frob:ticket 01M9R5HAQ73KNRBMSQHTRKC7M7
    // frob:tests crates/frob-check/src/no_detector.rs::NoDetector
    #[test]
    fn rows_per_rule_and_file_fold_into_one_line_per_language() {
        let mut fold = NoDetector::default();
        for file in ["A.java", "B.java"] {
            for rule in ["COH001", "ERR001", "PATH001"] {
                let m = format!("{rule} has no java detector, so {file} cannot be judged");
                assert!(fold.take(&record(rule, file, &m)));
            }
            let m = format!("{file} has no clock roles, so TIME001 cannot be decided");
            assert!(fold.take(&record("TIME001", file, &m)));
        }
        let m = "ERR001 has no go detector, so c.go cannot be judged";
        assert!(fold.take(&record("ERR001", "c.go", m)));
        assert!(!fold.take(&record("LOG001", "A.java", "logs a secret")));
        assert_eq!(fold.lines().len(), 2, "{:?}", fold.lines());
        assert!(fold.lines()[1].contains("4 rule(s) cannot judge java files (2 file(s)"));
    }
}
