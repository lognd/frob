//! Whole-tree caller analysis for a call through a parameter (option A of
//! required-findings-review.md section 1d, ticket 01MA45A9AK7Y48T6X7KBT9JMYR).
//!
//! A call through parameter `f` of function `run` is decided when every value that can reach `f`
//! is a closure literal or a fn item whose body is analysed where it is written. The values come
//! from the callers, so the function qualifies when no call of it anywhere in the walked tree
//! passes anything else, and no spelling of its name in the tree could hide a caller
//! (`gob_symbols::name_uses`): a value reference, a macro token tree, a rename, a field of that
//! name, a file that does not parse. A plain `pub` function is also reachable from crates outside
//! the tree, so it is decided only in a crate whose manifest says `publish = false`. A crate
//! that pulls in source with `include!(..)` is not decided (the included text is not read here).

// frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR

use std::collections::{BTreeMap, BTreeSet};

use gob_symbols::{CallUse, FnVisibility, ParamSite};

use crate::eval::Cx;

/// How many forwarding functions a parameter is followed through.
const MAX_HOPS: usize = 4;

/// What the whole tree spells of one function name.
struct Spelled {
    /// Some spelling is not understood (or a file holding the word did not parse).
    blocked: bool,
    /// Every call of the name in the tree, with the file it is written in.
    calls: Vec<(String, CallUse)>,
}

/// Per-run state: the word index of the Rust files and the verdicts so far.
#[derive(Default)]
pub(super) struct ArgFlow {
    /// For each word, the indexes in `rust` of the Rust files holding it; built on first use.
    index: Option<WordIndex>,
    /// The spellings of each function name.
    names: BTreeMap<String, Spelled>,
    /// Whether the crate whose manifest directory is the key says `publish = false`.
    unpublished: BTreeMap<String, bool>,
}

/// The words of every Rust file of the tree.
struct WordIndex {
    /// The paths of the Rust files, in walk order.
    files: Vec<String>,
    /// Word to file indexes.
    words: BTreeMap<String, Vec<usize>>,
    /// The directory of every file holding `include!(`.
    includes: Vec<String>,
    /// Some Rust file could not be read: nothing is decided.
    unreadable: bool,
}

impl ArgFlow {
    /// Whether every value reaching the parameter at `site`, a parameter of a function defined in
    /// `path`, is a closure literal or a fn item.
    // frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
    pub(super) fn decides(&mut self, cx: &Cx<'_>, path: &str, site: &ParamSite) -> bool {
        self.decides_via(cx, path, site, &mut Vec::new())
    }

    /// [`Self::decides`], following an argument that is itself a parameter of the calling
    /// function: it is good when that parameter is decided too (every caller of the forwarding
    /// function passes a closure or fn item, and the forwarding function's callers are all seen).
    /// `chain` holds the parameters being decided, so a cycle adds no new value and anything deeper
    /// than `MAX_HOPS` is not decided.
    // frob:ticket 01MA5A6GTQ8MVW4ZAF24K3ZWR1
    fn decides_via(
        &mut self,
        cx: &Cx<'_>,
        path: &str,
        site: &ParamSite,
        chain: &mut Vec<(String, ParamSite)>,
    ) -> bool {
        if self.unseen(cx, path, site).is_some() {
            return false;
        }
        let key = (path.to_owned(), site.clone());
        if chain.contains(&key) {
            // a cycle adds no value the other callers of this parameter do not already pass
            return true;
        }
        if chain.len() >= MAX_HOPS {
            return false;
        }
        let spelled = self.spelled(cx, &site.function);
        if spelled.blocked {
            return false;
        }
        // each call: Ok(()) is good as written, Err(Some) forwards a parameter, Err(None) is bad
        let mut forwarded: Vec<(String, ParamSite)> = Vec::new();
        for (file, c) in &spelled.calls {
            let Some(slot) = slot_for(c, site) else {
                continue;
            };
            if c.args.get(slot).copied().unwrap_or(false) {
                continue;
            }
            match c.forwards.get(slot).cloned().flatten() {
                Some(from) => forwarded.push((file.clone(), from)),
                None => return false,
            }
        }
        chain.push(key);
        let all = forwarded
            .iter()
            .all(|(file, from)| self.decides_via(cx, file, from, chain));
        chain.pop();
        all
    }

