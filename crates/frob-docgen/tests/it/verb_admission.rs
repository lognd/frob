//! Verb admission (docs/design/shared/cli-contract.md section 1.4.1, D104): every registered verb of frob, grimble and crunk has
//! a row in the section 4 table naming its justification (effect, policy or object), and every
//! Milestone 1 row names a registered verb, so the implementation and the design cannot drift.
// frob:ticket 01M48Q28JZ3AB6FNJ8H2Y6V4G2

use std::collections::BTreeSet;
use std::path::PathBuf;

/// One verb path of one product, for example `("frob", "ticket show")`.
type VerbKey = (String, String);

/// One table row of docs/design/shared/cli-contract.md section 1.4.1.
#[derive(Debug)]
struct Row {
    /// Verb paths the row names, per product (`grimble` rows carry their own product).
    verbs: Vec<VerbKey>,
    /// The raw first cell, for messages.
    cell: String,
    /// The `M` column: the milestone that builds it.
    milestone: String,
    /// The `Justification` column.
    justification: String,
    /// True for the catch-all row of a product whose verbs live in another file (no backticked verb).
    product_wide: Option<String>,
}

/// The section 1.4.1 body of cli-contract.md.
fn section(doc: &str) -> &str {
    let start = doc
        .find("#### 1.4.1 ")
        .expect("cli-contract.md has section 1.4.1");
    let rest = &doc[start..];
    let end = rest
        .find("#### 1.4.2 ")
        .expect("cli-contract.md has section 1.4.2");
    &rest[..end]
}

/// Cells of a table line, splitting on `|` that is not escaped as `\|`.
fn cells(line: &str) -> Vec<String> {
    let body = line.trim().trim_start_matches('|').trim_end_matches('|');
    let mut out = vec![String::new()];
    let mut prev = ' ';
    for c in body.chars() {
        if c == '|' && prev != '\\' {
            out.push(String::new());
        } else if let Some(last) = out.last_mut() {
            last.push(c);
        }
        prev = c;
    }
    out.into_iter().map(|c| c.trim().to_string()).collect()
}

/// Verb paths named by one backticked span: leading plain words, the last one may be `a\|b\|c`.
fn expand_span(span: &str, product: &str) -> Vec<VerbKey> {
    let span = span.replace("\\|", "|");
    let mut words: Vec<&str> = Vec::new();
    for w in span.split_whitespace() {
        if w.starts_with(['[', '<', '-', '(']) {
            break;
        }
        words.push(w);
    }
    let mut product = product.to_string();
    if words.len() > 1 && matches!(words[0], "frob" | "grimble" | "crunk") {
        product = words.remove(0).to_string();
    }
    let Some(last) = words.pop() else {
        return Vec::new();
    };
    let head = words.join(" ");
    last.split('|')
        .map(|alt| {
            let path = if head.is_empty() {
                alt.to_string()
            } else {
                format!("{head} {alt}")
            };
            (product.clone(), path)
        })
        .collect()
}

/// Backticked spans of a cell.
fn spans(cell: &str) -> Vec<&str> {
    cell.split('`').skip(1).step_by(2).collect()
}

/// Parse the section 1.4.1 table; the error names the problem (a missing `Justification` column).
fn parse_rows(doc: &str) -> Result<Vec<Row>, String> {
    let mut lines = section(doc)
        .lines()
        .filter(|l| l.trim_start().starts_with('|'));
    let header = cells(lines.next().ok_or("section 1.4.1 has no table")?);
    let col = |name: &str| {
        header
            .iter()
            .position(|h| h == name)
            .ok_or(format!("the verb table has no `{name}` column"))
    };
    let (ci_product, ci_m, ci_just) = (col("Product")?, col("M")?, col("Justification")?);
    let mut rows = Vec::new();
    for line in lines.skip(1) {
        let c = cells(line);
        if c.len() != header.len() {
            return Err(format!(
                "row `{}` has {} cells, the header has {}",
                c.first().map_or("", String::as_str),
                c.len(),
                header.len()
            ));
        }
        let products: Vec<&str> = c[ci_product].split(',').map(str::trim).collect();
        let found = spans(&c[0]);
        let mut verbs = Vec::new();
        for p in &products {
            for s in &found {
                verbs.extend(expand_span(s, p));
            }
        }
        let product_wide =
            (found.is_empty() && products.len() == 1).then(|| products[0].to_string());
        verbs.sort();
        verbs.dedup();
        rows.push(Row {
            verbs,
            cell: c[0].clone(),
            milestone: c[ci_m].clone(),
            justification: c[ci_just].clone(),
            product_wide,
        });
    }
    Ok(rows)
}

