//! The shape of a declared quantity type (types-quartzite.md slice QZ5): a representation after the unit
//! is UNIT016, and a kind word that names no kind is DECL001.

// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS

use crate::ast::{AttrType, Repr};
use crate::load_time::Label;
use crate::span::Span;

use super::Checker;

impl Checker<'_> {
    /// UNIT016 for a representation, DECL001 for an unknown kind, over the type `key: [u]<KIND>`.
    // frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
    pub(in crate::check) fn quantity_type(
        &mut self,
        file: usize,
        key: &str,
        (ty, repr): (&AttrType, Option<&Repr>),
        item: Span,
    ) {
        let AttrType::Unit(u, kind) = ty else {
            return;
        };
        if let Some(r) = repr {
            self.representation(file, key, u, r);
        }
        if let Some(k) = kind {
            self.kind_word(file, key, (u, k), item);
        }
    }

    /// UNIT016: `[s]<u32>`.
    // frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
    fn representation(&mut self, file: usize, key: &str, u: &str, r: &Repr) {
        let bare = AttrType::Unit(u.to_owned(), None).written();
        let says = format!(
            "the type of attr `{key}` names a representation (`<{}>`), and a quantity type takes none",
            r.word
        );
        let e = self
            .load_error("UNIT016", file, r.span, &says)
            .map(|e| self.quote(e, file, r.span))
            .map(|e| {
                e.with(
                    Label::Wants,
                    &format!("the unit alone, `{bare}`, or the unit and one kind word, `{bare}<KIND>`"),
                )
                .with(
                    Label::Got,
                    &format!("`<{}>`, a machine representation", r.word),
                )
                .with(
                    Label::Why,
                    "every quantity is an exact value that is loaded, never stored, so a width or a rounding has nothing to mean",
                )
                .with(Label::Fix, &format!("write `{bare}`"))
                .with(Label::Note, "see docs/design/grimble/types-quartzite.md, Q4")
            });
        self.raise_load(e, file, r.span, &format!("declare/{key}"));
    }

    /// DECL001: a kind word that the unit table does not list.
    // frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
    fn kind_word(&mut self, file: usize, key: &str, (u, kind): (&str, &str), item: Span) {
        let table = self.table.clone();
        let known = table.kind_names();
        if known.contains(&kind) {
            return;
        }
        let says = format!("the kind `{kind}` of attr `{key}` is not a kind of the unit table");
        let near = known
            .iter()
            .map(|k| (crate::units::edit_distance(k, kind), *k))
            .filter(|(n, _)| *n <= 2)
            .min_by_key(|(n, _)| *n)
            .map_or(known.first().copied().unwrap_or("duration"), |(_, k)| k);
        let e = self
            .load_error("DECL001", file, item, &says)
            .map(|e| self.quote(e, file, item))
            .map(|e| {
                e.with(
                    Label::Wants,
                    &format!("one of the kinds {}", known.join(", ")),
                )
                .with(Label::Got, &format!("`{kind}`"))
                .with(
                    Label::Fix,
                    &format!("write `{u}<{near}>`, or `{u}` for no kind"),
                )
                .with(
                    Label::Note,
                    "see docs/design/grimble/types-quartzite.md, 4.1",
                )
            });
        self.raise_load(e, file, item, &format!("declare/{key}"));
    }
}
