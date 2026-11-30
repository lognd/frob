//! A11Y002: the headings of a scene document skip a level (an `h2` followed by an `h4`) or there is more than one `h1`. Off when the project has no scene documents.

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::{CrunkHost, missing_scene_doc_inputs, scene_doc_subjects};

/// A heading out of order.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "A11Y002",
    slug = "heading-order-broken",
    severity = Error,
    polarity = Pplus,
    must_measure = true,
    scope = Repo,
    fix = Manual,
    applies = universal(needs = [Style], min_fidelity = F1),
    host = CrunkHost,
    version = 1,
    since = "0.532.0",
)]
pub struct A11y002;

/// The level of an `h1` to `h6` tag, `None` for any other tag.
fn level(tag: &str) -> Option<u8> {
    let tag = tag.to_ascii_lowercase();
    let digit = tag.strip_prefix('h')?;
    match digit.as_bytes() {
        [d @ b'1'..=b'6'] => Some(d - b'0'),
        _ => None,
    }
}

impl<P: ?Sized + CrunkHost> RepoRule<P> for A11y002 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let Some(facts) = host.scene_docs() else {
            return;
        };
        for file in &facts.files {
            let mut previous: Option<u8> = None;
            let mut h1_seen = false;
            for el in &file.doc.elements {
                let Some(now) = level(&el.tag) else {
                    continue;
                };
                let label = file.element_label(el.offset);
                if now == 1 && h1_seen {
                    tracing::debug!(path = %file.path, "A11Y002: second h1");
                    out.fire_in(
                        &file.path,
                        el.offset,
                        format!(
                            "{label} (line {}) is a second <h1>; a page has one top-level heading",
                            el.line
                        ),
                    );
                }
                if let Some(before) = previous.filter(|b| now > b + 1) {
                    tracing::debug!(path = %file.path, before, now, "A11Y002: skipped level");
                    out.fire_in(
                        &file.path,
                        el.offset,
                        format!(
                            "{label} (line {}) is an <h{now}> straight after an <h{before}>, skipping a heading level",
                            el.line
                        ),
                    );
                }
                h1_seen |= now == 1;
                previous = Some(now);
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_scene_doc_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for A11y002 {
    fn subjects(&self, host: &P) -> usize {
        scene_doc_subjects(host)
    }
}