/// True when one verb path equals the other or is a sub-path of it (`ticket evidence` covers `ticket evidence add`).
fn related(a: &str, b: &str) -> bool {
    a == b || a.starts_with(&format!("{b} ")) || b.starts_with(&format!("{a} "))
}

/// True when `row` names `verb` of `product` (`any` matches every product).
fn names(row: &Row, product: &str, verb: &str) -> bool {
    row.product_wide.as_deref() == Some(product)
        || row
            .verbs
            .iter()
            .any(|(p, v)| (product == "any" || p == product) && related(v, verb))
}

/// Every drift between the registry and the rows, each message naming the verb or row.
fn problems(rows: &[Row], registry: &BTreeSet<VerbKey>) -> Vec<String> {
    let mut out = Vec::new();
    for row in rows {
        let prefix = row.justification.split(':').next().unwrap_or("");
        let body = row
            .justification
            .split_once(':')
            .map_or("", |(_, b)| b.trim());
        if !matches!(prefix, "effect" | "policy" | "object") || body.is_empty() {
            out.push(format!(
                "row {} has no justification of the form `effect|policy|object: why` (found `{}`)",
                row.cell, row.justification
            ));
        }
    }
    for (product, verb) in registry {
        if !rows.iter().any(|r| names(r, product, verb)) {
            out.push(format!(
                "registered verb `{product} {verb}` has no row in docs/design/shared/cli-contract.md section 1.4.1"
            ));
        }
    }
    for row in rows {
        if row.milestone.trim() != "1" {
            continue;
        }
        for (product, verb) in &row.verbs {
            let registered = registry
                .iter()
                .any(|(p, v)| (p == "any" || p == product) && related(v, verb));
            if !registered {
                out.push(format!(
                    "row names `{product} {verb}` (milestone 1) but no such verb is registered"
                ));
            }
        }
    }
    out
}

/// The live registry of the three products, hidden deprecated aliases excluded.
fn registry() -> BTreeSet<VerbKey> {
    // Linking the product crates registers their verbs with the inventory.
    std::hint::black_box((frob_cli::cli(), grimble::cli(), crunk::cli()));
    gob_cli::all_commands()
        .filter(|m| m.deprecated_form().is_none())
        .map(|m| (m.product.to_string(), m.verb.to_string()))
        .collect()
}

/// The real cli-contract.md.
fn cli_md() -> String {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/design/shared/cli-contract.md");
    std::fs::read_to_string(path).expect("docs/design/shared/cli-contract.md is readable")
}

/// A one-row table for the synthetic cases.
fn doc_with(rows: &[&str]) -> String {
    let mut s = String::from(
        "#### 1.4.1 Verb admission\n\n| Verb | Product | Crate | Idempotent | Exit codes | M | Justification |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        s.push_str(r);
        s.push('\n');
    }
    s.push_str("\n#### 1.4.2 next\n");
    s
}

fn reg(items: &[(&str, &str)]) -> BTreeSet<VerbKey> {
    items
        .iter()
        .map(|(p, v)| (p.to_string(), v.to_string()))
        .collect()
}

// frob:tests crates/gob-cli/src/meta.rs::all_commands
#[test]
fn a_registered_verb_without_a_row_fails_naming_it() {
    let rows = parse_rows(&doc_with(&[
        "| `ticket show` | frob | c | yes | 0 | 1 | object: a ticket |",
    ]))
    .expect("parses");
    let found = problems(
        &rows,
        &reg(&[("frob", "ticket show"), ("frob", "ticket orphan")]),
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`frob ticket orphan`"), "{found:?}");
}

// frob:tests crates/gob-cli/src/meta.rs::all_commands
#[test]
fn a_row_without_a_registered_verb_fails_naming_it() {
    let rows = parse_rows(&doc_with(&[
        "| `ticket show` | frob | c | yes | 0 | 1 | object: a ticket |",
        "| `ticket ghost\\|phantom` | frob | c | yes | 0 | 1 | effect: haunts |",
        "| `ticket future` | frob | c | yes | 0 | 2 | effect: later |",
    ]))
    .expect("parses");
    let found = problems(&rows, &reg(&[("frob", "ticket show")]));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found.iter().any(|f| f.contains("`frob ticket ghost`")),
        "{found:?}"
    );
    assert!(
        found.iter().any(|f| f.contains("`frob ticket phantom`")),
        "{found:?}"
    );
}

