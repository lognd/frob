//! Layered loading: defaults < file < explicit overrides.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::describe::{ConfigTable, TableDescription};
use crate::error::ConfigError;

/// Where one config table is read from, plus explicit (CLI) overrides.
#[derive(Debug, Clone)]
pub struct ConfigSource {
    /// The product config file; may be absent on disk.
    pub file: PathBuf,
    /// Overrides keyed by full dotted key, e.g. `tickets.cas_retries`.
    pub overrides: BTreeMap<String, toml::Value>,
    /// The product reading the file; its `[check.<product>]` table overrides `[check]`.
    pub product: Option<String>,
}

impl ConfigSource {
    /// Source for `<root>/<product>.toml` with no overrides.
    pub fn new(root: &Path, product: &str) -> Self {
        Self {
            file: crate::config_path(root, product),
            overrides: BTreeMap::new(),
            product: Some(product.to_owned()),
        }
    }
}

thread_local! {
    /// Config files read from disk by this thread so far (test hook for the one-read-per-command guarantee); per thread so in-process tests running in parallel do not disturb each other's count.
    static FILE_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times the calling thread has read a config file from disk; a test hook, monotonic.
#[must_use]
pub fn file_reads() -> usize {
    FILE_READS.with(std::cell::Cell::get)
}

/// One product config file, read and parsed once, from which any number of tables are loaded.
#[derive(Debug, Clone)]
pub struct ConfigDocument {
    root: toml::Value,
    file: PathBuf,
    file_present: bool,
    product: Option<String>,
}

impl ConfigDocument {
    /// Read and parse `<root>/<product>.toml` once (a missing file is an empty document).
    ///
    /// # Errors
    ///
    /// `Io`/`Parse` for an unreadable or malformed file.
    pub fn read(root: &Path, product: &str) -> Result<Self, ConfigError> {
        crate::check_layout(root)?;
        let file = crate::config_path(root, product);
        let (table, file_present) = read_table(&file)?;
        validate_host_tables(&table, &file)?;
        Ok(Self {
            root: table,
            file,
            file_present,
            product: Some(product.to_owned()),
        })
    }

    /// The tables `product` reads, as a digest (comments, order and other products' tables do not change it).
    #[must_use]
    pub fn read_digest(&self, product: &str) -> String {
        crate::tables::read_digest(&self.root, product)
    }

    /// The file this document was read from.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// The raw value at dotted path `dotted` (for example `owner`), `None` when absent.
    #[must_use]
    pub fn raw(&self, dotted: &str) -> Option<&toml::Value> {
        lookup(&self.root, dotted)
    }

    /// Parse TOML `text` labelled `label` (for example a committed blob).
    ///
    /// # Errors
    ///
    /// `Parse` naming `label` when `text` is not TOML.
    pub fn parse(text: &str, label: &Path) -> Result<Self, ConfigError> {
        let table = text
            .parse::<toml::Table>()
            .map_err(|e| ConfigError::Parse {
                path: label.to_owned(),
                message: e.to_string(),
            })?;
        Ok(Self {
            root: toml::Value::Table(table),
            file: label.to_owned(),
            file_present: true,
            product: None,
        })
    }

    /// Load table `T` from the already-parsed document, with no overrides.
    ///
    /// # Errors
    ///
    /// As [`load_with`], minus the file errors.
    pub fn table<T: ConfigTable>(&self) -> Result<Loaded<T>, ConfigError> {
        let source = ConfigSource {
            file: self.file.clone(),
            overrides: BTreeMap::new(),
            product: self.product.clone(),
        };
        build(&self.root, self.file_present, &source)
    }
}

/// Which layer supplied a key's effective value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    /// The declared default.
    Default,
    /// The product config file.
    File,
    /// An explicit override.
    Override,
}

/// A loaded table with provenance per key.
#[derive(Debug)]
pub struct Loaded<T> {
    /// The effective value.
    pub value: T,
    /// Whether the config file existed.
    pub file_present: bool,
    /// Layer of each key, by key name within the table.
    pub provenance: BTreeMap<String, Provenance>,
}

