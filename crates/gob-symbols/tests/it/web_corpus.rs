//! The web conformance corpus: one fixture directory per web language (`ts`, `tsx`, `js`, `jsx`,
//! `css`, `html`) with expected symbols, imports, markup, style and digests, plus the capability
//! matrix rows and the generated languages page (docs/design/shared/code-model.md section 13.5, code-model.md
//! section 3, D96, D101). Regenerate expectations with `WEB_CORPUS_UPDATE=1`.

// frob:ticket 01M47QKW1R6KY7K1H6N4M1BX5H

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use gob_ir::const_value::{ConstValue, Value};
use gob_ir::{Model, markup, style};
use gob_symbols::{SymbolGraph, adapter_for_path, fidelity_report, fold_file, languages_page};
use gob_walk::{Digest, FileEntry, LanguageHint};

/// Web language directory, an extension it holds, and the adapter language that must claim it.
const WEB: [(&str, &str, &str); 6] = [
    ("ts", "ts", "typescript"),
    ("tsx", "tsx", "typescript"),
    ("js", "js", "typescript"),
    ("jsx", "jsx", "typescript"),
    ("css", "css", "css"),
    ("html", "html", "html"),
];

fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/web")
}

fn entry(path: &str, text: &str) -> FileEntry {
    FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    }
}

/// Rewrite the expectation at `path` with `actual` and echo it for remote runs.
#[allow(
    clippy::print_stdout,
    reason = "the update mode echoes files so a remote run can be copied back"
)]
fn store_expectation(path: &Path, actual: &str) {
    std::fs::write(path, actual).expect("write expectation");
    // Also echoed so a remote run (goway) can be copied back by hand.
    println!(
        "@@@FILE {}\n{actual}@@@END",
        gob_path::Shown::with_home(path, None)
    );
}

/// Compares `actual` with the expectation file, rewriting it when `WEB_CORPUS_UPDATE` is set.
fn expect_file(path: &Path, actual: &str) {
    if std::env::var_os("WEB_CORPUS_UPDATE").is_some() {
        store_expectation(path, actual);
        return;
    }
    let want = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        want == actual,
        "{} differs; actual output follows\n-----\n{actual}\n-----",
        gob_path::Shown::with_home(path, None)
    );
}

fn show_value(v: &ConstValue) -> String {
    match v {
        ConstValue::Known(Value::Str(s)) => format!("{s:?}"),
        ConstValue::Known(Value::Bool(b)) => b.to_string(),
        ConstValue::Unknown => "?".to_owned(),
        other => format!("{other:?}"),
    }
}

fn render_markup(model: &Model, out: &mut String) {
    for e in markup::elements(model) {
        let attrs: Vec<String> = e
            .attributes
            .iter()
            .map(|a| match &a.name {
                Some(n) => format!("{n}={}", show_value(&markup::attribute_value(model, a))),
                None => "...spread".to_owned(),
            })
            .collect();
        writeln!(
            out,
            "element {} {:?} [{}] children={}",
            e.tag.as_deref().unwrap_or("?"),
            e.kind,
            attrs.join(" "),
            e.children.len()
        )
        .ok();
    }
}

fn render_style(model: &Model, out: &mut String) {
    for r in style::style_rules(model) {
        writeln!(out, "rule {}", r.selector).ok();
    }
    for a in style::at_rules(model) {
        writeln!(out, "at-rule @{} {}", a.name, a.prelude).ok();
    }
    for d in style::declarations(model) {
        writeln!(out, "declaration {}: {}", d.property, d.raw).ok();
    }
    for c in style::custom_properties(model) {
        writeln!(out, "custom-property {}: {}", c.name, c.raw).ok();
    }
    for v in style::var_refs(model) {
        writeln!(out, "var {} {:?}", v.name, v.status).ok();
    }
}

/// Renders every source file of one fixture directory: file facts, symbols, edges, markup, style.
fn render_dir(lang_dir: &str) -> String {
    let dir = corpus().join(lang_dir);
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("fixture dir")
        .flatten()
        .map(|e| gob_path::Shown::with_home(std::path::Path::new(&e.file_name()), None).to_string())
        .filter(|n| n != "expected.txt")
        .collect();
    names.sort();
    assert!(!names.is_empty(), "{lang_dir} has no fixtures");
    let mut folded = Vec::new();
    for n in &names {
        let text = std::fs::read_to_string(dir.join(n)).expect("read fixture");
        let path = format!("web/{lang_dir}/{n}");
        folded.push((
            path.clone(),
            fold_file(&entry(&path, &text), &text).expect("fold"),
        ));
    }
    let models: Vec<Model> = folded
        .iter()
        .map(|(_, f)| Model::new(f.term.clone(), f.scopes.clone()))
        .collect();
    let graph = SymbolGraph::from_files(folded.iter().map(|(_, f)| f.file.clone()).collect());
    let mut out = String::new();
    for ((path, f), model) in folded.iter().zip(&models) {
        writeln!(
            out,
            "== {path} ==\nlanguage {} fidelity {} status {:?} digest {}",
            f.file.language, f.file.fidelity, f.file.parse_status, f.file.file_digest
        )
        .ok();
        writeln!(out, "-- symbols --").ok();
        for s in &f.file.symbols {
            writeln!(out, "{} {:?} {:?}", s.symref, s.kind, s.visibility).ok();
        }
        writeln!(out, "-- edges --").ok();
        for e in graph
            .edges_with_status()
            .iter()
            .filter(|e| e.from.path() == path.as_str())
        {
            let to =
                e.to.as_ref()
                    .map_or_else(|| "?".to_owned(), ToString::to_string);
            writeln!(
                out,
                "{:?} {} -> {to} {:?} {:?} {:?}",
                e.kind, e.from, e.status, e.reason, e.name
            )
            .ok();
        }
        writeln!(out, "-- markup --").ok();
        render_markup(model, &mut out);
        writeln!(out, "-- style --").ok();
        render_style(model, &mut out);
    }
    out
}

