//! A one-variable family (comptime.md 2.5, slice CT5): `never A: I uses ATOM [where EXPR]` and
//! `never A: I depends on REF [where EXPR]`. The claim is lowered to one member per implementer of `I` for which the
//! condition holds, named `C[X]`; a `uses` member is judged by the binding as `never X uses ATOM` is (CLAIM004), a
//! `depends on` member as `never X depends on REF` is.

// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8

use super::Checker;
use crate::ast::{ClaimWhat, EntityKind, FamilyEnd, RefPath};
use crate::claim::Verdict;
use crate::model::EntityRec;

impl Checker<'_> {
    // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
    /// Check a family and judge each member. Errors: the bound name is no interface (MDL006), the end names no node
    /// (MDL006), the condition is not sound (DECL006, DECL017, DECL002) or names a second variable (MDL009
    /// `where-shape`), and a family with no member is `where-vacuous`.
    pub(super) fn family_members(&mut self, rec: &EntityRec<'_>, w: &ClaimWhat, anchor: &str) {
        let ClaimWhat::Family {
            var,
            iface,
            end,
            expr,
        } = w
        else {
            return;
        };
        let span = var.span;
        if iface.text != "node" && !self.ifaces.contains_key(&iface.text) {
            let says = format!(
                "claim `{}` binds `{}` to `{}`, which is not an interface",
                rec.full, var.text, iface.text
            );
            self.unknown_interface(rec.file, iface, &says, anchor);
            return;
        }
        let fixed = match end {
            FamilyEnd::Depends(r) => {
                let hit = self.resolve_kind(
                    (rec.file, &rec.ctx),
                    r,
                    &[EntityKind::Node],
                    "MDL006",
                    anchor,
                );
                let Some(h) = hit else { return };
                Some(self.idx.entities[h].full.clone())
            }
            FamilyEnd::Uses(_) => None,
        };
        let names_only_var = expr
            .as_ref()
            .is_none_or(|e| e.variables().iter().all(|v| *v == var.text));
        if let Some(e) = expr
            && names_only_var
            && !self.expr_sound(
                (rec.file, &rec.ctx),
                &rec.full,
                [(&var.text, Some(iface)), ("", None)],
                (e, anchor),
            )
        {
            return;
        }
        let Some(spec) = crate::family::FamilySpec::of(w, span, &rec.ctx) else {
            return;
        };
        let low = crate::family::lower_family(&self.idx, rec.file, &spec);
        for p in low.problems {
            self.raise("MDL009", None, p.file, p.span, p.message, anchor);
        }
        for m in &low.members {
            let name = format!("{anchor}[{}]", m.full);
            match (&fixed, &m.undecided) {
                (_, Some(why)) => {
                    let v = Verdict::Unresolved(format!("`{}`: {why}", m.full));
                    self.member_verdict(rec, (span, anchor, &name), &v);
                }
                (Some(end), None) => {
                    let path = |full: &str| RefPath {
                        rooted: false,
                        segments: full.split('.').map(str::to_owned).collect(),
                        span,
                    };
                    let v = crate::claim::flow_verdict(
                        &self.idx,
                        &[],
                        (&path(&m.full), &path(end)),
                        (false, crate::claim::Graph::Dependency),
                        self.idx.degraded,
                    );
                    self.facts.deferred.push((name.clone(), "CLAIM003"));
                    self.member_verdict(rec, (span, anchor, &name), &v);
                }
                (None, None) => self.facts.deferred.push((name, "CLAIM004")),
            }
        }
    }

    /// Record one member's verdict under the member's own anchor, with the claim as its parent.
    fn member_verdict(
        &mut self,
        rec: &EntityRec<'_>,
        (span, parent, name): (crate::span::Span, &str, &str),
        v: &Verdict,
    ) {
        self.member = Some((parent.to_owned(), name.to_owned(), None));
        self.claim_verdict(rec, span, v, name);
        self.member = None;
    }
}
