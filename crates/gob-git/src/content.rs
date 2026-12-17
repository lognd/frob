//! Worktree files read as git would store them (clean filters applied, symlinks as targets).

// frob:ticket 01M40THSWB75TFY8949M4T7MXR
// frob:ticket 01M4D6NJCEYBXJKANS5BY7YNSY

use std::cell::OnceCell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use gix::filter::plumbing::pipeline::convert::ToGitOutcome;
use tracing::{debug, trace};

use crate::read::{MAX_READ_BYTES, odb_err};
use crate::{GitError, Repo};

/// The refusal for a worktree file past [`MAX_READ_BYTES`].
// frob:ticket 01M91GHTHD2TSJ533YXS83PNXB
fn over_cap(cap: u64) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        format!("larger than the {cap}-byte read cap"),
    )
}

/// A reader that converts worktree files to their git representation, reusing one filter pipeline.
///
/// Obtained from [`WorktreeSource::with_reader`] or [`Repo::with_worktree_reader`];
/// building the pipeline loads the index and attributes, so read many files per reader.
/// A file past [`MAX_READ_BYTES`], before or after its clean filter, is an error rather than an
/// allocation of whatever size the checkout holds.
pub struct WorktreeReader<'r> {
    root: &'r Path,
    prefix: &'r str,
    workdir: &'r Path,
    repo: &'r OnceCell<gix::Repository>,
    shared: &'r SharedRepo,
    live: Option<Live<'r>>,
    /// Directories already seen to be real directories (not links), so a run of reads stats each once.
    plain_dirs: std::collections::HashSet<PathBuf>,
}

/// The process-wide repository of a [`WorktreeSource`]: opened once, its index loaded once.
type SharedRepo = OnceLock<Result<gix::ThreadSafeRepository, String>>;

/// The filter pipeline and index state, built on the first file that needs conversion.
struct Live<'r> {
    pipeline: gix::filter::Pipeline<'r>,
    state: gix::worktree::IndexPersistedOrInMemory,
}

impl<'r> WorktreeReader<'r> {
    /// The pipeline, building it (open, index, attributes) on first use.
    fn live(&mut self) -> Result<&mut Live<'r>, GitError> {
        if self.live.is_none() {
            self.build_live()?;
        }
        match &mut self.live {
            Some(live) => Ok(live),
            None => unreachable!("build_live fills `live` or returns an error"),
        }
    }

    /// Opens the repository and builds the filter pipeline into `self.live`.
    fn build_live(&mut self) -> Result<(), GitError> {
        let repo = if let Some(r) = self.repo.get() {
            r
        } else {
            let shared = self.shared.get_or_init(|| {
                debug!(workdir = ?self.workdir, "opening the shared repository");
                gix::open(self.workdir)
                    .map(gix::Repository::into_sync)
                    .map_err(|e| e.to_string())
            });
            let shared = shared.as_ref().map_err(odb_err)?;
            self.repo.get_or_init(|| shared.to_thread_local())
        };
        let (pipeline, state) = repo
            .filter_pipeline(None)
            .map_err(|e| GitError::Index(e.to_string()))?;
        self.live = Some(Live { pipeline, state });
        Ok(())
    }
}