// frob:tests crates/gob-cli/src/meta.rs::all_commands
#[test]
fn the_justification_column_exists_for_every_row() {
    let missing = parse_rows(
        "#### 1.4.1 x\n\n| Verb | Product | M |\n|---|---|---|\n| `a` | frob | 1 |\n\n#### 1.4.2 y\n",
    );
    assert!(missing.expect_err("no column").contains("`Justification`"));

    let rows = parse_rows(&doc_with(&[
        "| `ticket show` | frob | c | yes | 0 | 1 | because |",
        "| `ticket list` | frob | c | yes | 0 | 1 | effect: |",
    ]))
    .expect("parses");
    let found = problems(
        &rows,
        &reg(&[("frob", "ticket show"), ("frob", "ticket list")]),
    );
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found[0].contains("`ticket show`") && found[1].contains("`ticket list`"),
        "{found:?}"
    );
}

// frob:tests crates/gob-cli/src/meta.rs::all_commands
#[test]
fn the_shipped_verb_table_matches_the_registry() {
    let rows = parse_rows(&cli_md()).expect("cli.md section 1.4.1 parses");
    let registry = registry();
    assert!(
        registry.len() > 100,
        "registry walk found {} verbs",
        registry.len()
    );
    let found = problems(&rows, &registry);
    assert!(found.is_empty(), "verb table drift:\n{}", found.join("\n"));
}

// ---- Verb naming (docs/design/shared/verb-cohesion.md section 8) ----

/// One registered verb with the one fact the naming rules need.
#[derive(Clone, Debug)]
struct Registered {
    product: String,
    verb: String,
    read_only: bool,
}

/// One-word verbs of every product (verb-cohesion.md 8.4).
const SHARED_ONE_WORD: [&str; 15] = [
    "ack", "approve", "check", "doctor", "explain", "fmt", "init", "migrate", "next", "serve",
    "schema", "stale", "status", "tutorial", "why",
];
/// One-word verbs per product.
const PRODUCT_ONE_WORD: [(&str, &str); 7] = [
    ("frob", "land"),
    ("frob", "work"),
    ("grimble", "shrink"),
    ("grimble", "vet"),
    ("crunk", "render"),
    ("crunk", "snapshot"),
    ("crunk", "tokens"),
];
/// Paths whose last word reads as a noun although the verb is an entry point or an act.
const NOUN_SECOND_WORD: [&str; 2] = ["agent hook", "teach reset"];
/// The read names (G5), plus the shared heads that may end a path (`ticket doctor`).
const READ_WORDS: [&str; 6] = ["show", "list", "status", "explain", "why", "diff"];

/// Verbs not yet renamed (ticket 01MADZCXGPZT31WX5RKMDVE2B2). Shrink only: an entry here
/// that the registry no longer violates fails the test, so rows are deleted as renames land.
const NOT_YET_RENAMED: &[(&str, &str)] = &[
    ("crunk", "diff"),
    ("crunk", "edit"),
    ("crunk", "guidelines"),
    ("crunk", "map"),
    ("crunk", "new"),
    ("crunk", "outline"),
    ("crunk", "preview"),
    ("crunk", "query"),
    ("crunk", "rename"),
    ("crunk", "review"),
    ("crunk", "stamp"),
    ("frob", "agent brief"),
    ("frob", "find"),
    ("frob", "graph affects"),
    ("frob", "mirror run"),
    ("frob", "plan"),
    ("frob", "profile"),
    ("frob", "refresh"),
    ("frob", "stats"),
    ("frob", "teach"),
    ("frob", "test"),
    ("frob", "ticket doable"),
    ("frob", "tour"),
    ("frob", "update"),
    ("grimble", "config"),
    ("grimble", "graph"),
    ("grimble", "matrix"),
];

