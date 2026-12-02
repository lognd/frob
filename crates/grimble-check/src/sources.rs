//! The walked files one rule pass reads, and the verdict for a file it could not read.
//!
//! Every text pass runs over the same gather: the walk entries whose language is known, read
//! through one reader. A file the reader cannot return (not UTF-8, unreadable) must not make a
//! rule quietly pass, so [`Sources::finish`] adds an Unresolved finding per rule for it.

// frob:ticket 01M59A2N1QCS2E5GPGD09V34R1

use gob_languages::Language;
use grimble_lints::lang::{is_code, script_family};
use grimble_lints::pass::{PathFile, PathReport, unparsable_file};

/// The rules a pass decides and the languages it judges.
pub(crate) struct PassSpec {
    /// The rule ids the pass reports.
    pub rules: &'static [&'static str],
    /// True for a language the pass reads; an unreadable file of another language is not its concern.
    pub judges: fn(Language) -> bool,
}

/// Rust, Python, TypeScript-family and C# files: the languages the path and error passes read.
fn rust_py_script_cs(language: Language) -> bool {
    matches!(
        language,
        Language::Rust | Language::Python | Language::CSharp
    ) || script_family(language)
}

/// The PATH rules.
pub(crate) const PATH: PassSpec = PassSpec {
    rules: &["PATH001", "PATH002", "PATH003"],
    judges: rust_py_script_cs,
};
/// The TIME rules.
pub(crate) const TIME: PassSpec = PassSpec {
    rules: &["TIME001", "TIME002"],
    judges: |l| matches!(l, Language::Rust | Language::Python),
};
/// The PAIR rule.
pub(crate) const PAIR: PassSpec = PassSpec {
    rules: &["PAIR001"],
    judges: |l| l == Language::CSharp || script_family(l),
};
/// The ERR rules.
pub(crate) const ERR: PassSpec = PassSpec {
    rules: &["ERR001", "ERR002", "ERR003"],
    judges: rust_py_script_cs,
};
/// The RES rule.
pub(crate) const RES: PassSpec = PassSpec {
    rules: &["RES001"],
    judges: script_family,
};
/// The TYPING rule.
pub(crate) const TYPING: PassSpec = PassSpec {
    rules: &["TYPING004"],
    judges: |l| matches!(l, Language::TypeScript | Language::Tsx),
};
/// The UNITY rules.
pub(crate) const UNITY: PassSpec = PassSpec {
    rules: &["UNITY201", "UNITY202", "UNITY301", "UNITY302"],
    judges: |l| l == Language::CSharp,
};
/// The COH002 and COH003 rules.
pub(crate) const COH: PassSpec = PassSpec {
    rules: &["COH002", "COH003"],
    judges: |l| matches!(l, Language::Rust | Language::Python) || script_family(l),
};
/// The LOG rules.
pub(crate) const LOG: PassSpec = PassSpec {
    rules: &["LOG001", "LOG002"],
    judges: is_code,
};
/// The TESTQ rules.
pub(crate) const TESTQ: PassSpec = PassSpec {
    rules: &["TESTQ001", "TESTQ002", "TESTQ003"],
    judges: is_code,
};

/// The files of a walk a pass could read, and those it could not.
pub(crate) struct Sources {
    /// Path, language and text of each readable file of a known language.
    texts: Vec<(String, Language, String)>,
    /// Path and language of each file the reader returned nothing for.
    unreadable: Vec<(String, Language)>,
}

impl Sources {
    /// Read every walk entry of a known language through `read`.
    pub(crate) fn gather(
        entries: &[gob_walk::FileEntry],
        read: &dyn Fn(&str) -> Option<String>,
    ) -> Self {
        let mut texts = Vec::new();
        let mut unreadable = Vec::new();
        for e in entries {
            let Some(language) = Language::detect(&e.path) else {
                continue;
            };
            match read(&e.path) {
                Some(text) => texts.push((e.path.clone(), language, text)),
                None => unreadable.push((e.path.clone(), language)),
            }
        }
        Self { texts, unreadable }
    }

    /// The readable files as pass input.
    pub(crate) fn files(&self) -> Vec<PathFile<'_>> {
        self.texts
            .iter()
            .map(|(path, language, text)| PathFile {
                path,
                language: *language,
                text,
            })
            .collect()
    }

    /// `report` with an Unresolved finding per rule of `spec` for each unreadable file it judges.
    pub(crate) fn finish(&self, mut report: PathReport, spec: &PassSpec) -> PathReport {
        for (path, _) in self.unreadable.iter().filter(|(_, l)| (spec.judges)(*l)) {
            for rule in spec.rules {
                report.findings.push(unparsable_file(
                    rule,
                    path,
                    &"the file is unreadable or not UTF-8 text",
                ));
            }
        }
        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A walk entry for `path` with no content.
    fn entry(path: &str) -> gob_walk::FileEntry {
        gob_walk::FileEntry {
            language: gob_walk::LanguageHint::from_path(path),
            digest: gob_walk::Digest::of(b""),
            size: 0,
            path: path.to_owned(),
        }
    }

    /// Read only `ok.rs`.
    fn read_ok(path: &str) -> Option<String> {
        (path == "ok.rs").then(|| "fn f() {}\n".to_owned())
    }

    // frob:tests crates/grimble-check/src/sources.rs::Sources::finish
    #[test]
    fn an_unreadable_file_is_unresolved_for_every_rule() {
        let entries = [entry("ok.rs"), entry("bad.rs")];
        let src = Sources::gather(&entries, &read_ok);
        let report = src.finish(PathReport::default(), &ERR);
        let rules: Vec<&str> = report.findings.iter().map(|f| f.rule).collect();
        assert_eq!(rules, ["ERR001", "ERR002", "ERR003"]);
        assert!(report.findings.iter().all(|f| f.file == "bad.rs"));
        assert!(
            report
                .findings
                .iter()
                .all(|f| f.severity == gob_rules::Severity::Unresolved)
        );
    }

    // frob:tests crates/grimble-check/src/sources.rs::Sources::finish
    #[test]
    fn an_unreadable_file_of_a_language_the_pass_ignores_is_not_reported() {
        let entries = [entry("bad.rs")];
        let src = Sources::gather(&entries, &|_| None);
        let report = src.finish(PathReport::default(), &RES);
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    // frob:tests crates/grimble-check/src/sources.rs::Sources::gather
    #[test]
    fn gather_keeps_readable_files_and_skips_unknown_languages() {
        let entries = [entry("ok.rs"), entry("notes.unknownext")];
        let src = Sources::gather(&entries, &read_ok);
        assert_eq!(src.files().len(), 1);
    }
}
