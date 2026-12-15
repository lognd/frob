//! Repository paths (`RelPath`), host-path bridges and display paths (`Shown`).
//!
//! frob:ticket 01M41S1KC8PQFTVDETMARHP82G
//! See `docs/design/shared/architecture.md` section 1 and 4. The bridge logic is written once over a
//! [`PathStyle`] with the `typed-path` crate so Windows paths are testable on any host.

mod error;
mod home;
mod lexical;
mod relpath;
mod shown;
mod style;

pub use error::PathError;
pub use home::{home_dir, home_dir_with};
pub use lexical::{
    AboveRoot, dir_of, fold_path, join_repo_relative, normalize, normalize_clamped,
    normalize_keeping_parents,
};
pub use relpath::{MAX_COMPONENT_BYTES, MAX_REL_PATH_BYTES, RelPath};
pub use shown::{Shown, exact_text, expand_home, expand_home_env, forward_slashes, slash_text};
pub use style::{PathStyle, validate_component};
