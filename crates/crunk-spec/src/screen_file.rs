//! A standalone screen spec file (`design/screens/<id>.screen.toml`): one screen's fields at the
//! top level with `[[states]]`, the same model as a `[[screen]]` table.

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH

use std::collections::HashSet;
use std::path::Path;

use crate::table::ScreenConfig;

/// Why a screen spec file could not be read as a [`ScreenConfig`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScreenFileError {
    /// Not valid TOML, or not the screen schema.
    #[error("invalid screen file: {0}")]
    Parse(String),
    /// The file has no states.
    #[error("screen `{0}` needs at least one state")]
    NoStates(String),
    /// Two states share an id.
    #[error("screen `{screen}` repeats state id `{state}`")]
    DuplicateState {
        /// The screen id.
        screen: String,
        /// The repeated state id.
        state: String,
    },
    /// A `diff_against` names no sibling state.
    #[error("screen `{screen}` state `{state}` diffs against unknown state `{target}`")]
    DanglingDiff {
        /// The screen id.
        screen: String,
        /// The state with the bad reference.
        state: String,
        /// The missing sibling id.
        target: String,
    },
}

/// Parse one screen spec file's text, checking the rules that need no project context.
///
/// # Errors
/// [`ScreenFileError`] on bad TOML, no states, a duplicate state id or a dangling `diff_from`.
pub fn parse_screen_file(text: &str) -> Result<ScreenConfig, ScreenFileError> {
    let screen: ScreenConfig =
        toml_edit::de::from_str(text).map_err(|e| ScreenFileError::Parse(e.to_string()))?;
    if screen.states.is_empty() {
        return Err(ScreenFileError::NoStates(screen.id));
    }
    let mut ids: HashSet<&str> = HashSet::new();
    for s in &screen.states {
        if !ids.insert(s.id.as_str()) {
            return Err(ScreenFileError::DuplicateState {
                screen: screen.id.clone(),
                state: s.id.clone(),
            });
        }
    }
    for s in &screen.states {
        if let Some(t) = &s.diff_against
            && !ids.contains(t.as_str())
        {
            return Err(ScreenFileError::DanglingDiff {
                screen: screen.id.clone(),
                state: s.id.clone(),
                target: t.clone(),
            });
        }
    }
    tracing::debug!(screen = %screen.id, states = screen.states.len(), "parsed screen file");
    Ok(screen)
}

/// Directory under the project root holding screen spec files.
pub const SCREENS_DIR: &str = "design/screens";

/// File-name suffix of a screen spec file.
pub const SCREEN_SUFFIX: &str = ".screen.toml";

/// A design file that could not be loaded: its path under the project root and why.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LoadProblem {
    /// The file or directory, relative to the project root with `/` separators.
    pub path: String,
    /// What went wrong.
    pub message: String,
}

/// Read and parse every `<root>/design/screens/*.screen.toml`, sorted by path.
///
/// A missing directory yields no screens. An unreadable or invalid file is left out of the screens
/// and recorded in the returned problems, so the caller can say it was not loaded.
pub fn load_screen_files(root: &Path) -> (Vec<ScreenConfig>, Vec<LoadProblem>) {
    let (located, problems) = load_screen_files_located(root);
    (located.into_iter().map(|(_, s)| s).collect(), problems)
}

