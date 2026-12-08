//! Source (a), code side: `grimble:binds` directives in code comments (binding.md 2.1).

// frob:ticket 01M3Z71450ZE377RBK3EG1XSWC

use std::collections::BTreeMap;

use gob_directives::{Binding, ScanConfig, Scanner};
use gob_languages::Language;

use crate::code::Code;
use crate::eval::Output;
use crate::types::Reason;

/// A `grimble:binds` directive and the unit it attaches to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeDirective {
    /// The file the comment is in.
    pub file: String,
    /// Byte range of the directive text.
    pub range: (usize, usize),
    /// The symref text of the target unit (the module unit when the directive binds to the file).
    pub target: String,
    /// The operand: `design:node/cli` or a symref.
    pub operand: String,
    /// The `role=` attribute.
    pub role: Option<String>,
    /// The `via=` attribute.
    pub via: Option<String>,
}

/// True when `f` mentions `grimble:binds`. An adapter file keeps its text only then; an opaque
/// file of a code-like extension is re-read, since nothing else read it.
// frob:ticket 01M99N5NVV4SH15E2BJT6YKWE3
fn mentions_binds(f: &crate::code::CodeFile) -> bool {
    if f.text.is_some() {
        return true;
    }
    let data = crate::caps::is_data_ext(&f.path);
    f.is_opaque()
        && !data
        && Language::detect(&f.path).is_none()
        && f.source().is_some_and(|t| t.contains("grimble:binds"))
}

/// Files that mention `grimble:binds` but whose comments the directive scanner cannot read.
///
/// One path per extension (`(none)` for no extension), so a repository with many such files
/// reports once per kind. A file counts when its language has no comment syntax in
/// `gob_languages` (`Language::detect` finds none) or when it could not be read.
// frob:ticket 01M99N5NVV4SH15E2BJT6YKWE3
pub fn unscanned(code: &Code) -> BTreeMap<String, String> {
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    for f in code.files.iter().filter(|f| mentions_binds(f)) {
        if Language::detect(&f.path).is_some() && f.symbols().is_some() {
            continue;
        }
        let ext = f
            .path
            .rsplit_once('.')
            .map_or("(none)", |(_, e)| e)
            .to_ascii_lowercase();
        found.entry(ext).or_insert_with(|| f.path.clone());
    }
    found
}

/// One Unresolved per kind of file [`unscanned`] found: a `grimble:binds` there binds nothing.
// frob:ticket 01M99N5NVV4SH15E2BJT6YKWE3
pub fn report_unscanned(code: &Code, out: &mut Output) {
    for (ext, path) in unscanned(code) {
        tracing::warn!(path = %path, ext = %ext, "grimble:binds in a file with no comment scanner");
        out.unresolved(
            "SYS002",
            Reason::Fidelity,
            &format!(
                "`grimble:binds` is mentioned in a `.{ext}` file ({path}) whose comments cannot be scanned, so any binding it declares is not applied"
            ),
            &format!("directive/unscanned/{ext}"),
            Some((&path, (0, 0))),
        );
    }
}

/// Scan every file that mentions `grimble:binds` for its directives.
///
/// Comment syntax comes from `gob_languages::comment_spans`: Rust, Python, TypeScript and
/// JavaScript, C#, Markdown, TOML and the other languages `Language::detect` knows all yield
/// directives. A file with no known language is reported by [`report_unscanned`].
// frob:ticket 01M99N5NVV4SH15E2BJT6YKWE3
pub fn scan(code: &Code) -> Vec<CodeDirective> {
    let scanner = Scanner::new(&ScanConfig {
        namespaces: vec!["grimble".to_owned()],
        product: "grimble".to_owned(),
    });
    let mut out = Vec::new();
    for f in &code.files {
        let (Some(text), Some(folded)) = (&f.text, f.symbols()) else {
            continue;
        };
        let Some(lang) = Language::detect(&f.path) else {
            tracing::debug!(path = %f.path, "grimble:binds in a language with no comment scanner");
            continue;
        };
        let result = scanner.scan(lang, text, folded);
        for finding in &result.findings {
            tracing::debug!(path = %f.path, message = %finding.message, "directive scan finding");
        }
        for d in result.directives {
            if d.namespace != "grimble" || d.verb != "binds" {
                continue;
            }
            let Some(operand) = d.args.positional.first().map(|t| t.value.clone()) else {
                continue;
            };
            let target = match &d.bound {
                Binding::Symbol(s) => s.to_string(),
                Binding::File => f.path.clone(),
            };
            let range = (
                u32::from(d.span.range.start()) as usize,
                u32::from(d.span.range.end()) as usize,
            );
            out.push(CodeDirective {
                file: f.path.clone(),
                range,
                target,
                operand,
                role: d.args.get("role").map(|t| t.value.clone()),
                via: d.args.get("via").map(|t| t.value.clone()),
            });
        }
    }
    tracing::info!(directives = out.len(), "grimble:binds directives found");
    out
}
