//! The `frob.toml` that `frob init` writes into a repository that has none.
// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
//!
//! The file is rendered from the registered config tables, so every table and key the loader accepts
//! appears in it with its default and its doc comment, and a table added without a hint in [`HINTS`]
//! fails a test. Enforcement knobs are written live (CFG001 requires them); every other key is a
//! `#key = default` line to uncomment. Tables that need required keys or are arrays of tables stay
//! fully commented with a space after the `#`, so uncommenting a `#key` line is always valid TOML.

use std::collections::BTreeMap;
use std::path::Path;

use gob_cli::CliError;
use gob_config::{FieldDescription, TableDescription};

use crate::config_cmd::{Detect, SyncData, sync_config};
use crate::workspace::registered_tables;

/// Width the generated comments wrap at.
const WIDTH: usize = 100;

// frob:ticket 01MAGDWZBMVWJ8M0DVSTCZ9CJB
/// The `# keep/delete:` hint of every registered table: whether a repository typically keeps the section and why.
const HINTS: &[(&str, &str)] = &[
    (
        "adoption",
        "keep. Declares how far this repository has climbed the adoption ratchet; delete only to stay unratcheted.",
    ),
    (
        "adoption.skip",
        "delete unless an adoption capability is waived; each row needs a reason, a ticket and an independent approval (frob approve adopt:skip:CAP).",
    ),
    (
        "agent",
        "keep if coding agents work here (it tunes the agent-facing guidance); delete to take the defaults.",
    ),
    (
        "cache",
        "delete unless the local .frob cache needs a different size or age bound.",
    ),
    (
        "check",
        "keep. The base branch, failure threshold, sibling and timeout knobs of `frob check`; trim what you do not tune.",
    ),
    (
        "claims",
        "keep if several people or agents work in parallel; delete to take the claim defaults.",
    ),
    (
        "claims.class",
        "delete unless a ticket class needs its own claim policy.",
    ),
    (
        "coh",
        "delete unless COH001 (cohesion) limits need tuning for your code.",
    ),
    (
        "compute",
        "keep if you use `[compute]` evidence; delete otherwise.",
    ),
    (
        "coverage",
        "keep if COV004 should demand coverage reports; delete if the repository has no coverage tooling.",
    ),
    (
        "directives",
        "delete unless you use in-source directives and want to change their handling.",
    ),
    (
        "drift.doc_code",
        "delete unless docs that cite code need a custom staleness policy.",
    ),
    (
        "drift.doc_doc",
        "delete unless docs that cite other docs need a custom staleness policy.",
    ),
    (
        "drift.generated_pin",
        "delete unless generated files pinned to a source need a custom staleness policy.",
    ),
    (
        "drift.tutorial",
        "delete unless tutorials need a custom staleness policy.",
    ),
    (
        "evidence",
        "keep. Who may attest, which tools may produce evidence and how it is accepted.",
    ),
    (
        "evidence.dotnet",
        "keep only for .NET repositories; delete otherwise.",
    ),
    (
        "evidence.unity",
        "keep only for Unity repositories; delete otherwise.",
    ),
    (
        "gc",
        "delete unless cache garbage collection needs different bounds.",
    ),
    (
        "git",
        "delete unless frob's git behaviour (remote name, fetch policy) needs changing.",
    ),
    (
        "grimble",
        "keep if the repository has grimble models; delete if it does not use them.",
    ),
    (
        "grl",
        "delete unless GRL (the rules language) limits need tuning.",
    ),
    (
        "invariants",
        "delete unless declared invariants need non-default handling.",
    ),
    (
        "land",
        "keep if you land tickets with `frob land`; tune the merge train and base-CI policy here.",
    ),
    (
        "history",
        "delete unless the git-history window of the HIST rules needs tuning.",
    ),
    (
        "lease",
        "delete unless ticket lease locking needs different timeouts.",
    ),
    (
        "log",
        "delete unless the log level or destination needs changing.",
    ),
    (
        "mirror",
        "delete unless the ticket ledger is mirrored to another remote.",
    ),
    ("packs", "keep if you consume rule packs; delete otherwise."),
    ("path", "delete unless path normalisation needs overriding."),
    ("perf", "delete unless performance budgets are enforced."),
    (
        "pm",
        "keep if you plan work with frob tickets (WIP limits, ageing, done requirements); delete to stay unmanaged.",
    ),
    (
        "pm.classes",
        "delete unless ticket classes of service need their own limits.",
    ),
    (
        "pm.evidence",
        "keep to tune how strong the evidence must be before a ticket may close; delete to take the defaults.",
    ),
    (
        "pm.max_age_days",
        "keep to tune how long tickets may sit in a state before PM rules flag them.",
    ),
    (
        "pm.wip",
        "keep to tune work-in-progress limits; delete to take the scrumban defaults.",
    ),
    (
        "release",
        "keep if frob cuts your releases (tag shape, products); delete otherwise.",
    ),
    ("review", "keep if reviews gate landing; delete otherwise."),
    (
        "sync",
        "delete unless ledger sync (claim publishing, offline behaviour) needs changing.",
    ),
    ("testing", "delete unless you declare test thresholds."),
    (
        "tests",
        "delete unless test discovery or naming needs overriding.",
    ),
    (
        "tickets",
        "keep. Where the ticket ledger lives (ref, branch, mode) and how tickets are numbered.",
    ),
    ("tour", "delete unless the guided tour gates need changing."),
    (
        "types",
        "delete unless the grimble type system limits need tuning.",
    ),
    (
        "ui",
        "delete unless the interactive presentation (colour, width) needs overriding.",
    ),
    (
        "vmodel",
        "keep if you use the V-model traceability checks; delete otherwise.",
    ),
    (
        "worktree",
        "delete unless linked worktree handling needs changing.",
    ),
];

