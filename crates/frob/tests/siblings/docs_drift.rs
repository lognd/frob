//! Hand-written docs must not name a command, flag or config key that does not exist.
//!
//! The generated references (`docs/reference/**`) are true by construction; this test reads the
//! prose that is not: the READMEs, the guides, the pack pages, the why cards, the glossary and the
//! contributing pages. Every `frob|grimble|crunk <verb> --flag` it finds in a code span or a shell
//! block must resolve in the real clap tree, and every `[table] key` it finds must exist in the
//! config schemas. The two allowlists next to this file hold today's known gaps, one per line as
//! `path|text`; they may only shrink: an entry that no longer fails is itself an error.
// frob:ticket 01M9BEDT8MRRFBNRMZKX0RM7C4

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The known command gaps (`path|product verb ...`), shrink-only.
const COMMAND_ALLOW: &str = include_str!("docs_drift_commands.allow");
/// The known config-key gaps (`path|[table] key`), shrink-only.
const CONFIG_ALLOW: &str = include_str!("docs_drift_config.allow");

/// The repository root (two levels above this crate).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `path` relative to the repository root, with forward slashes.
fn rel(path: &Path) -> String {
    let rel = path.strip_prefix(repo_root()).unwrap_or(path);
    gob_path::Shown::of(rel).to_string().replace('\\', "/")
}

/// The `.md` files directly inside `dir`, sorted.
fn md_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = read
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    out.sort();
    out
}

/// The hand-written pages the drift test reads (generated pages and the v1 migration guide are out).
fn doc_files() -> Vec<PathBuf> {
    let root = repo_root();
    let mut out = vec![root.join("README.md"), root.join("docs/glossary.md")];
    for dir in ["docs/guides", "docs/packs", "docs/why", "docs/contributing"] {
        out.extend(md_files(&root.join(dir)));
    }
    if let Ok(read) = std::fs::read_dir(root.join("crates")) {
        let mut crates: Vec<PathBuf> = read.flatten().map(|e| e.path()).collect();
        crates.sort();
        out.extend(
            crates
                .into_iter()
                .map(|c| c.join("README.md"))
                .filter(|p| p.is_file()),
        );
    }
    out
}

/// One line of a page, with its 1-based number and whether it sits inside a fenced block of `fence` kind.
struct Line<'a> {
    no: usize,
    text: &'a str,
    fence: Option<&'a str>,
}

/// The lines of `page`, each tagged with the info string of the fence it sits in.
fn lines_of(page: &str) -> Vec<Line<'_>> {
    let mut out = Vec::new();
    let mut fence: Option<&str> = None;
    for (i, text) in page.lines().enumerate() {
        let trimmed = text.trim();
        if let Some(info) = trimmed.strip_prefix("```") {
            fence = if fence.is_some() { None } else { Some(info) };
            continue;
        }
        out.push(Line {
            no: i + 1,
            text,
            fence,
        });
    }
    out
}

/// The products whose commands the docs quote.
const PRODUCTS: [&str; 3] = ["frob", "grimble", "crunk"];

/// A command quoted in a page: the product, and the words after it up to the first shell operator.
struct Quoted {
    file: String,
    line: usize,
    product: &'static str,
    words: String,
}

impl Quoted {
    /// The allowlist key of this quote.
    fn key(&self) -> String {
        format!("{}|{} {}", self.file, self.product, self.words)
    }
}

/// `text` cut at the first shell operator or comment.
fn cut_at_operator(text: &str) -> &str {
    let ops = [
        " | ", " && ", " || ", ";", " > ", " >> ", " # ", " <<", " 2>",
    ];
    let end = ops
        .iter()
        .filter_map(|o| text.find(o))
        .min()
        .unwrap_or(text.len());
    text[..end].trim()
}

/// The product and the cut words when `text` begins `<product> <word>`.
fn command_in(text: &str) -> Option<(&'static str, String)> {
    let text = text.trim().strip_prefix("$ ").unwrap_or(text.trim());
    PRODUCTS.iter().find_map(|p| {
        let rest = text.strip_prefix(p)?.strip_prefix(' ')?;
        let first = rest.chars().next()?;
        (first.is_ascii_lowercase() || first == '-').then(|| (*p, cut_at_operator(rest).to_owned()))
    })
}