    /// Why the callers of the function at `site` (defined in `path`) cannot all be seen, `None`
    /// when every caller is in the walked tree and every spelling of the name is understood.
    // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
    // frob:ticket 01MA4NAKR9JWQ057JT1EKQJEHD
    pub(super) fn unseen(
        &mut self,
        cx: &Cx<'_>,
        path: &str,
        site: &ParamSite,
    ) -> Option<&'static str> {
        let index = self.index.get_or_insert_with(|| word_index(cx));
        if index.unreadable || !is_rust(path) {
            return Some("a Rust file of the tree could not be read");
        }
        let dir = crate_dir(cx, path);
        let open = self.include_reaches(cx, &dir);
        if site.visibility == FnVisibility::Public {
            if open || !(self.unpublished_crate(cx, &dir) || unexported_file(cx, path, &dir)) {
                return Some(
                    "a plain `pub` function of a published crate has callers outside the tree",
                );
            }
        } else if open {
            return Some("the crate includes source with `include!`, which is not read");
        }
        self.spelled(cx, &site.function)
            .blocked
            .then_some("a spelling of the name is a value reference, a macro, a rename, a field or a file that does not parse")
    }

    /// The calls of the function at `site` in the walked tree, each with the file it is in and the
    /// argument that lands on the parameter (`None` when the call cannot be a call of it).
    // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
    pub(super) fn creators(
        &mut self,
        cx: &Cx<'_>,
        site: &ParamSite,
    ) -> Vec<(String, gob_symbols::ArgShape)> {
        self.spelled(cx, &site.function)
            .calls
            .iter()
            .filter_map(|(file, c)| {
                let slot = slot_for(c, site)?;
                Some((
                    file.clone(),
                    c.shapes
                        .get(slot)
                        .cloned()
                        .unwrap_or(gob_symbols::ArgShape::Other),
                ))
            })
            .collect()
    }

    /// The spellings of `name` across the tree, computed once.
    fn spelled(&mut self, cx: &Cx<'_>, name: &str) -> &Spelled {
        if !self.names.contains_key(name) {
            let index = self.index.get_or_insert_with(|| word_index(cx));
            let mut out = Spelled {
                blocked: false,
                calls: Vec::new(),
            };
            for at in index.words.get(name).map_or(&[][..], Vec::as_slice) {
                let src = cx
                    .code
                    .file(&index.files[*at])
                    .and_then(crate::code::CodeFile::source);
                match src.and_then(|s| gob_symbols::name_uses(&s, name)) {
                    Some(u) => {
                        out.blocked |= u.blocked;
                        out.calls
                            .extend(u.calls.into_iter().map(|c| (index.files[*at].clone(), c)));
                    }
                    None => out.blocked = true,
                }
            }
            tracing::debug!(
                name,
                calls = out.calls.len(),
                blocked = out.blocked,
                "name spelled in the tree"
            );
            self.names.insert(name.to_owned(), out);
        }
        &self.names[name]
    }

    /// Whether `include!` source, which is not read, could create calls of a function of crate
    /// `dir`: the crate itself includes, or a crate that (transitively) names it in its manifest
    /// does. A crate whose package name is not known is reached by every include in the tree.
    // frob:ticket 01MA4NAKR9JWQ057JT1EKQJEHD
    fn include_reaches(&self, cx: &Cx<'_>, dir: &str) -> bool {
        let Some(index) = self.index.as_ref() else {
            return true;
        };
        let mut holders: Vec<String> = Vec::new();
        for inc in &index.includes {
            let d = crate_dir(cx, inc);
            if !holders.contains(&d) {
                holders.push(d);
            }
        }
        if holders.is_empty() {
            return false;
        }
        if holders.iter().any(|h| h == dir) {
            return true;
        }
        let manifest = |d: &str| {
            cx.code
                .file(&manifest_of(d))
                .and_then(crate::code::CodeFile::source)
                .unwrap_or_default()
        };
        let all: Vec<String> = cx
            .code
            .files
            .iter()
            .filter_map(|f| {
                f.path
                    .strip_suffix("Cargo.toml")
                    .filter(|d| d.is_empty() || d.ends_with('/'))
                    .map(|d| d.trim_end_matches('/').to_owned())
            })
            .collect();
        let mut reached = vec![dir.to_owned()];
        let mut at = 0;
        while at < reached.len() {
            let Some(name) = package_name(&manifest(&reached[at])) else {
                return true;
            };
            at += 1;
            for d in &all {
                if !reached.contains(d) && names_dependency(&manifest(d), &name) {
                    reached.push(d.clone());
                }
            }
        }
        holders.iter().any(|h| reached.contains(h))
    }

    /// Whether the manifest in `dir` says `publish = false`, directly or through the workspace.
    fn unpublished_crate(&mut self, cx: &Cx<'_>, dir: &str) -> bool {
        if let Some(hit) = self.unpublished.get(dir) {
            return *hit;
        }
        let text = |d: &str| {
            cx.code
                .file(&manifest_of(d))
                .and_then(crate::code::CodeFile::source)
                .unwrap_or_default()
        };
        let own = text(dir);
        let verdict = if says_unpublished(&own) {
            true
        } else {
            own.lines().any(|l| {
                let l: String = l.split_whitespace().collect();
                l == "publish.workspace=true" || l.starts_with("publish={workspace=true")
            }) && says_unpublished(&text(""))
        };
        self.unpublished.insert(dir.to_owned(), verdict);
        verdict
    }
}

