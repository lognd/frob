//! `TYPING001`: strict null or type checking disabled in project configuration.
//!
//! The check is textual over one config file (`tsconfig.json`, a `.csproj`, `pyproject.toml`);
//! it only reports sites naming the exact key to set. Every finding is an Error
//! (docs/design/shared/rules.md section 6.1).

// frob:ticket 01M4D95N49XQ50SFQNHS82E1JG

use gob_text::line_of;
use tracing::debug;

/// The project config file kinds `TYPING001` understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigKind {
    /// A `tsconfig*.json` file.
    TsConfig,
    /// A `.csproj` project file.
    CsProj,
    /// A `pyproject.toml` file (mypy and pyright tables).
    PyProject,
}

impl ConfigKind {
    /// Classify a file name, or `None` when it is not a recognised config file.
    pub fn of_file_name(name: &str) -> Option<Self> {
        if name.starts_with("tsconfig")
            && name
                .rsplit('.')
                .next()
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        {
            Some(Self::TsConfig)
        } else if name
            .rsplit('.')
            .next()
            .is_some_and(|e| e.eq_ignore_ascii_case("csproj"))
        {
            Some(Self::CsProj)
        } else if name == "pyproject.toml" {
            Some(Self::PyProject)
        } else {
            None
        }
    }
}

/// One config site with strictness disabled or unset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// 1-based line of the offending key (1 when the key is absent).
    pub line: usize,
    /// The exact key and value to set, e.g. `"strict": true`.
    pub fix: &'static str,
    /// Human-readable explanation.
    pub message: &'static str,
}

/// Find strictness-disabled sites in one config file.
pub fn scan(kind: ConfigKind, text: &str) -> Vec<Site> {
    let sites = match kind {
        ConfigKind::TsConfig => scan_tsconfig(text),
        ConfigKind::CsProj => scan_csproj(text),
        ConfigKind::PyProject => scan_pyproject(text),
    };
    debug!(?kind, sites = sites.len(), "typing001 scan");
    sites
}

/// The rule id this module backs.
pub const RULE_ID: &str = "TYPING001";

/// One `TYPING001` finding: a [`Site`] bound to its file and rule id; always an Error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Always [`RULE_ID`].
    pub rule_id: &'static str,
    /// The config file path as given to [`check`].
    pub path: String,
    /// 1-based line of the offending key.
    pub line: usize,
    /// Human-readable explanation.
    pub message: &'static str,
    /// The exact key and value to set.
    pub fix: &'static str,
}

/// Run the `TYPING001` rule over one file: classify it by name, scan it, emit findings.
pub fn check(path: &str, text: &str) -> Vec<Finding> {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let Some(kind) = ConfigKind::of_file_name(name) else {
        debug!(path, "typing001 skip: not a recognised config file");
        return Vec::new();
    };
    let findings: Vec<Finding> = scan(kind, text)
        .into_iter()
        .map(|s| Finding {
            rule_id: RULE_ID,
            path: path.to_owned(),
            line: s.line,
            message: s.message,
            fix: s.fix,
        })
        .collect();
    debug!(path, findings = findings.len(), "typing001 check");
    findings
}

const TSCONFIG_FIX: &str = "\"strict\": true";
const TSCONFIG_MSG: &str =
    "tsconfig does not enable strict type checking; set compilerOptions.strict to true";
const CSPROJ_MSG: &str = "csproj does not enable nullable reference types; set <Nullable>enable</Nullable> in a PropertyGroup";
const CSPROJ_FIX: &str = "<Nullable>enable</Nullable>";

