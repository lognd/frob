//! The read-only export of the subject: `git archive` of a ref into a temp dir, with no `.git`,
//! no ledger and no lease, which is all a reviewer (and a cite check) can see.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

use std::path::{Path, PathBuf};
use std::time::Duration;

use gob_git::{GitOpts, Repo, run_git};

/// The most one file of the export is read (a cite check reads source text).
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// The most the archive of `HEAD` is read.
const MAX_ARCHIVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// How long `git archive` may take.
const ARCHIVE_TIMEOUT: Duration = Duration::from_secs(300);

/// An exported tree; deleted (and made writable again so it can be) on drop.
#[derive(Debug)]
pub struct Checkout {
    dir: tempfile::TempDir,
}

/// Every file below `dir`, never following a link into another directory.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn files_under(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let (mut dirs, mut files) = (vec![dir.to_path_buf()], Vec::new());
    while let Some(d) = dirs.pop() {
        for p in gob_fs::dir_entries(&d)?.iter().map(std::fs::DirEntry::path) {
            let into = if gob_fs::is_real_dir(&p) {
                &mut dirs
            } else {
                &mut files
            };
            into.push(p);
        }
    }
    Ok(files)
}

/// Mark every file below `dir` read-only (or writable again).
///
/// # Errors
/// The first I/O error listing a directory or changing a file's permissions.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn set_readonly(dir: &Path, readonly: bool) -> std::io::Result<()> {
    for p in files_under(dir)? {
        let Some(meta) = gob_fs::entry_metadata(&p)? else {
            continue;
        };
        let mut perm = meta.permissions();
        perm.set_readonly(readonly);
        std::fs::set_permissions(&p, perm)?;
    }
    Ok(())
}

impl Checkout {
    /// The tree's root.
    #[must_use]
    pub fn path(&self) -> PathBuf {
        self.dir.path().to_path_buf()
    }

    /// The text of a file under the tree; `None` for a path that leaves it, a link, a missing file or non-UTF-8.
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[must_use]
    pub fn read(&self, file: &str) -> Option<String> {
        gob_fs::read_repo_file_capped(self.dir.path(), file, MAX_FILE_BYTES)
            .ok()
            .flatten()
    }
}

impl Drop for Checkout {
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn drop(&mut self) {
        if let Err(e) = set_readonly(self.dir.path(), false) {
            tracing::warn!(error = %e, "the review export could not be made writable; its temp dir may stay behind");
        }
    }
}

/// The tar archive of `HEAD` of the repository at `root`, written by git into `into`.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn archive_head(root: &Path, into: &Path) -> Result<Vec<u8>, String> {
    let repo = Repo::discover(root).map_err(|e| format!("cannot open the repository: {e}"))?;
    let tar = into.join("head.tar");
    let out_arg = gob_path::exact_text(&tar).ok_or("the export path is not UTF-8")?;
    let out = run_git(
        repo.runner(),
        root,
        &["archive", "--format=tar", "-o", out_arg, "HEAD"],
        &GitOpts::with_timeout(ARCHIVE_TIMEOUT),
    )
    .map_err(|e| format!("cannot run git archive: {e}"))?;
    if !out.ok() {
        return Err(format!("git archive HEAD failed: {}", out.stderr.trim()));
    }
    gob_fs::read_regular_capped_bytes(&tar, MAX_ARCHIVE_BYTES)
        .map_err(|e| format!("cannot read the archive: {e}"))?
        .ok_or_else(|| "git archive wrote no archive".to_owned())
}

/// Export `HEAD` of the repository at `root` as a read-only tree.
///
/// # Errors
///
/// A message when git or the unpacking fails.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub fn export_head(root: &Path) -> Result<Checkout, String> {
    let scratch = tempfile::tempdir().map_err(|e| format!("cannot make a scratch dir: {e}"))?;
    let bytes = archive_head(root, scratch.path())?;
    let dir = tempfile::tempdir().map_err(|e| format!("cannot make the export dir: {e}"))?;
    tar::Archive::new(bytes.as_slice())
        .unpack(dir.path())
        .map_err(|e| format!("cannot unpack the export: {e}"))?;
    set_readonly(dir.path(), true).map_err(|e| format!("cannot make the export read-only: {e}"))?;
    Ok(Checkout { dir })
}
