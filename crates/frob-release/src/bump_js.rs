//! The JavaScript half of `frob release bump`: `package.json` versions and the `package-lock.json` copies.
//!
//! A repository with a root `package.json` that declares a `version` is bumped in lockstep with its Cargo
//! workspace: the root manifest, every workspace member's manifest (`workspaces` as an array or
//! `{ "packages": [...] }`, or `pnpm-workspace.yaml`'s `packages`), the exact-version pins members hold on
//! each other, and the same versions repeated in `package-lock.json`. Edits are made in the JSON text itself
//! (the span of one string value is replaced), so indentation, key order and the rest of the file are kept.

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ

use std::collections::BTreeSet;
use std::fs;
use std::ops::Range;
use std::path::Path;

use gob_version::parse_semver;
use serde_json::Value;

use crate::bump::{BumpError, Edit};

/// The dependency tables of a `package.json`.
const DEP_TABLES: [&str; 4] = [
    "dependencies",
    "devDependencies",
    "peerDependencies",
    "optionalDependencies",
];

/// One workspace member: its directory and its package name.
struct Member {
    dir: String,
    name: String,
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// Index of the first non-whitespace byte at or after `i`.
fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while b.get(i).is_some_and(u8::is_ascii_whitespace) {
        i += 1;
    }
    i
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// Index of the closing quote of the string whose opening quote is at `i`.
fn string_end(b: &[u8], i: usize) -> Option<usize> {
    let mut j = i + 1;
    while let Some(&c) = b.get(j) {
        match c {
            b'\\' => j += 2,
            b'"' => return Some(j),
            _ => j += 1,
        }
    }
    None
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// Exclusive end of the object or array whose opening bracket is at `i`.
fn container_end(b: &[u8], i: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut j = i;
    while let Some(&c) = b.get(j) {
        match c {
            b'"' => j = string_end(b, j)?,
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// Exclusive end of the JSON value that starts at `i`.
fn value_end(b: &[u8], i: usize) -> Option<usize> {
    match b.get(i)? {
        b'"' => string_end(b, i).map(|e| e + 1),
        b'{' | b'[' => container_end(b, i),
        _ => {
            let mut j = i;
            while b
                .get(j)
                .is_some_and(|c| !c.is_ascii_whitespace() && !matches!(c, b',' | b'}' | b']'))
            {
                j += 1;
            }
            Some(j)
        }
    }
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// The byte range of the string value (without its quotes) at `path` below the value that starts at `i`.
fn find(b: &[u8], i: usize, path: &[&str]) -> Option<Range<usize>> {
    let i = skip_ws(b, i);
    let Some((key, rest)) = path.split_first() else {
        let end = (b.get(i) == Some(&b'"')).then(|| string_end(b, i))??;
        return Some(i + 1..end);
    };
    if b.get(i) != Some(&b'{') {
        return None;
    }
    let mut j = i + 1;
    loop {
        j = skip_ws(b, j);
        if b.get(j) != Some(&b'"') {
            return None;
        }
        let key_end = string_end(b, j)?;
        let name = &b[j + 1..key_end];
        j = skip_ws(b, key_end + 1);
        if b.get(j) != Some(&b':') {
            return None;
        }
        j = skip_ws(b, j + 1);
        if name == key.as_bytes() {
            return find(b, j, rest);
        }
        j = skip_ws(b, value_end(b, j)?);
        if b.get(j) != Some(&b',') {
            return None;
        }
        j += 1;
    }
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// The string value at `path` in `text`, when there is one.
fn get_string<'a>(text: &'a str, path: &[&str]) -> Option<&'a str> {
    find(text.as_bytes(), 0, path).map(|r| &text[r])
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// Replace the string value at `path` with `new`; true when the text changed.
fn set_string(text: &mut String, path: &[&str], new: &str) -> bool {
    let Some(range) = find(text.as_bytes(), 0, path) else {
        return false;
    };
    if text[range.clone()] == *new {
        return false;
    }
    text.replace_range(range, new);
    true
}

// frob:ticket 01M9YQ7FZ1A627E7GX9PVS9X7B
/// The requirement that pins `version` the way `spec` pinned the old one: a leading `^`, `~` or `=` is kept.
/// `None` for anything that is not one exact version (`workspace:*`, a range, a tag, a path).
fn pin_requirement(spec: &str, version: &str) -> Option<String> {
    let bare = spec.trim_start_matches(['^', '~', '=']);
    parse_semver(bare).ok()?;
    Some(format!("{}{version}", &spec[..spec.len() - bare.len()]))
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// Re-pin every workspace member named in the dependency tables below `prefix`; true when anything changed.
fn pin_members(
    text: &mut String,
    prefix: &[&str],
    names: &BTreeSet<String>,
    version: &str,
) -> bool {
    let mut changed = false;
    for table in DEP_TABLES {
        for name in names {
            let path: Vec<&str> = prefix
                .iter()
                .copied()
                .chain([table, name.as_str()])
                .collect();
            let Some(new) = get_string(text, &path).and_then(|old| pin_requirement(old, version))
            else {
                continue;
            };
            changed |= set_string(text, &path, &new);
        }
    }
    changed
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// One manifest's text with its `version` and its member pins at `version`.
fn edit_package(text: &str, names: &BTreeSet<String>, version: &str) -> String {
    let mut out = text.to_owned();
    set_string(&mut out, &["version"], version);
    pin_members(&mut out, &[], names, version);
    out
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// `package-lock.json`'s text with the root and every member's version and pins at `version`.
fn edit_lock(text: &str, dirs: &[&str], names: &BTreeSet<String>, version: &str) -> String {
    let mut out = text.to_owned();
    set_string(&mut out, &["version"], version);
    for dir in std::iter::once("").chain(dirs.iter().copied()) {
        set_string(&mut out, &["packages", dir, "version"], version);
        pin_members(&mut out, &["packages", dir], names, version);
    }
    out
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// The workspace patterns of the root `package.json` (an array, or `{ "packages": [...] }`).
fn npm_patterns(manifest: &Value) -> Vec<String> {
    let Some(ws) = manifest.get("workspaces") else {
        return Vec::new();
    };
    string_list(ws.get("packages").unwrap_or(ws))
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// The strings of a JSON array (empty for anything else).
fn string_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// The `packages` patterns of `pnpm-workspace.yaml`, empty when the file is absent or unreadable.
fn pnpm_patterns(root: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(root.join("pnpm-workspace.yaml")) else {
        return Vec::new();
    };
    serde_saphyr::from_str::<Value>(&text)
        .map(|v| v.get("packages").map(string_list).unwrap_or_default())
        .unwrap_or_default()
}

// frob:ticket 01M9KM5XK11WFN4H1N5F4B6D27
/// Whether every component of `pattern` is a plain name, so joining it to the root stays under the root.
///
/// A `..`, a root, a drive prefix or a backslash is not plain; `.` components are tolerated and a trailing `*`
/// segment is a name here (the caller handles it).
fn stays_under_root(pattern: &str) -> bool {
    !pattern.contains('\\')
        && Path::new(pattern).components().all(|c| {
            matches!(
                c,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        })
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
// frob:ticket 01M9KM5XK11WFN4H1N5F4B6D27
// frob:ticket 01M9KM69HSA8SRC9N0EQ6MHH0A
/// The directories a pattern names that hold a `package.json`: `dir/*` lists children, a literal is itself.
/// Negations and `**` patterns are not expanded; a pattern that leaves the root (absolute or with `..`) names
/// nothing, and a child that is a symlink is not a member.
fn expand(root: &Path, pattern: &str) -> Vec<String> {
    let pattern = pattern.trim_start_matches("./").trim_end_matches('/');
    if pattern.starts_with('!') || pattern.contains("**") || !stays_under_root(pattern) {
        return Vec::new();
    }
    let Some(dir) = pattern.strip_suffix("/*") else {
        let literal = root.join(pattern).join("package.json").is_file();
        return if literal && !pattern.contains('*') {
            vec![pattern.to_owned()]
        } else {
            Vec::new()
        };
    };
    let Ok(entries) = fs::read_dir(root.join(dir)) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| e.path().join("package.json").is_file())
        .map(|e| format!("{dir}/{}", crate::pathtext::name_text(&e.file_name())))
        .collect()
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// The workspace members of the repository at `root`, sorted by directory.
fn members(root: &Path, manifest: &Value) -> Result<Vec<Member>, BumpError> {
    let patterns: Vec<String> = npm_patterns(manifest)
        .into_iter()
        .chain(pnpm_patterns(root))
        .collect();
    let dirs: BTreeSet<String> = patterns.iter().flat_map(|p| expand(root, p)).collect();
    dirs.into_iter()
        .map(|dir| {
            let text = read(root, &format!("{dir}/package.json"))?;
            let name = get_string(&text, &["name"]).unwrap_or(&dir).to_owned();
            Ok(Member { dir, name })
        })
        .collect()
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// The text of `rel` under `root`.
fn read(root: &Path, rel: &str) -> Result<String, BumpError> {
    let path = root.join(rel);
    fs::read_to_string(&path).map_err(|e| BumpError::Io {
        op: "read",
        path,
        reason: e.to_string(),
    })
}

// frob:ticket 01M9G9VW81K6XDEQ0FRV954MPJ
/// An edit of `rel` when `new` differs from `old`.
fn changed(rel: &str, old: String, new: String) -> Option<Edit> {
    (old != new).then(|| Edit {
        path: rel.to_owned(),
        old,
        new,
    })
}

// frob:ticket 01M9YQ7FZ1A627E7GX9PVS9X7B
/// Every JavaScript edit of a bump to `version`, and the root version before it.
///
/// `None` when the root has no `package.json` or it declares no `version`: nothing to bump.
///
/// # Errors
/// [`BumpError`] for a non-semver version, a downgrade without `allow_downgrade`, an unparsable manifest or an
/// unreadable file.
pub(crate) fn plan(
    root: &Path,
    version: &str,
    allow_downgrade: bool,
) -> Result<Option<(Vec<Edit>, String)>, BumpError> {
    let Ok(root_text) = fs::read_to_string(root.join("package.json")) else {
        return Ok(None);
    };
    let Some(current) = get_string(&root_text, &["version"]).map(str::to_owned) else {
        return Ok(None);
    };
    let requested =
        parse_semver(version).map_err(|_| BumpError::InvalidVersion(version.to_owned()))?;
    if let Ok(cur) = parse_semver(&current)
        && requested.cmp_precedence(&cur).is_lt()
        && !allow_downgrade
    {
        return Err(BumpError::Downgrade {
            current: cur.raw,
            requested: requested.raw,
        });
    }
    let manifest: Value = serde_json::from_str(&root_text).map_err(|e| BumpError::Shape {
        path: "package.json".to_owned(),
        reason: format!("is not valid JSON: {e}"),
    })?;
    let found = members(root, &manifest)?;
    let names: BTreeSet<String> = found.iter().map(|m| m.name.clone()).collect();
    let mut edits: Vec<Edit> = changed(
        "package.json",
        root_text.clone(),
        edit_package(&root_text, &names, version),
    )
    .into_iter()
    .collect();
    for m in &found {
        let rel = format!("{}/package.json", m.dir);
        let old = read(root, &rel)?;
        let new = edit_package(&old, &names, version);
        edits.extend(changed(&rel, old, new));
    }
    if let Ok(old) = fs::read_to_string(root.join("package-lock.json")) {
        let dirs: Vec<&str> = found.iter().map(|m| m.dir.as_str()).collect();
        let new = edit_lock(&old, &dirs, &names, version);
        edits.extend(changed("package-lock.json", old, new));
    }
    Ok(Some((edits, current)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCK: &str = "{\n  \"name\": \"r\",\n  \"version\": \"0.3.0\",\n  \"packages\": {\n    \"\": {\n      \"name\": \"r\",\n      \"version\": \"0.3.0\",\n      \"workspaces\": [\"packages/*\"]\n    },\n    \"node_modules/@p/core\": {\"resolved\": \"packages/core\", \"link\": true},\n    \"packages/core\": {\n      \"name\": \"@p/core\",\n      \"version\": \"0.3.0\",\n      \"dependencies\": {\"@p/util\": \"^0.3.0\", \"left-pad\": \"1.0.0\"}\n    },\n    \"packages/util\": {\"name\": \"@p/util\", \"version\": \"0.3.0\"}\n  }\n}\n";

    fn put(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn names() -> BTreeSet<String> {
        ["@p/core", "@p/util"].map(str::to_owned).into()
    }

    // frob:tests crates/frob-release/src/bump_js.rs::find
    #[test]
    fn a_value_is_found_by_key_path_past_nested_strings_and_escapes() {
        let text = "{\"a\": {\"version\": \"no\"}, \"s\": \"x\\\"}\", \"l\": [1, {\"version\": \"no\"}], \"version\": \"1.0.0\"}";
        let r = find(text.as_bytes(), 0, &["version"]).unwrap();
        assert_eq!(&text[r], "1.0.0");
        assert!(find(text.as_bytes(), 0, &["missing"]).is_none());
        assert!(find(text.as_bytes(), 0, &["l"]).is_none());
    }

    // frob:tests crates/frob-release/src/bump_js.rs::set_string
    #[test]
    fn setting_a_string_keeps_every_other_byte() {
        let mut text = "{\n\t\"version\" :   \"1.0.0\" ,\n\t\"x\": 1\n}".to_owned();
        assert!(set_string(&mut text, &["version"], "2.0.0"));
        assert_eq!(text, "{\n\t\"version\" :   \"2.0.0\" ,\n\t\"x\": 1\n}");
        assert!(!set_string(&mut text, &["version"], "2.0.0"));
        assert!(!set_string(&mut text, &["nope"], "2.0.0"));
    }

    // frob:tests crates/frob-release/src/bump_js.rs::pin_requirement
    #[test]
    fn only_an_exact_version_is_a_pin() {
        assert_eq!(
            pin_requirement("^0.3.0", "0.4.0").as_deref(),
            Some("^0.4.0")
        );
        assert_eq!(pin_requirement("0.3.0", "0.4.0").as_deref(), Some("0.4.0"));
        assert_eq!(
            pin_requirement("~1.2.3", "2.0.0").as_deref(),
            Some("~2.0.0")
        );
        assert_eq!(pin_requirement("workspace:*", "0.4.0"), None);
        assert_eq!(pin_requirement(">=1", "0.4.0"), None);
        assert_eq!(pin_requirement("*", "0.4.0"), None);
    }

    // frob:tests crates/frob-release/src/bump_js.rs::edit_lock
    #[test]
    fn the_lock_root_and_members_follow_the_version() {
        let out = edit_lock(LOCK, &["packages/core", "packages/util"], &names(), "0.4.0");
        assert_eq!(out.matches("\"0.4.0\"").count(), 4);
        assert!(out.contains("\"@p/util\": \"^0.4.0\""));
        assert!(out.contains("\"left-pad\": \"1.0.0\""));
        assert!(out.contains("\"resolved\": \"packages/core\""));
    }

    // frob:tests crates/frob-release/src/bump_js.rs::plan
    #[test]
    fn a_js_only_workspace_is_planned_from_array_form_and_the_lock() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        put(
            r,
            "package.json",
            "{\"name\":\"r\",\"version\":\"0.3.0\",\"workspaces\":[\"packages/*\"]}",
        );
        put(
            r,
            "packages/core/package.json",
            "{\"name\":\"@p/core\",\"version\":\"0.3.0\",\"dependencies\":{\"@p/util\":\"0.3.0\"}}",
        );
        put(
            r,
            "packages/util/package.json",
            "{\"name\":\"@p/util\",\"version\":\"0.3.0\"}",
        );
        put(r, "package-lock.json", LOCK);
        let (edits, current) = plan(r, "0.4.0", false).unwrap().unwrap();
        assert_eq!(current, "0.3.0");
        let paths: Vec<&str> = edits.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "package.json",
                "packages/core/package.json",
                "packages/util/package.json",
                "package-lock.json"
            ]
        );
        assert!(edits[1].new.contains("\"@p/util\":\"0.4.0\""));
    }

    // frob:tests crates/frob-release/src/bump_js.rs::members
    #[test]
    fn members_come_from_the_object_form_and_pnpm_yaml() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let root_json = "{\"version\":\"1.0.0\",\"workspaces\":{\"packages\":[\"apps/web\"]}}";
        put(r, "apps/web/package.json", "{\"name\":\"web\"}");
        put(
            r,
            "pnpm-workspace.yaml",
            "packages:\n  - 'libs/*'\n  - '!libs/skip'\n",
        );
        put(r, "libs/a/package.json", "{\"name\":\"a\"}");
        let manifest: Value = serde_json::from_str(root_json).unwrap();
        let dirs: Vec<String> = members(r, &manifest)
            .unwrap()
            .into_iter()
            .map(|m| m.dir)
            .collect();
        assert_eq!(dirs, ["apps/web", "libs/a"]);
    }

    // frob:tests crates/frob-release/src/bump_js.rs::plan
    #[test]
    fn a_manifest_without_a_version_plans_nothing_and_a_downgrade_is_refused() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        put(r, "package.json", "{\"name\":\"r\"}");
        assert!(plan(r, "1.0.0", false).unwrap().is_none());
        put(r, "package.json", "{\"version\":\"2.0.0\"}");
        assert!(matches!(
            plan(r, "1.0.0", false),
            Err(BumpError::Downgrade { .. })
        ));
        assert!(plan(r, "1.0.0", true).unwrap().is_some());
    }

    // frob:tests crates/frob-release/src/bump_js.rs::plan
    #[test]
    fn a_workspace_pattern_cannot_leave_the_root() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path().join("repo");
        put(
            &r,
            "package.json",
            "{\"name\":\"r\",\"version\":\"1.0.0\",\"workspaces\":[\"../outside\"]}",
        );
        put(
            d.path(),
            "outside/package.json",
            "{\"name\":\"o\",\"version\":\"1.0.0\"}",
        );
        let planned = plan(&r, "2.0.0", false);
        let escaped = planned.as_ref().is_ok_and(|p| {
            p.as_ref()
                .is_some_and(|(e, _)| e.iter().any(|e| e.path.contains("..")))
        });
        assert!(!escaped, "an edit was planned outside the root");
    }
}