impl WorktreeReader<'_> {
    /// The bytes git would store as the blob for `rel` (relative to the source root), or `None` when absent.
    ///
    /// A symlink yields its target path string (never the followed content); a
    /// regular file is run through the clean filters (`core.autocrlf`,
    /// `core.eol`, `.gitattributes` text/eol, configured filters).
    ///
    /// # Errors
    /// [`GitError::BadPath`] when `rel` is absolute or climbs out of the root with `..`,
    /// [`GitError::Io`] on unreadable files or a file past [`MAX_READ_BYTES`],
    /// [`GitError::Index`] when the filter pipeline fails.
    pub fn read(&mut self, rel: &str) -> Result<Option<Vec<u8>>, GitError> {
        self.read_within(rel, MAX_READ_BYTES)
    }

    /// [`WorktreeReader::read`] with `cap` as the most a file may be, before or after its filter.
    // frob:ticket 01M91GHTHD2TSJ533YXS83PNXB
    fn read_within(&mut self, rel: &str, cap: u64) -> Result<Option<Vec<u8>>, GitError> {
        use std::io::Read;
        if !stays_under_root(rel) {
            return Err(GitError::BadPath(rel.to_owned()));
        }
        let ctx = |e: std::io::Error| GitError::io(format!("reading {rel}"), e);
        // Git tracks a linked directory as one symlink entry, so nothing below it is a path of this checkout.
        if self.below_a_link(rel).map_err(ctx)? {
            return Ok(None);
        }
        let full = self.root.join(rel);
        let git_rel = if self.prefix.is_empty() {
            rel.to_owned()
        } else {
            format!("{}/{rel}", self.prefix)
        };
        let meta = match std::fs::symlink_metadata(&full) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(ctx(e)),
        };
        if meta.file_type().is_symlink() {
            let target = std::fs::read_link(&full).map_err(ctx)?;
            trace!(rel, "symlink hashed as its target string");
            return Ok(Some(gix::path::into_bstr(target).into_owned().into()));
        }
        if !meta.is_file() {
            return Ok(None);
        }
        if meta.len() > cap {
            return Err(ctx(over_cap(cap)));
        }
        let file = std::fs::File::open(&full).map_err(ctx)?;
        let live = self.live()?;
        let outcome = live
            .pipeline
            .convert_to_git(file, Path::new(&git_rel), &live.state)
            .map_err(|e| GitError::Index(e.to_string()))?;
        let mut out = Vec::new();
        // the limit also holds for a file that grew since `metadata` and for a filter that expands it
        match outcome {
            ToGitOutcome::Unchanged(f) => f.take(cap + 1).read_to_end(&mut out),
            ToGitOutcome::Buffer(b) => {
                out.extend_from_slice(b);
                Ok(b.len())
            }
            ToGitOutcome::Process(r) => r.take(cap + 1).read_to_end(&mut out),
        }
        .map_err(ctx)?;
        if u64::try_from(out.len()).unwrap_or(u64::MAX) > cap {
            return Err(ctx(over_cap(cap)));
        }
        Ok(Some(out))
    }
}

impl WorktreeReader<'_> {
    /// Whether a directory above the last component of `rel` is a symlink or junction.
    ///
    /// Following one would read files outside the checkout. A directory that does not exist is not
    /// a link; the caller's own lookup of the file reports it absent.
    fn below_a_link(&mut self, rel: &str) -> std::io::Result<bool> {
        let mut names: Vec<_> = Path::new(rel)
            .components()
            .filter_map(|c| match c {
                std::path::Component::Normal(n) => Some(n.to_owned()),
                _ => None,
            })
            .collect();
        names.pop();
        let mut dir = self.root.to_path_buf();
        for name in names {
            dir.push(name);
            if self.plain_dirs.contains(&dir) {
                continue;
            }
            match std::fs::symlink_metadata(&dir) {
                Ok(m) if m.file_type().is_symlink() => return Ok(true),
                Ok(_) => {
                    self.plain_dirs.insert(dir.clone());
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
                Err(e) => return Err(e),
            }
        }
        Ok(false)
    }
}

/// Whether `rel` names a path below the source root: no root, drive prefix or `..` component.
fn stays_under_root(rel: &str) -> bool {
    Path::new(rel).components().all(|c| {
        matches!(
            c,
            std::path::Component::Normal(_) | std::path::Component::CurDir
        )
    })
}

/// A thread-safe handle on a worktree directory inside a git checkout; opens a fresh reader per use.
#[derive(Debug, Clone)]
pub struct WorktreeSource {
    workdir: PathBuf,
    /// Slash-separated path of the source root below the checkout root (empty when equal).
    prefix: String,
    root: PathBuf,
    /// Opened on first use and shared by every reader (and thread) of this source and its clones.
    shared: Arc<SharedRepo>,
}

