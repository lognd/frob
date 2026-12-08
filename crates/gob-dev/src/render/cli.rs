//! `docs/reference/cli/<product>.md`: verb tables from the command inventory.

use std::collections::BTreeMap;

use gob_cli::{CommandMeta, ExitCode, FlagDoc, FlagDocs, all_commands};

use super::{cell, md_header};
use crate::files::GenFile;

/// `code name` for an exit code, for example `1 negative`.
fn exit_label(e: ExitCode) -> String {
    let name = match e {
        ExitCode::Ok => "ok",
        ExitCode::Negative => "negative",
        ExitCode::Usage => "usage",
        ExitCode::Refused => "refused",
        ExitCode::Internal => "internal",
    };
    format!("{} {name}", e.code())
}

// frob:ticket 01M9BEDR1XAM9A0R53M03EKZKX
/// `--name VALUE` (with `-x` when the flag has a one-letter alias), as the flag tables spell it.
fn flag_label(f: &FlagDoc) -> String {
    let short = f.short.map(|c| format!("-{c}, ")).unwrap_or_default();
    match &f.value {
        Some(v) => format!("`{short}--{} <{v}>`", f.long),
        None => format!("`{short}--{}`", f.long),
    }
}

// frob:ticket 01M9BEDR1XAM9A0R53M03EKZKX
/// The `## Flags` section: the global flags, then one row per flag a verb declares itself.
fn render_flags(flags: &FlagDocs) -> String {
    let mut out = String::from(
        "
## Flags

Global flags, accepted by every verb:

| Flag | Summary |
|---|---|
",
    );
    for f in &flags.globals {
        out.push_str(&format!(
            "| {} | {} |
",
            flag_label(f),
            cell(&f.help)
        ));
    }
    out.push_str(
        "
Flags a verb declares itself:

| Verb | Flag | Summary |
|---|---|---|
",
    );
    for (verb, list) in &flags.verbs {
        for f in list {
            out.push_str(&format!(
                "| `{verb}` | {} | {} |
",
                flag_label(f),
                cell(&f.help)
            ));
        }
    }
    out
}

/// Render one product's verb table, then its flags when the product's command root is known.
pub fn render_product(product: &str, verbs: &[&CommandMeta], flags: Option<&FlagDocs>) -> String {
    let mut sorted = verbs.to_vec();
    sorted.sort_by_key(|m| m.verb);
    let mut out = md_header("cli");
    out.push_str(&format!("\n# `{product}` commands\n\n"));
    out.push_str("| Verb | Idempotent | Dry run | Exits | Summary |\n|---|---|---|---|---|\n");
    for m in sorted {
        let exits: Vec<String> = m.exits.iter().map(|e| exit_label(*e)).collect();
        out.push_str(&format!(
            "| `{}` | {} | {} | {} | {} |\n",
            m.verb,
            if m.idempotent { "yes" } else { "no" },
            if m.dry_run { "yes" } else { "no" },
            cell(&exits.join(", ")),
            cell(m.summary),
        ));
    }
    if let Some(flags) = flags {
        out.push_str(&render_flags(flags));
    }
    out
}

/// One page per product for the global inventory.
pub fn generate() -> Vec<GenFile> {
    let mut by_product: BTreeMap<&str, Vec<&CommandMeta>> = BTreeMap::new();
    for m in all_commands().filter(|m| m.deprecated_form().is_none()) {
        by_product.entry(m.product).or_default().push(m);
    }
    let clis: Vec<(&str, FlagDocs)> = crate::products::clis()
        .into_iter()
        .map(|(name, cli)| (name, cli().flag_docs()))
        .collect();
    by_product
        .into_iter()
        .map(|(product, verbs)| GenFile {
            path: format!("docs/reference/cli/{product}.md"),
            content: render_product(
                product,
                &verbs,
                clis.iter().find(|(p, _)| *p == product).map(|(_, f)| f),
            ),
        })
        .collect()
}
