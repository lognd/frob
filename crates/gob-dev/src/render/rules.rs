//! Rule pages (`docs/reference/rules/<ID>.md`) and their index.

use std::collections::BTreeMap;
use std::path::Path;

use gob_mdtest::{Block, Expect, parse_suite};
use gob_rules::{FixKind, Registry, RuleMeta, Scope, Severity, Tier};

use super::{cell, md_header};
use crate::files::GenFile;

/// One mdtest corpus block shown on a rule page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    /// Case name from the corpus headings.
    pub name: String,
    /// Fence language.
    pub language: String,
    /// `fire` or `clean`.
    pub expect: Expect,
    /// Block text.
    pub text: String,
    /// Inline config, if the case sets one.
    pub config: Option<String>,
}

impl From<&Block> for Example {
    fn from(b: &Block) -> Self {
        Self {
            name: b.name.clone(),
            language: b.language.clone(),
            expect: b.expect,
            text: b.text.clone(),
            config: b.config.clone(),
        }
    }
}

/// Lowercase severity name.
pub fn severity_name(s: Severity) -> &'static str {
    match s {
        Severity::Unresolved => "unresolved",
        Severity::Error => "error",
    }
}

/// The severity a page shows: a gap (the `ADOPT` family) has none, it is not a finding.
pub fn severity_label(meta: &RuleMeta) -> &'static str {
    if meta.family == gob_rules::GAP_FAMILY {
        "none (gap)"
    } else {
        severity_name(meta.severity)
    }
}

/// Lowercase tier name.
pub fn tier_name(t: Tier) -> &'static str {
    match t {
        Tier::Universal => "universal",
        Tier::Lang => "lang",
    }
}

/// Lowercase scope name.
pub fn scope_name(s: Scope) -> &'static str {
    match s {
        Scope::File => "file",
        Scope::Repo => "repo",
    }
}

/// Lowercase fix-kind name.
pub fn fix_name(f: FixKind) -> &'static str {
    match f {
        FixKind::Manual => "manual",
        FixKind::Deterministic => "deterministic",
        FixKind::VerifyCommit => "verify-commit",
        FixKind::FixIt => "fix-it",
    }
}

