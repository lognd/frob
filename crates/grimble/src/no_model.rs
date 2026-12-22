//! A repository with no model: what `check`, `status`, `graph show`, `status --view matrix` and `exceptions list` say
//! about it. The envelope carries `no model: grimble init` as a warning and `next_command` is
//! `grimble init`, so the first run in a fresh repository leads on instead of printing a bare
//! "ok" (docs/design/shared/discoverability.md, slice DS14).

// frob:ticket 01MA5Z1A1D08S6PNV6CN8R19K2

use std::path::Path;

use gob_cli::Payload;
use gob_diagnostics::RemedyCommand;
use grimble_check::MODEL_EXTENSION;

/// The notice an empty repository's envelope carries.
pub(crate) const NOTICE: &str = "no model: grimble init";

/// True when no `.grmb` model file is in the walk of `root` (a walk that fails counts as a model
/// being there, so a broken repository is never told to run `init`).
// frob:ticket 01MA5Z1A1D08S6PNV6CN8R19K2
pub(crate) fn absent(root: &Path) -> bool {
    match grimble_check::walk_repo(root) {
        Ok(entries) => has_no_model(entries.iter().map(|e| e.path.as_str())),
        Err(err) => {
            tracing::debug!(%err, "walk failed; not claiming there is no model");
            false
        }
    }
}

/// True when none of `paths` is a model file.
// frob:ticket 01MA5Z1A1D08S6PNV6CN8R19K2
fn has_no_model<'a>(mut paths: impl Iterator<Item = &'a str>) -> bool {
    !paths.any(|p| p.ends_with(MODEL_EXTENSION))
}

/// `payload` with the no-model notice and `grimble init` as its next command when `root` holds no model.
///
/// A verb that already named its own next command keeps it.
// frob:ticket 01MA5Z1A1D08S6PNV6CN8R19K2
pub(crate) fn mark<T>(payload: Payload<T>, root: &Path) -> Payload<T> {
    if !absent(root) {
        return payload;
    }
    tracing::debug!("no model in the repository; pointing at `grimble init`");
    let payload = payload.with_warning(NOTICE);
    if payload.next_command.is_some() {
        return payload;
    }
    payload.with_next(RemedyCommand::new(crate::PRODUCT, "init"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble/src/no_model.rs::has_no_model
    #[test]
    fn a_walk_without_a_grmb_file_has_no_model() {
        assert!(has_no_model(["src/a.py", "frob.toml"].into_iter()));
        assert!(!has_no_model(["design/m.grmb"].into_iter()));
    }

    // frob:tests crates/grimble/src/no_model.rs::mark
    #[test]
    fn an_empty_repository_gets_the_notice_and_init() {
        let dir = tempfile::tempdir().expect("tempdir");
        let marked = mark(Payload::new(1), dir.path());
        assert_eq!(marked.warnings, vec![NOTICE.to_owned()]);
        let next = marked.next_command.expect("next command");
        assert_eq!(next.render(), "grimble init");
    }

    // frob:tests crates/grimble/src/no_model.rs::mark
    #[test]
    fn a_repository_with_a_model_is_left_alone() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("m.grmb"), "grimble = \"2\";\nmodule m;\n").expect("write");
        let marked = mark(Payload::new(1), dir.path());
        assert!(marked.warnings.is_empty());
        assert!(marked.next_command.is_none());
    }
}
