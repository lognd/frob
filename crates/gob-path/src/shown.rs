//! Display paths: text for people, home directory shown as `~`.

use std::path::Path;

use crate::style::PathStyle;

/// What a path under the home directory starts with when shown.
const HOME_PREFIX: &str = "~/";
/// The separator forward-slash text uses.
const FORWARD: &str = "/";

/// A path rendered for a person (render-only; never parse or persist it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown(String);

impl Shown {
    /// Render `p` with the home directory (`HOME` or `USERPROFILE`) shown as `~`.
    pub fn of(p: &Path) -> Self {
        let home = crate::home_dir();
        Self::with_home(p, home.as_deref())
    }

    /// Render `p` with an explicit `home` (none skips the rule); the one scrub function.
    #[expect(
        clippy::disallowed_methods,
        reason = "gob-path is the one crate that renders paths to text"
    )]
    pub fn with_home(p: &Path, home: Option<&Path>) -> Self {
        let shown = match home
            .filter(|h| !h.as_os_str().is_empty())
            .and_then(|h| p.strip_prefix(h).ok())
        {
            Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
            // frob:ticket 01M963JQ9J5Y0GPMA4VM08XR7X
            // One style after the `~/`: forward slashes, so Windows never prints `~/AppData\Local`.
            Some(rest) => format!("{HOME_PREFIX}{}", forward_slashes(rest)),
            None => p.display().to_string(),
        };
        tracing::trace!(shown = %shown, "path shown");
        Self(shown)
    }

    /// The rendered text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// `p` as exact text, or `None` when it is not valid Unicode (never lossy, never `~`-collapsed).
///
/// For callers that must refuse a non-text path rather than render it; accepts `&Path`,
/// `&OsStr` and anything else `AsRef<Path>`.
#[expect(
    clippy::disallowed_methods,
    reason = "gob-path is the one crate that converts paths to text"
)]
pub fn exact_text<P: AsRef<Path> + ?Sized>(p: &P) -> Option<&str> {
    let text = p.as_ref().to_str();
    if text.is_none() {
        tracing::trace!(path = ?p.as_ref(), "path is not valid unicode");
    }
    text
}

/// `p` as lossy text with the host's path separator turned into `/`: the portable form for messages and data.
///
/// On Windows that folds every `\`. On Unix `\` is an ordinary file-name character, so it is kept
/// (use [`slash_text`] to fold text that is known to hold Windows separators).
///
/// Render-only (a non-Unicode name is replaced, never refused); use [`crate::RelPath`] for a
/// path that is stored or compared.
#[expect(
    clippy::disallowed_methods,
    reason = "gob-path is the one crate that converts paths to text"
)]
// frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
pub fn forward_slashes(p: &Path) -> String {
    let text = p.to_string_lossy();
    if PathStyle::host() == PathStyle::Windows {
        text.replace(PathStyle::Windows.sep(), FORWARD)
    } else {
        text.into_owned()
    }
}

/// `text` with every `\` turned into `/`: the same fold as [`forward_slashes`] for text that is already a string.
#[must_use]
pub fn slash_text(text: &str) -> String {
    text.replace(PathStyle::Windows.sep(), FORWARD)
}

/// Undo [`Shown`]'s home folding: text starting `~` or `~/` becomes a path under `home`.
///
/// Extra slashes after the `~` are ignored, so `~//etc` stays under `home` rather than naming the
/// absolute `/etc`. Any other text is returned as is, so a stored verbatim path passes through
/// unchanged. With no `home` a `~`-form is returned unexpanded.
// frob:ticket 01M8M95CTPP0NA4GAYKSKFXSKM
pub fn expand_home(text: &str, home: Option<&Path>) -> std::path::PathBuf {
    let Some(home) = home.filter(|h| !h.as_os_str().is_empty()) else {
        return std::path::PathBuf::from(text);
    };
    if text == "~" {
        return home.to_path_buf();
    }
    match text.strip_prefix(HOME_PREFIX) {
        Some(rest) => join_under(home, rest.trim_start_matches('/'), text),
        None => std::path::PathBuf::from(text),
    }
}

/// `home` joined with `rest`, or `text` verbatim when `rest` would escape it: by being anchored
/// (a drive prefix or root such as `C:x`, since `Path::join` lets an anchored path replace `home`)
/// or by holding a `..` component that could climb out of `home`.
// frob:ticket 01M91R3DAGP867NS5196P9HVSK
fn join_under(home: &Path, rest: &str, text: &str) -> std::path::PathBuf {
    let anchored = Path::new(rest).components().any(|c| {
        matches!(
            c,
            std::path::Component::Prefix(_)
                | std::path::Component::RootDir
                | std::path::Component::ParentDir
        )
    });
    if anchored {
        std::path::PathBuf::from(text)
    } else {
        home.join(rest)
    }
}

/// [`expand_home`] against the environment's home (`HOME` or `USERPROFILE`).
// frob:ticket 01M8M95CTPP0NA4GAYKSKFXSKM
pub fn expand_home_env(text: &str) -> std::path::PathBuf {
    let home = ["HOME", "USERPROFILE"].iter().find_map(std::env::var_os);
    expand_home(text, home.as_deref().map(Path::new))
}

impl std::fmt::Display for Shown {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod expand_tests {
    use super::*;

    // frob:tests crates/gob-path/src/shown.rs::expand_home
    #[test]
    fn expand_home_inverts_shown_and_passes_verbatim_through() {
        let home = Path::new("fakehome");
        let p = home.join("wt").join("a");
        let shown = Shown::with_home(&p, Some(home));
        assert!(shown.as_str().starts_with("~/"));
        assert_eq!(expand_home(shown.as_str(), Some(home)), p);
        assert_eq!(expand_home("~", Some(home)), home);
        assert_eq!(expand_home("other/x", Some(home)), Path::new("other/x"));
        assert_eq!(expand_home("~/x", None), Path::new("~/x"));
    }

    // frob:tests crates/gob-path/src/shown.rs::Shown.with_home
    // frob:ticket 01M963JQ9J5Y0GPMA4VM08XR7X
    #[test]
    fn a_path_under_home_prints_one_separator_style() {
        let home = Path::new("fakehome");
        let p = home.join("AppData").join("Local").join("x");
        assert_eq!(
            Shown::with_home(&p, Some(home)).as_str(),
            "~/AppData/Local/x"
        );
    }

    // frob:tests crates/gob-path/src/shown.rs::expand_home
    // frob:ticket 01M91R3DAGP867NS5196P9HVSK
    #[test]
    fn expand_home_does_not_climb_out_of_home() {
        let home = Path::new("fakehome");
        assert_eq!(expand_home("~/..", Some(home)), Path::new("~/.."));
        assert_eq!(expand_home("~/a/../..", Some(home)), Path::new("~/a/../.."));
    }

    // frob:tests crates/gob-path/src/shown.rs::expand_home
    #[test]
    fn expand_home_keeps_a_doubled_separator_under_home() {
        let home = Path::new("fakehome");
        assert_eq!(expand_home("~//etc", Some(home)), home.join("etc"));
    }
}