/// Load table `T` from `<root>/<product>.toml` (missing file means defaults).
///
/// # Errors
///
/// See [`load_with`].
pub fn load<T: ConfigTable>(root: &Path, product: &str) -> Result<Loaded<T>, ConfigError> {
    crate::check_layout(root)?;
    load_with(&ConfigSource::new(root, product))
}

/// Load table `T` from `source`, layering defaults < file < overrides.
///
/// # Errors
///
/// `Io`/`Parse` for an unreadable file, `UnknownKey` (with nearest-key
/// suggestion) for an undeclared key in the file or overrides, `Invalid` for a
/// wrong-shaped table or mistyped value.
pub fn load_with<T: ConfigTable>(source: &ConfigSource) -> Result<Loaded<T>, ConfigError> {
    let (root, file_present) = read_table(&source.file)?;
    validate_host_tables(&root, &source.file)?;
    build(&root, file_present, source)
}

/// Load table `T` from TOML `text` (for example a committed blob) labelled `label`, with no overrides.
///
/// # Errors
///
/// As [`load_with`]; `Parse` names `label` instead of a file.
pub fn load_str<T: ConfigTable>(text: &str, label: &Path) -> Result<Loaded<T>, ConfigError> {
    let table = text
        .parse::<toml::Table>()
        .map_err(|e| ConfigError::Parse {
            path: label.to_owned(),
            message: e.to_string(),
        })?;
    let source = ConfigSource {
        file: label.to_owned(),
        overrides: BTreeMap::new(),
        product: None,
    };
    build(&toml::Value::Table(table), true, &source)
}

/// Layer defaults < `root` table < overrides into `T`.
fn build<T: ConfigTable>(
    root: &toml::Value,
    file_present: bool,
    source: &ConfigSource,
) -> Result<Loaded<T>, ConfigError> {
    let desc = T::describe();
    let mut merged = match lookup(root, &desc.table) {
        Some(toml::Value::Table(t)) => t.clone(),
        Some(_) => {
            return Err(ConfigError::Invalid {
                table: desc.table,
                message: "expected a table".to_owned(),
            });
        }
        None => toml::Table::new(),
    };
    if desc.table == "check" {
        apply_check_product(&mut merged, source.product.as_deref())?;
    }
    let mut provenance: BTreeMap<String, Provenance> = desc
        .fields
        .iter()
        .map(|f| (f.key.clone(), Provenance::Default))
        .collect();
    // Keys naming a nested table owned by another registered table are not ours.
    let child_prefix = format!("{}.", desc.table);
    let child_tables: Vec<String> = crate::describe::product_tables(&desc.product)
        .map(|d| d.table)
        .filter(|t| t.starts_with(&child_prefix))
        .collect();
    merged.retain(|key, _| {
        let child = format!("{child_prefix}{key}");
        let nested = format!("{child}.");
        !child_tables
            .iter()
            .any(|t| *t == child || t.starts_with(&nested))
    });
    for key in merged.keys() {
        reject_unknown(&desc, key)?;
        provenance.insert(key.clone(), Provenance::File);
    }
    let prefix = format!("{}.", desc.table);
    for (full, value) in &source.overrides {
        if let Some(key) = full.strip_prefix(&prefix) {
            reject_unknown(&desc, key)?;
            merged.insert(key.to_owned(), value.clone());
            provenance.insert(key.to_owned(), Provenance::Override);
        }
    }
    tracing::debug!(table = %desc.table, file = ?source.file, file_present, "loading config table");
    let value = toml::Value::Table(merged)
        .try_into::<T>()
        .map_err(|e| ConfigError::Invalid {
            table: desc.table.clone(),
            message: e.to_string(),
        })?;
    Ok(Loaded {
        value,
        file_present,
        provenance,
    })
}

