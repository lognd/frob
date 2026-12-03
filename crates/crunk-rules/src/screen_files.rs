//! The authored screen spec files (`design/screens/*.screen.toml`) as the STATE rules read them:
//! each parsed into a [`ScreenConfig`] with its text kept so findings can anchor.

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH

use crunk_spec::table::{ScreenConfig, ScreenKind};
use crunk_spec::{DesignSpec, parse_screen_file};

use crate::component_files::TokenLookup;
use crate::file_problem::{DesignFileProblem, fingerprint_files, line_offset};
use crate::sheets::site_path;

/// The project directory holding the authored screen files, relative to the root.
pub const SCREENS_DIR: &str = "design/screens";

/// The file suffix that marks a screen file.
pub const SCREEN_SUFFIX: &str = ".screen.toml";

/// One screen file that parsed.
#[derive(Debug, Clone)]
pub struct ScreenFile {
    /// The file, relative to the project root with forward slashes.
    pub path: String,
    /// The file's text, for anchoring findings.
    pub text: String,
    /// The parsed screen.
    pub screen: ScreenConfig,
}

impl ScreenFile {
    /// Byte offset of the first line starting with `key` (a top-level key), 0 when absent.
    #[must_use]
    pub fn offset_of(&self, key: &str) -> usize {
        line_offset(&self.text, |line| line.starts_with(key))
    }

    /// The state ids this screen declares.
    pub fn state_ids(&self) -> impl Iterator<Item = &str> {
        self.screen.states.iter().map(|s| s.id.as_str())
    }

    /// The states `kind` requires that this screen does not declare, in requirement order.
    #[must_use]
    pub fn missing_states(&self, kind: ScreenKind) -> Vec<&'static str> {
        required_states(kind)
            .iter()
            .copied()
            .filter(|need| !self.state_ids().any(|id| id == *need))
            .collect()
    }
}

/// The state ids a screen of `kind` must declare (STATE001, 002, 003 and 006).
#[must_use]
pub const fn required_states(kind: ScreenKind) -> &'static [&'static str] {
    match kind {
        ScreenKind::Interactive => &["default", "hover", "focus-visible", "active", "disabled"],
        ScreenKind::DataBound => &["loading", "empty", "error", "partial"],
        ScreenKind::Form => &["error", "success", "validation"],
        ScreenKind::Game => &["menu-default", "pause", "disconnect", "low-hull", "death"],
    }
}

// frob:ticket 01M5EF4AEM3BG06QWEX6081JS9
/// The content hash of a screen: blake3 over its canonical JSON with `status` and `content_hash`
/// cleared, so recording the hash does not change it, followed by the resolved default value of
/// every token in `tokens` (in name order), so changing a token invalidates the hash. A token
/// that does not resolve contributes its name only.
///
/// A `ScreenConfig` always serializes to JSON; were it ever not, its debug form is hashed instead of panicking.
#[must_use]
pub fn content_hash(screen: &ScreenConfig, tokens: &TokenLookup) -> String {
    let mut body = screen.clone();
    body.status = None;
    body.content_hash = None;
    let json = serde_json::to_string(&body).unwrap_or_else(|_| format!("{body:?}"));
    let mut hasher = blake3::Hasher::new();
    hasher.update(json.as_bytes());
    for name in tokens.names() {
        hasher.update(b"\0");
        hasher.update(name.as_bytes());
        if let Some(v) = tokens.resolved_json(&name) {
            hasher.update(b"=");
            hasher.update(v.as_bytes());
        }
    }
    hasher.finalize().to_hex().to_string()
}

/// Every authored screen file of a project that parsed, sorted by path.
#[derive(Debug, Clone, Default)]
pub struct ScreenFacts {
    /// The files, in path order.
    pub files: Vec<ScreenFile>,
    /// The files that could not be read or parsed, in path order (SPEC001).
    pub problems: Vec<DesignFileProblem>,
}

