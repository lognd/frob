//! `symbol list WORDS...`: see whether something in the workspace already does a job, by searching an
//! index of public fn names, signatures and doc first lines, with the matching `[[owner]]` rows first.

// frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74

use std::path::{Path, PathBuf};

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use schemars::JsonSchema;
use serde::Serialize;

use crate::owners::{self, OwnerRow};
use crate::pretty::PrettyExt;

/// The most hits printed.
const LIMIT: usize = 20;

/// One public fn that matched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FindHit {
    /// The crate the fn is in (underscored, as in a path).
    pub krate: String,
    /// `crate::module::Type::name` as far as the file shows it.
    pub path: String,
    /// The signature as written.
    pub signature: String,
    /// The first doc-comment line; empty when none.
    pub doc: String,
    /// The file, relative to the repository root.
    pub file: String,
    /// One-based line.
    pub line: u32,
    /// Distinct query words found, a name hit counting double.
    pub score: u32,
}

/// Output of `symbol list`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct FindData {
    /// The query words, lowercased.
    pub words: Vec<String>,
    /// Owner rows of `[[owner]]` whose capability shares a word with the query.
    pub owners: Vec<OwnerRow>,
    /// The best hits, at most 20, best first.
    pub hits: Vec<FindHit>,
}

/// The flags of `symbol list`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct FindArgs {
    #[arg(
        value_name = "WORDS",
        required = true,
        help = "Words describing the job, matched against public fn names, signatures and doc lines"
    )]
    words: Vec<String>,
}

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Search the workspace's public fns for words describing a job, with the `[[owner]]` rows for it first, to see whether something already does it.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "symbol list",
    next = "check",
    topic = "menu",
    example = "symbol list parse config file",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, usage, refused, internal)
)]
pub struct Find {
    words: Vec<String>,
}

impl Command for Find {
    type Data = FindData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<FindArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<FindArgs>(m)?;
        Ok(Self { words: a.words })
    }

    // frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74
    fn run(&self, ctx: &Context) -> Outcome<FindData> {
        let (_, root) = crate::workspace::Located::discover(&ctx.cwd).into_repo()?;
        let data = find(&root, &self.words);
        tracing::info!(hits = data.hits.len(), owners = data.owners.len(), "find");
        let rows = render(&data);
        Ok(Payload::new(data).with_pretty(rows))
    }
}

// frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74
/// Search the crates under `<root>/crates` for `words`.
pub fn find(root: &Path, words: &[String]) -> FindData {
    let mut words: Vec<String> = words
        .iter()
        .flat_map(|w| w.split(|c: char| !c.is_alphanumeric() && c != '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    words.sort();
    words.dedup();
    let rows = owners::load(root);
    let owner_rows = owners::matching(&rows, &words.join(" "))
        .into_iter()
        .cloned()
        .collect();
    let mut hits = Vec::new();
    for (krate, dir) in workspace_crates(root) {
        let mut files = Vec::new();
        rust_files(&dir.join("src"), &mut files);
        files.sort();
        for file in files {
            let Ok(src) = std::fs::read_to_string(&file) else {
                continue;
            };
            let rel = gob_path::RelPath::from_host(root, &file).map_or_else(
                |_| gob_path::Shown::of(&file).to_string(),
                |r| r.to_string(),
            );
            for f in gob_symbols::fn_index(&src) {
                let score = score(&words, &f.name, &f.signature, &f.doc);
                if score == 0 {
                    continue;
                }
                let path = if f.container.is_empty() {
                    format!("{krate}::{}", f.name)
                } else {
                    format!("{krate}::{}::{}", f.container, f.name)
                };
                hits.push(FindHit {
                    krate: krate.clone(),
                    path,
                    signature: f.signature,
                    doc: f.doc,
                    file: rel.clone(),
                    line: f.line,
                    score,
                });
            }
        }
    }
    hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.path.cmp(&b.path)));
    hits.truncate(LIMIT);
    FindData {
        words,
        owners: owner_rows,
        hits,
    }
}

/// Distinct words found in the name (2 each) or else the signature or doc line (1 each).
fn score(words: &[String], name: &str, signature: &str, doc: &str) -> u32 {
    let name = name.to_lowercase();
    let rest = format!("{} {}", signature.to_lowercase(), doc.to_lowercase());
    words
        .iter()
        .map(|w| {
            if name.contains(w.as_str()) {
                2
            } else {
                u32::from(rest.contains(w.as_str()))
            }
        })
        .sum()
}

