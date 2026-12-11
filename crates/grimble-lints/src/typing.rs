//! `TYPING001`: strict null or type checking disabled in project configuration.
//!
//! The check parses one config file (`tsconfig.json` as a syntax tree, a `.csproj` as `MSBuild`
//! XML, `pyproject.toml` as TOML); it only reports sites naming the exact key to set. Every
//! finding is an Error (docs/design/shared/rules.md section 6.1).

// frob:ticket 01M4D95N49XQ50SFQNHS82E1JG

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use gob_symbols::parse_project;
use gob_text::line_of;
use serde::Deserialize;
use toml::Spanned;
use tracing::debug;
use tree_sitter::Node;

use crate::res::text;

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

/// The `key` pair of object node `obj` (a string or bare-identifier key), if it has one.
// frob:ticket 01M9H5YHJHH8185AFDDF9XKN5J
fn object_pair<'t>(obj: Node<'t>, key: &str, src: &str) -> Option<Node<'t>> {
    let mut cursor = obj.walk();
    obj.named_children(&mut cursor).find(|pair| {
        pair.kind() == "pair"
            && pair
                .child_by_field_name("key")
                .is_some_and(|k| text(k, src).trim_matches(['"', '\'']) == key)
    })
}

/// The value node of the `key` pair of object node `obj`.
// frob:ticket 01M9H5YHJHH8185AFDDF9XKN5J
fn object_value<'t>(obj: Node<'t>, key: &str, src: &str) -> Option<Node<'t>> {
    object_pair(obj, key, src)?.child_by_field_name("value")
}