/// A fence of backticks longer than any run inside `text` (minimum three).
fn fence_for(text: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        if c == '`' {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    "`".repeat(longest.max(2) + 1)
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// Render one rule page from its metadata and corpus examples.
pub fn render_rule_page(meta: &RuleMeta, examples: &[Example]) -> String {
    let mut out = md_header("rules");
    out.push_str(&format!("\n# {}: {}\n\n", meta.id, meta.slug));
    out.push_str("| Field | Value |\n|---|---|\n");
    out.push_str(&field_rows(meta));
    out.push_str(&format!("\n{}\n", meta.explanation.trim()));
    if !examples.is_empty() {
        out.push_str("\n## Examples\n");
        for ex in examples {
            out.push_str(&render_example(ex));
        }
    }
    out
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// The `| field | value |` rows of a rule page.
fn field_rows(meta: &RuleMeta) -> String {
    let rows = [
        ("family", meta.family.to_owned()),
        ("product", meta.product.to_owned()),
        ("severity (default)", severity_label(meta).to_owned()),
        ("tier", tier_name(meta.tier).to_owned()),
        ("scope", scope_name(meta.scope).to_owned()),
        ("fix", fix_name(meta.fix).to_owned()),
        ("polarity", meta.polarity.symbol().to_owned()),
        ("must_measure", meta.must_measure.to_string()),
        ("version", meta.version.to_string()),
        ("since", meta.since.to_owned()),
    ];
    let mut out = String::new();
    for (k, v) in rows {
        out.push_str(&format!("| {k} | {} |\n", cell(&v)));
    }
    out
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// One corpus example as a heading, optional config line and a fenced block.
fn render_example(ex: &Example) -> String {
    let fence = fence_for(&ex.text);
    let mut out = format!("\n### {} ({})\n\n", ex.name, ex.expect);
    if let Some(config) = &ex.config {
        out.push_str(&format!("Config: `{}`\n\n", config.replace('`', "'")));
    }
    out.push_str(&format!("{fence}{}\n{}", ex.language, ex.text));
    if !ex.text.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&format!("{fence}\n"));
    out
}

/// Render the index table grouped by family.
pub fn render_index(metas: &[&RuleMeta]) -> String {
    let mut by_family: BTreeMap<&str, Vec<&RuleMeta>> = BTreeMap::new();
    for m in metas {
        by_family.entry(m.family).or_default().push(m);
    }
    let mut out = md_header("rules");
    out.push_str("\n# Rules\n");
    for (family, mut rules) in by_family {
        rules.sort_by_key(|m| m.id);
        out.push_str(&format!("\n## {family}\n\n"));
        out.push_str("| Rule | Slug | Severity | Fix | Polarity | Must measure | Summary |\n|---|---|---|---|---|---|---|\n");
        for m in rules {
            out.push_str(&format!(
                "| [{id}]({id}.md) | {} | {} | {} | {} | {} | {} |\n",
                cell(m.slug),
                severity_label(m),
                fix_name(m.fix),
                m.polarity.symbol(),
                m.must_measure,
                cell(m.summary),
                id = m.id,
            ));
        }
    }
    out
}

/// Corpus examples for `id` from `crates/*/tests/mdtest/<lowercase id>.md` under `crates_dir`.
pub fn load_examples(crates_dir: &Path, id: &str) -> Vec<Example> {
    let file = format!("{}.md", id.to_ascii_lowercase());
    let mut crate_dirs: Vec<_> = match std::fs::read_dir(crates_dir) {
        Ok(rd) => rd.filter_map(Result::ok).map(|e| e.path()).collect(),
        Err(e) => {
            tracing::warn!(dir = ?crates_dir, error = %e, "cannot list crates dir");
            return Vec::new();
        }
    };
    crate_dirs.sort();
    let mut examples = Vec::new();
    for dir in crate_dirs {
        // The legacy corpus lives under tests/mdtest, the two-file shape beside its rule.
        let Some((path, text)) = [
            dir.join("tests").join("mdtest").join(&file),
            dir.join("src").join("rules").join(&file),
        ]
        .into_iter()
        .find_map(|p| std::fs::read_to_string(&p).ok().map(|t| (p, t))) else {
            continue;
        };
        match parse_suite(&text) {
            Ok(blocks) => {
                tracing::debug!(path = ?path, blocks = blocks.len(), "corpus parsed");
                examples.extend(
                    blocks
                        .iter()
                        .filter(|b| b.rule.to_string() == id)
                        .map(Example::from),
                );
            }
            Err(e) => {
                tracing::warn!(path = ?path, error = %e.message, "corpus unparsable");
            }
        }
    }
    examples
}

/// Every rule page plus the index, for the global registry.
pub fn generate(crates_dir: &Path) -> Vec<GenFile> {
    // frob:ticket 01M48R04HAG82FJV1T77Z6YH8P
    let mut metas: Vec<&RuleMeta> = Registry::global().iter().collect();
    let declared = declared_metas();
    let known: std::collections::BTreeSet<&str> = metas.iter().map(|m| m.id).collect();
    let fresh: Vec<&RuleMeta> = declared.iter().filter(|d| !known.contains(d.id)).collect();
    metas.extend(fresh);
    generate_for(metas, crates_dir)
}

/// The rule pages (no index) for the `#[rule]` declarations of `products`, each read from the rule's own `.md`.
// frob:ticket 01M48R067DQ5C408CN4B00MAQ3
pub fn pages_for_products(
    products: &[crate::products::ProductRules],
    crates_dir: &Path,
) -> Vec<GenFile> {
    let metas = product_metas(products);
    tracing::debug!(rules = metas.len(), "rule pages rendered for products");
    metas
        .iter()
        .map(|m| GenFile {
            path: format!("docs/reference/rules/{}.md", m.id),
            content: super::with_visible_line(render_rule_page(
                m,
                &load_examples(crates_dir, m.id),
            )),
        })
        .collect()
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// Page metadata for every `#[rule]` declaration of `products`.
fn product_metas(products: &[crate::products::ProductRules]) -> Vec<RuleMeta> {
    products
        .iter()
        .flat_map(|(product, indexes)| {
            indexes
                .iter()
                .flat_map(move |ix| ix.metas.iter().map(move |d| meta_of(product, d)))
        })
        .collect()
}

/// Page metadata for one `#[rule]` declaration of `product`.
fn meta_of(product: &'static str, def: &gob_rules::RuleDef) -> RuleMeta {
    RuleMeta {
        id: def.id,
        slug: def.slug,
        family: def.family,
        product,
        severity: def.severity,
        summary: def.summary(),
        explanation: def.doc,
        tier: Tier::Universal,
        scope: def.scope,
        fix: def.fix,
        polarity: def.polarity,
        must_measure: def.must_measure,
        needs: def.needs,
        version: def.version,
        since: def.since,
        module: product,
    }
}

/// Page metadata for every `#[rule]` declaration of every product, built once per process.
fn declared_metas() -> &'static [RuleMeta] {
    static CELL: std::sync::OnceLock<Vec<RuleMeta>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        crate::products::all_defs()
            .into_iter()
            .map(|(product, def)| meta_of(product, def))
            .collect()
    })
}

/// Rule pages plus index for an explicit rule set.
pub fn generate_for(mut metas: Vec<&RuleMeta>, crates_dir: &Path) -> Vec<GenFile> {
    metas.sort_by_key(|m| m.id);
    let mut files: Vec<GenFile> = metas
        .iter()
        .map(|m| GenFile {
            path: format!("docs/reference/rules/{}.md", m.id),
            content: render_rule_page(m, &load_examples(crates_dir, m.id)),
        })
        .collect();
    files.push(GenFile {
        path: "docs/reference/rules/README.md".to_owned(),
        content: render_index(&metas),
    });
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAKE: RuleMeta = RuleMeta {
        id: "FAKE001",
        slug: "fake-rule",
        family: "FAKE",
        product: "frob",
        severity: Severity::Error,
        summary: "A fake | rule.",
        explanation: "A fake rule.\n\nFix it.\n",
        tier: Tier::Lang,
        scope: Scope::Repo,
        fix: FixKind::VerifyCommit,
        polarity: gob_rules::Polarity::Pplus,
        must_measure: false,
        needs: gob_rules::Needs::Structural,
        version: 3,
        since: "2.0.0",
        module: "x",
    };

    #[test]
    fn page_has_title_table_explanation_examples() {
        let ex = Example {
            name: "Case / A #1".to_owned(),
            language: "rust".to_owned(),
            expect: Expect::Fire,
            text: "fn a() {}\n".to_owned(),
            config: Some("a = 1".to_owned()),
        };
        let page = render_rule_page(&FAKE, &[ex]);
        assert!(page.starts_with("<!-- GENERATED by frob v"));
        assert!(page.contains("# FAKE001: fake-rule"));
        assert!(page.contains("| severity (default) | error |"));
        assert!(page.contains("| fix | verify-commit |"));
        assert!(page.contains("| polarity | P+ |"));
        assert!(page.contains("| must_measure | false |"));
        assert!(page.contains("| version | 3 |"));
        assert!(page.contains("A fake rule.\n\nFix it."));
        assert!(page.contains("### Case / A #1 (fire)"));
        assert!(page.contains("```rust\nfn a() {}\n```"));
        assert!(page.is_ascii());
    }

    #[test]
    fn index_row_shows_polarity_and_must_measure() {
        let index = render_index(&[&FAKE]);
        assert!(index.contains("| Polarity | Must measure |"));
        assert!(
            index.contains("| verify-commit | P+ | false | A fake \\| rule. |"),
            "{index}"
        );
    }

    #[test]
    fn page_without_examples_has_no_examples_section() {
        assert!(!render_rule_page(&FAKE, &[]).contains("## Examples"));
    }

    #[test]
    fn fence_grows_past_inner_backticks() {
        assert_eq!(fence_for("a ``` b"), "````");
        assert_eq!(fence_for("plain"), "```");
    }

    #[test]
    fn index_groups_by_family_and_escapes() {
        let idx = render_index(&[&FAKE]);
        assert!(idx.contains("## FAKE"));
        assert!(idx.contains("[FAKE001](FAKE001.md)"));
        assert!(idx.contains("A fake \\| rule."));
    }
}
