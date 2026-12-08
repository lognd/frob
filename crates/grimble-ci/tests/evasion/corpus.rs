//! The examples the rewrites start from: every `expect=fire` block of the CI and DK rule pages,
//! each with the page's matching `expect=clean` block as the base decoys are added to.

// frob:ticket 01M9B40HM7ND7CBTSJA8WM1QCV

use gob_mdtest::{Block, Expect, parse_document};

use crate::Lang;

/// The rule pages, rule id first.
const PAGES: [(&str, &str); 21] = [
    ("CI001", include_str!("../../src/rules/ci001.md")),
    ("CI002", include_str!("../../src/rules/ci002.md")),
    ("CI003", include_str!("../../src/rules/ci003.md")),
    ("CI004", include_str!("../../src/rules/ci004.md")),
    ("CI005", include_str!("../../src/rules/ci005.md")),
    ("CI006", include_str!("../../src/rules/ci006.md")),
    ("CI007", include_str!("../../src/rules/ci007.md")),
    ("CI008", include_str!("../../src/rules/ci008.md")),
    ("CI009", include_str!("../../src/rules/ci009.md")),
    ("CI010", include_str!("../../src/rules/ci010.md")),
    ("CI011", include_str!("../../src/rules/ci011.md")),
    ("CI012", include_str!("../../src/rules/ci012.md")),
    ("CI013", include_str!("../../src/rules/ci013.md")),
    ("CI014", include_str!("../../src/rules/ci014.md")),
    ("CI015", include_str!("../../src/rules/ci015.md")),
    ("CI016", include_str!("../../src/rules/ci016.md")),
    ("CI017", include_str!("../../src/rules/ci017.md")),
    ("DK001", include_str!("../../src/rules/dk001.md")),
    ("DK002", include_str!("../../src/rules/dk002.md")),
    ("DK003", include_str!("../../src/rules/dk003.md")),
    ("DK004", include_str!("../../src/rules/dk004.md")),
];

/// One firing example of a rule.
#[derive(Debug, Clone)]
pub struct Example {
    /// The rule id.
    pub rule: &'static str,
    /// Which fire block of the page this is (0-based among the page's fire blocks).
    pub case: usize,
    /// What kind of file the text is.
    pub lang: Lang,
    /// The repository path the text sits at.
    pub path: String,
    /// The config words of the block.
    pub config: String,
    /// The firing text.
    pub fire: String,
    /// The text of the page's clean block with the same path and config, if there is one.
    pub clean: Option<String>,
}

/// The language of a fence, if the CI pass reads it.
fn lang_of(block: &Block) -> Option<Lang> {
    match block.language.as_str() {
        "yaml" => Some(Lang::Yaml),
        "dockerfile" => Some(Lang::Docker),
        _ => None,
    }
}

/// The examples of one page.
fn page_examples(rule: &'static str, md: &str) -> Vec<Example> {
    let parsed = parse_document(md).expect("a rule page parses");
    let same = |a: &Block, b: &Block| a.file_name == b.file_name && a.config == b.config;
    parsed
        .blocks
        .iter()
        .filter(|b| b.expect == Expect::Fire)
        .enumerate()
        .filter_map(|(case, fire)| {
            let clean = parsed
                .blocks
                .iter()
                .find(|c| c.expect == Expect::Clean && same(c, fire))
                .map(|c| c.text.clone());
            Some(Example {
                rule,
                case,
                lang: lang_of(fire)?,
                path: fire.file_name.clone(),
                config: fire.config.clone().unwrap_or_default(),
                fire: fire.text.clone(),
                clean,
            })
        })
        .collect()
}

/// Every firing example of every CI and DK rule page.
pub fn examples() -> Vec<Example> {
    PAGES
        .iter()
        .flat_map(|(rule, md)| page_examples(rule, md))
        .collect()
}
