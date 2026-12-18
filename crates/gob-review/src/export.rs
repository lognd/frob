//! The read-only export of the subject: `git archive` of a ref into a temp dir, with no `.git`,
//! no ledger and no lease, which is all a reviewer (and a cite check) can see.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

use std::path::{Component, Path, PathBuf};
use std::process::Command;

/// An exported tree; deleted (and made writable again so it can be) on drop.
#[derive(Debug)]
pub struct Checkout {
    dir: tempfile::TempDir,
}

fn set_readonly(dir: &Path, readonly: bool) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            set_readonly(&p, readonly);
        } else if let Ok(meta) = std::fs::metadata(&p) {
            let mut perm = meta.permissions();
            perm.set_readonly(readonly);
            let _ = std::fs::set_permissions(&p, perm);
        }
    }
}

impl Checkout {
    /// The tree's root.
    #[must_use]
    pub fn path(&self) -> PathBuf {
        self.dir.path().to_path_buf()
    }

    /// The text of a file under the tree; `None` for a path that leaves it, a missing file or non-UTF-8.
    #[must_use]
    pub fn read(&self, file: &str) -> Option<String> {
        let rel = Path::new(file);
        if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
            return None;
        }
        std::fs::read_to_string(self.dir.path().join(rel)).ok()
    }
}

impl Drop for Checkout {
    fn drop(&mut self) {
        set_readonly(self.dir.path(), false);
    }
}

/// Export `HEAD` of the repository at `root` as a read-only tree.
///
/// # Errors
///
/// A message when git or the unpacking fails.
pub fn export_head(root: &Path) -> Result<Checkout, String> {
    let out = Command::new("git")
        .args(["archive", "--format=tar", "HEAD"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("cannot run git archive: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git archive HEAD failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let dir = tempfile::tempdir().map_err(|e| format!("cannot make the export dir: {e}"))?;
    tar::Archive::new(out.stdout.as_slice())
        .unpack(dir.path())
        .map_err(|e| format!("cannot unpack the export: {e}"))?;
    set_readonly(dir.path(), true);
    Ok(Checkout { dir })
}