/// The position among the arguments of `c` that lands on the parameter of `site`; `None` when the
/// call cannot be a call of the function.
fn slot_for(c: &CallUse, site: &ParamSite) -> Option<usize> {
    if c.method {
        if !site.has_self || c.args.len() + 1 != site.total {
            return None;
        }
        Some(site.index)
    } else {
        if c.args.len() != site.total {
            return None;
        }
        Some(site.index + usize::from(site.has_self))
    }
}

/// Whether `path` is a file no other crate can name an item of: a test, example or bench crate
/// root tree, a `src/bin` target, or `src/main.rs` and its modules in a crate with no library
/// target. A `pub` function there is reachable only from the walked tree.
// frob:ticket 01MA4NAKR9JWQ057JT1EKQJEHD
fn unexported_file(cx: &Cx<'_>, path: &str, dir: &str) -> bool {
    let rel = if dir.is_empty() {
        path
    } else {
        match path.strip_prefix(dir).and_then(|r| r.strip_prefix('/')) {
            Some(r) => r,
            None => return false,
        }
    };
    let join = |r: &str| {
        if dir.is_empty() {
            r.to_owned()
        } else {
            format!("{dir}/{r}")
        }
    };
    if ["tests/", "examples/", "benches/", "src/bin/"]
        .iter()
        .any(|p| rel.starts_with(p))
        || rel == "src/main.rs"
    {
        return !declares_lib_path(cx, dir) || !rel.starts_with("src/");
    }
    rel.starts_with("src/")
        && cx.code.file(&join("src/main.rs")).is_some()
        && cx.code.file(&join("src/lib.rs")).is_none()
        && !declares_lib_path(cx, dir)
}

/// Whether the manifest of `dir` has a `[lib]` table (a library target at an unknown path).
fn declares_lib_path(cx: &Cx<'_>, dir: &str) -> bool {
    cx.code
        .file(&manifest_of(dir))
        .and_then(crate::code::CodeFile::source)
        .is_none_or(|t| t.lines().any(|l| l.trim().starts_with("[lib]")))
}

/// Whether manifest `text` has a `publish = false` line.
fn says_unpublished(text: &str) -> bool {
    text.lines().any(|l| {
        let l: String = l.split_whitespace().collect();
        l == "publish=false"
    })
}

