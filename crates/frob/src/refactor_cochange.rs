//! `frob refactor list --cochange`: crate pairs that change together in git history, the merge-candidate report of
//! docs/design/shared/refactoring.md (slice R7, root cause C5), now on the shared history layer of
//! docs/design/shared/smell-litmus-research.md (sections 3.0 and 3.9). It reads git and manifests and writes nothing.
//!
//! Decisions are pure over a transaction window and a crate graph; only [`window`] and [`load_graph`] read the
//! repository.

// frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41
// frob:ticket 01MB9EG8DJT4VRX4Z956AYST3B

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_git::{HistoryOpts, HistoryWindow, Transaction};
use schemars::JsonSchema;
use serde::Serialize;

/// Smallest confidence (whole percent, over the less-changed crate) listed when `--threshold` is not given.
pub const DEFAULT_THRESHOLD: u32 = 30;
/// Fewest transactions touching both crates when `--support` is not given.
pub const DEFAULT_SUPPORT: u32 = 10;
/// The window size standing for `--window all` (git is asked for at most four times this many commits).
const ALL_WINDOW: usize = 10_000_000;
/// Smallest lift when `--min-lift` is not given; it removes hub artifacts (pairs that co-change only by chance).
pub const DEFAULT_MIN_LIFT: f64 = 2.0;

/// The floors a pair must pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floors {
    /// Fewest transactions touching both crates.
    pub support: usize,
    /// Smallest confidence, as a whole percent.
    pub confidence: u32,
    /// Smallest lift.
    pub lift: f64,
}

/// One crate pair that changes together.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CoChange {
    /// The first crate (alphabetical).
    pub a: String,
    /// The second crate.
    pub b: String,
    /// Transactions touching both (support).
    pub together: usize,
    /// Transactions touching `a`.
    pub a_commits: usize,
    /// Transactions touching `b`.
    pub b_commits: usize,
    /// Confidence: `together` over the transactions touching the less-changed crate, as a whole percent.
    pub percent: u32,
    /// Lift: `together * window / (a_commits * b_commits)`, rounded to two decimals; 1 is chance.
    pub lift: f64,
    /// True when the crates have no direct dependency but one reaches the other transitively: change propagating
    /// along a declared path, not hidden coupling.
    pub ripple: bool,
}

/// How two crates are related by Cargo dependencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    /// One depends on the other directly.
    Direct,
    /// One reaches the other only through other workspace crates.
    Transitive,
    /// Neither reaches the other.
    None,
}

/// Workspace crates and their workspace dependencies (normal, dev and build).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Graph {
    edges: BTreeMap<String, BTreeSet<String>>,
}

impl Graph {
    // frob:ticket 01MB9EG8DJT4VRX4Z956AYST3B
    /// Read the graph from `(fallback name, Cargo.toml text)` manifests (the `[package]` name wins); unparsable ones are skipped.
    pub fn from_manifests(manifests: &[(String, String)]) -> Self {
        let parsed: Vec<(String, toml::Table)> = manifests
            .iter()
            .filter_map(|(dir, text)| Some((dir.clone(), text.parse::<toml::Table>().ok()?)))
            .collect();
        let name_of = |dir: &str, doc: &toml::Table| {
            doc.get("package")
                .and_then(|p| p.get("name"))
                .and_then(toml::Value::as_str)
                .map_or_else(|| dir.to_owned(), str::to_owned)
        };
        let names: BTreeSet<String> = parsed.iter().map(|(d, t)| name_of(d, t)).collect();
        let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (dir, doc) in &parsed {
            let deps = ["dependencies", "dev-dependencies", "build-dependencies"]
                .iter()
                .filter_map(|k| doc.get(*k).and_then(toml::Value::as_table))
                .flatten()
                .map(|(key, v)| {
                    v.get("package")
                        .and_then(toml::Value::as_str)
                        .unwrap_or(key)
                        .to_owned()
                })
                .filter(|d| names.contains(d))
                .collect();
            edges.insert(name_of(dir, doc), deps);
        }
        Self { edges }
    }

