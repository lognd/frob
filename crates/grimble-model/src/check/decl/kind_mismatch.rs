//! UNIT011 (types-quartzite.md slice QZ6): a quantity of the declared dimension whose unit has another kind
//! than the declared `[U]<KIND>` (`5s`, a duration, against `[s]<instant>`). Kinds separate quantities of one
//! dimension, so grimble never converts between them.

// frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0

use crate::ast::{AttrType, Quantity};
use crate::load_time::Label;
use crate::units::UnitTable;

use super::{Checker, Decl};

/// The declared kind when `q` is of another kind, and the kind of `q`. The declared kind is the `<KIND>` word, or
/// (QZ8) the kind of the declared unit itself, so `[baud]` refuses `115200Hz`. A kind-free quantity fits any kind,
/// and a literal of an absolute kind in a slot of its delta kind is a delta (`20K` in a `[K]<delta>` slot).
// frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
// frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF
pub(super) fn kind_clash<'t>(
    decl: &'t Decl,
    q: &Quantity,
    table: &'t UnitTable,
) -> Option<(&'t str, &'t str)> {
    let AttrType::Unit(unit, word) = &decl.ty else {
        return None;
    };
    let want = match word {
        Some(w) if table.kind_names().contains(&w.as_str()) => w.as_str(),
        Some(_) => return None, // DECL001, raised at the declaration
        None => table.unit_kind(unit)?,
    };
    let got = table.unit_kind(&q.unit)?;
    if got == want {
        return None;
    }
    let delta = table.kind_op(Some(got), '-', Some(got));
    (delta.ok().flatten().as_deref() != Some(want)).then_some((want, got))
}

/// `a duration`, `an instant`.
fn a_kind(kind: &str) -> String {
    let an = kind.starts_with(['a', 'e', 'i', 'o', 'u']);
    format!("{} {kind}", if an { "an" } else { "a" })
}

impl Checker<'_> {
    /// UNIT011 for attr `name` of `owner` given `q`, of kind `got` where `want` is declared.
    // frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
    pub(super) fn kind_error(
        &mut self,
        file: usize,
        (owner, name): (&str, &str),
        (decl, q): (&Decl, &Quantity),
        anchor: &str,
    ) {
        let table = self.table.clone();
        let Some((want, got)) = kind_clash(decl, q, &table) else {
            return;
        };
        let written = format!("{}{}", q.number, q.unit);
        let says = format!(
            "attr `{name}` of {owner} is {}, but its declared type is {}",
            a_kind(got),
            a_kind(want)
        );
        let wants = format!(
            "a value of kind `{want}`, declared {}: `{}`",
            self.where_declared(decl),
            Self::declared_text(decl)
        );
        let unit = match &decl.ty {
            AttrType::Unit(u, _) => u.as_str(),
            _ => "[s]",
        };
        let fix = if matches!(&decl.ty, AttrType::Unit(_, Some(_))) {
            format!(
                "if `{written}` is the right value, declare the kind it has: `declare attr {name}: {unit}<{got}>;`"
            )
        } else {
            format!(
                "if `{written}` is the right value, declare the unit it has: `declare attr {name}: [{}];`",
                crate::unit_expr::unbracket(&q.unit)
            )
        };
        let e = self
            .load_error("UNIT011", file, q.span, &says)
            .map(|e| self.quote(e, file, q.span))
            .map(|e| {
                e.with(Label::Wants, &wants)
                    .with(Label::Got, &format!("`{written}`, of kind `{got}`"))
                    .with(
                        Label::Why,
                        "a kind keeps quantities of one dimension apart (a duration is an amount, an instant a position), so grimble never converts between kinds",
                    )
                    .with(Label::Fix, &fix)
                    .with(
                        Label::Or,
                        &format!(
                            "if the declaration is right, write a quantity whose unit is of kind `{want}`"
                        ),
                    )
            });
        self.raise_load(e, file, q.span, anchor);
    }
}
