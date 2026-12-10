//! Lexical joins of repo-relative, forward-slash paths: no filesystem access, no symlink resolution.

// frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
/// The directory part of the repo-relative file path `path`; empty at the top.
pub fn dir_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

// frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
/// `rel` resolved against the directory `base`, with `.` and empty segments dropped; `None` when a `..` climbs above the top.
pub fn normalize(base: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for seg in base.split('/').chain(rel.split('/')) {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            s => parts.push(s),
        }
    }
    Some(parts.join("/"))
}

// frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
/// `rel` resolved against the directory `base` like [`normalize`], but a `..` that climbs above the top is kept in the result instead of failing.
pub fn normalize_keeping_parents(base: &str, rel: &str) -> String {
    let mut parts: Vec<&str> = base.split('/').filter(|p| !p.is_empty()).collect();
    for seg in rel.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") {
                    parts.pop();
                } else {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
    // frob:tests crates/gob-path/src/lexical.rs::dir_of
    #[test]
    fn dir_of_is_the_part_before_the_last_slash() {
        assert_eq!(dir_of("a/b/c.md"), "a/b");
        assert_eq!(dir_of("c.md"), "");
    }

    // frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
    // frob:tests crates/gob-path/src/lexical.rs::normalize
    #[test]
    fn normalize_resolves_dots_and_refuses_to_escape() {
        assert_eq!(normalize("docs/a", "../b.md").as_deref(), Some("docs/b.md"));
        assert_eq!(normalize("", "./x//y").as_deref(), Some("x/y"));
        assert_eq!(normalize("docs", "../../x"), None);
    }

    // frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
    // frob:tests crates/gob-path/src/lexical.rs::normalize_keeping_parents
    #[test]
    fn normalize_keeping_parents_keeps_the_climb() {
        assert_eq!(
            normalize_keeping_parents("crates/a", "../b/x.rs"),
            "crates/b/x.rs"
        );
        assert_eq!(normalize_keeping_parents("a", "../../x"), "../x");
    }
}