impl ScreenFacts {
    /// Read and parse `<root>/design/screens/*.screen.toml`; a missing directory gives no files,
    /// and an unreadable or invalid file becomes a [`DesignFileProblem`].
    pub fn load(spec: &DesignSpec) -> Self {
        let dir = spec.root.join(SCREENS_DIR);
        let mut paths: Vec<_> = match std::fs::read_dir(&dir) {
            Ok(entries) => entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().ends_with(SCREEN_SUFFIX))
                })
                .collect(),
            Err(_) => Vec::new(),
        };
        paths.sort();
        let mut problems = Vec::new();
        let files: Vec<ScreenFile> = paths
            .into_iter()
            .filter_map(|path| {
                let rel = site_path(spec, &path);
                let text = crunk_spec::read_design_file(&path)
                    .map_err(|err| {
                        problems.push(DesignFileProblem::new(&rel, "screen file unreadable", &err));
                    })
                    .ok()?;
                let screen = parse_screen_file(&text)
                    .map_err(|err| {
                        problems.push(DesignFileProblem::new(&rel, "screen file invalid", &err));
                    })
                    .ok()?;
                tracing::debug!(path = %rel, states = screen.states.len(), "screen file loaded");
                Some(ScreenFile {
                    path: rel,
                    text,
                    screen,
                })
            })
            .collect();
        Self { files, problems }
    }

    /// A stable digest of the files' paths and texts, for the repo digest.
    pub fn fingerprint(&self) -> String {
        fingerprint_files(
            self.files
                .iter()
                .map(|f| (f.path.as_str(), f.text.as_str())),
            &self.problems,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> ScreenFile {
        ScreenFile {
            path: "design/screens/a.screen.toml".into(),
            text: text.into(),
            screen: parse_screen_file(text).expect("parses"),
        }
    }

    const TEXT: &str =
        "id = \"a\"\nentry = \"/\"\nkinds = [\"form\"]\n[[states]]\nid = \"error\"\n";

    // frob:tests crates/crunk-rules/src/screen_files.rs::ScreenFile.missing_states
    #[test]
    fn missing_states_lists_what_the_kind_still_needs() {
        let f = file(TEXT);
        assert_eq!(
            f.missing_states(ScreenKind::Form),
            ["success", "validation"]
        );
        assert!(f.missing_states(ScreenKind::DataBound).contains(&"loading"));
    }

    // frob:tests crates/crunk-rules/src/screen_files.rs::ScreenFile.offset_of
    #[test]
    fn offset_of_finds_a_top_level_key_line() {
        let f = file(TEXT);
        assert_eq!(f.offset_of("kinds"), TEXT.find("kinds").expect("kinds"));
        assert_eq!(f.offset_of("nope"), 0);
    }

    // frob:tests crates/crunk-rules/src/screen_files.rs::content_hash
    #[test]
    fn content_hash_ignores_status_and_the_hash_itself() {
        let mut s = file(TEXT).screen;
        let none = TokenLookup::default();
        let h = content_hash(&s, &none);
        s.status = Some(crunk_spec::table::ScreenStatus::Ready);
        s.content_hash = Some("x".into());
        assert_eq!(content_hash(&s, &none), h);
        s.headings.push("Hi".into());
        assert_ne!(content_hash(&s, &none), h);
    }

    // frob:tests crates/crunk-rules/src/screen_files.rs::content_hash
    #[test]
    fn content_hash_folds_in_resolved_token_values() {
        let s = file(TEXT).screen;
        let tokens = |ink: &str| {
            let set = crunk_tokens::dialect::parse(
                &format!("[color.ink]\nvalue = \"{ink}\"\n"),
                "t.toml",
            )
            .expect("token file compiles");
            let facts = crate::token_files::TokenFacts {
                files: vec![crate::token_files::TokenFile {
                    path: "t.toml".into(),
                    text: String::new(),
                    set: Ok(set),
                }],
                merge_error: None,
            };
            TokenLookup::new(None, Some(&facts))
        };
        let (a, b) = (tokens("#111111"), tokens("#222222"));
        assert!(!a.names().is_empty(), "the fixture defines a token");
        assert_eq!(content_hash(&s, &a), content_hash(&s, &tokens("#111111")));
        assert_ne!(content_hash(&s, &a), content_hash(&s, &b));
        assert_ne!(
            content_hash(&s, &a),
            content_hash(&s, &TokenLookup::default())
        );
    }

    // frob:tests crates/crunk-rules/src/screen_files.rs::ScreenFacts.fingerprint
    #[test]
    fn fingerprint_changes_with_the_text() {
        let a = ScreenFacts {
            files: vec![file(TEXT)],
            ..Default::default()
        };
        let b = ScreenFacts {
            files: vec![file(&format!("{TEXT}# x\n"))],
            ..Default::default()
        };
        assert_ne!(a.fingerprint(), b.fingerprint());
    }
}