/// Commented examples of the sections that are not config tables (`frob.toml` free-form parts).
const EXTRAS: &str = r#"# ----------------------------------------------------------------------------
# More sections (not part of the tables above)
# ----------------------------------------------------------------------------

# keep/delete: keep as a reference; uncomment and edit only the ones you need.

# Per-product walk exclusions, added to the built-in defaults.
# [check.frob]
# exclude_also = ["target/", ".frob/", "notes/"]

# External tool stages run after the built-in rules (fmt, clippy, tests, linters). `frob init`
# adds the stages it detects for your languages; add your own here.
# [[check.tool]]
# name = "cargo"
# command = "cargo"
# args = ["fmt", "{packages}", "--check"]
# parser = "formatter-list"
# timeout_secs = 1200

# Silence or change a rule. Findings you cannot fix yet belong in frob-baseline.toml instead.
# [rules.PROC001]
# severity = "off"

# Ownership of a capability: only the listed crates may define it or use the banned crates.
# [[owner]]
# capability = "git"
# owners = ["my-git-crate"]
# bans = [{ crate = "gix", allowed = [] }]
"#;

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// The hint text of `table`, when one is registered.
pub(super) fn hint_for(table: &str) -> Option<&'static str> {
    HINTS.iter().find(|(t, _)| *t == table).map(|(_, h)| *h)
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// `text` collapsed to single spaces and wrapped into `# ` comment lines.
fn comment(text: &str) -> String {
    let mut out = String::new();
    let mut line = String::from("#");
    for word in text.split_whitespace() {
        if line.len() + 1 + word.len() > WIDTH && line.len() > 1 {
            out.push_str(&line);
            out.push('\n');
            line = String::from("#");
        }
        line.push(' ');
        line.push_str(word);
    }
    out.push_str(&line);
    out.push('\n');
    out
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// True when the field is an array of tables (`[[check.tool]]`), shown in the extras instead.
fn is_table_array(f: &FieldDescription) -> bool {
    !f.enforcement
        && f.schema
            .get("items")
            .is_some_and(|i| i.get("$ref").is_some() || i.get("properties").is_some())
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// A table whose keys are all optional and which is a plain `[table]`: its commented keys may be uncommented as they stand.
fn is_plain(desc: &TableDescription) -> bool {
    !desc.array && !desc.inline && desc.rest.is_none() && desc.fields.iter().all(|f| !f.required)
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// The value written for `f`: an override, else its default; `None` when there is nothing to write.
fn value_of<'a>(
    desc: &TableDescription,
    f: &'a FieldDescription,
    overrides: &'a BTreeMap<String, String>,
) -> Option<&'a str> {
    let given = overrides.get(&format!("{}.{}", desc.table, f.key));
    let value = given.map_or(f.default_toml.as_str(), String::as_str);
    (!value.is_empty()).then_some(value)
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// Whether the key is written live: an enforcement knob or an override of a plain table.
fn is_live(
    desc: &TableDescription,
    f: &FieldDescription,
    overrides: &BTreeMap<String, String>,
) -> bool {
    is_plain(desc)
        && value_of(desc, f, overrides).is_some()
        && (f.enforcement || overrides.contains_key(&format!("{}.{}", desc.table, f.key)))
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// One key: its wrapped doc and either a live line or a `#key = value` line to uncomment.
fn field_block(
    desc: &TableDescription,
    f: &FieldDescription,
    overrides: &BTreeMap<String, String>,
) -> String {
    let mut out = comment(&f.doc);
    let value = value_of(desc, f, overrides);
    let line = match (is_live(desc, f, overrides), value) {
        (true, Some(v)) => format!("{} = {v}", f.key),
        (false, Some(v)) if is_plain(desc) => format!("#{} = {v}", f.key),
        (false, Some(v)) => format!("# {} = {v}", f.key),
        (_, None) if f.required => format!("# {} = <{}>  (required)", f.key, f.type_name),
        (_, None) => format!("# {} = (unset by default)", f.key),
    };
    out.push_str(&line);
    out.push('\n');
    out
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// The `[table]` header line: live when the table has a live key, `#[table]` when plain, else spaced.
fn header_of(desc: &TableDescription, any_live: bool) -> String {
    let t = &desc.table;
    match (desc.array, any_live, is_plain(desc)) {
        (true, ..) => format!("# [[{t}]]"),
        (_, true, _) => format!("[{t}]"),
        (_, _, true) => format!("#[{t}]"),
        _ => format!("# [{t}]"),
    }
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// One table: banner, hint, header and keys.
fn table_block(desc: &TableDescription, overrides: &BTreeMap<String, String>) -> String {
    let rule = format!("# {}\n", "-".repeat(WIDTH - 2));
    let mut out = rule.clone();
    let first = desc.doc.lines().next().unwrap_or_default();
    out.push_str(&comment(&format!("[{}] {first}", desc.table)));
    let hint = hint_for(&desc.table).unwrap_or("(no hint registered)");
    out.push_str(&comment(&format!("keep/delete: {hint}")));
    out.push_str(&rule);
    let fields: Vec<&FieldDescription> =
        desc.fields.iter().filter(|f| !is_table_array(f)).collect();
    let any_live = fields.iter().any(|f| is_live(desc, f, overrides));
    out.push_str(&header_of(desc, any_live));
    out.push('\n');
    for f in fields {
        out.push_str(&field_block(desc, f, overrides));
    }
    out.push('\n');
    out
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// The whole file for `tables`, with `overrides` (`table.key` to TOML value) written live.
pub(super) fn render(tables: &[TableDescription], overrides: &BTreeMap<String, String>) -> String {
    let mut out = String::from(
        "# frob.toml: the configuration of frob in this repository.\n\
         #\n\
         # `frob init` wrote every section frob knows with its defaults, so you can see what exists.\n\
         # Each section says whether to keep or delete it. Deleting a section keeps its defaults.\n\
         #   key = value   a live setting (enforcement knobs are written so a changed default is visible)\n\
         #   #key = value  the default, shown for reference: uncomment it (and its `#[section]` line) to change it\n\
         #   # [[x]]       an example that needs your own values\n\
         # `frob config show` prints the effective configuration; `frob config sync` re-adds any knob\n\
         # that frob requires and you deleted.\n\n",
    );
    for desc in tables {
        out.push_str(&table_block(desc, overrides));
    }
    out.push_str(EXTRAS);
    out
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// Dotted keys of the enforcement knobs `render` writes live.
fn live_keys(tables: &[TableDescription], overrides: &BTreeMap<String, String>) -> Vec<String> {
    let mut keys = Vec::new();
    for d in tables {
        for f in d.fields.iter().filter(|f| is_live(d, f, overrides)) {
            keys.push(format!("{}.{}", d.table, f.key));
        }
    }
    keys
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// Crate directory names under `crates/` named by the first path segment below it.
fn crate_of(rel: &str) -> Option<String> {
    let rest = rel.strip_prefix("crates/")?;
    rest.split('/').next().map(str::to_owned)
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// The crates that spawn processes, and the crates that print, today: the candidates `frob init` lists so the PROC rules start clean.
pub(super) fn proc_candidates(root: &Path) -> (Vec<String>, Vec<String>) {
    if !root.join("crates").is_dir() {
        return (Vec::new(), Vec::new());
    }
    let mut spawners: Vec<String> = gob_exec::proc001::scan(root, &[])
        .iter()
        .filter_map(|h| {
            let rel = gob_path::forward_slashes(h.path.strip_prefix(root).unwrap_or(&h.path));
            crate_of(&rel)
        })
        .collect();
    spawners.sort();
    spawners.dedup();
    (spawners, printing_crates(root))
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// The crates with a print macro in checked (non-test library) code.
fn printing_crates(root: &Path) -> Vec<String> {
    let cfg = gob_walk::WalkConfig::source_scan(&[]);
    let Ok(walk) = gob_walk::walk_paths(root, &cfg) else {
        return Vec::new();
    };
    let mut crates: Vec<String> = walk
        .files
        .iter()
        .filter(|f| gob_check::proc002::is_checked_path(&f.path, &[]))
        .filter(|f| {
            std::fs::read_to_string(root.join(&f.path)).is_ok_and(|text| {
                !gob_check::proc002::scan_text(Path::new(&f.path), &text).is_empty()
            })
        })
        .filter_map(|f| crate_of(&f.path))
        .collect();
    crates.sort();
    crates.dedup();
    crates
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// A TOML array of the names, or `None` when there are none (an empty list would turn the rule off).
fn list_value(names: &[String]) -> Option<String> {
    (!names.is_empty()).then(|| {
        toml::Value::Array(names.iter().cloned().map(toml::Value::String).collect()).to_string()
    })
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// The detected value of every absent knob plus the PROC candidate lists, keyed `table.key`.
fn overrides_for(
    root: &Path,
    tables: &[TableDescription],
    detect: Detect<'_>,
) -> Result<BTreeMap<String, String>, CliError> {
    let mut out = BTreeMap::new();
    for d in tables {
        for f in d.fields.iter().filter(|f| f.enforcement) {
            let key = format!("{}.{}", d.table, f.key);
            if let Some(v) = detect(&key)? {
                out.insert(key, v.to_string());
            }
        }
    }
    let (spawners, printers) = proc_candidates(root);
    tracing::info!(
        ?spawners,
        ?printers,
        "process and output candidates detected"
    );
    for (key, names) in [
        ("check.process_spawners", spawners),
        ("check.output_presenters", printers),
    ] {
        if let Some(v) = list_value(&names) {
            out.insert(key.to_owned(), v);
        }
    }
    Ok(out)
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
/// Write the full template when `frob.toml` is absent, else add only the missing knobs (comments and edits are kept).
///
/// # Errors
/// A refusal from detection or from writing the file.
pub(crate) fn init_config(
    root: &Path,
    dry_run: bool,
    detect: Detect<'_>,
) -> Result<SyncData, CliError> {
    let path = root.join("frob.toml");
    config_action(dry_run, path.exists()).apply(root, &path, dry_run, detect)
}

/// What `init` does to `frob.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConfigAction {
    /// Add only the missing knobs.
    Sync,
    /// Write the full template.
    Create,
}

impl ConfigAction {
    /// Carry the action out.
    // frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
    fn apply(
        self,
        root: &Path,
        path: &Path,
        dry_run: bool,
        detect: Detect<'_>,
    ) -> Result<SyncData, CliError> {
        match self {
            Self::Sync => sync_config(root, dry_run, Some(detect)),
            Self::Create => create_config(root, path, detect),
        }
    }
}

/// The action for a dry run or an existing file (`Sync`), else `Create`.
// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
fn config_action(dry_run: bool, exists: bool) -> ConfigAction {
    if dry_run || exists {
        ConfigAction::Sync
    } else {
        ConfigAction::Create
    }
}

/// Write the full template to `path`.
// frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
fn create_config(root: &Path, path: &Path, detect: Detect<'_>) -> Result<SyncData, CliError> {
    let tables = registered_tables();
    let overrides = overrides_for(root, &tables, detect)?;
    let text = render(&tables, &overrides);
    gob_fs::write_atomic(path, text.as_bytes()).map_err(|e| CliError::Internal(Box::new(e)))?;
    tracing::info!("frob.toml written from the full template");
    Ok(SyncData {
        path: gob_path::forward_slashes(path),
        added: live_keys(&tables, &overrides),
        created: true,
        dry_run: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::FrobConfig;

    fn defaults() -> String {
        render(&registered_tables(), &BTreeMap::new())
    }

    fn load(text: &str) -> FrobConfig {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("frob.toml"), text).expect("write");
        crate::workspace::load_config(dir.path()).expect("the template loads")
    }

    // frob:tests crates/frob/src/init/template.rs::hint_for
    #[test]
    fn every_registered_table_has_a_keep_delete_hint() {
        let missing: Vec<String> = registered_tables()
            .into_iter()
            .map(|t| t.table)
            .filter(|t| hint_for(t).is_none())
            .collect();
        assert!(missing.is_empty(), "add a HINTS entry for: {missing:?}");
    }

    // frob:tests crates/frob/src/init/template.rs::hint_for
    #[test]
    fn no_hint_names_a_table_that_is_gone() {
        let names: Vec<String> = registered_tables().into_iter().map(|t| t.table).collect();
        let stale: Vec<&str> = HINTS
            .iter()
            .map(|(t, _)| *t)
            .filter(|t| !names.iter().any(|n| n == t))
            .collect();
        assert!(stale.is_empty(), "drop the HINTS entry for: {stale:?}");
    }

    // frob:tests crates/frob/src/init/template.rs::render
    #[test]
    fn the_template_loads_with_the_default_configuration() {
        let text = defaults();
        let cfg = load(&text);
        let empty = load("");
        assert_eq!(
            format!("{cfg:?}"),
            format!("{empty:?}"),
            "the template changes a default"
        );
    }

    // frob:tests crates/frob/src/init/template.rs::render
    #[test]
    fn uncommenting_every_default_still_loads_to_the_same_configuration() {
        let text: String = defaults()
            .lines()
            .map(|l| {
                l.strip_prefix('#')
                    .filter(|r| !r.starts_with(' '))
                    .unwrap_or(l)
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("\npm.wip") || text.contains("\n[pm.wip]"));
        assert_eq!(format!("{:?}", load(&text)), format!("{:?}", load("")));
    }

    // frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
    // frob:tests crates/frob/src/init/template.rs::render
    #[test]
    fn every_live_key_is_present_in_the_template() {
        let text = defaults();
        let doc: toml::Table = text.parse().expect("valid toml");
        for key in live_keys(&registered_tables(), &BTreeMap::new()) {
            let (table, k) = key.rsplit_once('.').expect("dotted");
            let found = table
                .split('.')
                .try_fold(&doc, |t, seg| t.get(seg)?.as_table())
                .is_some_and(|t| t.contains_key(k));
            assert!(found, "{key} is not live in the template");
        }
    }

    // frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
    // frob:tests crates/frob/src/init/template.rs::live_keys
    #[test]
    fn every_enforcement_knob_is_a_live_key() {
        let tables = registered_tables();
        let live = live_keys(&tables, &BTreeMap::new());
        for d in tables.iter().filter(|d| d.materialize) {
            for f in d.fields.iter().filter(|f| f.enforcement) {
                let key = format!("{}.{}", d.table, f.key);
                assert!(live.contains(&key), "{key} not live");
            }
        }
    }

    // frob:tests crates/frob/src/init/template.rs::render
    #[test]
    fn candidate_lists_are_written_live_under_check() {
        let mut over = BTreeMap::new();
        over.insert("check.process_spawners".to_owned(), "[\"a\"]".to_owned());
        let text = render(&registered_tables(), &over);
        assert!(text.contains("\nprocess_spawners = [\"a\"]\n"));
        assert!(text.contains("# output_presenters = (unset by default)"));
        let cfg = load(&text);
        assert_eq!(cfg.check.process_spawners, Some(vec!["a".to_owned()]));
        assert_eq!(cfg.check.output_presenters, None);
    }

    // frob:ticket 01MAG8D3DHNB1T28T3ASN08ZWA
    // frob:tests crates/frob/src/init/template.rs::proc_candidates
    #[test]
    fn candidates_name_the_crates_that_spawn_and_print() {
        let dir = tempfile::tempdir().expect("tempdir");
        let src = |name: &str, body: &str| {
            let d = dir.path().join("crates").join(name).join("src");
            std::fs::create_dir_all(&d).expect("mkdir");
            std::fs::write(d.join("lib.rs"), body).expect("write");
        };
        // Assembled at run time so this test source is not itself a spawn site.
        let spawn = format!(
            "pub fn go() {{ {}::new(\"x\"); }}\n",
            ["std::process::Com", "mand"].concat()
        );
        src("runner", &spawn);
        src("shout", "pub fn go() { println!(\"hi\"); }\n");
        src("quiet", "pub fn go() {}\n");
        let (spawners, printers) = proc_candidates(dir.path());
        assert_eq!(spawners, vec!["runner".to_owned()]);
        assert_eq!(printers, vec!["shout".to_owned()]);
    }

    // frob:tests crates/frob/src/init/template.rs::proc_candidates
    #[test]
    fn a_repository_without_crates_has_no_candidates() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert_eq!(proc_candidates(dir.path()), (Vec::new(), Vec::new()));
    }
}
