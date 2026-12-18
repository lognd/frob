//! Which product hosts a repository root and which old-layout files it still carries
//! (docs/design/shared/config-consolidation.md sections 1 and 5).
//!
//! [`detect`] only stats and reads: it writes nothing and refuses nothing. A path it cannot
//! judge (unreadable, a symbolic link, a directory where a file belongs, a versioned file with
//! no readable version) is listed in [`Layout::unreadable`], never taken as absent, so a caller
//! can fail closed on it.

// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS

use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::Serialize;

/// The lock format version of the new layout (config-consolidation.md 4.2).
pub const LOCK_VERSION: i64 = 3;

/// The baseline format version of the new layout (config-consolidation.md 4.3).
pub const BASELINE_VERSION: i64 = 2;

/// A product that can host a repository root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Host {
    /// `frob.toml` exists.
    Frob,
    /// `grimble.toml` exists and `frob.toml` does not.
    Grimble,
    /// `crunk.toml` is the only product config.
    Crunk,
}

/// Every host in precedence order: the first whose config exists is the host.
const HOSTS: [Host; 3] = [Host::Frob, Host::Grimble, Host::Crunk];

impl Host {
    /// The product name, which is also the stem of its three files.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Frob => "frob",
            Self::Grimble => "grimble",
            Self::Crunk => "crunk",
        }
    }
}

/// A root-relative path as the layout scan names it: validated as a repo-relative path, and
/// written with a trailing `/` when it names a directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct LayoutPath(String);

impl LayoutPath {
    /// Validate `rel` (without its trailing `/`) as a repo-relative path.
    ///
    /// # Errors
    /// [`gob_path::PathError`] when the path is not a valid repo-relative path.
    pub fn new(rel: &str) -> Result<Self, gob_path::PathError> {
        gob_path::RelPath::new(rel.trim_end_matches('/'))?;
        Ok(Self(rel.to_owned()))
    }

    /// The path as `/`-separated text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PartialEq<&str> for LayoutPath {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl std::fmt::Display for LayoutPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// An old-layout file or directory found under the root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OldFile {
    /// Path relative to the root, `/`-separated; a directory ends in `/`.
    pub path: LayoutPath,
    /// Where its content goes in the new layout.
    pub becomes: String,
    /// The format version found, for the host's own lock or baseline at an old version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

/// A path that could not be judged, so it is neither old nor absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Unreadable {
    /// Path relative to the root, `/`-separated.
    pub path: LayoutPath,
    /// Why it could not be judged.
    pub reason: String,
}

/// What the layout scan found at a repository root.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Layout {
    /// The host product; absent when no product config is there or the first candidate could not be judged.
    pub host: Option<Host>,
    /// Every old-layout file and directory found, in scan order.
    pub old: Vec<OldFile>,
    /// Every path that could not be judged.
    pub unreadable: Vec<Unreadable>,
}

impl Layout {
    /// True when nothing old and nothing unjudged was found.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.old.is_empty() && self.unreadable.is_empty()
    }
}

/// What one path is, without following a symbolic link.
enum Kind {
    /// Nothing there.
    Absent,
    /// A regular file.
    File,
    /// A real directory.
    Dir,
    /// Something that cannot be judged, with the reason.
    Odd(String),
}

/// The kind of `path`; a missing parent is absent, a symbolic link or a stat error is odd.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn kind_of(path: &Path) -> Kind {
    match gob_fs::entry_metadata(path) {
        Ok(None) => Kind::Absent,
        Ok(Some(m)) if m.file_type().is_symlink() => {
            Kind::Odd("a symbolic link, not followed".to_owned())
        }
        Ok(Some(m)) if m.is_file() => Kind::File,
        Ok(Some(m)) if m.is_dir() => Kind::Dir,
        Ok(Some(_)) => Kind::Odd("neither a regular file nor a directory".to_owned()),
        Err(e) => Kind::Odd(format!("cannot stat: {e}")),
    }
}