/// True for a fence that holds shell input rather than output or data.
fn shell_fence(info: &str) -> bool {
    matches!(
        info.split_whitespace().next(),
        Some("sh" | "bash" | "console" | "shell" | "text")
    )
}

/// The commands quoted in one page: shell-fence lines (backslash continuations joined) and inline code spans.
fn quotes_in(file: &str, page: &str) -> Vec<Quoted> {
    let mut out = Vec::new();
    let mut joined = String::new();
    let mut start = 0;
    for line in lines_of(page) {
        if let Some(info) = line.fence {
            if !shell_fence(info) {
                continue;
            }
            if joined.is_empty() {
                start = line.no;
            }
            match line.text.trim_end().strip_suffix('\\') {
                Some(head) => {
                    joined.push_str(head);
                    continue;
                }
                None => joined.push_str(line.text),
            }
            let full = std::mem::take(&mut joined);
            if let Some((product, words)) = command_in(&full) {
                out.push(Quoted {
                    file: file.to_owned(),
                    line: start,
                    product,
                    words,
                });
            }
            continue;
        }
        for span in line.text.split('`').skip(1).step_by(2) {
            if let Some((product, words)) = command_in(span) {
                out.push(Quoted {
                    file: file.to_owned(),
                    line: line.no,
                    product,
                    words,
                });
            }
        }
    }
    out
}

/// A product's verbs and the long flags each accepts, plus the flags the root and every verb accept.
struct Surface {
    verbs: BTreeMap<String, BTreeSet<String>>,
    globals: BTreeSet<String>,
}

/// The surface of `cli`.
fn surface_of(cli: &gob_cli::Cli) -> Surface {
    let globals = cli
        .flag_docs()
        .globals
        .into_iter()
        .map(|f| f.long)
        .chain(["help", "version", "schema"].map(str::to_owned))
        .collect();
    Surface {
        verbs: cli.verb_flags(),
        globals,
    }
}

/// The three products' surfaces by name.
fn surfaces() -> BTreeMap<&'static str, Surface> {
    BTreeMap::from([
        ("frob", surface_of(&frob_cli::cli())),
        ("grimble", surface_of(&grimble::cli())),
        ("crunk", surface_of(&crunk::cli())),
    ])
}

/// The words with trailing prose punctuation and quotes removed.
fn bare(word: &str) -> &str {
    word.trim_matches(|c: char| matches!(c, ')' | '(' | ',' | '.' | ';' | ':' | '"' | '\''))
}

/// The verb path the leading words name, and the words left after it.
fn resolve(verbs: &BTreeMap<String, BTreeSet<String>>, words: &[&str]) -> (String, usize) {
    let mut path = String::new();
    let mut used = 0;
    for w in words {
        let cand = if path.is_empty() {
            bare(w).to_owned()
        } else {
            format!("{path} {}", bare(w))
        };
        let group = format!("{cand} ");
        if !verbs.contains_key(&cand) && !verbs.keys().any(|k| k.starts_with(&group)) {
            break;
        }
        path = cand;
        used += 1;
    }
    (path, used)
}

