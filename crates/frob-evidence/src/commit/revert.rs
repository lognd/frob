//! The before tree of `frob test prove` (`docs/design/frob/evidence-classes.md` 4.2): the tip with the ticket's
//! non-test hunks reversed. Pure text work: patches in, file contents out, no git and no process.
//!
//! The patches are read at zero context, so a hunk is exactly the lines it changed. A hunk is a test hunk when it lies
//! inside a test item: a test file, a `#[test]` fn or `#[cfg(test)]` module, or a `def test_` function. Everything else
//! is reversed. A hunk whose lines are not at the tip any more (later edits to the same lines) is a conflict, and a
//! conflict is reported, never guessed around.

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59

use std::collections::BTreeMap;

use super::checks::excluded;

/// One zero-context hunk of a file's patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Hunk {
    /// 1-based first line of the new side (the line after which a pure deletion happened when `new` is empty).
    pub new_start: usize,
    /// The lines the patch removed.
    pub old: Vec<String>,
    /// The lines the patch added.
    pub new: Vec<String>,
}

/// One file of a patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FilePatch {
    pub path: String,
    pub created: bool,
    pub deleted: bool,
    pub binary: bool,
    pub hunks: Vec<Hunk>,
}

/// Read a zero-context unified diff (`git log -p -U0 --no-renames`).
pub(super) fn parse(patch: &str) -> Vec<FilePatch> {
    let mut out: Vec<FilePatch> = Vec::new();
    let mut lines = patch.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(rest) = line.strip_prefix("diff --git a/") {
            let path = rest.split_once(" b/").map_or(rest, |(a, _)| a).to_owned();
            out.push(FilePatch {
                path,
                created: false,
                deleted: false,
                binary: false,
                hunks: Vec::new(),
            });
            continue;
        }
        let Some(file) = out.last_mut() else { continue };
        if line.starts_with("new file mode") {
            file.created = true;
        } else if line.starts_with("deleted file mode") {
            file.deleted = true;
        } else if line.starts_with("Binary files ") || line.starts_with("GIT binary patch") {
            file.binary = true;
        } else if let Some(head) = line.strip_prefix("@@ -") {
            let Some((ranges, _)) = head.split_once(" @@") else {
                continue;
            };
            let Some((old, new)) = ranges.split_once(" +") else {
                continue;
            };
            let (_, old_count) = range(old);
            let (new_start, new_count) = range(new);
            let (mut removed, mut added) = (Vec::new(), Vec::new());
            while removed.len() < old_count || added.len() < new_count {
                let Some(next) = lines.peek().copied() else {
                    break;
                };
                if let Some(text) = next.strip_prefix('-').filter(|_| removed.len() < old_count) {
                    removed.push(text.to_owned());
                } else if let Some(text) =
                    next.strip_prefix('+').filter(|_| added.len() < new_count)
                {
                    added.push(text.to_owned());
                } else if !next.starts_with('\\') {
                    break;
                }
                lines.next();
            }
            file.hunks.push(Hunk {
                new_start,
                old: removed,
                new: added,
            });
        }
    }
    out
}

/// `start[,count]` of a hunk header side.
fn range(text: &str) -> (usize, usize) {
    let (start, count) = text.split_once(',').unwrap_or((text, "1"));
    (
        start.trim().parse().unwrap_or(0),
        count.trim().parse().unwrap_or(0),
    )
}

/// Whether the path itself is a test file.
pub(super) fn is_test_path(path: &str) -> bool {
    let mut parts: Vec<&str> = path.split('/').collect();
    let name = parts.pop().unwrap_or(path);
    parts
        .iter()
        .any(|d| matches!(*d, "tests" | "test" | "__tests__" | "spec" | "testing"))
        || name.starts_with("test_")
        || name == "conftest.py"
        || name.contains(".test.")
        || name.contains(".spec.")
        || name.rsplit_once('.').is_some_and(|(stem, _)| {
            stem.ends_with("_test")
                || stem.ends_with("_tests")
                || stem.ends_with("Tests")
                || stem.ends_with("Test")
        })
}

/// 1-based inclusive line ranges of the test items inside `lines` (Rust and Python).
fn test_regions(path: &str, lines: &[String]) -> Vec<(usize, usize)> {
    let ext = path.rsplit_once('.').map_or("", |(_, e)| e);
    let mut out = Vec::new();
    match ext {
        "rs" => {
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim();
                let attr = t.strip_prefix("#[").is_some_and(|a| {
                    let name = a.split(['(', ']']).next().unwrap_or("").trim();
                    name.rsplit("::").next() == Some("test")
                        || name == "cfg" && a.contains("(test)")
                });
                if attr {
                    out.push((i + 1, rust_item_end(lines, i) + 1));
                }
            }
        }
        "py" => {
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim_start();
                let indent = line.len() - t.len();
                if t.starts_with("def test_")
                    || t.starts_with("async def test_")
                    || t.starts_with("class Test")
                {
                    let mut end = i;
                    for (j, l) in lines.iter().enumerate().skip(i + 1) {
                        if l.trim().is_empty() {
                            continue;
                        }
                        if l.len() - l.trim_start().len() <= indent {
                            break;
                        }
                        end = j;
                    }
                    out.push((i + 1, end + 1));
                }
            }
        }
        _ => {}
    }
    out
}