impl WorktreeSource {
    /// The source for `root` when it lies inside a non-bare git checkout; `None` otherwise.
    pub fn locate(root: &Path) -> Option<Self> {
        let repo = Repo::discover_shared(root).ok()?;
        let workdir = gob_exec::canonical(repo.work_dir()?).ok()?;
        let canon = gob_exec::canonical(root).ok()?;
        let rel = canon.strip_prefix(&workdir).ok()?;
        let prefix = if rel.as_os_str().is_empty() {
            String::new()
        } else {
            gob_path::RelPath::from_host(&workdir, &canon).map_or_else(
                |_| gob_path::Shown::with_home(rel, None).to_string(),
                |r| r.as_str().to_owned(),
            )
        };
        debug!(root = ?root, workdir = ?workdir, "git-normalized content source located");
        Some(Self {
            workdir,
            prefix,
            root: canon,
            shared: Arc::new(OnceLock::new()),
        })
    }

    /// True once the shared repository has been opened (it is opened at most once per source).
    pub fn is_open(&self) -> bool {
        self.shared.get().is_some()
    }

    /// Runs `f` with a [`WorktreeReader`] over this source's shared repository.
    ///
    /// The repository is opened (and its index loaded) once per source, on the first
    /// file that needs it; each reader then builds only its own filter pipeline. A
    /// failure surfaces as that read's error.
    pub fn with_reader<T>(&self, f: impl FnOnce(&mut WorktreeReader<'_>) -> T) -> T {
        let repo = OnceCell::new();
        let mut reader = WorktreeReader {
            root: &self.root,
            prefix: &self.prefix,
            workdir: &self.workdir,
            repo: &repo,
            shared: &self.shared,
            live: None,
            plain_dirs: std::collections::HashSet::new(),
        };
        f(&mut reader)
    }
}

impl Repo {
    /// Runs `f` with a [`WorktreeReader`] over this checkout.
    ///
    /// # Errors
    /// [`GitError::Unsupported`] for a bare repository.
    pub fn with_worktree_reader<T>(
        &self,
        f: impl FnOnce(&mut WorktreeReader<'_>) -> T,
    ) -> Result<T, GitError> {
        let Some(root) = self.work_dir() else {
            return Err(GitError::Unsupported(
                "bare repository has no worktree".into(),
            ));
        };
        let src = WorktreeSource {
            workdir: root.to_path_buf(),
            prefix: String::new(),
            root: root.to_path_buf(),
            shared: Arc::new(OnceLock::new()),
        };
        Ok(src.with_reader(f))
    }

    /// The bytes git would store as the blob for worktree path `rel`, or `None` when it is absent.
    ///
    /// A symlink yields its target path string (never the followed content);
    /// a regular file is run through the clean filters (`core.autocrlf`,
    /// `core.eol`, `.gitattributes` text/eol, configured filters). Use this,
    /// not raw file bytes, for any digest meant to match git's view; for many
    /// files use [`Repo::with_worktree_reader`] to share one pipeline.
    ///
    /// # Errors
    /// [`GitError::Unsupported`] for a bare repository, [`GitError::Io`] on
    /// unreadable files, [`GitError::Index`] when the filter pipeline fails.
    pub fn worktree_content_as_git(&self, rel: &str) -> Result<Option<Vec<u8>>, GitError> {
        self.with_worktree_reader(|r| r.read(rel))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-git/src/content.rs::WorktreeReader.read
    // frob:ticket 01M91GHTHD2TSJ533YXS83PNXB
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn a_worktree_file_over_the_cap_is_an_error_not_an_allocation() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        std::fs::write(dir.path().join("big.txt"), "0123456789").expect("write");
        let at_cap = repo
            .with_worktree_reader(|r| r.read_within("big.txt", 10))
            .expect("reader");
        assert_eq!(at_cap.expect("at the cap").map(|b| b.len()), Some(10));
        let over_cap = repo
            .with_worktree_reader(|r| r.read_within("big.txt", 9))
            .expect("reader");
        assert!(over_cap.is_err());
    }
}