/// The scan in progress: the root and what has been found so far.
struct Scan<'a> {
    /// The repository root.
    root: &'a Path,
    /// The result being built.
    layout: Layout,
}

impl Scan<'_> {
    /// Record `rel` as unjudged.
    fn odd(&mut self, rel: &str, reason: String) {
        tracing::warn!(path = rel, %reason, "layout: path cannot be judged");
        match LayoutPath::new(rel) {
            Ok(path) => self.layout.unreadable.push(Unreadable { path, reason }),
            Err(e) => tracing::error!(path = rel, error = %e, "layout: path is not repo-relative"),
        }
    }

    /// Record `rel` as old.
    fn old(&mut self, rel: &str, becomes: &str, version: Option<i64>) {
        tracing::debug!(path = rel, becomes, "layout: old file");
        match LayoutPath::new(rel) {
            Ok(path) => self.layout.old.push(OldFile {
                path,
                becomes: becomes.to_owned(),
                version,
            }),
            Err(e) => tracing::error!(path = rel, error = %e, "layout: path is not repo-relative"),
        }
    }

    /// Whether the file `rel` exists; a directory or odd entry there is recorded as unjudged and is `false`.
    // frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
    fn has_file(&mut self, rel: &str) -> bool {
        match kind_of(&self.root.join(rel)) {
            Kind::File => true,
            Kind::Absent => false,
            Kind::Dir => {
                self.odd(rel, "a directory where a file belongs".to_owned());
                false
            }
            Kind::Odd(why) => {
                self.odd(rel, why);
                false
            }
        }
    }

    /// Record the file `rel` as old when it exists.
    fn old_file(&mut self, rel: &str, becomes: &str) {
        if self.has_file(rel) {
            self.old(rel, becomes, None);
        }
    }

    /// Record the directory `rel` (written with a trailing `/`) as old when it exists.
    // frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
    fn old_dir(&mut self, rel: &str, becomes: &str) {
        match kind_of(&self.root.join(rel.trim_end_matches('/'))) {
            Kind::Dir => self.old(rel, becomes, None),
            Kind::Absent => {}
            Kind::File => self.odd(rel, "a file where a state directory belongs".to_owned()),
            Kind::Odd(why) => self.odd(rel, why),
        }
    }
}

/// The host and every old-layout file at `root` (config-consolidation.md sections 1 and 5).
///
/// Reads only: it never writes, never refuses, and lists each path it cannot judge in
/// [`Layout::unreadable`] rather than treating it as absent.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
#[must_use]
pub fn detect(root: &Path) -> Layout {
    let mut scan = Scan {
        root,
        layout: Layout::default(),
    };
    scan.layout.host = host_of(&mut scan);
    other_products(&mut scan);
    own_versions(&mut scan);
    frob_moves(&mut scan);
    shared_files(&mut scan);
    tracing::info!(
        host = scan.layout.host.map(Host::name),
        old = scan.layout.old.len(),
        unreadable = scan.layout.unreadable.len(),
        "layout detected"
    );
    scan.layout
}

/// The old-layout files whose presence is an error now: `grimble.toml` beside a `frob.toml` (also under a workspace member), `owners.toml`, and every `*-baseline.toml` the detector lists (another product's baseline, `vmodel-baseline.toml`, the host's own at an old version).
///
/// A name joins this set in the slice that deletes the file from this repository
/// (config-consolidation.md 5.1); [`detect`] lists the rest without refusing them yet.
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
#[must_use]
pub fn retired(root: &Path) -> Vec<OldFile> {
    let mut found = detect(root).old;
    found.retain(|o| {
        let name = o
            .path
            .as_str()
            .rsplit('/')
            .next()
            .unwrap_or(o.path.as_str());
        o.path == "owners.toml" || name == "grimble.toml" || name.ends_with("-baseline.toml")
    });
    found
}

