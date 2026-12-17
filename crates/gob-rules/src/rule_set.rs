//! The generated `src/rules/mod.rs` of a rule crate declares its rules once, through `rule_set!`.
//!
//! The macro expands to the crate's `METAS` and a `Catalog` marker that implements [`RuleSet`]
//! for every host the crate's rules all bind to, so the per-rule lines of the index are one short
//! entry each instead of a where bound, a constructor call and a declaration reference.

// frob:ticket 01M97W4HAGPCPQ62HX49WJ249H

use crate::decl::{FileRule, Measured, RelayRule, RepoRule};
use crate::index::BoundRule;

/// Marker types naming how a rule is bound; the fourth argument of a `rule_set!` entry.
pub mod bind_kind {
    /// A `scope = File` rule ([`FileRule`](crate::FileRule)).
    pub struct File;
    /// A `scope = Repo` rule without `must_measure` ([`RepoRule`](crate::RepoRule)).
    pub struct Repo;
    /// A `scope = Repo`, `must_measure = true` rule ([`Measured`](crate::Measured)).
    pub struct Measured;
    /// A `scope = Repo`, `body = relay` rule ([`RelayRule`](crate::RelayRule)).
    pub struct Relay;
}

/// A rule that host `P` can bind as kind `K` (one of [`bind_kind`]).
pub trait Hosted<P: ?Sized + 'static, K>: Sized + Send + Sync + 'static {
    /// The rule bound to the host.
    fn bound(self) -> BoundRule<P>;
}

impl<P: ?Sized + 'static, R: FileRule<P> + Send + Sync + 'static> Hosted<P, bind_kind::File> for R {
    // frob:ticket 01M97W4HAGPCPQ62HX49WJ249H
    fn bound(self) -> BoundRule<P> {
        BoundRule::file(self)
    }
}

impl<P: ?Sized + 'static, R: RepoRule<P> + Send + Sync + 'static> Hosted<P, bind_kind::Repo> for R {
    // frob:ticket 01M97W4HAGPCPQ62HX49WJ249H
    fn bound(self) -> BoundRule<P> {
        BoundRule::repo(self)
    }
}

impl<P: ?Sized + 'static, R: RepoRule<P> + Measured<P> + Send + Sync + 'static>
    Hosted<P, bind_kind::Measured> for R
{
    // frob:ticket 01M97W4HAGPCPQ62HX49WJ249H
    fn bound(self) -> BoundRule<P> {
        BoundRule::measured(self)
    }
}

impl<P: ?Sized + 'static, R: RelayRule<P> + Send + Sync + 'static> Hosted<P, bind_kind::Relay>
    for R
{
    // frob:ticket 01M97W4HAGPCPQ62HX49WJ249H
    fn bound(self) -> BoundRule<P> {
        BoundRule::relay(self)
    }
}

/// Every rule of one crate, bound to host `P`; implemented by the crate's generated `Catalog`.
pub trait RuleSet<P: ?Sized + 'static> {
    /// One bound rule per declared rule, in declaration order.
    fn bound() -> Vec<BoundRule<P>>;
}

/// Declare a crate's rules: `METAS`, a `Catalog` and its [`RuleSet`] impl.
///
/// Each entry is `module Type Kind`, the kind being one of [`bind_kind`]. The impl exists only
/// for a host that implements what every rule needs, so binding to a host that lacks one fails to
/// compile.
#[macro_export]
macro_rules! rule_set {
    ($($m:ident $t:ident $k:ident),* $(,)?) => {
        /// The declaration of every rule in this crate, sorted by file stem.
        pub const METAS: &[&$crate::RuleDef] = &[$(<$m::$t as $crate::RuleDecl>::DEF),*];

        /// The rules of this crate as one [`RuleSet`]($crate::RuleSet).
        pub struct Catalog;

        impl<P: ?Sized + 'static> $crate::RuleSet<P> for Catalog
        where
            $($m::$t: $crate::Hosted<P, $crate::bind_kind::$k>,)*
        {
            fn bound() -> Vec<$crate::BoundRule<P>> {
                vec![$(<$m::$t as $crate::Hosted<P, $crate::bind_kind::$k>>::bound($m::$t)),*]
            }
        }
    };
}

/// Declare a crate's rule index and its `bind`: `INDEX`, the uniqueness check and the host binding.
///
/// The generated `rules/mod.rs` ends with one call, so the block exists once instead of in every
/// rule crate. `renamed` and `retired` are the crate's renamed and retired id tables.
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
#[macro_export]
macro_rules! rule_crate {
    ($renamed:expr, $retired:expr) => {
        /// This crate's rule index: the declarations plus renamed and retired ids.
        pub const INDEX: $crate::RuleIndex = $crate::RuleIndex {
            krate: env!("CARGO_PKG_NAME"),
            metas: METAS,
            renamed: $renamed,
            retired: $retired,
        };

        const _: () = $crate::assert_unique("crate", &[&[&INDEX]]);

        /// Bind every rule of this crate to the product host `P`; fails to compile unless `P` hosts them all.
        pub fn bind<P: ?Sized + 'static>() -> Vec<$crate::BoundRule<P>>
        where
            Catalog: $crate::RuleSet<P>,
        {
            <Catalog as $crate::RuleSet<P>>::bound()
        }
    };
}
