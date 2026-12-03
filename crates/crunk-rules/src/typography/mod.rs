//! The typography judgments shared by TYPE002 and TYPE003 (port of `crunk/rules/_typography.py`):
//! reading a `font-family` stack, the stacks a project declares, and the numeric weight of a
//! `font-weight` value.

// frob:ticket 01M43ATBDWVSJBXP7TEQ6DBW3W

use std::collections::BTreeMap;

use crunk_spec::DesignSpec;

/// `normal` and `bold` resolve to fixed numeric weights.
const KEYWORD_WEIGHTS: &[(&str, i64)] = &[("normal", 400), ("bold", 700)];

/// Keywords with no fixed numeric weight: relative (`bolder`, `lighter`) or inherited. Exempt.
const EXEMPT_KEYWORDS: &[&str] = &[
    "bolder",
    "lighter",
    "inherit",
    "initial",
    "unset",
    "revert",
    "revert-layer",
];

/// A `font-family` value as lowercase, quote-stripped member names, empty members dropped.
pub fn split_family_stack(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|part| part.trim().trim_matches(['"', '\'']).to_lowercase())
        .filter(|part| !part.is_empty())
        .collect()
}

/// The named stacks TYPE002 checks against, lowercased: the declared `[typography.stacks]` when
/// there are any, else the single implicit stack of `families` (keyed `<families>`).
pub fn effective_stacks(spec: &DesignSpec) -> BTreeMap<String, Vec<String>> {
    let lowered = |members: &[String]| members.iter().map(|m| m.to_lowercase()).collect();
    if spec.typography.stacks.is_empty() {
        return BTreeMap::from([("<families>".to_owned(), lowered(&spec.typography.families))]);
    }
    spec.typography
        .stacks
        .iter()
        .map(|(name, members)| (name.clone(), lowered(members)))
        .collect()
}

/// What a `font-weight` value means for TYPE003.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    /// A numeric weight (`bold` is 700, `normal` 400).
    Numeric(i64),
    /// A relative or inherited keyword: nothing fixed to check.
    Exempt,
    /// Text that is not a weight (a `var()`, a number with a unit): skipped.
    Unparseable,
}

/// The weight `value` names.
pub fn weight_of(value: &str) -> Weight {
    let raw = value.trim().to_lowercase();
    if EXEMPT_KEYWORDS.contains(&raw.as_str()) {
        return Weight::Exempt;
    }
    if let Some((_, weight)) = KEYWORD_WEIGHTS.iter().find(|(keyword, _)| *keyword == raw) {
        return Weight::Numeric(*weight);
    }
    raw.parse::<i64>()
        .map_or(Weight::Unparseable, Weight::Numeric)
}

/// The byte ranges of the `{ ... }` bodies of every `@font-face` rule in `source`.
pub fn font_face_ranges(source: &str) -> Vec<(usize, usize)> {
    source
        .match_indices("@font-face")
        .filter_map(|(at, _)| {
            let open = source[at..].find('{')? + at;
            let close = source[open..].find('}')? + open;
            Some((open, close))
        })
        .collect()
}

/// True when `stack` is a lone CSS-wide keyword (`inherit`, `initial`, `unset`, `revert`,
/// `revert-layer`): it names no family, so there is no stack to judge.
pub fn is_css_wide(stack: &[String]) -> bool {
    matches!(stack, [only] if EXEMPT_KEYWORDS.contains(&only.as_str()) && !matches!(only.as_str(), "bolder" | "lighter"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-rules/src/typography/mod.rs::font_face_ranges
    #[test]
    fn font_face_ranges_cover_each_body_and_skip_an_unclosed_rule() {
        let css = "@font-face { font-family: A; } p { color: red; } @font-face { font-family: B; ";
        let ranges = font_face_ranges(css);
        assert_eq!(ranges.len(), 1);
        assert_eq!(&css[ranges[0].0..=ranges[0].1], "{ font-family: A; }");
    }

    // frob:tests crates/crunk-rules/src/typography/mod.rs::is_css_wide
    #[test]
    fn a_lone_css_wide_keyword_is_css_wide_and_a_family_or_weight_word_is_not() {
        let stack = |s: &str| vec![s.to_owned()];
        assert!(is_css_wide(&stack("inherit")));
        assert!(!is_css_wide(&stack("bolder")));
        assert!(!is_css_wide(&stack("Inter")));
        assert!(!is_css_wide(&["inherit".to_owned(), "serif".to_owned()]));
    }
}
