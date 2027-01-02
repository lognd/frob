//! UNIT010 (types-quartzite.md slice QZ6): a quantity whose dimension differs from the declared one only in
//! count bases (`msg/s` where `req/s` is declared). Nothing converts one count into the other, so the fix
//! is the declared unit, and the second answer names a flow of the model that already carries the value's
//! dimension when there is one.

// frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0

use crate::ast::{ClauseKind, Header, QuantKey, Quantity};
use crate::load_time::Label;
use crate::units::Dimension;

use super::{Checker, Decl, quantity_example};

/// The two dimensions and the declared unit of one count-base mismatch.
pub(super) struct CountClash<'x> {
    /// The dimension the declaration wants.
    pub want: &'x Dimension,
    /// The dimension the value has.
    pub got: &'x Dimension,
    /// The declared unit as written without brackets, `req/s`.
    pub want_unit: &'x str,
}

impl Checker<'_> {
    /// UNIT010 for attr `name` of `owner` given `q`, whose dimension differs from the declared one only in `diff`.
    // frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
    pub(super) fn count_base_error(
        &mut self,
        file: usize,
        (owner, name): (&str, &str),
        (decl, q): (&Decl, &Quantity),
        (clash, diff): (&CountClash<'_>, &[&str]),
        anchor: &str,
    ) {
        let table = self.table.clone();
        let side = |d: &Dimension| {
            let words: Vec<&str> = diff
                .iter()
                .copied()
                .filter(|b| {
                    table
                        .bases()
                        .iter()
                        .zip(d.exponents())
                        .any(|(x, e)| x == b && !e.is_zero())
                })
                .collect();
            if words.is_empty() {
                "no count".to_owned()
            } else {
                format!("`{}`", words.join("`, `"))
            }
        };
        let (want_count, got_count) = (side(clash.want), side(clash.got));
        let says = format!(
            "attr `{name}` of {owner} counts {got_count}, but its declared type counts {want_count}, and nothing converts one into the other"
        );
        let wants = format!(
            "a quantity in {} ({}), declared {}: `{}`",
            clash.want_unit,
            table.describe(clash.want),
            self.where_declared(decl),
            Self::declared_text(decl)
        );
        let got_line = format!(
            "{}{}, a quantity of dimension {}",
            q.number,
            q.unit,
            table.describe(clash.got)
        );
        let why = format!(
            "{want_count} and {got_count} are different count bases, and grimble never assumes one of them is the other"
        );
        let fix = format!(
            "if the value counts what the declaration counts: `attr {name} = {};`",
            quantity_example(clash.want_unit)
        );
        let or = match self.flow_of_dimension(clash.got) {
            Some(at) => format!(
                "if the value is what {got_count} counts, it belongs on a flow whose rate is in that unit; this model has one, `{}` ({})",
                at.flow, at.place
            ),
            None => format!(
                "if the value is what {got_count} counts, declare a flow with `rate ...{};` for it and state the quantity on that flow",
                q.unit
            ),
        };
        let e = self
            .load_error("UNIT010", file, q.span, &says)
            .map(|e| self.quote(e, file, q.span))
            .map(|e| {
                e.with(Label::Wants, &wants)
                    .with(Label::Got, &got_line)
                    .with(Label::Why, &why)
                    .with(Label::Fix, &fix)
                    .with(Label::Or, &or)
            });
        self.raise_load(e, file, q.span, anchor);
    }

    /// The first flow of the model, in canonical order, with a `rate` of dimension `dim`.
    // frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
    pub(in crate::check) fn flow_of_dimension(&mut self, dim: &Dimension) -> Option<FlowAt> {
        let table = self.table.clone();
        let (file, span, flow) = self.idx.entities.iter().find_map(|rec| {
            if !matches!(rec.entity.header, Header::Flow { .. }) {
                return None;
            }
            rec.entity.clauses.iter().find_map(|c| match &c.kind {
                ClauseKind::Quantity(QuantKey::Rate, q)
                    if table.resolve(&q.unit).is_ok_and(|r| r.dim == *dim) =>
                {
                    Some((rec.file, c.span, rec.full.clone()))
                }
                _ => None,
            })
        })?;
        let (line, col) = self.place(file, span.start);
        Some(FlowAt {
            flow,
            place: format!("{}:{line}:{col}", self.root.files[file].parsed.path),
        })
    }
}

/// A flow and where its rate is written.
pub(in crate::check) struct FlowAt {
    pub flow: String,
    pub place: String,
}
