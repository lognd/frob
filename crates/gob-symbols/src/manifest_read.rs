//! Bounded, link-refusing reads of repository manifests (`Cargo.toml`, project files, `package.json`, ...).
//!
//! A manifest is data a repository author shapes, so reading one must neither follow a symlink out
//! of the repository nor allocate without bound: an oversized, linked or non-regular file is an
//! error, which every caller treats as "this manifest cannot be trusted" (fail closed).

use std::io;
use std::path::Path;

/// The most bytes a manifest may hold; larger files are refused rather than read.
pub const MAX_MANIFEST_BYTES: u64 = 4 * 1024 * 1024;

/// The UTF-8 text of the manifest at `path`: a regular file (never a symlink) of at most
/// [`MAX_MANIFEST_BYTES`] bytes.
///
/// # Errors
///
/// An I/O error for a missing, linked, non-regular, oversized or non-UTF-8 file.
pub fn read_manifest(path: &Path) -> io::Result<String> {
    read_manifest_capped(path, MAX_MANIFEST_BYTES)
}

/// [`read_manifest`] with an explicit byte cap.
///
/// # Errors
///
/// As [`read_manifest`].
pub fn read_manifest_capped(path: &Path, cap: u64) -> io::Result<String> {
    if std::fs::symlink_metadata(path)?.is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a manifest may not be a symbolic link",
        ));
    }
    gob_fs::read_regular_capped(path, cap)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the manifest disappeared"))
}

/// [`read_manifest`] of `root/rel`, additionally refusing when any directory between `root` and the
/// file is a symbolic link: a linked parent would carry the read out of the repository just as a
/// linked file would.
///
/// # Errors
///
/// As [`read_manifest`], plus `InvalidInput` for a linked parent directory of the manifest.
pub fn read_manifest_under(root: &Path, rel: impl AsRef<Path>) -> io::Result<String> {
    gob_fs::read_repo_file_capped(root, rel, MAX_MANIFEST_BYTES)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the manifest does not exist"))
}