/// `(underscored crate name, directory)` of every `<root>/crates/*` package.
// frob:ticket 01M9Z3DYQDY8WP9SEW130QG5QF
fn workspace_crates(root: &Path) -> Vec<(String, PathBuf)> {
    let crates = root.join("crates");
    let config = gob_walk::WalkConfig::source_scan(&[]);
    let Ok(walked) = gob_walk::walk_paths(&crates, &config) else {
        return Vec::new();
    };
    let mut out: Vec<(String, PathBuf)> = walked
        .files
        .iter()
        .filter_map(|f| {
            let (name_dir, file) = f.path.split_once('/')?;
            if file != "Cargo.toml" {
                return None;
            }
            let dir = crates.join(name_dir);
            let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).ok()?;
            let value: toml::Value = toml::from_str(&manifest).ok()?;
            let name = value
                .get("package")?
                .get("name")?
                .as_str()?
                .replace('-', "_");
            Some((name, dir))
        })
        .collect();
    out.sort();
    out
}

/// Every `.rs` file under `dir`.
// frob:ticket 01M9Z3DYQDY8WP9SEW130QG5QF
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let config = gob_walk::WalkConfig::source_scan(&[]);
    let Ok(walked) = gob_walk::walk_paths(dir, &config) else {
        return;
    };
    out.extend(
        walked
            .files
            .iter()
            .filter(|f| Path::new(&f.path).extension().is_some_and(|e| e == "rs"))
            .map(|f| dir.join(&f.path)),
    );
}

/// The text lines of `data`: owners first, then `path  signature  — doc`.
fn render(data: &FindData) -> Vec<String> {
    let mut rows = owners::section(&data.owners);
    if !rows.is_empty() {
        rows.push(String::new());
    }
    if data.hits.is_empty() {
        rows.push("No public fn matches those words.".to_owned());
    }
    for h in &data.hits {
        let doc = if h.doc.is_empty() {
            String::new()
        } else {
            format!("  \u{2014} {}", h.doc)
        };
        rows.push(format!("{}  {}{doc}", h.path, h.signature));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> tempfile::TempDir {
        let t = tempfile::tempdir().expect("tempdir");
        let w = |rel: &str, text: &str| {
            let p = t.path().join(rel);
            std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
            std::fs::write(p, text).expect("write");
        };
        w(
            "crates/gob-time/Cargo.toml",
            "[package]\nname = \"gob-time\"\n",
        );
        w(
            "crates/gob-time/src/lib.rs",
            "/// Parse a date string.\npub fn parse_date(s: &str) -> u32 { 0 }\n/// Unrelated.\npub fn other() {}\n",
        );
        w("crates/gob-fs/Cargo.toml", "[package]\nname = \"gob-fs\"\n");
        w(
            "crates/gob-fs/src/lib.rs",
            "/// Read a file and parse the date in it.\npub fn read_file() {}\n",
        );
        w(
            "frob.toml",
            "[[owner]]\ncapability = \"time and date\"\nowners = [\"gob-time\"]\n",
        );
        t
    }

    // frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74
    // frob:tests crates/frob/src/find_cmd.rs::find
    #[test]
    fn a_name_hit_outranks_a_doc_hit_and_owner_rows_come_first() {
        let t = fixture();
        let d = find(t.path(), &["parse".into(), "date".into()]);
        let paths: Vec<_> = d.hits.iter().map(|h| h.path.as_str()).collect();
        assert_eq!(paths, ["gob_time::parse_date", "gob_fs::read_file"]);
        assert_eq!(d.hits[0].score, 4);
        assert_eq!(d.hits[1].score, 2);
        assert_eq!(d.hits[0].doc, "Parse a date string.");
        assert_eq!(d.owners.len(), 1);
        let rows = render(&d);
        assert_eq!(rows[1], "Owners");
        assert!(rows.last().expect("row").starts_with("gob_fs::read_file"));
    }

    // frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
    // frob:tests crates/frob/src/owners.rs::load
    #[test]
    fn find_reads_owner_tables_from_config() {
        let t = fixture();
        let d = find(t.path(), &["parse".into(), "date".into()]);
        assert_eq!(d.owners.len(), 1);
        assert_eq!(d.owners[0].owners, ["gob-time"]);
        // A typo in a row is a config error, not a silent empty table.
        std::fs::write(
            t.path().join("frob.toml"),
            "[[owner]]\ncapability = \"x\"\nowners = []\nbogus = 1\n",
        )
        .unwrap();
        assert!(crate::config::FrobConfig::load(t.path()).is_err());
    }

    // frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74
    // frob:tests crates/frob/src/find_cmd.rs::find
    #[test]
    fn no_match_says_so() {
        let t = fixture();
        let d = find(t.path(), &["zebra".into()]);
        assert!(d.hits.is_empty());
        assert_eq!(render(&d), ["No public fn matches those words."]);
    }
}