/// 0-based index of the last line of the Rust item whose attribute is at `from`: the matching `}` or the first `;`.
fn rust_item_end(lines: &[String], from: usize) -> usize {
    let mut depth = 0usize;
    let mut opened = false;
    for (i, line) in lines.iter().enumerate().skip(from) {
        let code = line.split("//").next().unwrap_or("");
        let mut in_str = false;
        let mut prev = ' ';
        for c in code.chars() {
            match c {
                '"' if prev != '\\' => in_str = !in_str,
                '{' if !in_str => {
                    depth += 1;
                    opened = true;
                }
                '}' if !in_str => depth = depth.saturating_sub(1),
                ';' if !in_str && !opened && !code.trim_start().starts_with("#[") => return i,
                _ => {}
            }
            prev = c;
        }
        if opened && depth == 0 {
            return i;
        }
    }
    lines.len().saturating_sub(1)
}

/// Whether the new-side lines `pos..pos + len` (0-based) lie in a test item of `lines`.
fn in_test_item(path: &str, lines: &[String], pos: usize, len: usize) -> bool {
    let regions = test_regions(path, lines);
    let inside = |lo: usize, hi: usize| regions.iter().any(|(s, e)| *s <= lo && hi <= *e);
    if len > 0 {
        inside(pos + 1, pos + len)
    } else {
        // A pure deletion happened between line `pos` and `pos + 1`: inside only when both neighbours are.
        pos >= 1 && inside(pos, pos + 1)
    }
}

/// The text of a file as lines plus whether it ended with a newline.
#[derive(Debug, Clone, Default)]
struct Text {
    lines: Vec<String>,
    newline: bool,
}

impl Text {
    fn of(content: &str) -> Self {
        let newline = content.ends_with('\n');
        let body = content.strip_suffix('\n').unwrap_or(content);
        let lines = if content.is_empty() {
            Vec::new()
        } else {
            body.split('\n').map(str::to_owned).collect()
        };
        Self { lines, newline }
    }

    fn render(&self) -> String {
        let mut text = self.lines.join("\n");
        if self.newline && !self.lines.is_empty() {
            text.push('\n');
        }
        text
    }
}

/// What reversing the ticket's non-test hunks does.
#[derive(Debug, Default)]
pub(super) struct Plan {
    /// New content of each file the revert changes; `None` deletes the file.
    pub files: BTreeMap<String, Option<String>>,
    /// The non-test hunks, as the `+`/`-` lines of the patch that made them (for the patch fingerprint).
    pub fix_lines: String,
    /// How many non-test hunks there are (reversed, or the cause of `conflict`).
    pub non_test_hunks: usize,
    /// How many test hunks were left alone.
    pub test_hunks: usize,
    /// Why a hunk could not be reversed.
    pub conflict: Option<String>,
}

/// Where the new side of `hunk` is in `lines`, 0-based: its expected place, else the nearest exact match.
fn locate(lines: &[String], hunk: &Hunk) -> Option<usize> {
    let expect = if hunk.new.is_empty() {
        hunk.new_start
    } else {
        hunk.new_start.saturating_sub(1)
    };
    let fits = |at: usize| {
        at + hunk.new.len() <= lines.len() && lines[at..at + hunk.new.len()] == hunk.new[..]
    };
    if fits(expect) {
        return Some(expect);
    }
    if hunk.new.is_empty() {
        return None;
    }
    (0..lines.len())
        .filter(|at| fits(*at))
        .min_by_key(|at| at.abs_diff(expect))
}

