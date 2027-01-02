//! `grimble fmt`: the alpha-normal printer (grmb-spec 9.3).

// frob:ticket 01M3Z713VGKF4Z0JJ3263XJMC3

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::ast::{Entity, EntityKind, FileStatus, Header, Item, ModuleKind, ParsedFile};
use crate::lex::CommentKind;
use crate::span::Span;
use crate::text::{clause_sort_key, clause_text, exception_text, quote};

/// Why a file was not formatted.
#[derive(Clone, PartialEq, Eq, Debug, thiserror::Error)]
pub enum FmtError {
    /// The file holds a `hole`, is opaque or is refused: fmt never rewrites it (9.3 item 6).
    #[error("{path}: not rewritten, {reason}")]
    Damaged {
        /// The file.
        path: String,
        /// The first problem.
        reason: String,
        /// Where the first problem is, when it has a span.
        span: Option<Span>,
    },
}

/// The column past which a line is wrapped (grmb-spec 2.5).
pub const WRAP_COLUMN: usize = 100;

/// Formats one file; `Err` when it holds a hole (a syntax error is never "formatted away").
///
/// # Errors
///
/// [`FmtError::Damaged`] when the file has a hole, is opaque or was refused.
pub fn format_file(file: &ParsedFile) -> Result<String, FmtError> {
    if file.is_damaged() {
        let first = file.diags.first();
        let reason = match (&file.status, first) {
            (FileStatus::Parsed, Some(d)) => format!("hole at bytes {}: {}", d.span, d.message),
            (FileStatus::Parsed, None) => "the file contains a hole".to_owned(),
            (s, _) => format!("the file is {s:?}"),
        };
        tracing::info!(path = %file.path, %reason, "fmt refused");
        return Err(FmtError::Damaged {
            path: file.path.clone(),
            reason,
            span: first.map(|d| d.span),
        });
    }
    let mut p = Printer {
        f: file,
        out: String::new(),
        pinned: BTreeSet::new(),
        arm_of: None,
    };
    p.file();
    tracing::debug!(path = %file.path, bytes = p.out.len(), "formatted");
    Ok(p.out)
}

mod order;
mod plan;
pub(crate) use plan::policy_text;

struct Printer<'a> {
    f: &'a ParsedFile,
    out: String,
    /// Floating comments (grmb-spec 9.3 item 5): printed at their slot, never with their item.
    pinned: BTreeSet<usize>,
    /// The step whose body is being printed: its evidence prints arm-first (language v3).
    arm_of: Option<crate::ast::RefPath>,
}

/// The canonical one-line text of a ceiling item.
fn ceiling_text(c: &crate::ast::Ceiling) -> String {
    let atoms: Vec<String> = c.forbids.iter().map(crate::ast::Atom::written).collect();
    format!(
        "ceiling {} {{ never uses {}; }}",
        c.level.text,
        atoms.join(", ")
    )
}

/// Wraps `line` after `|`, `&` or `,` (outside strings) so no line passes [`WRAP_COLUMN`].
fn wrap(line: &str, indent: usize) -> String {
    if line.chars().count() <= WRAP_COLUMN {
        return line.to_owned();
    }
    let chars: Vec<char> = line.chars().collect();
    let mut breaks = Vec::new();
    let mut in_str = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_str {
            if c == '\\' {
                i += 1;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
        } else if matches!(c, '|' | '&' | ',') && chars.get(i + 1) == Some(&' ') {
            breaks.push(i + 2);
        }
        i += 1;
    }
    let cont = " ".repeat(indent + 4);
    let mut out = String::new();
    let mut start = 0;
    let mut width_base = 0;
    while chars.len() - start + width_base > WRAP_COLUMN {
        let limit = start + WRAP_COLUMN - width_base;
        // `breaks` ascends: binary-search the last one within the limit instead of scanning
        let upto = breaks.partition_point(|&b| b <= limit);
        let Some(&b) = breaks[..upto].last().filter(|&&b| b > start) else {
            break;
        };
        out.extend(&chars[start..b]);
        while out.ends_with(' ') {
            out.pop();
        }
        out.push('\n');
        out.push_str(&cont);
        start = b;
        width_base = indent + 4;
    }
    out.extend(&chars[start..]);
    out
}