    fn reaches(&self, from: &str, to: &str) -> bool {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut todo = vec![from];
        while let Some(n) = todo.pop() {
            if n == to {
                return true;
            }
            if seen.insert(n) {
                todo.extend(self.edges.get(n).into_iter().flatten().map(String::as_str));
            }
        }
        false
    }

    // frob:ticket 01MB9EG8DJT4VRX4Z956AYST3B
    /// How `a` and `b` are related, in either direction.
    pub fn link(&self, a: &str, b: &str) -> Link {
        let direct = |x: &str, y: &str| self.edges.get(x).is_some_and(|d| d.contains(y));
        if direct(a, b) || direct(b, a) {
            Link::Direct
        } else if self.reaches(a, b) || self.reaches(b, a) {
            Link::Transitive
        } else {
            Link::None
        }
    }
}

// frob:ticket 01MAJWJCSHH36QXRXWTBYC4X41
/// The crate a repo-relative path belongs to (`crates/NAME/...`), else none.
fn crate_of(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("crates/")?;
    let (name, tail) = rest.split_once('/')?;
    (!name.is_empty() && !tail.is_empty()).then_some(name)
}

// frob:ticket 01MB9EG8DJT4VRX4Z956AYST3B
/// Pairs of crates over `txs` that pass every floor, most confident first.
///
/// Each crate counts once per transaction. Both crates must have been in at least twice `support` transactions, so
/// a rarely-seen crate does not read as always coupled. Confidence is taken over the less-changed crate; lift is
/// `together * txs / (a_commits * b_commits)`.
pub fn pairs(txs: &[Transaction], graph: &Graph, floors: &Floors) -> Vec<CoChange> {
    let mut singles: BTreeMap<&str, usize> = BTreeMap::new();
    let mut both: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for tx in txs {
        for a in &tx.units {
            *singles.entry(a).or_insert(0) += 1;
            for b in tx.units.range::<str, _>((
                std::ops::Bound::Excluded(a.as_str()),
                std::ops::Bound::Unbounded,
            )) {
                *both.entry((a, b)).or_insert(0) += 1;
            }
        }
    }
    let min_seen = floors.support.saturating_mul(2);
    let mut out: Vec<CoChange> = both
        .into_iter()
        .filter_map(|((a, b), together)| {
            let (na, nb) = (singles[a], singles[b]);
            let low = na.min(nb);
            if together < floors.support || low < min_seen {
                return None;
            }
            let percent = u32::try_from(together * 100 / low).unwrap_or(100);
            #[allow(clippy::cast_precision_loss)]
            let lift = (together as f64 * txs.len() as f64) / (na as f64 * nb as f64);
            let lift = (lift * 100.0).round() / 100.0;
            (percent >= floors.confidence && lift >= floors.lift).then(|| CoChange {
                a: a.to_owned(),
                b: b.to_owned(),
                together,
                a_commits: na,
                b_commits: nb,
                percent,
                lift,
                ripple: graph.link(a, b) == Link::Transitive,
            })
        })
        .collect();
    out.sort_by(|x, y| {
        (
            std::cmp::Reverse(x.percent),
            std::cmp::Reverse(x.together),
            &x.a,
            &x.b,
        )
            .cmp(&(
                std::cmp::Reverse(y.percent),
                std::cmp::Reverse(y.together),
                &y.a,
                &y.b,
            ))
    });
    out
}

// frob:ticket 01MB9EG8DJT4VRX4Z956AYST3B
/// The crate-level transaction window of `root`: the last `window` ticket-grouped transactions (all when none),
/// or why git could not be read.
///
/// # Errors
///
/// The message when `root` is not a git repository, git fails, or a shallow clone holds too little history.
pub fn window(root: &Path, window: Option<usize>) -> Result<Vec<Transaction>, String> {
    let repo = gob_git::Repo::discover(root).map_err(|e| e.to_string())?;
    let opts = HistoryOpts {
        window: window.unwrap_or(ALL_WINDOW),
        ..HistoryOpts::default()
    };
    let unit = |p: &str| crate_of(p).map(str::to_owned);
    match repo
        .history_window(root, None, &opts, &unit)
        .map_err(|e| e.to_string())?
    {
        HistoryWindow::Resolved { transactions, .. } => Ok(transactions),
        HistoryWindow::Unresolved { reason } => Err(format!(
            "{reason}: this is a shallow clone with fewer transactions than the window; fetch full history (`git fetch --unshallow`, or `fetch-depth: 0` in CI) or pass a smaller --window"
        )),
    }
}

