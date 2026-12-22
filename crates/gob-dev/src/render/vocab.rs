//! `docs/reference/vocabulary.md`: the cheat sheet of every grimble and GRL word, grouped by concept.

// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
use std::fmt::Write as _;
use std::path::Path;

use super::md_header;
use crate::files::GenFile;
use crate::vocab::{Row, VocabError, rows};

/// Repo-relative path of the cheat sheet.
pub const PATH: &str = "docs/reference/vocabulary.md";

/// The cheat sheet for `rows`.
pub fn render(rows: &[Row]) -> String {
    let mut out = md_header("vocab");
    out.push_str(
        "\n# Vocabulary cheat sheet\n\n\
Every word of grimble (`.grmb`) and of GRL (`.grl`), one row each, grouped by concept. The rows are \
read from the tables the parser and the GRL engine use, never written by hand; the drift tests in \
`crates/gob-dev/tests/it/vocab_drift.rs` fail on a code word with no doc row, on a non-planned doc \
row with no code, and on a defined word that no fixture or pack uses.\n\n\
Start with `grimble tutorial`; the full language reference is \
[LANGUAGE.md](../design/grimble/LANGUAGE.md) and the GRL one is [catalog.md](grl/catalog.md). \
Not covered yet (follow-up tickets): rule ids, reason words, units, channels and the symbol tables.\n",
    );
    let mut group = "";
    for r in rows {
        if r.concept_group != group {
            group = &r.concept_group;
            let _ = write!(
                out,
                "\n## {group}\n\n| Word | Kind | Status | Owner | Documented in |\n|---|---|---|---|---|\n"
            );
        }
        let doc = if r.doc_anchor.is_empty() {
            "-".to_owned()
        } else {
            let path = r.doc_anchor.trim_start_matches("docs/");
            let name = path.split('#').next().unwrap_or(path);
            let name = name.rsplit('/').next().unwrap_or(name);
            format!("[{name}](../{path})")
        };
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} | {} |",
            r.word,
            r.kind.name(),
            r.status.name(),
            r.owner_crate,
            doc
        );
    }
    out
}

/// The cheat sheet as a generated file.
///
/// # Errors
/// [`VocabError`] when the language page is unreadable.
pub fn generate(root: &Path) -> Result<Vec<GenFile>, VocabError> {
    Ok(vec![GenFile {
        path: PATH.to_owned(),
        content: render(&rows(root)?),
    }])
}
