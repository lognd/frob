//! The `pack.toml` manifest model and its validation, shared by frob, grimble
//! and crunk (docs/design/shared/packs-and-plugins.md section 2 and 10, security.md 2.1 and 2.6).
//!
//! Manifests come from untrusted repositories and external packs, so loading
//! is total: every table is closed (`deny_unknown_fields`), every size is
//! bounded, and no input panics. Failures are [`PackError`] values:
//! PACK005 for a malformed manifest (file, key and line named) and PACK004
//! for two packs owning one family or one name.
//!
//! ```
//! let text = r#"
//! [pack]
//! name = "py-safety"
//! version = "1.2.0"
//! families = ["PYS"]
//! needs = { grimble = ">=2.0", u = "1" }
//!
//! [provides]
//! atoms = "atoms.toml"
//! rules = ["rules/*.grl"]
//!
//! [effects]
//! "#;
//! let m = gob_packs::Manifest::parse("pack.toml", text).unwrap();
//! assert_eq!(m.pack.name, "py-safety");
//! assert!(m.effects.is_empty());
//! ```

mod activation;
pub mod core_effects;
mod digest;
pub mod embedded;
mod error;
mod finding_handle;
pub mod hooks;
mod limits;
pub mod loader;
pub mod lock;
mod manifest;
mod names;
pub mod page;
mod plan_cache;
pub mod replaces;
#[path = "std/mod.rs"]
pub mod std_pack;
pub mod sysdesign;
pub mod tier1;
pub mod unity;
mod validate;

pub use activation::{Activation, Active, Enable};
pub use digest::{Digest, to_hex, tree_digest};
pub use error::{PackCode, PackError};
pub use finding_handle::{
    Dropped, FileHandle, FileRef, Finding, RawFinding, RawSpan, Span, SubjectSet,
};
pub use limits::{MAX_MANIFEST_BYTES, Owner};
pub use manifest::{Manifest, PackTable, Provides, check_unique, load};
pub use names::{Provenance, RESERVED_PREFIXES, check_reserved};
pub use plan_cache::{Loaded, PlanCache, Source};
