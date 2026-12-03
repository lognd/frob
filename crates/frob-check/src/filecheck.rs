//! frob's per-file checks: the obligation rules and the link-target side input of `DOC002`.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use frob_obligations::{Todo001, evaluate_file};
use gob_check::{CheckCtx, FileCheck, SharedCtx};
use gob_rules::{Finding, Rule, RuleMeta};
use gob_text::FileId;

use crate::product::Frob;

/// The obligation rules that work on one file: `TODO001`, `DOC001`, `DOC002`, `REF001`.
pub(crate) struct ObligationFileCheck;

/// True for markdown paths.
fn is_markdown(path: &str) -> bool {
    matches!(
        Path::new(path).extension().and_then(|e| e.to_str()),
        Some("md" | "markdown")
    )
}

/// `base_dir` joined with `rel`, normalized; `None` when it escapes the root.
fn normalize(base_dir: &Path, rel: &str) -> Option<PathBuf> {
    let joined = match rel.strip_prefix('/') {
        Some(root_rel) => PathBuf::from(root_rel),
        None => base_dir.join(rel),
    };
    let mut out = PathBuf::new();
    for comp in joined.components() {
        match comp {
            Component::Normal(p) => out.push(p),
            Component::ParentDir if !out.pop() => return None,
            _ => {}
        }
    }
    Some(out)
}

/// The longest link destination, in characters, that [`link_destinations`] reads; a longer one
/// names no path a filesystem could hold and is skipped, so a file of unclosed `](` cannot make
/// the scan quadratic.
const MAX_LINK_CHARS: usize = 4096;

/// Destinations of inline links (`](dest)`) written in `text`, over-approximated.
fn link_destinations(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(p) = rest.find("](") {
        rest = &rest[p + 2..];
        let body = rest.strip_prefix('<').unwrap_or(rest);
        let mut scanned = body.char_indices();
        let end = scanned
            .by_ref()
            .take(MAX_LINK_CHARS)
            .find(|(_, c)| matches!(c, ')' | '>') || c.is_whitespace())
            .map(|(i, _)| i);
        match end {
            Some(0) => {}
            Some(end) => out.push(&body[..end]),
            None if scanned.next().is_none() && !body.is_empty() => out.push(body),
            None => {}
        }
    }
    out
}

/// Digest of the state of every file a markdown file links to (`DOC002`'s side input).
///
/// A target contributes its content digest when walked, `dir` when it is a
/// directory of walked files, `disk` or `absent` otherwise (an excluded file
/// can still satisfy a link), `escape` when it leaves the repository.
pub(crate) fn link_target_digest(ctx: &SharedCtx<'_, Frob>, path: &str, text: &str) -> String {
    let base_dir = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
    let mut targets: BTreeSet<&str> = BTreeSet::new();
    for dest in link_destinations(text) {
        let no_query = dest.split('?').next().unwrap_or(dest);
        let target = no_query.split('#').next().unwrap_or(no_query);
        if target.is_empty() || target.contains("://") || target.starts_with("mailto:") {
            continue;
        }
        targets.insert(target);
    }
    // One state per distinct target: a file repeating a link does not repeat its filesystem probe.
    let mut parts: Vec<String> = Vec::new();
    for target in targets {
        let state = match normalize(base_dir, target) {
            None => "escape".to_owned(),
            Some(p) => {
                let rel = gob_path::forward_slashes(&p);
                if let Some(d) = ctx.digest_of(&rel) {
                    format!("file:{d}")
                } else if ctx.has_dir(&rel) {
                    "dir".to_owned()
                } else if ctx.root.join(&p).exists() {
                    "disk".to_owned()
                } else {
                    "absent".to_owned()
                }
            }
        };
        parts.push(format!("{target}={state}"));
    }
    blake3::hash(parts.join("\n").as_bytes())
        .to_hex()
        .to_string()
}

impl FileCheck<Frob> for ObligationFileCheck {
    // frob:ticket 01M3ZX86MA30ABW915Z943BQYB
    fn rules(&self) -> Vec<&'static RuleMeta> {
        vec![
            Todo001.meta(),
            frob_obligations::Doc001.meta(),
            frob_obligations::Doc002.meta(),
            frob_obligations::Ref001.meta(),
            frob_obligations::Tick006.meta(),
        ]
    }

    // frob:ticket 01M43KP0RXKB1DJA8KGJTV288R
    fn applies(&self, ctx: &SharedCtx<'_, Frob>, path: &str) -> bool {
        ctx.product.roles.role(path).scans_directives()
            && (ctx.product.obligation_paths.contains(path)
                || ctx.product.file_info.contains_key(path))
    }

    fn examines(&self, ctx: &SharedCtx<'_, Frob>, rule: &RuleMeta, _path: &str) -> bool {
        // REF001 resolves ticket references against the ledger; without one it examines nothing.
        rule.id != "REF001" || ctx.product.has_ledger
    }

    fn side_input(
        &self,
        ctx: &SharedCtx<'_, Frob>,
        rule: &RuleMeta,
        path: &str,
        text: &str,
    ) -> String {
        match rule.id {
            // REF001 reads the ledger only through the references the file makes that are not open or terminal.
            "REF001" => ctx
                .product
                .ref_unsettled
                .get(path)
                .cloned()
                .unwrap_or_default(),
            // TICK006 classifies ticket-branch paths against the ledger only for texts that mention `.md`.
            "TICK006" if frob_obligations::tick006_reads_ledger(text) => {
                ctx.product.ledger_tip.clone()
            }
            "DOC002" if is_markdown(path) => link_target_digest(ctx, path, text),
            _ => String::new(),
        }
    }

    fn side_input_needs_text(&self, rule: &RuleMeta) -> bool {
        matches!(rule.id, "DOC002" | "TICK006")
    }

    fn check(
        &self,
        ctx: &CheckCtx<'_, Frob>,
        file: FileId,
        path: &str,
        text: &str,
    ) -> Vec<Finding> {
        evaluate_file(&ctx.inputs.obligations_for(file), file, path, text)
    }
}

/// The checks every run carries before the caller's extras.
pub(crate) fn builtin_checks() -> Vec<Arc<dyn FileCheck<Frob>>> {
    vec![Arc::new(ObligationFileCheck)]
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-check/src/filecheck.rs::link_target_digest
    #[test]
    fn link_destinations_reads_each_destination_and_stops_at_its_end() {
        let got = link_destinations("[a](x.md) [b](<y z.md>) [c](d.md \"t\") ]( ](");
        assert_eq!(got, vec!["x.md", "y", "d.md"]);
    }

    // frob:tests crates/frob-check/src/filecheck.rs::link_target_digest
    #[test]
    fn a_destination_past_the_cap_is_skipped_and_the_rest_still_read() {
        let long = "a".repeat(MAX_LINK_CHARS + 1);
        let text = format!("[x]({long}) [y](ok.md)");
        assert_eq!(link_destinations(&text), vec!["ok.md"]);
    }

    // frob:tests crates/frob-check/src/filecheck.rs::link_target_digest
    #[test]
    fn a_run_of_unclosed_destinations_stays_bounded_and_within_the_cap() {
        let unclosed = "](".repeat(10_000);
        let all = link_destinations(&unclosed);
        assert!(all.len() < 5_000, "{}", all.len());
        assert!(all.iter().all(|d| d.len() <= MAX_LINK_CHARS));
    }

    // frob:tests crates/frob-check/src/filecheck.rs::link_target_digest
    #[test]
    fn a_trailing_unclosed_destination_within_the_cap_is_kept() {
        assert_eq!(link_destinations("[x](tail.md"), vec!["tail.md"]);
    }
}