impl Printer<'_> {
    fn line(&mut self, indent: usize, text: &str) {
        let full = format!("{}{text}", " ".repeat(indent));
        self.out.push_str(&wrap(&full, indent));
        self.out.push('\n');
    }

    /// The leading floating banner of a target: the comments of `ids` up to the last one that
    /// is followed by a blank line before the next comment or the target at `start`.
    fn floating_prefix(&self, ids: &[usize], start: usize) -> Vec<usize> {
        let mut last = None;
        for (n, &i) in ids.iter().enumerate() {
            let c = &self.f.comments[i];
            if c.kind == CommentKind::Doc || c.span.end > start {
                break;
            }
            let next = ids
                .get(n + 1)
                .map_or(start, |&j| self.f.comments[j].span.start.min(start));
            let blank = self
                .f
                .text
                .get(c.span.end..next)
                .is_some_and(|gap| gap.matches('\n').count() >= 2);
            if blank {
                last = Some(n);
            }
        }
        last.map_or_else(Vec::new, |n| ids[..=n].to_vec())
    }

    /// Pins the floating banners of `targets` (id, start byte) to their source slot (their
    /// index in `targets`), marks them as not travelling with their target, and returns them.
    fn pin_banners(&mut self, targets: &[(usize, usize)]) -> BTreeMap<usize, Vec<usize>> {
        let mut slots: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (slot, &(id, start)) in targets.iter().enumerate() {
            let banner = self.floating_prefix(self.f.attachments.of(id), start);
            if banner.is_empty() {
                continue;
            }
            tracing::debug!(id, slot, comments = banner.len(), "pinned floating comment");
            self.pinned.extend(banner.iter().copied());
            slots.entry(slot).or_default().extend(banner);
        }
        slots
    }

    /// Prints a floating banner followed by the blank line that keeps it floating.
    fn banner(&mut self, ids: &[usize], indent: usize) {
        self.write_comments(ids, indent);
        self.out.push('\n');
    }

    fn comments(&mut self, ids: &[usize], indent: usize) {
        let own: Vec<usize> = ids
            .iter()
            .copied()
            .filter(|i| !self.pinned.contains(i))
            .collect();
        self.write_comments(&own, indent);
    }

    fn write_comments(&mut self, ids: &[usize], indent: usize) {
        let text = self.comment_block(ids, indent);
        self.out.push_str(&text);
    }

    /// The printed lines of comments `ids` at `indent`: plain comments first, then doc comments.
    fn comment_block(&self, ids: &[usize], indent: usize) -> String {
        let pad = " ".repeat(indent);
        let mut out = String::new();
        for &i in ids {
            let c = &self.f.comments[i];
            if c.kind != CommentKind::Doc {
                out.push_str(&pad);
                out.push_str(&c.text);
                out.push('\n');
            }
        }
        for &i in ids {
            let c = &self.f.comments[i];
            if c.kind == CommentKind::Doc {
                out.push_str(&pad);
                let t = c.doc_text();
                if t.is_empty() {
                    out.push_str("///");
                } else {
                    out.push_str("/// ");
                    out.push_str(t);
                }
                out.push('\n');
            }
        }
        out
    }

    /// The comments attached to target `id`, printed at `indent`, minus the pinned banners.
    fn lead_comments(&self, id: usize, indent: usize) -> String {
        let own: Vec<usize> = self
            .f
            .attachments
            .of(id)
            .iter()
            .copied()
            .filter(|i| !self.pinned.contains(i))
            .collect();
        self.comment_block(&own, indent)
    }

    fn file(&mut self) {
        let f = self.f;
        self.comments(&f.attachments.file, 0);
        if let Some(v) = &f.version {
            self.line(0, &format!("grimble = {};", quote(&v.value)));
        }
        if let Some(m) = &f.module {
            self.comments(f.attachments.of(m.id), 0);
            let text = match m.kind {
                ModuleKind::Module => format!("module {};", m.name.written()),
                ModuleKind::PartOf => format!("part of {};", m.name.written()),
            };
            self.line(0, &text);
        }
        let items: Vec<&Item> = f.items.iter().collect();
        self.items(&items, 0, true);
    }

    // frob:ticket 01MA2YSP89QF77NVD780NTVW0K
    fn items(&mut self, all: &[&Item], indent: usize, top: bool) {
        // impls that print inside their step take no slot, so slots agree before and after
        let regroup = plan::Regroup::new(self.f, all);
        let items: Vec<&Item> = all
            .iter()
            .copied()
            .filter(|i| !regroup.is_absorbed(i))
            .collect();
        let keys = order::keys(&items);
        let mut at: Vec<usize> = (0..items.len()).collect();
        at.sort_by(|&a, &b| keys[a].cmp(&keys[b]));
        let sorted: Vec<&Item> = at.iter().map(|&i| items[i]).collect();
        let anchors: Vec<(usize, usize)> = items.iter().map(|i| (i.id(), i.span().start)).collect();
        let mut banners = self.pin_banners(&anchors);
        let mut prev_include = false;
        let mut n = 0;
        while n < sorted.len() {
            let is_include = matches!(sorted[n], Item::Include(_));
            let banner = banners.remove(&n);
            if (top || n > 0) && (banner.is_some() || !(prev_include && is_include)) {
                self.out.push('\n');
            }
            prev_include = is_include;
            if let Some(b) = banner {
                self.banner(&b, indent);
            }
            n += self.item_at(&sorted[n..], n, &banners, &regroup, indent);
        }
    }

    /// Prints the item at the head of `rest` (a step group takes the steps that follow it too) and
    /// returns how many items it used.
    // frob:ticket 01MA2YSP89QF77NVD780NTVW0K
    fn item_at(
        &mut self,
        rest: &[&Item],
        base: usize,
        banners: &BTreeMap<usize, Vec<usize>>,
        regroup: &plan::Regroup<'_>,
        indent: usize,
    ) -> usize {
        let first = rest[0];
        if let Some(owner) = regroup.group_owner(first) {
            let mut members = vec![first];
            // a floating banner pinned to a later step starts a group of its own
            // (banners are keyed by sorted position, `base` is that of `rest[0]`)
            while let Some(next) = rest.get(members.len())
                && regroup.group_owner(next).as_ref() == Some(&owner)
                && !banners.contains_key(&(base + members.len()))
            {
                members.push(next);
            }
            self.step_group(&owner, &members, regroup, indent);
            return members.len();
        }
        if let Item::Plan(p) = first
            && let crate::plan::PlanItem::Step(s) = &**p
        {
            self.step_decl(s, &format!("step {}", s.target.written()), regroup, indent);
            return 1;
        }
        self.item(first, indent);
        1
    }

    // frob:ticket 01MAN76VDAR02EM75NCR67PVHD
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn item(&mut self, item: &Item, indent: usize) {
        match item {
            Item::Include(inc) => {
                self.comments(self.f.attachments.of(inc.id), indent);
                let word = if inc.spelled_include {
                    "include"
                } else {
                    "use"
                };
                let mut t = format!("{word} {}", quote(&inc.path.value));
                if let Some(m) = &inc.mount {
                    write!(t, " as {}", m.written()).ok();
                }
                if inc.outside {
                    t.push_str(" outside");
                }
                t.push(';');
                self.line(indent, &t);
            }
            Item::Entity(e) => self.entity(e, indent),
            Item::Exception(t) => {
                self.comments(self.f.attachments.of(t.id), indent);
                self.line(indent, &format!("{};", exception_text(&t.exception)));
            }
            Item::Interface(i) => {
                self.comments(self.f.attachments.of(i.id), indent);
                self.line(indent, &i.head());
                for m in &i.members {
                    self.line(indent + 2, &m.written());
                }
                self.line(indent, "}");
            }
            Item::Declare(d) => {
                self.comments(self.f.attachments.of(d.id), indent);
                self.line(indent, &d.written());
            }
            Item::Fail(f) => {
                self.comments(self.f.attachments.of(f.id), indent);
                self.line(indent, &f.written());
            }
            Item::Fn(f) => {
                self.comments(self.f.attachments.of(f.id), indent);
                self.line(indent, &f.written());
            }
            Item::Unit(u) => {
                self.comments(self.f.attachments.of(u.id), indent);
                self.line(indent, &u.written());
            }
            Item::Ceiling(c) => {
                self.comments(self.f.attachments.of(c.id), indent);
                let atoms: Vec<String> = c.forbids.iter().map(crate::ast::Atom::written).collect();
                self.line(indent, &format!("ceiling {} {{", c.level.text));
                self.line(indent + 2, &format!("never uses {};", atoms.join(", ")));
                self.line(indent, "}");
            }
            Item::Plan(p) => self.plan_item(p, indent),
            Item::Hole { .. } => unreachable!("a file with a hole is never printed"),
        }
    }

    fn entity(&mut self, e: &Entity, indent: usize) {
        self.comments(self.f.attachments.of(e.id), indent);
        let head = match (&e.header, e.extension) {
            (_, true) => format!("extend {} {}", e.kind.keyword(), e.target.written()),
            (Header::Node { trust: Some(t) }, _) => {
                format!("node {} : {}", e.name.written(), t.written())
            }
            // frob:ticket 01MA0FR9DTDBQ4PN7T8NW3GA4X
            (Header::Artifact { level }, _) => format!(
                "artifact {} : {}",
                e.name.written(),
                crate::text::canonical_level(&level.text)
            ),
            (Header::Decision, _) => format!("decision {}", e.name.written()),
            // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
            (Header::Link { mechanism }, _) => {
                format!("link {} : {}", e.name.written(), mechanism.written())
            }
            (Header::Flow { verb, from, to }, _) => format!(
                "flow {} : {} {} {}",
                e.name.written(),
                from.written(),
                verb.keyword(),
                to.written()
            ),
            (
                Header::Boundary {
                    direction,
                    flow,
                    part,
                    from,
                    to,
                    via,
                },
                _,
            ) => {
                let part = part
                    .as_ref()
                    .map_or_else(String::new, |p| format!(" for {}", p.written()));
                let mut t = format!(
                    "boundary {} {} {}{part} : {} -> {}",
                    e.name.written(),
                    direction.keyword(),
                    flow.written(),
                    from.written(),
                    to.written()
                );
                if !via.is_empty() {
                    let texts: Vec<&str> = via.iter().map(|s| s.text.as_str()).collect();
                    write!(t, " via {}", texts.join(", ")).ok();
                }
                t
            }
            _ => format!("{} {}", e.kind.keyword(), e.name.written()),
        };
        let mut clauses: Vec<&crate::ast::Clause> = e.clauses.iter().collect();
        clauses.sort_by_cached_key(|c| clause_sort_key(c));
        let mut printed: Vec<(&crate::ast::Clause, String)> = Vec::new();
        for c in clauses {
            let text = clause_text(&c.kind);
            let has_att = !self.f.attachments.of(c.id).is_empty();
            if let Some((_, pt)) = printed.last()
                && *pt == text
                && !has_att
            {
                continue;
            }
            printed.push((c, text));
        }
        if printed.is_empty()
            && (e.kind == EntityKind::Boundary || matches!(e.header, Header::Artifact { .. }))
            && !e.extension
        {
            self.line(indent, &format!("{head};"));
            return;
        }
        self.line(indent, &format!("{head} {{"));
        let anchors: Vec<(usize, usize)> = e.clauses.iter().map(|c| (c.id, c.span.start)).collect();
        let mut banners = self.pin_banners(&anchors);
        let last = printed.len();
        for (n, (c, text)) in printed.into_iter().enumerate() {
            // A slot past the end (a dropped duplicate) lands on the last clause.
            let hit: Vec<usize> = banners
                .keys()
                .copied()
                .filter(|&k| k == n || (n + 1 == last && k > n))
                .collect();
            for k in hit {
                if let Some(b) = banners.remove(&k) {
                    self.banner(&b, indent + 2);
                }
            }
            self.comments(self.f.attachments.of(c.id), indent + 2);
            self.line(indent + 2, &format!("{text};"));
        }
        self.line(indent, "}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_file;

    fn fmt(src: &str) -> String {
        format_file(&parse_file("t.grmb", src.as_bytes())).expect("formats")
    }

    /// A line of thousands of break points wraps to the column without losing any text.
    #[test]
    fn wrap_breaks_a_very_long_line_and_keeps_every_character() {
        let line = format!("  {}", vec!["\"a\""; 3000].join(" | "));
        let wrapped = wrap(&line, 2);
        let rows: Vec<&str> = wrapped.lines().collect();
        assert!(rows.len() > 100);
        assert!(rows.iter().all(|r| r.chars().count() <= WRAP_COLUMN));
        let squash = |t: &str| t.split_whitespace().collect::<String>();
        assert_eq!(squash(&wrapped), squash(&line));
    }

    #[test]
    fn prints_canonical_text_and_is_idempotent() {
        let src = "grimble=\"2\";module m;\n node b:trusted{ owns \"z\" | \"a\"; kind component; }\n\n node a:trusted{} // tail\n";
        let once = fmt(src);
        assert_eq!(
            once,
            "grimble = \"2\";\nmodule m;\n\nnode b : trusted {\n  kind component;\n  owns \"a\" | \"z\";\n}\n\n// tail\nnode a : trusted {\n}\n"
        );
        assert_eq!(fmt(&once), once);
    }

    // frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
    #[test]
    fn bracket_units_print_glued_and_idempotently() {
        let src = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  attr t = 3[ KiB / ( req * s ) ];\n  attr u = 5 [req/s];\n  attr v = 15 %/d;\n  attr w = 30 s;\n  attr x = 30[s];\n  attr y = 5req/s;\n}\n";
        let once = fmt(src);
        assert!(once.contains("attr t = 3[KiB/(req*s)];"), "{once}");
        assert!(once.contains("attr u = 5[req/s];"), "{once}");
        assert!(once.contains("attr v = 15[%/d];"), "{once}");
        assert!(once.contains("attr w = 30s;"), "{once}");
        assert!(once.contains("attr x = 30s;"), "{once}");
        assert!(once.contains("attr y = 5[req/s];"), "{once}");
        assert_eq!(fmt(&once), once);
    }

    #[test]
    fn a_hole_is_never_formatted_away() {
        let f = parse_file(
            "t.grmb",
            b"grimble = \"2\";\nmodule m;\nnode a : trusted { owns ; }\n",
        );
        assert!(matches!(format_file(&f), Err(FmtError::Damaged { .. })));
    }

    #[test]
    fn long_selectors_wrap_after_operators() {
        let long = (0..12)
            .map(|i| format!("\"crates/some-long-crate-name-{i}/src/**\""))
            .collect::<Vec<_>>()
            .join(" | ");
        let out = fmt(&format!(
            "grimble = \"2\";\nmodule m;\nnode a : trusted {{ owns {long}; }}\n"
        ));
        assert!(
            out.lines().all(|l| l.chars().count() <= WRAP_COLUMN),
            "{out}"
        );
        assert_eq!(fmt(&out), out);
    }

    const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

    #[test]
    fn floating_banner_keeps_its_slot_above_the_sorted_group() {
        let src =
            format!("{HEAD}\n// ---- nodes ----\n\nnode b : trusted {{}}\nnode a : trusted {{}}\n");
        let once = fmt(&src);
        assert_eq!(
            once,
            format!(
                "{HEAD}\n// ---- nodes ----\n\nnode b : trusted {{\n}}\n\nnode a : trusted {{\n}}\n"
            )
        );
        assert_eq!(fmt(&once), once);
    }

    #[test]
    fn attached_comments_still_follow_their_entity_and_clause() {
        let src = format!(
            "{HEAD}\n// about b\nnode b : trusted {{\n  // the owner\n  owns \"z\";\n  // the kind\n  kind component;\n}}\n\nnode a : trusted {{}}\n"
        );
        let once = fmt(&src);
        assert_eq!(
            once,
            format!(
                "{HEAD}\n// about b\nnode b : trusted {{\n  // the kind\n  kind component;\n  // the owner\n  owns \"z\";\n}}\n\nnode a : trusted {{\n}}\n"
            )
        );
        assert_eq!(fmt(&once), once);
    }

    #[test]
    fn floating_clause_banner_stays_above_the_first_sorted_clause() {
        let src = format!(
            "{HEAD}\nnode a : trusted {{\n  // the clauses below\n\n  owns \"z\";\n  // direct\n  kind component;\n}}\n"
        );
        let once = fmt(&src);
        assert_eq!(
            once,
            format!(
                "{HEAD}\nnode a : trusted {{\n  // the clauses below\n\n  // direct\n  kind component;\n  owns \"z\";\n}}\n"
            )
        );
        assert_eq!(fmt(&once), once);
    }

    #[test]
    fn mixed_banner_and_attached_comment_split_and_are_idempotent() {
        let src = format!(
            "{HEAD}\nuse \"a\";\n\n// banner\n\n// own\nnode z : trusted {{}}\nnode y : trusted {{}}\n"
        );
        let once = fmt(&src);
        assert_eq!(
            once,
            format!(
                "{HEAD}\nuse \"a\";\n\n// banner\n\n// own\nnode z : trusted {{\n}}\n\nnode y : trusted {{\n}}\n"
            )
        );
        assert_eq!(fmt(&once), once);
    }

    /// The names of the top-level declarations of `text`, in printed order.
    fn heads(text: &str) -> Vec<String> {
        text.lines()
            .filter(|l| !l.starts_with([' ', '/', '}']) && !l.is_empty())
            .skip(2)
            .map(|l| {
                l.split([' ', ';', '{'])
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    }

    // frob:ticket 01MA2F1V97T4VZ1C1FVV57PKD3
    #[test]
    fn declarations_follow_the_v_from_needs_to_acceptance() {
        let src = format!(
            "{HEAD}\nartifact t : customer_test {{ ref \"a\"; }}\nimpl s.a for * {{ in node n; }}\nceiling Internal {{\nnever uses net.connect;\n}}\nnode n : trusted {{ kind component; }}\nflow f : n calls n {{ }}\nartifact d : component_design {{ ref \"a\"; }}\nscenario sc satisfies g {{ s.a -> end ok; }}\ngoal g {{ v; }}\nactor u : human;\nartifact r : requirement_spec {{ ref \"a\"; }}\nartifact need : requirements {{ ref \"a\"; }}\nuse \"x.grmb\";\n"
        );
        let once = fmt(&src);
        assert_eq!(
            heads(&once),
            [
                "use \"x.grmb\"",
                "artifact need",
                "artifact r",
                "actor u",
                "goal g",
                "scenario sc",
                "artifact d",
                "node n",
                "flow f",
                "ceiling Internal",
                "impl s.a",
                "artifact t"
            ]
        );
        assert_eq!(fmt(&once), once);
    }

    // frob:ticket 01MA2F1V97T4VZ1C1FVV57PKD3
    #[test]
    fn a_parent_precedes_its_children_depth_first_and_siblings_keep_their_order() {
        let src = format!(
            "{HEAD}\ngoal b.y {{ v; }}\ngoal a.x {{ v; }}\ngoal b {{ v; }}\ngoal a {{ v; }}\ngoal b.x {{ v; }}\n"
        );
        let once = fmt(&src);
        assert_eq!(
            heads(&once),
            ["goal b", "goal b.y", "goal b.x", "goal a", "goal a.x"]
        );
        assert_eq!(fmt(&once), once);
    }

    // frob:ticket 01MA2F1V97T4VZ1C1FVV57PKD3
    #[test]
    fn same_level_satisfies_nests_a_child_under_its_parent_and_flows_follow_their_source_node() {
        let src = format!(
            "{HEAD}\nflow g : z calls y {{ }}\nflow f : y calls z {{ }}\nnode z : trusted {{ }}\nnode y : trusted {{ }}\nartifact c2 : requirement_spec {{ satisfies c1; }}\nartifact o : requirement_spec {{ ref \"a\"; }}\nartifact c1 : requirement_spec {{ ref \"a\"; }}\n"
        );
        let once = fmt(&src);
        assert_eq!(
            heads(&once),
            [
                "artifact c1",
                "artifact c2",
                "artifact o",
                "node z",
                "node y",
                "flow g",
                "flow f"
            ]
        );
        assert_eq!(fmt(&once), once);
    }

    // frob:ticket 01MA2F1V97T4VZ1C1FVV57PKD3
    #[test]
    fn comments_travel_with_the_declaration_that_moves_and_a_banner_stays() {
        let src = format!(
            "{HEAD}\n// banner\n\n/// doc of n\n// own of n\nnode n : trusted {{}}\n\n/// doc of r\nartifact r : requirement_spec {{ ref \"a\"; }}\n"
        );
        let once = fmt(&src);
        assert_eq!(
            once,
            format!(
                "{HEAD}\n// banner\n\n/// doc of r\nartifact r : requirement_spec {{\n  ref \"a\";\n}}\n\n// own of n\n/// doc of n\nnode n : trusted {{\n}}\n"
            )
        );
        assert_eq!(fmt(&once), once);
    }

    // frob:ticket 01MA2F1V97T4VZ1C1FVV57PKD3
    #[test]
    fn every_permutation_of_unrelated_declarations_prints_the_same_kinds_in_the_same_sections() {
        let parts = [
            "artifact need : requirements { ref \"a\"; }",
            "actor u : human;",
            "node n : trusted { kind component; }",
            "pack p { version \"1.0.0\"; ref \"grimble/p\"; }",
        ];
        let want = fmt(&format!("{HEAD}\n{}\n", parts.join("\n")));
        for shift in 1..parts.len() {
            let mut rot = parts.to_vec();
            rot.rotate_left(shift);
            assert_eq!(fmt(&format!("{HEAD}\n{}\n", rot.join("\n"))), want);
        }
    }

    // frob:ticket 01MA2F1V97T4VZ1C1FVV57PKD3
    #[test]
    fn a_crlf_source_formats_to_the_same_text_as_its_lf_twin() {
        let lf = format!(
            "{HEAD}\n// c\nnode b : trusted {{\n  owns \"x\";\n}}\n\nartifact n : requirements {{ ref \"a\"; }}\n"
        );
        let crlf = lf.replace('\n', "\r\n");
        assert_eq!(fmt(&crlf), fmt(&lf));
    }
}