// frob:ticket 01M9PTHPVGRNGWDG3SPRPFHRNA
/// [`load_screen_files`] with each screen paired with its file, relative to the project root.
pub fn load_screen_files_located(root: &Path) -> (Vec<(String, ScreenConfig)>, Vec<LoadProblem>) {
    let dir = root.join(SCREENS_DIR);
    let mut problems = Vec::new();
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            tracing::debug!("no screens directory");
            return (Vec::new(), problems);
        }
        Err(err) => {
            problems.push(LoadProblem {
                path: SCREENS_DIR.to_owned(),
                message: format!("screens directory unreadable: {err}"),
            });
            return (Vec::new(), problems);
        }
    };
    let mut names = Vec::new();
    for entry in entries {
        match entry {
            Ok(e) => {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.ends_with(SCREEN_SUFFIX) {
                    names.push(name);
                }
            }
            Err(err) => problems.push(LoadProblem {
                path: SCREENS_DIR.to_owned(),
                message: format!("directory entry unreadable: {err}"),
            }),
        }
    }
    let (names, left_out) = crate::read_file::cap_names(names);
    if left_out > 0 {
        problems.push(LoadProblem {
            path: SCREENS_DIR.to_owned(),
            message: crate::read_file::left_out_message(left_out),
        });
    }
    let mut budget = crate::read_file::ByteBudget::for_dir();
    let mut screens = Vec::new();
    for name in names {
        let rel = format!("{SCREENS_DIR}/{name}");
        let parsed = crate::read_file::read_design_file(&dir.join(&name))
            .map_err(|err| format!("screen file unreadable: {err}"))
            .and_then(|text| {
                if budget.take(text.len()) {
                    Ok(text)
                } else {
                    Err(crate::read_file::over_budget_message())
                }
            })
            .and_then(|text| {
                parse_screen_file(&text).map_err(|err| format!("screen file invalid: {err}"))
            });
        match parsed {
            Ok(screen) => screens.push((rel, screen)),
            Err(message) => {
                tracing::warn!(path = %rel, %message, "screen file skipped");
                problems.push(LoadProblem { path: rel, message });
            }
        }
    }
    (screens, problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::{ScreenKind, ScreenStatus};

    const FILE: &str = r#"
id = "home"
entry = "/"
kinds = ["interactive", "form"]
landmarks = ["main", "nav"]
headings = ["Welcome"]
copy_keys = ["home.title"]
status = "ready"
content_hash = "abc"

[[states]]
id = "default"

[[states]]
id = "hover"
diff_against = "default"
"#;

    // frob:tests crates/crunk-spec/src/screen_file.rs::parse_screen_file
    #[test]
    fn screen_file_parses_extended_fields() {
        let s = parse_screen_file(FILE).expect("parses");
        assert_eq!(s.kinds, [ScreenKind::Interactive, ScreenKind::Form]);
        assert_eq!(s.status, Some(ScreenStatus::Ready));
        assert_eq!(s.landmarks, ["main", "nav"]);
        assert_eq!(s.copy_keys, ["home.title"]);
        assert_eq!(s.content_hash.as_deref(), Some("abc"));
    }

    // frob:tests crates/crunk-spec/src/screen_file.rs::parse_screen_file
    #[test]
    fn screen_file_rejects_bad_states() {
        let none = "id = \"a\"\nentry = \"/\"\nstates = []\n";
        assert!(matches!(
            parse_screen_file(none),
            Err(ScreenFileError::NoStates(_))
        ));
        let dup = "id = \"a\"\nentry = \"/\"\n[[states]]\nid = \"x\"\n[[states]]\nid = \"x\"\n";
        assert!(matches!(
            parse_screen_file(dup),
            Err(ScreenFileError::DuplicateState { .. })
        ));
        let dang = "id = \"a\"\nentry = \"/\"\n[[states]]\nid = \"x\"\ndiff_against = \"y\"\n";
        assert!(matches!(
            parse_screen_file(dang),
            Err(ScreenFileError::DanglingDiff { .. })
        ));
        assert!(matches!(
            parse_screen_file("id = 3"),
            Err(ScreenFileError::Parse(_))
        ));
    }

    // frob:tests crates/crunk-spec/src/table.rs::ScreenConfig
    #[test]
    fn old_screen_tables_serialize_without_new_fields() {
        let s = parse_screen_file("id = \"a\"\nentry = \"/\"\n[[states]]\nid = \"x\"\n")
            .expect("parses");
        let json = serde_json::to_string(&s).expect("json");
        for k in [
            "kinds",
            "landmarks",
            "headings",
            "copy_keys",
            "status",
            "content_hash",
        ] {
            assert!(!json.contains(k), "{k} leaked into {json}");
        }
    }
}