/// The `--flag` names in `words` that `known` does not contain.
fn unknown_flags(
    words: &[&str],
    known: &BTreeSet<String>,
    globals: &BTreeSet<String>,
) -> Vec<String> {
    words
        .iter()
        .filter_map(|w| bare(w).strip_prefix("--"))
        .map(|f| f.split('=').next().unwrap_or(f))
        .filter(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
        .filter(|f| !known.contains(*f) && !globals.contains(*f))
        .map(str::to_owned)
        .collect()
}

/// Why `quote` does not match the real CLI, or `None` when it does.
fn problem(quote: &Quoted, surface: &Surface) -> Option<String> {
    let words: Vec<&str> = quote.words.split_whitespace().collect();
    let (path, used) = resolve(&surface.verbs, &words);
    let rest = &words[used..];
    if path.is_empty() {
        let first = bare(words.first()?);
        if first.starts_with('-') {
            let bad = unknown_flags(&words[..1], &BTreeSet::new(), &surface.globals);
            return bad.first().map(|f| format!("the root has no flag --{f}"));
        }
        let verb_like = first.chars().all(|c| c.is_ascii_lowercase() || c == '-');
        return (verb_like && first != "help")
            .then(|| format!("`{first}` is not a {} verb", quote.product));
    }
    let known = surface.verbs.get(&path).cloned().unwrap_or_default();
    let bad = unknown_flags(rest, &known, &surface.globals);
    bad.first().map(|f| format!("`{path}` has no flag --{f}"))
}

/// The allowlist entries of `text` (comments and blanks dropped).
fn allowed(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Every quoted command that does not exist, as `(allowlist key, file:line, why)`.
fn command_problems() -> Vec<(String, String, String)> {
    let surfaces = surfaces();
    let mut out = Vec::new();
    for file in doc_files() {
        let page = std::fs::read_to_string(&file).expect("read doc page");
        for quote in quotes_in(&rel(&file), &page) {
            if let Some(why) = problem(&quote, &surfaces[quote.product]) {
                out.push((quote.key(), format!("{}:{}", quote.file, quote.line), why));
            }
        }
    }
    out
}

/// The failures not on `allow`, and the `allow` entries that no longer fail.
fn ratchet(
    found: &[(String, String, String)],
    allow: &BTreeSet<String>,
) -> (Vec<String>, Vec<String>) {
    let keys: BTreeSet<&String> = found.iter().map(|(k, _, _)| k).collect();
    let new = found
        .iter()
        .filter(|(k, _, _)| !allow.contains(k))
        .map(|(k, at, why)| format!("{at}: {why} (`{k}`)"))
        .collect();
    let stale = allow
        .iter()
        .filter(|a| !keys.contains(a))
        .cloned()
        .collect();
    (new, stale)
}

/// Every command and flag the hand-written docs quote exists, except the allowlisted gaps.
// frob:tests crates/gob-cli/src/cli.rs::Cli.verb_flags
#[test]
fn quoted_commands_and_flags_exist() {
    let found = command_problems();
    let (new, _) = ratchet(&found, &allowed(COMMAND_ALLOW));
    assert!(
        new.is_empty(),
        "docs quote commands or flags that do not exist (fix the doc, or add the key to docs_drift_commands.allow with a ticket):\n{}",
        new.join("\n")
    );
}

/// An allowlisted command gap that has been fixed must leave the list.
// frob:tests crates/gob-cli/src/cli.rs::Cli.verb_flags
#[test]
fn the_command_allowlist_only_shrinks() {
    let found = command_problems();
    let (_, stale) = ratchet(&found, &allowed(COMMAND_ALLOW));
    assert!(
        stale.is_empty(),
        "these allowlist entries no longer fail; delete them from docs_drift_commands.allow:\n{}",
        stale.join("\n")
    );
}

/// The scan really finds quotes: a fence line, a continued line and an inline span.
// frob:tests crates/gob-cli/src/cli.rs::Cli.verb_flags
#[test]
fn the_scan_reads_fences_continuations_and_spans() {
    let page = "Run `frob check --ticket X` now.\n\n```sh\nfrob ticket new \\\n    --title t\ncat x | frob board show\n```\n\n```toml\nfrob check\n```\n";
    let quotes = quotes_in("p.md", page);
    let words: Vec<&str> = quotes.iter().map(|q| q.words.as_str()).collect();
    assert_eq!(words, ["check --ticket X", "ticket new     --title t"]);
}

/// A made-up verb and a made-up flag are reported; real ones are not.
// frob:tests crates/gob-cli/src/cli.rs::Cli.verb_flags
#[test]
fn a_missing_verb_or_flag_is_a_problem() {
    let surfaces = surfaces();
    let quote = |words: &str| Quoted {
        file: "p.md".to_owned(),
        line: 1,
        product: "frob",
        words: words.to_owned(),
    };
    let frob = &surfaces["frob"];
    assert!(problem(&quote("check --json"), frob).is_none());
    assert!(problem(&quote("nosuchverb"), frob).is_some());
    assert!(problem(&quote("check --nosuchflag"), frob).is_some());
}

// ---- config keys -------------------------------------------------------------------------

/// The keys each top-level config table accepts, unioned over every schema (a table such as `[packs]` is in several).
fn schema_tables() -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for name in ["config", "crunk"] {
        let path = repo_root().join(format!("docs/schemas/{name}.json"));
        let schema: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).expect("read schema"))
                .expect("schema json");
        let defs = schema.get("$defs").cloned().unwrap_or_default();
        let props = schema["properties"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        for (table, body) in props {
            let body = resolve_ref(&body, &defs);
            let keys = body["properties"].as_object().map(|p| p.keys().cloned());
            let free = body.get("additionalProperties").is_some_and(|a| a != false);
            let entry = out.entry(table).or_default();
            entry.extend(keys.into_iter().flatten());
            if free {
                entry.insert("*".to_owned());
            }
        }
    }
    out
}