/// Blank out `//` and `/* */` comments (keeping newlines and every byte offset) so key search
/// ignores them. Bytes outside comments are copied verbatim, so multi-byte text survives.
fn strip_json_comments(text: &str) -> String {
    let b = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let (mut i, mut in_str) = (0, false);
    while i < b.len() {
        let c = b[i];
        if in_str {
            out.push(c);
            if c == b'\\' && i + 1 < b.len() {
                out.push(b[i + 1]);
                i += 1;
            } else if c == b'"' {
                in_str = false;
            }
        } else if c == b'"' {
            in_str = true;
            out.push(c);
        } else if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                out.push(b' ');
                i += 1;
            }
            continue;
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            let end = text[i + 2..].find("*/").map_or(b.len(), |n| i + 2 + n + 2);
            out.extend(
                b[i..end]
                    .iter()
                    .map(|&x| if x == b'\n' { b'\n' } else { b' ' }),
            );
            i = end;
            continue;
        } else {
            out.push(c);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Offset of the object key `"key"` followed by `:` and the trimmed text after the colon; a
/// quoted string that merely contains the key text (a value, an escaped quote) never matches.
fn json_value<'a>(text: &'a str, key: &str) -> Option<(usize, &'a str)> {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'"' {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        while i < b.len() && b[i] != b'"' {
            i += if b[i] == b'\\' { 2 } else { 1 };
        }
        let body = text.get(start + 1..i)?;
        i += 1;
        if body != key {
            continue;
        }
        let after = text.get(i..).unwrap_or("").trim_start();
        if let Some(rest) = after.strip_prefix(':') {
            return Some((start, rest.trim_start()));
        }
    }
    None
}

fn scan_tsconfig(text: &str) -> Vec<Site> {
    let clean = strip_json_comments(text);
    match json_value(&clean, "strict") {
        Some((at, v)) if v.starts_with("false") => {
            vec![Site {
                line: line_of(&clean, at),
                fix: TSCONFIG_FIX,
                message: TSCONFIG_MSG,
            }]
        }
        Some(_) => Vec::new(),
        // An extended config may supply strict; only flag a self-contained one.
        None if json_value(&clean, "extends").is_some() => Vec::new(),
        None if json_value(&clean, "compilerOptions").is_none() => Vec::new(),
        None => vec![Site {
            line: 1,
            fix: TSCONFIG_FIX,
            message: TSCONFIG_MSG,
        }],
    }
}

fn scan_csproj(text: &str) -> Vec<Site> {
    match text.find("<Nullable>") {
        Some(at) => {
            let val = text[at + 10..].split('<').next().unwrap_or("").trim();
            if val.eq_ignore_ascii_case("enable") {
                Vec::new()
            } else {
                vec![Site {
                    line: line_of(text, at),
                    fix: CSPROJ_FIX,
                    message: CSPROJ_MSG,
                }]
            }
        }
        None if text.contains("<Project") => vec![Site {
            line: 1,
            fix: CSPROJ_FIX,
            message: CSPROJ_MSG,
        }],
        None => Vec::new(),
    }
}