/// The top-level object of a tsconfig parsed as a parenthesised TypeScript expression.
// frob:ticket 01M9H5YHJHH8185AFDDF9XKN5J
fn root_object(root: Node<'_>) -> Option<Node<'_>> {
    let mut node = root;
    loop {
        if node.kind() == "object" {
            return Some(node);
        }
        let mut cursor = node.walk();
        let next = node
            .named_children(&mut cursor)
            .find(|c| c.kind() != "comment")?;
        node = next;
    }
}

/// `TYPING001` sites of a tsconfig, read from the syntax tree of the file as a TypeScript
/// expression (which already admits comments and trailing commas); `compilerOptions.strict`
/// is the setting, so a `strict` key elsewhere or inside a string is never mistaken for it.
// frob:ticket 01M9GMW7HT341DQJAHKE5EMPXM
// frob:ticket 01M9H5YHJHH8185AFDDF9XKN5J
fn scan_tsconfig(text: &str) -> Vec<Site> {
    // The wrapper adds no line before the file's own, and the newline ends a trailing comment.
    let wrapped = format!("({text}\n)");
    let ParseResult::Parsed(tree) = parse(Language::TypeScript, &wrapped, &ParseLimits::default())
    else {
        debug!("typing001 tsconfig did not parse");
        return Vec::new();
    };
    let Some(top) = root_object(tree.root()) else {
        return Vec::new();
    };
    let Some(options) = object_value(top, "compilerOptions", &wrapped) else {
        return Vec::new();
    };
    let strict = (options.kind() == "object")
        .then(|| object_pair(options, "strict", &wrapped))
        .flatten();
    let site = |line| Site {
        line,
        fix: TSCONFIG_FIX,
        message: TSCONFIG_MSG,
    };
    match strict {
        Some(pair) => {
            let off = pair
                .child_by_field_name("value")
                .is_some_and(|v| v.kind() == "false");
            if off {
                vec![site(pair.start_position().row + 1)]
            } else {
                Vec::new()
            }
        }
        // An extended config may supply strict; only flag a self-contained one.
        None if object_pair(top, "extends", &wrapped).is_some() => Vec::new(),
        None => vec![site(1)],
    }
}

/// `TYPING001` sites of a project file: the `Nullable` property of its parsed `MSBuild` XML.
// frob:ticket 01M9GMW7HT341DQJAHKE5EMPXM
// frob:ticket 01M9H5YHJHH8185AFDDF9XKN5J
fn scan_csproj(text: &str) -> Vec<Site> {
    let Ok(project) = parse_project("project.csproj", text) else {
        debug!("typing001 project file is not well-formed MSBuild XML");
        return Vec::new();
    };
    let site = |line| Site {
        line,
        fix: CSPROJ_FIX,
        message: CSPROJ_MSG,
    };
    match project.nullable {
        Some(n) if n.value.eq_ignore_ascii_case("enable") => Vec::new(),
        Some(n) => vec![site(n.line)],
        None => vec![site(1)],
    }
}

/// The `[tool.mypy]` and `[tool.pyright]` tables of a `pyproject.toml` that `TYPING001` reads.
#[derive(Debug, Default, Deserialize)]
struct PyTools {
    mypy: Option<MypyTable>,
    pyright: Option<PyrightTable>,
}

/// `[tool.mypy]`: only `strict`, with its source span.
#[derive(Debug, Deserialize)]
struct MypyTable {
    strict: Option<Spanned<toml::Value>>,
}

/// `[tool.pyright]`: only `typeCheckingMode`, with its source span.
#[derive(Debug, Deserialize)]
struct PyrightTable {
    #[serde(rename = "typeCheckingMode")]
    mode: Option<Spanned<toml::Value>>,
}

/// A `pyproject.toml` document, reduced to its `[tool]` table.
#[derive(Debug, Default, Deserialize)]
struct PyProject {
    #[serde(default)]
    tool: PyTools,
}

/// `TYPING001` sites of a `pyproject.toml`, from its TOML parse (dotted keys, inline tables and
/// quoting all resolve) with each value's own source line.
// frob:ticket 01M9GMW7HT341DQJAHKE5EMPXM
// frob:ticket 01M9H5YHJHH8185AFDDF9XKN5J
fn scan_pyproject(text: &str) -> Vec<Site> {
    let Ok(doc) = toml::from_str::<PyProject>(text) else {
        debug!("typing001 pyproject.toml is not valid TOML");
        return Vec::new();
    };
    let mut sites = Vec::new();
    if let Some(strict) = doc.tool.mypy.and_then(|m| m.strict)
        && strict.get_ref().as_bool() == Some(false)
    {
        sites.push(Site {
            line: line_of(text, strict.span().start),
            fix: "strict = true",
            message: "mypy strict mode is off; set strict = true under [tool.mypy]",
        });
    }
    if let Some(mode) = doc.tool.pyright.and_then(|p| p.mode)
        && matches!(mode.get_ref().as_str(), Some("off" | "basic"))
    {
        sites.push(Site {
            line: line_of(text, mode.span().start),
            fix: "typeCheckingMode = \"strict\"",
            message: "pyright is not strict; set typeCheckingMode = \"strict\" under [tool.pyright]",
        });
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

    // frob:ticket 01M9H5YHJHH8185AFDDF9XKN5J
    // frob:tests crates/grimble-lints/src/typing.rs::scan_tsconfig
    #[test]
    fn tsconfig_key_inside_a_string_value_is_not_the_setting() {
        let text = r#"{"compilerOptions": {"d": "\"strict\": false", "strict": true}}"#;
        assert!(scan(ConfigKind::TsConfig, text).is_empty());
    }

    // frob:ticket 01M9H5YHJHH8185AFDDF9XKN5J
    // frob:tests crates/grimble-lints/src/typing.rs::scan_tsconfig
    #[test]
    fn tsconfig_comments_trailing_commas_and_non_ascii_keep_the_line() {
        let text = "// head\n{\n  \"name\": \"café 世界\", /* é */\n  \"compilerOptions\": {\n    \"strict\": false, // off\n  },\n}\n// tail";
        let sites = scan(ConfigKind::TsConfig, text);
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].line, 5);
    }

    // frob:ticket 01M9GMW7HT341DQJAHKE5EMPXM
    // frob:tests crates/grimble-lints/src/typing.rs::scan_csproj
    #[test]
    fn csproj_nullable_site_names_its_line_and_a_comment_is_not_the_setting() {
        let text = "<Project>\n<!-- <Nullable>enable</Nullable> -->\n<PropertyGroup>\n<Nullable>disable</Nullable>\n</PropertyGroup>\n</Project>";
        let sites = scan(ConfigKind::CsProj, text);
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].line, 4);
        assert!(scan(ConfigKind::CsProj, "<Project><oops></Project>").is_empty());
    }

    // frob:ticket 01M9GMW7HT341DQJAHKE5EMPXM
    // frob:tests crates/grimble-lints/src/typing.rs::scan_pyproject
    #[test]
    fn pyproject_reads_dotted_keys_and_ignores_comments() {
        let t = "# strict = false\n[tool]\nmypy.strict = false\n[tool.pyright]\ntypeCheckingMode = 'off'\n";
        let sites = scan(ConfigKind::PyProject, t);
        let lines: Vec<usize> = sites.iter().map(|s| s.line).collect();
        assert_eq!(lines, [3, 5]);
        assert!(scan(ConfigKind::PyProject, "[tool.mypy\nstrict = false").is_empty());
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