// frob:tests crates/gob-symbols/src/registry.rs::fidelity_report
#[test]
fn every_web_language_has_a_conformance_fixture_directory_matching_its_snapshot() {
    for (dir, ext, language) in WEB {
        let sample = format!("web/{dir}/x.{ext}");
        assert_eq!(
            adapter_for_path(&sample).map(gob_symbols::Adapter::language),
            Some(language),
            "{ext} is claimed by {language}"
        );
        expect_file(&corpus().join(dir).join("expected.txt"), &render_dir(dir));
    }
}

/// The matrix rows of the six web extensions: language, fidelity and every capability cell.
fn render_matrix() -> String {
    let report = fidelity_report();
    let mut out = String::new();
    for (_, ext, language) in WEB {
        let row = report
            .iter()
            .find(|r| r.language == language && r.extensions.contains(&ext))
            .unwrap_or_else(|| panic!("no matrix row claims .{ext}"));
        let cells: Vec<String> = row
            .capabilities
            .iter()
            .map(|(c, p)| format!("{}={}({})", c.name(), p.cell(), p.label()))
            .collect();
        writeln!(
            out,
            ".{ext} {language} {} {}",
            row.fidelity,
            cells.join(" ")
        )
        .ok();
    }
    out
}

// frob:tests crates/gob-caps/src/capability.rs::Precision.cell
#[test]
fn the_capability_matrix_cells_of_every_web_extension_match_the_snapshot() {
    expect_file(&corpus().join("matrix.txt"), &render_matrix());
}

// frob:tests crates/gob-symbols/src/languages_page.rs::languages_page
#[test]
fn the_generated_languages_page_lists_every_web_extension() {
    let page = languages_page();
    for (_, ext, language) in WEB {
        assert!(
            page.contains(&format!("| `.{ext}` | {language} |")),
            ".{ext} row missing"
        );
    }
    // Equality with docs/reference/languages.md is checked by `gob-dev gen all --check`, where the
    // adapter feature set is the whole workspace.
}

// frob:ticket 01M9GMH3YGY83QZM9W7QB2P78J
// frob:tests crates/gob-symbols/src/languages_page.rs::languages_page
#[test]
fn the_generated_languages_page_carries_the_support_matrix() {
    let page = languages_page();
    assert!(page.contains("## Support matrix"));
    assert!(page.contains("| Go, Java, C, C++ | no |"));
}

/// Fixtures that contain markup and style, with the path that selects each adapter.
const MARKUP_STYLE_FIXTURES: [(&str, &str, &str); 6] = [
    (
        "a.tsx",
        "export const A = () => <div style={{ color: 'red' }}>hi</div>;\n",
        "typescript",
    ),
    (
        "a.jsx",
        "export const A = () => <p style={{ margin: 0 }}>hi</p>;\n",
        "typescript",
    ),
    (
        "a.html",
        "<style>p { color: red; }</style><p style=\"margin: 0\">hi</p>\n",
        "html",
    ),
    ("a.css", "p { color: red; }\n", "css"),
    (
        "a.md",
        "# T\n\n<div style=\"color: red\">hi</div>\n\n<p>x</p>\n",
        "markdown",
    ),
    (
        "a.py",
        "def f():\n    return '<div style=\"color: red\"></div>'\n",
        "python",
    ),
];

// frob:tests crates/gob-symbols/src/lang.rs::lang_of_tag
#[test]
fn markup_and_style_terms_appear_iff_the_matrix_cell_is_provided() {
    use gob_caps::{Capability, precision};
    for (path, text, language) in MARKUP_STYLE_FIXTURES {
        let f = fold_file(&entry(path, text), text).expect("fold");
        let model = Model::new(f.term.clone(), f.scopes.clone());
        let lang = gob_symbols::lang_of_tag(language).expect("language maps");
        let has_markup = !markup::elements(&model).is_empty();
        let has_style =
            !style::declarations(&model).is_empty() || !style::style_rules(&model).is_empty();
        assert_eq!(
            has_markup,
            precision(lang, Capability::Markup).is_provided(),
            "{path}: markup terms vs the matrix cell"
        );
        assert_eq!(
            has_style,
            precision(lang, Capability::Style).is_provided(),
            "{path}: style terms vs the matrix cell"
        );
    }
}
