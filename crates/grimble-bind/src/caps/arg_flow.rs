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

/// What the whole tree spells of one function name.
struct Spelled {
    /// Some spelling is not understood (or a file holding the word did not parse).
    blocked: bool,
    /// Every call of the name in the tree.
    calls: Vec<CallUse>,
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
        let index = self.index.get_or_insert_with(|| word_index(cx));
        if index.unreadable || !is_rust(path) {
            return false;
        }
        let dir = crate_dir(cx, path);
        if site.visibility == FnVisibility::Public {
            let open = !index.includes.is_empty();
            if open || !self.unpublished_crate(cx, &dir) {
                return false;
            }
        } else if self
            .index
            .as_ref()
            .is_some_and(|i| i.includes.iter().any(|inc| crate_dir(cx, inc) == dir))
        {
            return false;
        }
        let spelled = self.spelled(cx, &site.function);
        !spelled.blocked
            && spelled
                .calls
                .iter()
                .all(|c| argument_for(c, site).is_none_or(|good| good))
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
                        out.calls.extend(u.calls);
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

/// The verdict for the argument of call `c` that lands on the parameter of `site`; `None` when the
/// call cannot be a call of the function (a method call of a function with no `self`, or a call
/// with a different number of arguments, which no overload can make one).
fn argument_for(c: &CallUse, site: &ParamSite) -> Option<bool> {
    let slot = if c.method {
        if !site.has_self || c.args.len() + 1 != site.total {
            return None;
        }
        site.index
    } else {
        if c.args.len() != site.total {
            return None;
        }
        site.index + usize::from(site.has_self)
    };
    c.args.get(slot).copied()
}

/// Whether manifest `text` has a `publish = false` line.
fn says_unpublished(text: &str) -> bool {
    text.lines().any(|l| {
        let l: String = l.split_whitespace().collect();
        l == "publish=false"
    })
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
        if src.contains("include!") {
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
