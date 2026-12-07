//! TYPE002: a `font-family` stack that is not a prefix of any declared stack (port of
//! `crunk/rules/_typography.py` `type002`).
//!
//! The stack is compared case-insensitively and quote-stripped with every declared
//! `[typography.stacks]` entry (the single implicit stack of `families` when none is declared). A
//! declaration whose value holds a `var()` is conformant by construction, as in Python, even
//! when literals follow it. Not fixable: choosing a replacement stack is a design decision.

// frob:ticket 01M43ATBDWVSJBXP7TEQ6DBW3W
// frob:ticket 01M97DS13NM2SBWMA1N32NBR18

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::{CrunkHost, missing_inputs};
use crate::sheets::{examined_sheets, site_path};
use crate::typography::{effective_stacks, font_face_ranges, is_css_wide, split_family_stack};

/// A `font-family` stack that is not a prefix of any declared stack.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "TYPE002",
    slug = "font-family-off-stack",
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
pub struct Type002;

/// Whether `at` falls inside one of the `@font-face` bodies in `faces` (source order, so
/// non-overlapping and sorted by start).
fn in_font_face(faces: &[(usize, usize)], at: usize) -> bool {
    let before = faces.partition_point(|(from, _)| *from <= at);
    before
        .checked_sub(1)
        .and_then(|i| faces.get(i))
        .is_some_and(|(from, to)| (*from..*to).contains(&at))
}

// frob:ticket 01M97DS13NM2SBWMA1N32NBR18
/// The declared stacks as the author wrote them: each named stack's members, and for the single
/// implicit stack (keyed `<families>`) just its members, never the internal key.
fn declared_stacks(stacks: &std::collections::BTreeMap<String, Vec<String>>) -> Vec<String> {
    stacks
        .iter()
        .map(|(name, members)| {
            if name == "<families>" {
                format!("{members:?}")
            } else {
                format!("{name} {members:?}")
            }
        })
        .collect()
}

impl<P: ?Sized + CrunkHost> RepoRule<P> for Type002 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let (Some(spec), Some(styles)) = (host.spec(), host.styles()) else {
            return;
        };
        let stacks = effective_stacks(spec);
        for sheet in &styles.sheets {
            let path = site_path(spec, &sheet.path);
            let faces = font_face_ranges(&sheet.source);
            let families = sheet
                .declarations
                .iter()
                .filter(|d| d.prop == "font-family")
                .filter(|d| !in_font_face(&faces, d.span.0));
            for decl in families.filter(|d| d.var_refs.is_empty()) {
                let stack = split_family_stack(&decl.value);
                if is_css_wide(&stack) {
                    continue;
                }
                if stacks.values().any(|declared| declared.starts_with(&stack)) {
                    continue;
                }
                let names = declared_stacks(&stacks);
                tracing::debug!(%path, prop = %decl.prop, "TYPE002: undeclared font stack");
                out.fire_in(
                    &path,
                    decl.span.0,
                    format!(
                        "font-family stack {stack:?} is not a prefix of any declared stack ({})",
                        names.join("; ")
                    ),
                );
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for Type002 {
    fn subjects(&self, host: &P) -> usize {
        host.styles().map_or(0, examined_sheets)
    }
}

#[cfg(test)]
mod tests {
    use super::in_font_face;

    // frob:tests crates/crunk-rules/src/rules/type002.rs::in_font_face
    #[test]
    fn in_font_face_is_true_only_inside_a_body() {
        let faces = [(10, 20), (40, 50)];
        let inside: Vec<bool> = [5, 10, 19, 20, 30, 45, 50, 60]
            .iter()
            .map(|at| in_font_face(&faces, *at))
            .collect();
        assert_eq!(
            inside,
            [false, true, true, false, false, true, false, false]
        );
        assert!(!in_font_face(&[], 3));
    }
}