/// The first host whose config file exists; `None` when none does or a candidate cannot be judged.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn host_of(scan: &mut Scan<'_>) -> Option<Host> {
    for host in HOSTS {
        let rel = format!("{}.toml", host.name());
        let before = scan.layout.unreadable.len();
        if scan.has_file(&rel) {
            return Some(host);
        }
        if scan.layout.unreadable.len() != before {
            return None;
        }
    }
    None
}

/// The other products' locks and baselines, which fold into the host's; nothing without a host.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn other_products(scan: &mut Scan<'_>) {
    let Some(host) = scan.layout.host else {
        return;
    };
    let lock = format!("{}.lock", host.name());
    let baseline = format!("{}-baseline.toml", host.name());
    for other in HOSTS.into_iter().filter(|h| *h != host) {
        let name = other.name();
        scan.old_file(
            &format!("{name}.lock"),
            &format!("[{name}.*] sections of {lock}"),
        );
        scan.old_file(
            &format!("{name}-baseline.toml"),
            &format!("[{name}.<RULE>] tables of {baseline}"),
        );
    }
}

/// The host's own lock and baseline when at an old format version; nothing without a host.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn own_versions(scan: &mut Scan<'_>) {
    let Some(host) = scan.layout.host else {
        return;
    };
    let lock = format!("{}.lock", host.name());
    let baseline = format!("{}-baseline.toml", host.name());
    versioned(
        scan,
        &lock,
        LOCK_VERSION,
        &format!("{lock} version {LOCK_VERSION}"),
    );
    versioned(
        scan,
        &baseline,
        BASELINE_VERSION,
        &format!("{baseline} version {BASELINE_VERSION}"),
    );
}

/// The moves only a frob host makes: `grimble.toml` beside `frob.toml`, nested `grimble.toml` under a member, and the sibling state directories.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn frob_moves(scan: &mut Scan<'_>) {
    if scan.layout.host != Some(Host::Frob) {
        return;
    }
    scan.old_file("grimble.toml", "tables in frob.toml");
    nested_grimble(scan);
    scan.old_dir(".grimble/", ".frob/grimble/");
    scan.old_dir(".crunk/", ".frob/crunk/");
}

/// The files that are old under any host, or with none.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn shared_files(scan: &mut Scan<'_>) {
    let lock = scan.layout.host.map_or_else(
        || "the host lock".to_owned(),
        |h| format!("{}.lock", h.name()),
    );
    let config = scan.layout.host.map_or_else(
        || "the host config".to_owned(),
        |h| format!("{}.toml", h.name()),
    );
    let packs = format!("[pack.*] of {lock}");
    scan.old_file("grimble.packs.lock", &packs);
    scan.old_file("frob.packs.lock", &packs);
    scan.old_file(
        "grimble.grants.toml",
        &format!("[approvals] rows of {lock}"),
    );
    scan.old_file(
        "vmodel-baseline.toml",
        "[grimble.VMOD*] tables of the host baseline",
    );
    scan.old_file("owners.toml", &format!("[[owner]] tables of {config}"));
    scan.old_file(
        "grimble-vet.toml",
        &format!("vet approvals in {lock} (slice 11)"),
    );
}

/// Record the host's own `rel` as old when its `version` is not `current`; a file with no readable version is unjudged.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn versioned(scan: &mut Scan<'_>, rel: &str, current: i64, becomes: &str) {
    if !scan.has_file(rel) {
        return;
    }
    match file_version(&scan.root.join(rel)) {
        Ok(v) if v == current => {}
        Ok(v) => scan.old(rel, becomes, Some(v)),
        Err(why) => scan.odd(rel, why),
    }
}

/// The top-level `version` of the TOML file at `path`; a read failure, a parse failure (conflict markers included) or a missing or non-integer key is the reason.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn file_version(path: &Path) -> Result<i64, String> {
    let text = gob_fs::read_regular_capped(path, gob_fs::MAX_CONFIG_BYTES)
        .map_err(|e| format!("cannot read: {e}"))?
        .ok_or_else(|| "vanished while being read".to_owned())?;
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| format!("not valid TOML: {}", e.message()))?;
    table
        .get("version")
        .and_then(toml::Value::as_integer)
        .ok_or_else(|| "no integer top-level `version`".to_owned())
}