/// Fold the `[check.<product>]` override of `product` into the shared `[check]` table `merged`.
///
/// A key set there replaces the shared value; `exclude_also` appends to `exclude`
/// (config-consolidation.md 4.1). Every product's sub-table is checked for shape, so a typo in
/// another product's override is an error for everyone; only `product`'s is applied.
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
fn apply_check_product(
    merged: &mut toml::Table,
    product: Option<&str>,
) -> Result<(), ConfigError> {
    let invalid = |message: String| ConfigError::Invalid {
        table: "check".to_owned(),
        message,
    };
    let mut mine: Option<toml::Table> = None;
    for name in crate::tables::PRODUCTS {
        let Some(value) = merged.remove(name) else {
            continue;
        };
        let toml::Value::Table(sub) = value else {
            return Err(invalid(format!("`[check.{name}]` must be a table")));
        };
        if let Some(also) = sub.get("exclude_also") {
            let ok = also
                .as_array()
                .is_some_and(|a| a.iter().all(toml::Value::is_str));
            if !ok {
                return Err(invalid(format!(
                    "`[check.{name}] exclude_also` must be a list of strings"
                )));
            }
        }
        if product == Some(name) {
            mine = Some(sub);
        }
    }
    let Some(mut mine) = mine else {
        return Ok(());
    };
    if let Some(toml::Value::Array(also)) = mine.remove("exclude_also") {
        let mut all = match merged.remove("exclude") {
            Some(toml::Value::Array(base)) => base,
            _ => Vec::new(),
        };
        all.extend(also);
        merged.insert("exclude".to_owned(), toml::Value::Array(all));
    }
    for (key, value) in mine {
        merged.insert(key, value);
    }
    tracing::debug!(product, "applied [check.<product>] override");
    Ok(())
}

/// Reject a top-level table of a `frob.toml` or `grimble.toml` that no product reads.
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
fn validate_host_tables(root: &toml::Value, file: &Path) -> Result<(), ConfigError> {
    let host = file.file_name().is_some_and(|n| {
        n == std::ffi::OsStr::new("frob.toml") || n == std::ffi::OsStr::new("grimble.toml")
    });
    if !host {
        return Ok(());
    }
    match crate::tables::unknown_tables(root).into_iter().next() {
        Some(table) => {
            tracing::warn!(%table, file = ?file, "unknown config table");
            Err(ConfigError::UnknownTable {
                table,
                path: file.to_owned(),
            })
        }
        None => Ok(()),
    }
}

/// The most bytes read from one config file: a regular file this large is already absurd, and the
/// cap keeps a hostile checkout from forcing an unbounded read (or a hang on a FIFO).
pub(crate) const MAX_CONFIG_BYTES: u64 = 4 * 1024 * 1024;

/// Read and parse a TOML file; a missing file yields an empty table. A non-regular or oversized
/// file is an error.
pub(crate) fn read_table(path: &Path) -> Result<(toml::Value, bool), ConfigError> {
    FILE_READS.with(|c| c.set(c.get() + 1));
    match gob_fs::read_regular_capped(path, MAX_CONFIG_BYTES) {
        Ok(Some(text)) => {
            let table = text
                .parse::<toml::Table>()
                .map_err(|e| ConfigError::Parse {
                    path: path.to_owned(),
                    message: e.to_string(),
                })?;
            Ok((toml::Value::Table(table), true))
        }
        Ok(None) => {
            tracing::debug!(file = ?path, "config file absent; using defaults");
            Ok((toml::Value::Table(toml::Table::new()), false))
        }
        Err(source) => Err(ConfigError::Io {
            path: path.to_owned(),
            source,
        }),
    }
}

/// Follow a dotted table path through nested tables.
pub(crate) fn lookup<'a>(root: &'a toml::Value, dotted: &str) -> Option<&'a toml::Value> {
    dotted.split('.').try_fold(root, |cur, seg| cur.get(seg))
}

// frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
fn reject_unknown(desc: &TableDescription, key: &str) -> Result<(), ConfigError> {
    if desc.fields.iter().any(|f| f.key == key) {
        return Ok(());
    }
    let suggestion = nearest(key, desc.fields.iter().map(|f| f.key.as_str()));
    tracing::warn!(table = %desc.table, key, ?suggestion, "unknown config key");
    Err(ConfigError::UnknownKey {
        table: desc.table.clone(),
        key: key.to_owned(),
        suggestion,
        at: None,
    })
}

/// The candidate with the smallest edit distance, if within a sane bound.
fn nearest<'a>(key: &str, candidates: impl Iterator<Item = &'a str>) -> Option<String> {
    let limit = (key.len() / 2).max(2);
    candidates
        .map(|c| (strsim::levenshtein(key, c), c))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c.to_owned())
}