fn scan_pyproject(text: &str) -> Vec<Site> {
    let mut sites = Vec::new();
    let mut table = String::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.starts_with('[') {
            table = line.trim_matches(|c| c == '[' || c == ']').to_string();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim().trim_matches('"').trim_matches('\''));
        if table == "tool.mypy" && k == "strict" && v.starts_with("false") {
            sites.push(Site {
                line: idx + 1,
                fix: "strict = true",
                message: "mypy strict mode is off; set strict = true under [tool.mypy]",
            });
        } else if table == "tool.pyright" && k == "typeCheckingMode" && matches!(v, "off" | "basic")
        {
            sites.push(Site {
                line: idx + 1,
                fix: "typeCheckingMode = \"strict\"",
                message: "pyright is not strict; set typeCheckingMode = \"strict\" under [tool.pyright]",
            });
        }
    }
    sites
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tsconfig_strict_false_or_unset_is_a_site_and_strict_true_is_clean() {
        let off = scan(
            ConfigKind::TsConfig,
            "{\n  \"compilerOptions\": {\n    \"strict\": false\n  }\n}",
        );
        assert_eq!(off.len(), 1);
        assert_eq!(off[0].line, 3);
        assert_eq!(off[0].fix, "\"strict\": true");
        assert_eq!(
            scan(ConfigKind::TsConfig, "{\"compilerOptions\":{}}").len(),
            1
        );
        assert!(
            scan(
                ConfigKind::TsConfig,
                "{\"compilerOptions\":{\"strict\": true}}"
            )
            .is_empty()
        );
        assert!(
            scan(
                ConfigKind::TsConfig,
                "{\"extends\":\"./base\",\"compilerOptions\":{}}"
            )
            .is_empty()
        );
        assert!(
            scan(
                ConfigKind::TsConfig,
                "{\"compilerOptions\":{ // \"strict\": false\n\"strict\": true}}"
            )
            .is_empty()
        );
    }

    // frob:tests crates/grimble-lints/src/typing.rs::strip_json_comments
    #[test]
    fn comment_stripping_keeps_non_ascii_text_and_offsets() {
        let src = "{\"name\": \"café 世界\", /* é */ \"k\": 1 // é\n}";
        let out = strip_json_comments(src);
        assert!(out.contains("café 世界"), "{out}");
        assert_eq!(out.len(), src.len());
        assert!(!out.contains("//"), "{out}");
        assert_eq!(
            strip_json_comments("{ /* never closed"),
            "{                "
        );
    }

    // frob:tests crates/grimble-lints/src/typing.rs::json_value
    #[test]
    fn json_value_matches_keys_not_string_contents() {
        let text = r#"{"note": "set \"strict\": false", "strict": true}"#;
        let (at, v) = json_value(text, "strict").expect("key found");
        assert_eq!(&text[at..at + 8], "\"strict\"");
        assert!(v.starts_with("true"), "{v}");
        assert!(json_value(r#"{"a": "strict"}"#, "strict").is_none());
        assert!(json_value(r#"{"a": "strict"#, "strict").is_none());
    }

    #[test]
    fn tsconfig_key_inside_a_string_value_is_not_the_setting() {
        let text = r#"{"compilerOptions": {"d": "\"strict\": false", "strict": true}}"#;
        assert!(scan(ConfigKind::TsConfig, text).is_empty());
    }

    #[test]
    fn csproj_needs_nullable_enable() {
        assert_eq!(scan(ConfigKind::CsProj, "<Project>\n</Project>").len(), 1);
        assert_eq!(
            scan(
                ConfigKind::CsProj,
                "<Project><PropertyGroup><Nullable>disable</Nullable></PropertyGroup></Project>"
            )
            .len(),
            1
        );
        assert!(
            scan(
                ConfigKind::CsProj,
                "<Project><PropertyGroup><Nullable>enable</Nullable></PropertyGroup></Project>"
            )
            .is_empty()
        );
    }

    #[test]
    fn pyproject_flags_lax_mypy_and_pyright_only() {
        let t = "[tool.mypy]\nstrict = false\n[tool.pyright]\ntypeCheckingMode = \"basic\"\n";
        assert_eq!(scan(ConfigKind::PyProject, t).len(), 2);
        let ok = "[tool.mypy]\nstrict = true\n[tool.pyright]\ntypeCheckingMode = \"strict\"\n";
        assert!(scan(ConfigKind::PyProject, ok).is_empty());
    }

    #[test]
    fn file_names_classify() {
        assert_eq!(
            ConfigKind::of_file_name("tsconfig.build.json"),
            Some(ConfigKind::TsConfig)
        );
        assert_eq!(
            ConfigKind::of_file_name("a.csproj"),
            Some(ConfigKind::CsProj)
        );
        assert_eq!(
            ConfigKind::of_file_name("pyproject.toml"),
            Some(ConfigKind::PyProject)
        );
        assert_eq!(ConfigKind::of_file_name("x.json"), None);
    }

    #[test]
    fn check_emits_advisory_findings_for_config_files_only() {
        let f = check(
            "web/tsconfig.json",
            "{\"compilerOptions\": {\"strict\": false}}",
        );
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].rule_id, "TYPING001");
        assert_eq!(f[0].path, "web/tsconfig.json");
        assert_eq!(f[0].fix, "\"strict\": true");
        assert!(check("src/main.rs", "strict = false").is_empty());
        assert!(
            check(
                "a/tsconfig.json",
                "{\"compilerOptions\": {\"strict\": true}}"
            )
            .is_empty()
        );
    }
}