/// Reverse the non-test hunks of `patches` (newest commit first) over the tip contents `read` returns.
///
/// `read(path)` is the file at the tip, `None` when the tip has none.
pub(super) fn plan(patches: &[String], read: &dyn Fn(&str) -> Option<String>) -> Plan {
    let mut plan = Plan::default();
    let mut now: BTreeMap<String, Option<Text>> = BTreeMap::new();
    // Files where a test hunk of a newer patch stays, so line numbers of older patches may have drifted there.
    let mut drifted: BTreeMap<String, bool> = BTreeMap::new();
    for patch in patches {
        for file in parse(patch) {
            if excluded(&file.path) {
                continue;
            }
            if file.binary {
                if !is_test_path(&file.path) {
                    plan.non_test_hunks += 1;
                    plan.conflict.get_or_insert_with(|| {
                        format!("{} is a binary file the fix changed", file.path)
                    });
                }
                continue;
            }
            let test_file = is_test_path(&file.path);
            let entry = now
                .entry(file.path.clone())
                .or_insert_with(|| read(&file.path).map(|c| Text::of(&c)));
            let mut hunks = file.hunks.clone();
            hunks.sort_by(|a, b| b.new_start.cmp(&a.new_start));
            for hunk in &hunks {
                let text = entry.get_or_insert_with(Text::default);
                let was_drifted = drifted.get(&file.path).copied().unwrap_or(false);
                let found = if hunk.new.is_empty() && was_drifted {
                    None
                } else {
                    locate(&text.lines, hunk)
                };
                let Some(at) = found else {
                    if test_file {
                        plan.test_hunks += 1;
                    } else {
                        plan.non_test_hunks += 1;
                        plan.conflict.get_or_insert_with(|| {
                            format!(
                                "a hunk of {} (line {}) does not match the tip any more",
                                file.path, hunk.new_start
                            )
                        });
                    }
                    continue;
                };
                let is_test =
                    test_file || in_test_item(&file.path, &text.lines, at, hunk.new.len());
                if is_test {
                    plan.test_hunks += 1;
                    if hunk.new.len() != hunk.old.len() {
                        drifted.insert(file.path.clone(), true);
                    }
                    continue;
                }
                plan.non_test_hunks += 1;
                for l in &hunk.old {
                    plan.fix_lines.push_str(&format!("-{l}\n"));
                }
                for l in &hunk.new {
                    plan.fix_lines.push_str(&format!("+{l}\n"));
                }
                text.lines
                    .splice(at..at + hunk.new.len(), hunk.old.iter().cloned());
                if file.deleted || text.lines.is_empty() {
                    text.newline = true;
                }
            }
            if file.created && entry.as_ref().is_some_and(|t| t.lines.is_empty()) && !test_file {
                *entry = None;
            }
        }
    }
    for (path, text) in now {
        let before = read(&path);
        let after = text.map(|t| t.render());
        if before != after {
            plan.files.insert(path, after);
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIX: &str = "diff --git a/src/lib.rs b/src/lib.rs\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -2 +2 @@\n-    a - b\n+    a + b\n@@ -6,0 +7,4 @@\n+#[test]\n+fn adds() {\n+    assert_eq!(add(1, 2), 3);\n+}\n";
    const TIP: &str = "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {}\n#[test]\nfn adds() {\n    assert_eq!(add(1, 2), 3);\n}\n";

    #[test]
    fn parses_hunks_at_zero_context() {
        let files = parse(FIX);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].hunks.len(), 2);
        assert_eq!(files[0].hunks[0].old, vec!["    a - b"]);
        assert_eq!(files[0].hunks[0].new, vec!["    a + b"]);
        assert_eq!(files[0].hunks[1].new_start, 7);
    }

    #[test]
    fn reverses_the_fix_and_keeps_the_test() {
        let p = plan(&[FIX.to_owned()], &|_| Some(TIP.to_owned()));
        assert_eq!(p.conflict, None);
        assert_eq!((p.non_test_hunks, p.test_hunks), (1, 1));
        let out = p.files["src/lib.rs"].clone().unwrap();
        assert!(out.contains("a - b") && out.contains("fn adds()"), "{out}");
        assert!(p.fix_lines.contains("+    a + b"));
    }

    #[test]
    fn a_hunk_the_tip_changed_is_a_conflict() {
        let moved = TIP.replace("a + b", "b + a");
        let p = plan(&[FIX.to_owned()], &|_| Some(moved.clone()));
        assert!(p.conflict.is_some_and(|c| c.contains("src/lib.rs")));
        assert!(p.non_test_hunks >= 1);
    }

    #[test]
    fn a_test_only_change_has_no_fix_hunk() {
        let only = "diff --git a/tests/t.rs b/tests/t.rs\nnew file mode 100644\n--- /dev/null\n+++ b/tests/t.rs\n@@ -0,0 +1 @@\n+fn x() {}\n";
        let p = plan(&[only.to_owned()], &|_| Some("fn x() {}\n".to_owned()));
        assert_eq!(p.non_test_hunks, 0);
        assert_eq!(p.test_hunks, 1);
        assert!(p.files.is_empty());
    }

    #[test]
    fn a_created_source_file_is_deleted() {
        let made = "diff --git a/src/new.rs b/src/new.rs\nnew file mode 100644\n--- /dev/null\n+++ b/src/new.rs\n@@ -0,0 +1 @@\n+fn n() {}\n";
        let p = plan(&[made.to_owned()], &|_| Some("fn n() {}\n".to_owned()));
        assert_eq!(p.files.get("src/new.rs"), Some(&None));
    }

    #[test]
    fn a_deleted_source_file_comes_back() {
        let gone = "diff --git a/src/old.rs b/src/old.rs\ndeleted file mode 100644\n--- a/src/old.rs\n+++ /dev/null\n@@ -1 +0,0 @@\n-fn o() {}\n";
        let p = plan(&[gone.to_owned()], &|_| None);
        assert_eq!(
            p.files.get("src/old.rs"),
            Some(&Some("fn o() {}\n".to_owned()))
        );
    }

    #[test]
    fn classifies_test_paths() {
        for p in [
            "tests/it/a.rs",
            "pkg/test_a.py",
            "web/a.test.ts",
            "src/a_test.go",
            "pkg/conftest.py",
        ] {
            assert!(is_test_path(p), "{p}");
        }
        for p in ["src/lib.rs", "src/latest.rs", "docs/a.md"] {
            assert!(!is_test_path(p), "{p}");
        }
    }
}