/// Every naming violation of `verbs`, each message naming the verb and the rule.
fn naming_problems(verbs: &[Registered], exceptions: &[(&str, &str)]) -> Vec<String> {
    let mut out = Vec::new();
    for v in verbs {
        let key = (v.product.as_str(), v.verb.as_str());
        let mut why = Vec::new();
        if v.verb.contains('-') {
            why.push("a hyphen in a verb path (G1)");
        }
        let words: Vec<&str> = v.verb.split(' ').collect();
        if words.len() == 1 {
            let allowed = SHARED_ONE_WORD.contains(&words[0])
                || PRODUCT_ONE_WORD.contains(&(v.product.as_str(), words[0]));
            if !allowed {
                why.push("a one-word verb not on the allowlist (move it under a noun)");
            }
        } else if v.read_only
            && !NOUN_SECOND_WORD.contains(&v.verb.as_str())
            && !words
                .last()
                .is_some_and(|w| READ_WORDS.contains(w) || SHARED_ONE_WORD.contains(w))
        {
            why.push("a read-only verb whose last word is not show, list, status, explain, why or diff (G5)");
        }
        let excepted = exceptions.contains(&key);
        match (why.is_empty(), excepted) {
            (false, false) => out.push(format!("`{} {}`: {}", v.product, v.verb, why.join("; "))),
            (true, true) => out.push(format!(
                "`{} {}` is on the not-yet-renamed list but passes: delete its row",
                v.product, v.verb
            )),
            _ => {}
        }
    }
    out
}

fn registered(items: &[(&str, &str, bool)]) -> Vec<Registered> {
    items
        .iter()
        .map(|(p, v, r)| Registered {
            product: p.to_string(),
            verb: v.to_string(),
            read_only: *r,
        })
        .collect()
}

// frob:ticket 01MADZCY499N01867EWE0075C8
// frob:tests crates/gob-cli/src/meta.rs::all_commands
#[test]
fn a_hyphenated_verb_path_fails() {
    let found = naming_problems(
        &registered(&[("crunk", "export figma-variables", false)]),
        &[],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("hyphen"), "{found:?}");
}

// frob:ticket 01MADZCY499N01867EWE0075C8
// frob:tests crates/gob-cli/src/meta.rs::all_commands
#[test]
fn an_off_allowlist_one_word_verb_fails_and_an_allowed_one_passes() {
    let found = naming_problems(
        &registered(&[
            ("frob", "board", true),
            ("frob", "work", false),
            ("crunk", "work", false),
            ("shared", "check", false),
        ]),
        &[],
    );
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found[0].contains("`frob board`") && found[0].contains("one-word"),
        "{found:?}"
    );
    assert!(found[1].contains("`crunk work`"), "{found:?}");
}

// frob:ticket 01MADZCY499N01867EWE0075C8
// frob:tests crates/gob-cli/src/meta.rs::all_commands
#[test]
fn a_read_only_verb_must_end_in_a_read_word() {
    let found = naming_problems(
        &registered(&[
            ("frob", "ticket doable", true),
            ("frob", "ticket show", true),
            ("frob", "ticket fragment", false),
            ("frob", "agent hook", true),
            ("frob", "teach reset", true),
        ]),
        &[],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`frob ticket doable`"), "{found:?}");
}

// frob:ticket 01MADZCY499N01867EWE0075C8
// frob:tests crates/gob-cli/src/meta.rs::all_commands
#[test]
fn the_not_yet_renamed_list_only_shrinks() {
    let verbs = registered(&[("frob", "board", true), ("frob", "ticket show", true)]);
    assert!(naming_problems(&verbs, &[("frob", "board")]).is_empty());
    let found = naming_problems(&verbs, &[("frob", "board"), ("frob", "ticket show")]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("delete its row"), "{found:?}");
}

// frob:ticket 01MADZCY499N01867EWE0075C8
// frob:tests crates/gob-cli/src/meta.rs::all_commands
#[test]
fn the_registered_verbs_follow_the_naming_convention() {
    std::hint::black_box((frob_cli::cli(), grimble::cli(), crunk::cli()));
    let mut verbs: Vec<Registered> = gob_cli::all_commands()
        .filter(|m| m.deprecated_form().is_none())
        .map(|m| Registered {
            product: m.product.to_string(),
            verb: m.verb.to_string(),
            read_only: m.read_only,
        })
        .collect();
    verbs.sort_by(|a, b| (&a.product, &a.verb).cmp(&(&b.product, &b.verb)));
    let found = naming_problems(&verbs, NOT_YET_RENAMED);
    assert!(
        found.is_empty(),
        "verb naming drift (docs/design/shared/verb-cohesion.md section 8):\n{}",
        found.join("\n")
    );
}