/// Record each `grimble.toml` under a `[workspace] members` directory of either root config as old.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn nested_grimble(scan: &mut Scan<'_>) {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for config in ["frob.toml", "grimble.toml"] {
        match member_dirs(scan.root, config) {
            Ok(found) => dirs.extend(found),
            Err(why) => scan.odd(config, why),
        }
    }
    dirs.sort();
    dirs.dedup();
    for dir in dirs {
        let rel = dir
            .strip_prefix(scan.root)
            .unwrap_or(&dir)
            .join("grimble.toml");
        scan.old_file(&gob_path::forward_slashes(&rel), "a nested frob.toml");
    }
}

/// The `[workspace] members` directories the root `config` lists; none when the file is absent.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn member_dirs(root: &Path, config: &str) -> Result<Vec<PathBuf>, String> {
    let text = gob_fs::read_regular_capped(&root.join(config), gob_fs::MAX_CONFIG_BYTES)
        .map_err(|e| format!("cannot read: {e}"))?;
    let Some(text) = text else {
        return Ok(Vec::new());
    };
    crate::workspace::workspace_members(root, &text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A temporary root holding each `(path, text)` file.
    fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (rel, text) in files {
            let path = dir.path().join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        dir
    }

    /// The old paths of `layout`, in order.
    fn old_paths(layout: &Layout) -> Vec<&str> {
        layout.old.iter().map(|o| o.path.as_str()).collect()
    }

    // frob:tests crates/gob-config/src/layout.rs::host_of
    #[test]
    fn layout_host_is_frob_when_frob_toml_exists() {
        let dir = tree(&[("frob.toml", ""), ("grimble.toml", ""), ("crunk.toml", "")]);
        let layout = detect(dir.path());
        assert_eq!(layout.host, Some(Host::Frob));
        assert_eq!(old_paths(&layout), ["grimble.toml"]);
    }

    // frob:tests crates/gob-config/src/layout.rs::other_products
    // frob:tests crates/gob-config/src/layout.rs::own_versions
    #[test]
    fn layout_standalone_grimble_is_host() {
        let dir = tree(&[
            ("grimble.toml", ""),
            ("grimble.lock", "version = 3\n"),
            ("frob-baseline.toml", "version = 1\n"),
            (".grimble/cache", ""),
        ]);
        let layout = detect(dir.path());
        assert_eq!(layout.host, Some(Host::Grimble));
        assert_eq!(old_paths(&layout), ["frob-baseline.toml"]);
        assert_eq!(
            layout.old[0].becomes,
            "[frob.<RULE>] tables of grimble-baseline.toml"
        );
        assert!(layout.unreadable.is_empty());
    }

    // frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
    // frob:tests crates/gob-config/src/layout.rs::retired
    #[test]
    fn retired_lists_old_baselines() {
        let dir = tree(&[
            ("frob.toml", ""),
            ("frob-baseline.toml", "version = 1\n"),
            ("grimble-baseline.toml", ""),
            ("vmodel-baseline.toml", ""),
        ]);
        let paths: Vec<_> = retired(dir.path()).into_iter().map(|o| o.path).collect();
        assert_eq!(
            paths,
            [
                "grimble-baseline.toml",
                "frob-baseline.toml",
                "vmodel-baseline.toml"
            ]
        );
        let ok = tree(&[("frob.toml", ""), ("frob-baseline.toml", "version = 2\n")]);
        assert!(retired(ok.path()).is_empty());
    }

    // frob:tests crates/gob-config/src/layout.rs::detect
    // frob:tests crates/gob-config/src/layout.rs::frob_moves
    // frob:tests crates/gob-config/src/layout.rs::shared_files
    // frob:tests crates/gob-config/src/layout.rs::nested_grimble
    // frob:tests crates/gob-config/src/layout.rs::member_dirs
    #[test]
    fn layout_lists_every_old_file() {
        let dir = tree(&[
            ("frob.toml", "[workspace]\nmembers = [\"sub\"]\n"),
            ("grimble.toml", ""),
            ("sub/grimble.toml", ""),
            ("frob.lock", "version = 2\ndigest_scheme = 2\n"),
            ("grimble.lock", ""),
            ("crunk.lock", ""),
            ("grimble.packs.lock", ""),
            ("frob.packs.lock", ""),
            ("grimble.grants.toml", ""),
            ("frob-baseline.toml", "version = 1\n"),
            ("vmodel-baseline.toml", ""),
            ("owners.toml", ""),
            ("grimble-vet.toml", ""),
            (".grimble/cache", ""),
            (".crunk/cache", ""),
        ]);
        let layout = detect(dir.path());
        assert_eq!(layout.host, Some(Host::Frob));
        let mut got = old_paths(&layout);
        got.sort_unstable();
        assert_eq!(
            got,
            [
                ".crunk/",
                ".grimble/",
                "crunk.lock",
                "frob-baseline.toml",
                "frob.lock",
                "frob.packs.lock",
                "grimble-vet.toml",
                "grimble.grants.toml",
                "grimble.lock",
                "grimble.packs.lock",
                "grimble.toml",
                "owners.toml",
                "sub/grimble.toml",
                "vmodel-baseline.toml",
            ]
        );
        let lock = layout.old.iter().find(|o| o.path == "frob.lock").unwrap();
        assert_eq!(lock.version, Some(2));
        assert!(layout.unreadable.is_empty());
    }

    // frob:tests crates/gob-config/src/layout.rs::versioned
    #[test]
    fn layout_clean_tree_is_empty() {
        let dir = tree(&[
            ("frob.toml", ""),
            ("frob.lock", "version = 3\n"),
            ("frob-baseline.toml", "version = 2\n"),
            ("crunk.toml", ""),
            (".frob/grimble/cache", ""),
        ]);
        let layout = detect(dir.path());
        assert_eq!(layout.host, Some(Host::Frob));
        assert!(layout.is_clean(), "{layout:?}");
    }

    // frob:tests crates/gob-config/src/layout.rs::detect
    #[test]
    fn layout_of_an_empty_root_has_no_host_and_nothing_old() {
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(detect(empty.path()), Layout::default());
    }

    // frob:tests crates/gob-config/src/layout.rs::kind_of
    // frob:tests crates/gob-config/src/layout.rs::file_version
    #[test]
    fn layout_reports_an_odd_path_instead_of_reading_it_as_absent() {
        let dir = tree(&[
            ("frob.toml", ""),
            (
                "frob.lock",
                "<<<<<<< ours\nversion = 3\n=======\nversion = 3\n>>>>>>> theirs\n",
            ),
            ("frob-baseline.toml", "[rules.X]\n"),
            ("grimble.grants.toml/inner", ""),
            (".grimble", ""),
        ]);
        let layout = detect(dir.path());
        assert!(layout.old.is_empty(), "{layout:?}");
        let mut odd: Vec<&str> = layout.unreadable.iter().map(|u| u.path.as_str()).collect();
        odd.sort_unstable();
        assert_eq!(
            odd,
            [
                ".grimble/",
                "frob-baseline.toml",
                "frob.lock",
                "grimble.grants.toml"
            ]
        );
        assert!(!layout.is_clean());
    }

    // frob:tests crates/gob-config/src/layout.rs::host_of
    #[test]
    fn layout_host_is_unknown_when_frob_toml_cannot_be_judged() {
        let dir = tree(&[("frob.toml/inner", ""), ("grimble.toml", "")]);
        let layout = detect(dir.path());
        assert_eq!(layout.host, None);
        assert_eq!(layout.unreadable[0].path, "frob.toml");
    }
}
