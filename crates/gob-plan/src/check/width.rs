//! GRL025: a rule whose joins are wider than the pack cap (docs/design/shared/grl-v2/03-core.md
//! section 4.2 and decision D8). A closure without `within` stays GRL010.

use gob_text::{Span, TextRange};

use super::cost::{PACK_WIDTH_CAP, cost_of, over_width_cap};
use super::{Code, Diagnostic};
use crate::grl::ast::{HeaderKind, Rule};

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The width diagnostic of `rule`, if its width breaks the cap its `allow_width` allows.
pub(super) fn check_rule(rule: &Rule) -> Vec<Diagnostic> {
    let cost = cost_of(rule);
    let allow = allow_width(rule);
    if !over_width_cap(&cost, allow.map(|(n, _)| n)) {
        return Vec::new();
    }
    let head = Span::new(
        rule.id.span.file,
        TextRange::new(rule.span.range.start(), rule.slug.span.range.end()),
    );
    let d = Diagnostic::new(
        Code::Grl025,
        format!(
            "`{}` joins {} things at once; the most a pack rule may join is {}",
            rule.id.text,
            cost.width,
            allow.map_or(PACK_WIDTH_CAP, |(n, _)| n.max(PACK_WIDTH_CAP))
        ),
        head,
        "too wide",
    )
    .with_note(format!("cost class {}, width {}", cost.class.as_str(), cost.width))
    .with_help(format!(
        "name the middle of the join with a `def`, split the rule in two, or raise the cap for this rule with `allow_width {}`",
        cost.width
    ));
    vec![d]
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The rule's `allow_width` header: the number and its span.
fn allow_width(rule: &Rule) -> Option<(usize, Span)> {
    rule.headers.iter().find_map(|h| match &h.node {
        HeaderKind::AllowWidth(n) => Some((usize::try_from(*n).unwrap_or(usize::MAX), h.span)),
        _ => None,
    })
}
