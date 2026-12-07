//! The one declaration shape of the pack rules wired into `crunk check` from this crate
//! ([`crate::design_cycle`], [`crate::research_pack`], [`crate::gx_pack`]): a unit struct that
//! derives [`gob_rules::Rule`] as a universal, manual-fix, error-severity repo rule of the
//! `crunk` product at version 1.

// frob:ticket 01M97W4HAGPCPQ62HX49WJ249H

/// Declare a pack rule: `pack_rule! { /// doc  Name = "ID" "slug" "FAMILY"; }`.
macro_rules! pack_rule {
    ($(#[$doc:meta])* $name:ident = $id:literal $slug:literal $family:literal;) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
        #[rule(
            id = $id,
            slug = $slug,
            family = $family,
            product = "crunk",
            severity = Error,
            tier = Universal,
            scope = Repo,
            fix = Manual,
            version = 1
        )]
        pub struct $name;
    };
}
pub(crate) use pack_rule;
