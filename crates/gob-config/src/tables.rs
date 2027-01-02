//! Which top-level tables the host config may hold, and which of them each product reads
//! (docs/design/shared/config-consolidation.md 4.1).
//!
//! One file holds every product's authored config, so a table nobody reads would be a typo that
//! silently does nothing: [`unknown_tables`] names each one (fail closed). The same grouping gives
//! [`read_digest`], the digest of only the tables a product reads, so a `[pm]` edit does not
//! invalidate a sibling run of another product.

// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6

/// Tables every product reads, each written once.
pub const SHARED: &[&str] = &[
    "check",
    "compute",
    "directives",
    "packs",
    "rules",
    "evidence",
    "approval",
    "workspace",
];

/// Tables only frob reads (`owner` is the `[[owner]]` capability table that was `owners.toml`).
pub const FROB: &[&str] = &[
    "tickets",
    "git",
    "lease",
    "pm",
    "release",
    "coverage",
    "agent",
    "tour",
    "gc",
    "owner",
    "cache",
    "claims",
    "land",
    "sync",
    "worktree",
    "tests",
    "types",
    "perf",
    "invariants",
    "testing",
    "mirror",
    "ui",
    "adoption",
    "drift",
    "grl",
];

/// Tables only grimble reads.
pub const GRIMBLE: &[&str] = &[
    "grimble", "vmodel", "log", "coh", "neat", "ci", "vet", "path", "history",
];

/// Tables only crunk reads from the host config (`[crunk]`, `[review]`); its design tables stay in its own spec file.
pub const CRUNK: &[&str] = &["crunk", "review"];

/// The products that may have a `[check.<product>]` override table, in registry order.
pub const PRODUCTS: [&str; 3] = ["frob", "grimble", "crunk"];

/// Whether `name` is a table of some product.
#[must_use]
pub fn is_known(name: &str) -> bool {
    [SHARED, FROB, GRIMBLE, CRUNK]
        .iter()
        .any(|group| group.contains(&name))
}

/// The top-level tables of `root` no product reads, sorted.
#[must_use]
pub fn unknown_tables(root: &toml::Value) -> Vec<String> {
    let Some(table) = root.as_table() else {
        return Vec::new();
    };
    let mut out: Vec<String> = table.keys().filter(|k| !is_known(k)).cloned().collect();
    out.sort();
    out
}

/// Whether `product` reads the top-level table `name`: shared tables, its own, and `[tickets]` (which grimble reads for the ledger directory).
#[must_use]
pub fn reads(product: &str, name: &str) -> bool {
    if SHARED.contains(&name) {
        return true;
    }
    match product {
        "frob" => FROB.contains(&name),
        "grimble" => GRIMBLE.contains(&name) || name == "tickets",
        "crunk" => CRUNK.contains(&name),
        _ => false,
    }
}

/// The blake3 digest of the tables of `root` that `product` reads.
///
/// Comments, key order, the tables of other products and the `[check.<other>]` overrides of other
/// products do not change it; any value `product` reads does.
#[must_use]
pub fn read_digest(root: &toml::Value, product: &str) -> String {
    let mut picked = toml::Table::new();
    if let Some(table) = root.as_table() {
        for (name, value) in table {
            if !reads(product, name) {
                continue;
            }
            let mut value = value.clone();
            if name == "check"
                && let Some(check) = value.as_table_mut()
            {
                check.retain(|k, _| {
                    let k: &str = k;
                    k == product || !PRODUCTS.contains(&k)
                });
            }
            picked.insert(name.clone(), value);
        }
    }
    let text = toml::Value::Table(picked).to_string();
    format!("blake3:{}", blake3::hash(text.as_bytes()).to_hex())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> toml::Value {
        toml::Value::Table(text.parse().unwrap())
    }

    // frob:tests crates/gob-config/src/tables.rs::unknown_tables
    #[test]
    fn unknown_table_is_listed() {
        let doc = parse("[check]\n[bogus]\n[zeta]\n[[owner]]\ncapability = \"x\"\n");
        assert_eq!(unknown_tables(&doc), ["bogus", "zeta"]);
    }

    // frob:tests crates/gob-config/src/tables.rs::read_digest
    #[test]
    fn read_digest_ignores_tables_the_product_does_not_read() {
        let base = parse("[check]\nbase = \"main\"\n[pm]\nx = 1\n[coh]\nmax_level_spread = 2\n");
        let pm_edit = parse("[check]\nbase = \"main\"\n[pm]\nx = 2\n[coh]\nmax_level_spread = 2\n");
        let coh_edit =
            parse("[check]\nbase = \"main\"\n[pm]\nx = 1\n[coh]\nmax_level_spread = 3\n");
        assert_eq!(
            read_digest(&base, "grimble"),
            read_digest(&pm_edit, "grimble")
        );
        assert_ne!(
            read_digest(&base, "grimble"),
            read_digest(&coh_edit, "grimble")
        );
        assert_ne!(read_digest(&base, "frob"), read_digest(&pm_edit, "frob"));
    }

    // frob:tests crates/gob-config/src/tables.rs::read_digest
    #[test]
    fn read_digest_ignores_other_products_check_overrides() {
        let a = parse("[check]\nbase = \"m\"\n[check.frob]\nexclude_also = [\"a\"]\n");
        let b = parse("[check]\nbase = \"m\"\n[check.frob]\nexclude_also = [\"b\"]\n");
        assert_eq!(read_digest(&a, "grimble"), read_digest(&b, "grimble"));
        assert_ne!(read_digest(&a, "frob"), read_digest(&b, "frob"));
    }
}