/// `body` with a `$ref` into `defs` followed (arrays of tables look at their `items`).
fn resolve_ref(body: &serde_json::Value, defs: &serde_json::Value) -> serde_json::Value {
    let body = body.get("items").unwrap_or(body);
    match body
        .get("$ref")
        .and_then(|r| r.as_str())
        .and_then(|r| r.rsplit('/').next())
    {
        Some(name) => defs.get(name).cloned().unwrap_or_default(),
        None => body.clone(),
    }
}

/// A `[table] key` quoted in a page.
struct QuotedKey {
    file: String,
    line: usize,
    table: String,
    key: String,
}

/// The `[table] key` pairs of the code spans on `line`.
fn spans_with_keys(file: &str, line: &Line<'_>) -> Vec<QuotedKey> {
    line.text
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|span| {
            let rest = span.strip_prefix('[')?;
            let (table, tail) = rest.split_once("] ")?;
            let key: String = tail
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
                .collect();
            let table_ok = table
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '_' || c == '.');
            (table_ok && !key.is_empty()).then(|| QuotedKey {
                file: file.to_owned(),
                line: line.no,
                table: table.to_owned(),
                key,
            })
        })
        .collect()
}

/// The `[table] key` quotes of a page's prose spans.
fn key_quotes(file: &str, page: &str) -> Vec<QuotedKey> {
    lines_of(page)
        .iter()
        .filter(|l| l.fence.is_none())
        .flat_map(|l| spans_with_keys(file, l))
        .collect()
}

/// Why `quote` names no config key, or `None`.
fn key_problem(quote: &QuotedKey, tables: &BTreeMap<String, BTreeSet<String>>) -> Option<String> {
    let top = quote.table.split('.').next().unwrap_or(&quote.table);
    let Some(keys) = tables.get(top) else {
        return Some(format!("no config table [{top}]"));
    };
    (quote.table == top && !keys.contains("*") && !keys.contains(&quote.key))
        .then(|| format!("[{top}] has no key `{}`", quote.key))
}

/// Every config key problem in the pages, as `(allowlist key, file:line, why)`.
fn config_problems() -> Vec<(String, String, String)> {
    let tables = schema_tables();
    let mut out = Vec::new();
    for file in doc_files() {
        let page = std::fs::read_to_string(&file).expect("read doc page");
        for q in key_quotes(&rel(&file), &page) {
            if let Some(why) = key_problem(&q, &tables) {
                out.push((
                    format!("{}|[{}] {}", q.file, q.table, q.key),
                    format!("{}:{}", q.file, q.line),
                    why,
                ));
            }
        }
    }
    out
}

/// Every `[table] key` the hand-written docs quote exists in a config schema, except the allowlisted gaps.
#[test]
fn quoted_config_keys_exist() {
    let found = config_problems();
    let (new, _) = ratchet(&found, &allowed(CONFIG_ALLOW));
    assert!(
        new.is_empty(),
        "docs quote config keys that do not exist (fix the doc, or add the key to docs_drift_config.allow with a ticket):\n{}",
        new.join("\n")
    );
}

/// An allowlisted config gap that has been fixed must leave the list.
#[test]
fn the_config_allowlist_only_shrinks() {
    let found = config_problems();
    let (_, stale) = ratchet(&found, &allowed(CONFIG_ALLOW));
    assert!(
        stale.is_empty(),
        "these allowlist entries no longer fail; delete them from docs_drift_config.allow:\n{}",
        stale.join("\n")
    );
}

/// The key scan reads a prose span and skips a fenced one; the checker rejects a made-up key.
#[test]
fn the_key_scan_and_checker_work() {
    let page = "Set `[pm] done_requires` and `[pm] nope_key`.\n\n```toml\n[pm] x\n```\n";
    let quotes = key_quotes("p.md", page);
    let keys: Vec<&str> = quotes.iter().map(|q| q.key.as_str()).collect();
    assert_eq!(keys, ["done_requires", "nope_key"]);
    let tables = schema_tables();
    assert!(key_problem(&quotes[0], &tables).is_none());
    assert!(key_problem(&quotes[1], &tables).is_some());
}