/// The `name = "..."` of the `[package]` table of manifest `text`.
fn package_name(text: &str) -> Option<String> {
    let mut in_package = false;
    for l in text.lines() {
        let l = l.trim();
        if l.starts_with('[') {
            in_package = l == "[package]";
        } else if in_package {
            let l: String = l.split_whitespace().collect();
            if let Some(v) = l.strip_prefix("name=\"") {
                return v.strip_suffix('"').map(str::to_owned);
            }
        }
    }
    None
}

/// Whether manifest `text` mentions crate `name` (as a word, `-` and `_` alike).
fn names_dependency(text: &str, name: &str) -> bool {
    let norm = |s: &str| s.replace('-', "_");
    let name = norm(name);
    norm(text)
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|w| w == name)
}

/// Whether `path` names a Rust source file.
fn is_rust(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("rs"))
}

fn manifest_of(dir: &str) -> String {
    if dir.is_empty() {
        "Cargo.toml".to_owned()
    } else {
        format!("{dir}/Cargo.toml")
    }
}

/// The directory of the nearest walked `Cargo.toml` above `path` (empty: the root).
fn crate_dir(cx: &Cx<'_>, path: &str) -> String {
    let mut cur = path.rsplit_once('/').map_or("", |(d, _)| d);
    loop {
        if cx.code.file(&manifest_of(cur)).is_some() {
            return cur.to_owned();
        }
        match cur.rsplit_once('/') {
            Some((up, _)) => cur = up,
            None if cur.is_empty() => return String::new(),
            None => cur = "",
        }
    }
}

/// Reads every Rust file once and lists the words each holds.
fn word_index(cx: &Cx<'_>) -> WordIndex {
    let mut out = WordIndex {
        files: Vec::new(),
        words: BTreeMap::new(),
        includes: Vec::new(),
        unreadable: false,
    };
    for f in cx
        .code
        .files
        .iter()
        .filter(|f| is_rust(&f.path) && !f.is_opaque())
    {
        let Some(src) = f.source() else {
            out.unreadable = true;
            continue;
        };
        let at = out.files.len();
        out.files.push(f.path.clone());
        if gob_symbols::rust_opens_include(&src) {
            out.includes
                .push(f.path.rsplit_once('/').map_or("", |(d, _)| d).to_owned());
        }
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for w in src.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            if !w.is_empty() && seen.insert(w) {
                out.words.entry(w.to_owned()).or_default().push(at);
            }
        }
    }
    tracing::info!(
        files = out.files.len(),
        words = out.words.len(),
        "rust word index built"
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argument_for(c: &CallUse, site: &ParamSite) -> Option<bool> {
        c.args.get(slot_for(c, site)?).copied()
    }

    fn site(has_self: bool, total: usize, index: usize) -> ParamSite {
        ParamSite {
            function: "run".to_owned(),
            visibility: FnVisibility::Private,
            has_self,
            total,
            index,
        }
    }

    // frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
    #[test]
    fn an_argument_is_bound_to_the_parameter_by_position() {
        let free = site(false, 2, 1);
        let call = |method, args: &[bool]| CallUse {
            method,
            args: args.to_vec(),
            shapes: Vec::new(),
            forwards: Vec::new(),
            line: 1,
        };
        assert_eq!(
            argument_for(&call(false, &[false, true]), &free),
            Some(true)
        );
        assert_eq!(
            argument_for(&call(false, &[true, false]), &free),
            Some(false)
        );
        assert_eq!(
            argument_for(&call(false, &[true]), &free),
            None,
            "other arity"
        );
        assert_eq!(argument_for(&call(true, &[true]), &free), None, "no self");
        let method = site(true, 2, 0);
        assert_eq!(argument_for(&call(true, &[false]), &method), Some(false));
        assert_eq!(
            argument_for(&call(false, &[true, false]), &method),
            Some(false),
            "path form with the receiver first"
        );
    }

    // frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
    #[test]
    fn publish_false_is_read_from_the_manifest() {
        assert!(says_unpublished("[package]\npublish = false\n"));
        assert!(says_unpublished("[package]\npublish=false\n"));
        assert!(!says_unpublished("[package]\npublish = true\n"));
        assert!(!says_unpublished("[package]\nname = \"x\"\n"));
    }
}