// frob:ticket 01MB9EG8DJT4VRX4Z956AYST3B
/// The dependency graph of the `crates/*/Cargo.toml` manifests under `root` (empty when none can be read).
pub fn load_graph(root: &Path) -> Graph {
    let manifests: Vec<(String, String)> = std::fs::read_dir(root.join("crates"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path().join("Cargo.toml")).ok())
        .enumerate()
        .map(|(i, text)| (format!("manifest{i}"), text))
        .collect();
    Graph::from_manifests(&manifests)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_git::TxKey;
    use std::fmt::Write as _;

    fn tx(n: usize, units: &[&str]) -> Transaction {
        Transaction {
            key: TxKey::Commit(format!("c{n}")),
            units: units.iter().map(|u| (*u).to_owned()).collect(),
        }
    }

    fn txs(rows: &[&[&str]]) -> Vec<Transaction> {
        rows.iter().enumerate().map(|(i, r)| tx(i, r)).collect()
    }

    const LOOSE: Floors = Floors {
        support: 1,
        confidence: 1,
        lift: 0.0,
    };

    fn manifest(name: &str, deps: &[&str]) -> (String, String) {
        let rows = deps.iter().fold(String::new(), |mut acc, d| {
            let _ = writeln!(acc, "{d} = \"1\"");
            acc
        });
        (
            name.to_owned(),
            format!("[package]\nname = \"{name}\"\n[dependencies]\n{rows}"),
        )
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::pairs
    #[test]
    fn a_pair_changing_together_is_listed_with_support_confidence_and_lift() {
        let t = txs(&[&["a", "b"], &["a", "b"], &["a", "b"], &["c"]]);
        let floors = Floors {
            support: 1,
            ..LOOSE
        };
        let got = pairs(&t, &Graph::default(), &floors);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!((got[0].a.as_str(), got[0].b.as_str()), ("a", "b"));
        assert_eq!((got[0].together, got[0].percent), (3, 100));
        assert!((got[0].lift - 1.33).abs() < 1e-9, "{}", got[0].lift);
        assert!(!got[0].ripple);
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::pairs
    #[test]
    fn the_support_confidence_lift_and_seen_floors_each_drop_a_pair() {
        let t = txs(&[
            &["a", "b"],
            &["a", "b"],
            &["a"],
            &["a"],
            &["b"],
            &["b"],
            &["c"],
            &["c"],
            &["c"],
            &["c"],
        ]);
        let g = Graph::default();
        let ok = Floors {
            support: 2,
            confidence: 50,
            lift: 1.0,
        };
        assert_eq!(pairs(&t, &g, &ok).len(), 1, "a+b: s 2, c 50, lift 1.25");
        let hi_support = Floors { support: 3, ..ok };
        assert!(pairs(&t, &g, &hi_support).is_empty(), "support");
        let hi_conf = Floors {
            confidence: 51,
            ..ok
        };
        assert!(pairs(&t, &g, &hi_conf).is_empty(), "confidence");
        let hi_lift = Floors { lift: 1.3, ..ok };
        assert!(pairs(&t, &g, &hi_lift).is_empty(), "lift");
        let one = txs(&[&["a", "b"]]);
        assert!(
            pairs(&one, &g, &LOOSE).is_empty(),
            "a crate seen once is below twice the support"
        );
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::Graph::link
    // frob:tests crates/frob/src/refactor_cochange.rs::Graph::from_manifests
    #[test]
    fn a_path_through_another_crate_is_transitive_and_marks_the_pair_ripple() {
        let g = Graph::from_manifests(&[
            manifest("a", &["m"]),
            manifest("m", &["z"]),
            manifest("z", &[]),
            manifest("q", &["a", "not-in-workspace"]),
            manifest("lone", &[]),
        ]);
        assert_eq!(g.link("a", "m"), Link::Direct);
        assert_eq!(g.link("z", "m"), Link::Direct, "either direction");
        assert_eq!(g.link("a", "z"), Link::Transitive);
        assert_eq!(g.link("q", "z"), Link::Transitive);
        assert_eq!(g.link("a", "lone"), Link::None);
        let t = txs(&[&["a", "z"], &["a", "z"], &["a", "m"], &["a", "m"]]);
        let got = pairs(&t, &g, &LOOSE);
        let az = got.iter().find(|p| p.b == "z").expect("a+z");
        let am = got.iter().find(|p| p.b == "m").expect("a+m");
        assert!(az.ripple && !am.ripple, "{got:?}");
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::pairs
    #[test]
    fn pairs_are_ordered_by_confidence_then_support_then_name() {
        let t = txs(&[
            &["a", "b"],
            &["a", "b"],
            &["c", "d"],
            &["c", "d"],
            &["c", "d"],
            &["c"],
        ]);
        let got = pairs(&t, &Graph::default(), &LOOSE);
        let names: Vec<_> = got.iter().map(|p| (p.a.as_str(), p.b.as_str())).collect();
        assert_eq!(names, [("c", "d"), ("a", "b")], "{got:?}");
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::crate_of
    #[test]
    fn only_paths_inside_a_crate_count() {
        assert_eq!(crate_of("crates/a/src/x.rs"), Some("a"));
        assert_eq!(crate_of("crates/a"), None);
        assert_eq!(crate_of("docs/a/b.md"), None);
    }

    fn git(dir: &Path, args: &[&str]) {
        let mut all = vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ];
        all.extend_from_slice(args);
        let spec = gob_git::git_spec(dir, &all, std::time::Duration::from_secs(30));
        let out = gob_exec::Runner::new(gob_exec::Limits { jobs: 1 })
            .run(&spec)
            .expect("git runs");
        assert!(
            matches!(out.status, gob_exec::Outcome::Exited(0)),
            "{args:?}: {}",
            out.stderr
        );
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::window
    #[test]
    fn window_keeps_the_newest_n_transactions_and_all_keeps_every_one() {
        let dir = tempfile::tempdir().expect("tempdir");
        git(dir.path(), &["init", "-q"]);
        for (n, file) in ["crates/a/old.rs", "crates/b/mid.rs", "crates/c/new.rs"]
            .iter()
            .enumerate()
        {
            let path = dir.path().join(file);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(&path, format!("{n}")).expect("write");
            git(dir.path(), &["add", "-A"]);
            git(dir.path(), &["commit", "-q", "-m", &format!("c{n}")]);
        }
        let two = window(dir.path(), Some(2)).expect("window");
        let units: Vec<_> = two.iter().flat_map(|t| t.units.iter().cloned()).collect();
        assert_eq!(units, ["c", "b"], "newest first, oldest dropped");
        assert_eq!(window(dir.path(), None).expect("all").len(), 3);
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::window
    #[test]
    fn window_outside_a_git_repository_is_an_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(window(dir.path(), Some(5)).is_err());
    }

    // frob:tests crates/frob/src/refactor_cochange.rs::load_graph
    #[test]
    fn load_graph_reads_the_crate_manifests_under_the_root() {
        let dir = tempfile::tempdir().expect("tempdir");
        for (name, deps) in [("a", &["b"][..]), ("b", &[][..])] {
            let (n, text) = manifest(name, deps);
            let d = dir.path().join("crates").join(&n);
            std::fs::create_dir_all(&d).expect("mkdir");
            std::fs::write(d.join("Cargo.toml"), text).expect("write");
        }
        assert_eq!(load_graph(dir.path()).link("a", "b"), Link::Direct);
        assert_eq!(load_graph(&dir.path().join("nowhere")), Graph::default());
    }
}
