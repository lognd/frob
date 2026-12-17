//! Putting a downloaded release in place: integrity, extraction, package-manager detection, and the
//! swap of the running executable with a rollback (docs/design/frob/update.md sections 6 to 8).
//!
//! Nothing here reaches the network. Every step either completes or leaves the installed binary
//! exactly as it was: the new file is staged beside the target, checked, and only then renamed in.

use std::ffi::OsString;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use gob_path::Shown;
use gob_text::hex_lower as hex;
use sha2::{Digest, Sha256};

use super::source::Asset;

/// Largest binary an archive may unpack to.
const MAX_BINARY: u64 = 512 * 1024 * 1024;

/// Largest a `.tar.xz` may inflate to in memory: the binary plus room for the other release files.
const MAX_UNPACKED: u64 = MAX_BINARY + 64 * 1024 * 1024;

/// Why a release could not be installed; each message ends with what to do.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InstallError {
    /// The download is not the size GitHub lists.
    #[error(
        "downloaded {got} bytes but the release lists {want}; the download was cut short, retry"
    )]
    SizeMismatch {
        /// Bytes received.
        got: u64,
        /// Bytes the release lists.
        want: u64,
    },
    /// The download hashes differently from the published checksum.
    #[error(
        "sha256 of the download is {got} but the release publishes {want} (from {source_name}); nothing was installed, retry, and report it if it repeats"
    )]
    ChecksumMismatch {
        /// Computed hash.
        got: String,
        /// Published hash.
        want: String,
        /// Which published value disagreed (`checksum file` or `API digest`).
        source_name: &'static str,
    },
    /// The release publishes neither a checksum file nor an API digest for the archive.
    #[error(
        "the release publishes no checksum for {0}; refusing an unverified install, install it by hand from the release page"
    )]
    NoChecksum(String),
    /// The archive could not be read.
    #[error("cannot unpack {0}: {1}; nothing was installed, retry")]
    BadArchive(String, String),
    /// The archive has no executable of the expected name.
    #[error(
        "the archive has no `{0}` executable; nothing was installed, report it at the release page"
    )]
    NoBinary(String),
    /// The unpacked file does not look like an executable for any platform.
    #[error(
        "the unpacked `{0}` is not an executable; nothing was installed, report it at the release page"
    )]
    NotExecutable(String),
    /// The install location cannot be written.
    #[error(
        "cannot write {0}: permission denied; rerun from a shell that may write there, or reinstall from the release page"
    )]
    NotWritable(String),
    /// A filesystem step failed; the old binary is back in place.
    #[error("cannot replace {0}: {1}; the previous version is still installed")]
    Io(String, String),
    /// The new binary did not run, so the previous version was restored.
    #[error("the new binary failed its self check ({0}); the previous version was restored")]
    SelfCheck(String),
    /// An install managed by a package manager.
    #[error("{0}")]
    Managed(String),
}

/// An install location owned by a package manager, which must update it instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Managed {
    /// `cargo install` (`~/.cargo/bin`).
    Cargo,
    /// A pip or maturin wheel (`site-packages`, or a virtualenv `bin`/`Scripts`).
    Pip,
    /// Homebrew or Linuxbrew.
    Brew,
    /// The Nix store.
    Nix,
}

impl Managed {
    /// The command that updates an install of this kind.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    #[must_use]
    pub const fn remedy(self) -> &'static str {
        match self {
            Self::Cargo => "cargo install frob-cli --locked --force",
            Self::Pip => "pip install --upgrade frob",
            Self::Brew => "brew upgrade frob",
            Self::Nix => "update the Nix package that provides frob",
        }
    }

    /// What manages it, for the message.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cargo => "cargo install",
            Self::Pip => "a pip wheel",
            Self::Brew => "Homebrew",
            Self::Nix => "Nix",
        }
    }
}

/// Which package manager owns the executable at `exe`, judged from its path alone.
///
/// `exists` answers whether a path exists (injected so a test needs no real virtualenv).
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
#[must_use]
pub fn managed_by(exe: &Path, exists: impl Fn(&Path) -> bool) -> Option<Managed> {
    managed_by_layout(exe).or_else(|| in_venv_bin(exe, &exists).then_some(Managed::Pip))
}

/// The package manager the directory layout of `exe` names: `site-packages`, `nix/store`, a
/// Homebrew cellar or prefix, or `.cargo/bin`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn managed_by_layout(exe: &Path) -> Option<Managed> {
    let parts: Vec<&std::ffi::OsStr> = exe
        .components()
        .map(std::path::Component::as_os_str)
        .collect();
    if parts.iter().any(|c| component_is(c, "site-packages")) {
        Some(Managed::Pip)
    } else if has_pair(&parts, "nix", "store") {
        Some(Managed::Nix)
    } else if parts.iter().any(|c| {
        component_is(c, "Cellar") || component_is(c, "homebrew") || component_is(c, "linuxbrew")
    }) {
        Some(Managed::Brew)
    } else if has_pair(&parts, ".cargo", "bin") {
        Some(Managed::Cargo)
    } else {
        None
    }
}

/// True when `exe` sits in the `bin` (or `Scripts`) directory of a virtualenv: a `pyvenv.cfg`
/// in the directory above it, as `exists` reports it.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn in_venv_bin(exe: &Path, exists: &impl Fn(&Path) -> bool) -> bool {
    let Some(dir) = exe.parent() else {
        return false;
    };
    let bin = dir
        .file_name()
        .is_some_and(|n| component_is(n, "bin") || component_is(n, "Scripts"));
    bin && dir.parent().is_some_and(|v| exists(&v.join("pyvenv.cfg")))
}

/// True when two adjacent path components are `a` then `b`, ignoring ASCII case.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn has_pair(parts: &[&std::ffi::OsStr], a: &str, b: &str) -> bool {
    parts
        .windows(2)
        .any(|w| component_is(w[0], a) && component_is(w[1], b))
}

/// True when the path component `c` is `name`, ignoring ASCII case.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn component_is(c: &std::ffi::OsStr, name: &str) -> bool {
    c.eq_ignore_ascii_case(name)
}

/// The facts of a verified download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    /// Hex sha256 of the archive.
    pub sha256: String,
    /// Which published values it was checked against (`checksum file`, `API digest`).
    pub checked_against: Vec<&'static str>,
}

/// The 64 hex characters at the start of a `.sha256` file (`<hex>  <name>` or bare `<hex>`).
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub fn parse_checksum_file(text: &str) -> Option<String> {
    let word = text.split_whitespace().next()?.trim_start_matches('*');
    (word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| word.to_ascii_lowercase())
}

/// Check `bytes` against the size the release lists and every published hash.
///
/// `checksum_text` is the body of the `.sha256` file when the release has one. At least one hash
/// must be available (the file or the API digest); an archive with neither is refused.
///
/// # Errors
///
/// [`InstallError::SizeMismatch`], [`InstallError::ChecksumMismatch`] or [`InstallError::NoChecksum`].
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
pub fn verify(
    bytes: &[u8],
    asset: &Asset,
    checksum_text: Option<&str>,
) -> Result<Verified, InstallError> {
    check_size(bytes, asset)?;
    check_hashes(bytes, asset, checksum_text)
}

/// Refuse an archive whose length differs from the size the release lists (0 lists none).
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn check_size(bytes: &[u8], asset: &Asset) -> Result<(), InstallError> {
    let got = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if asset.size != 0 && asset.size != got {
        return Err(InstallError::SizeMismatch {
            got,
            want: asset.size,
        });
    }
    Ok(())
}

/// Check the sha256 of `bytes` against every published hash, at least one of which must exist.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn check_hashes(
    bytes: &[u8],
    asset: &Asset,
    checksum_text: Option<&str>,
) -> Result<Verified, InstallError> {
    let got = hex(&Sha256::digest(bytes));
    let mut published: Vec<(&'static str, String)> = Vec::new();
    if let Some(h) = checksum_text.and_then(parse_checksum_file) {
        published.push(("checksum file", h));
    }
    if let Some(h) = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .map(str::to_ascii_lowercase)
    {
        published.push(("API digest", h));
    }
    if published.is_empty() {
        return Err(InstallError::NoChecksum(asset.name.clone()));
    }
    for (source_name, want) in &published {
        if *want != got {
            return Err(InstallError::ChecksumMismatch {
                got,
                want: want.clone(),
                source_name,
            });
        }
    }
    Ok(Verified {
        sha256: got,
        checked_against: published.into_iter().map(|(s, _)| s).collect(),
    })
}

/// The file name of the executable inside an archive for `command` on this host.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub fn exe_name(command: &str, windows: bool) -> String {
    if windows {
        format!("{command}.exe")
    } else {
        command.to_owned()
    }
}

/// Extract the executable called `exe` from a `.zip` or `.tar.xz` archive held in memory.
///
/// # Errors
///
/// [`InstallError::BadArchive`], [`InstallError::NoBinary`] or [`InstallError::NotExecutable`].
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
pub fn extract(archive: &[u8], ext: &str, exe: &str) -> Result<Vec<u8>, InstallError> {
    let bad = |e: String| InstallError::BadArchive(exe.to_owned(), e);
    let found = if ext == "zip" {
        let mut zip = zip::ZipArchive::new(Cursor::new(archive)).map_err(|e| bad(e.to_string()))?;
        let mut out = None;
        for i in 0..zip.len() {
            let entry = zip.by_index(i).map_err(|e| bad(e.to_string()))?;
            if entry.is_file() && entry.name().is_ok_and(|n| base_name(&n) == exe) {
                let mut buf = Vec::new();
                entry
                    .take(MAX_BINARY)
                    .read_to_end(&mut buf)
                    .map_err(|e| bad(e.to_string()))?;
                out = Some(buf);
                break;
            }
        }
        out
    } else {
        let tar_bytes = unxz_bounded(archive, MAX_UNPACKED).map_err(bad)?;
        let mut tar = tar::Archive::new(Cursor::new(tar_bytes));
        let mut out = None;
        for entry in tar.entries().map_err(|e| bad(e.to_string()))? {
            let entry = entry.map_err(|e| bad(e.to_string()))?;
            let path = entry.path().map_err(|e| bad(e.to_string()))?.into_owned();
            let name = path.file_name().map(std::ffi::OsStr::to_os_string);
            if entry.header().entry_type().is_file() && name.as_deref() == Some(exe.as_ref()) {
                let mut buf = Vec::new();
                entry
                    .take(MAX_BINARY)
                    .read_to_end(&mut buf)
                    .map_err(|e| bad(e.to_string()))?;
                out = Some(buf);
                break;
            }
        }
        out
    };
    let bytes = found.ok_or_else(|| InstallError::NoBinary(exe.to_owned()))?;
    if !looks_executable(&bytes) {
        return Err(InstallError::NotExecutable(exe.to_owned()));
    }
    Ok(bytes)
}

/// A writer that refuses to take more than `left` more bytes, so a decompression bomb stops early.
struct CappedVec {
    /// Bytes written so far.
    buf: Vec<u8>,
    /// How many more bytes may be written.
    left: u64,
}

impl std::io::Write for CappedVec {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let n = u64::try_from(data.len()).unwrap_or(u64::MAX);
        if n > self.left {
            return Err(std::io::Error::other("decompressed archive is too large"));
        }
        self.left -= n;
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Decompress an xz stream, refusing to hold more than `cap` bytes of output.
///
/// # Errors
///
/// The decoder's message when the stream is corrupt or inflates past `cap`.
// frob:ticket 01M9R5FKTHNX77TJ5K0SYCN078
fn unxz_bounded(archive: &[u8], cap: u64) -> Result<Vec<u8>, String> {
    let mut out = CappedVec {
        buf: Vec::new(),
        left: cap,
    };
    lzma_rs::xz_decompress(&mut Cursor::new(archive), &mut out).map_err(|e| e.to_string())?;
    Ok(out.buf)
}

/// The last `/` or `\` separated part of an archive entry name.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn base_name(name: &str) -> &str {
    name.rsplit(['/', '\\']).next().unwrap_or(name)
}

/// True when `bytes` start with the magic of a PE, ELF or Mach-O executable.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub fn looks_executable(bytes: &[u8]) -> bool {
    const MAGICS: [&[u8]; 7] = [
        b"MZ",
        b"\x7fELF",
        &[0xfe, 0xed, 0xfa, 0xce],
        &[0xfe, 0xed, 0xfa, 0xcf],
        &[0xce, 0xfa, 0xed, 0xfe],
        &[0xcf, 0xfa, 0xed, 0xfe],
        &[0xca, 0xfe, 0xba, 0xbe],
    ];
    MAGICS.iter().any(|m| bytes.starts_with(m))
}

/// `path` with `suffix` appended to its file name (`frob.exe` and `.old` give `frob.exe.old`).
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// What a completed swap left behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Swapped {
    /// The previous binary, kept for rollback until the next start sweeps it (Windows only).
    pub backup: Option<PathBuf>,
}

/// The shown form of a path for a message.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn shown(p: &Path) -> String {
    Shown::with_home(p, None).to_string()
}

/// Map an I/O failure on `path` to the error it means.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn io_err(path: &Path, e: &std::io::Error) -> InstallError {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        InstallError::NotWritable(shown(path))
    } else {
        InstallError::Io(shown(path), e.to_string())
    }
}

/// Replace the executable at `target` with `bytes`, keeping a rollback.
///
/// The new file is staged at `<target>.new` first. With `windows` set (a running `.exe` cannot be
/// overwritten but can be renamed) the old file is renamed to `<target>.old`, the new one renamed in,
/// and `check` runs on the new target; any failure puts the old file back. Without it the staged file
/// is checked first and then renamed over the target, which is atomic on Unix.
///
/// # Errors
///
/// [`InstallError::NotWritable`], [`InstallError::Io`] or [`InstallError::SelfCheck`]; on every error
/// the previous binary is in place at `target` and the staged file is gone.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
pub fn swap(
    target: &Path,
    bytes: &[u8],
    windows: bool,
    check: impl Fn(&Path) -> Result<(), String>,
) -> Result<Swapped, InstallError> {
    let staged = with_suffix(target, ".new");
    gob_fs::write_atomic_executable(&staged, bytes).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => InstallError::NotWritable(shown(&staged)),
        _ => InstallError::Io(shown(&staged), e.to_string()),
    })?;
    let result = if windows {
        swap_aside(target, &staged, check)
    } else {
        swap_atomic(target, &staged, check)
    };
    result.inspect_err(|_| {
        std::fs::remove_file(&staged).ok();
    })
}

/// The Unix swap: check the staged file, then rename it over `target`.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn swap_atomic(
    target: &Path,
    staged: &Path,
    check: impl Fn(&Path) -> Result<(), String>,
) -> Result<Swapped, InstallError> {
    check(staged).map_err(InstallError::SelfCheck)?;
    std::fs::rename(staged, target).map_err(|e| io_err(target, &e))?;
    Ok(Swapped { backup: None })
}

/// The Windows swap: rename `target` aside, rename `staged` in, check, and roll back on failure.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn swap_aside(
    target: &Path,
    staged: &Path,
    check: impl Fn(&Path) -> Result<(), String>,
) -> Result<Swapped, InstallError> {
    let old = with_suffix(target, ".old");
    // A previous update's leftover; it is not running any more or the rename below reports it.
    std::fs::remove_file(&old).ok();
    std::fs::rename(target, &old).map_err(|e| io_err(target, &e))?;
    std::fs::rename(staged, target).map_err(|e| {
        std::fs::rename(&old, target).ok();
        io_err(target, &e)
    })?;
    check(target).map_err(|why| {
        std::fs::remove_file(target).ok();
        std::fs::rename(&old, target).ok();
        InstallError::SelfCheck(why)
    })?;
    Ok(Swapped { backup: Some(old) })
}

/// Remove a backup left by an earlier update of `exe` (`<exe>.old`); a failure is ignored.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
pub fn sweep_old(exe: &Path) {
    std::fs::remove_file(with_suffix(exe, ".old")).ok();
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    /// A fake PE-looking binary.
    fn fake_exe(tag: u8) -> Vec<u8> {
        let mut v = b"MZ".to_vec();
        v.extend([tag; 32]);
        v
    }

    fn asset_for(bytes: &[u8], with_digest: bool) -> Asset {
        Asset {
            name: "frob-cli-x.zip".into(),
            url: "https://example.invalid/x".into(),
            size: bytes.len() as u64,
            digest: with_digest.then(|| format!("sha256:{}", hex(&Sha256::digest(bytes)))),
        }
    }

    fn zip_with(name: &str, body: &[u8]) -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut out);
            let opts = zip::write::SimpleFileOptions::default();
            w.start_file(name, opts).expect("start");
            w.write_all(body).expect("body");
            w.finish().expect("finish");
        }
        out.into_inner()
    }

    fn tar_xz_with(name: &str, body: &[u8]) -> Vec<u8> {
        let mut tar_bytes = Vec::new();
        {
            let mut b = tar::Builder::new(&mut tar_bytes);
            let mut h = tar::Header::new_gnu();
            h.set_size(body.len() as u64);
            h.set_mode(0o755);
            h.set_cksum();
            b.append_data(&mut h, name, body).expect("append");
            b.finish().expect("finish");
        }
        let mut out = Vec::new();
        lzma_rs::xz_compress(&mut Cursor::new(tar_bytes), &mut out).expect("xz");
        out
    }

    #[allow(clippy::unnecessary_wraps)]
    fn ok_check(_: &Path) -> Result<(), String> {
        Ok(())
    }

    // frob:tests crates/frob/src/update/install.rs::managed_by
    #[test]
    fn package_manager_installs_are_recognised_by_path() {
        let table = [
            ("home/u/.cargo/bin/frob", Some(Managed::Cargo)),
            ("Users/u/.cargo/bin/frob.exe", Some(Managed::Cargo)),
            (
                "usr/lib/python3/site-packages/frob/bin/frob",
                Some(Managed::Pip),
            ),
            ("Python/Lib/Site-Packages/frob/frob.exe", Some(Managed::Pip)),
            ("opt/homebrew/bin/frob", Some(Managed::Brew)),
            ("usr/local/Cellar/frob/1/bin/frob", Some(Managed::Brew)),
            ("home/linuxbrew/.linuxbrew/bin/frob", Some(Managed::Brew)),
            ("nix/store/abc-frob/bin/frob", Some(Managed::Nix)),
            ("usr/local/bin/frob", None),
            ("Tools/frob/frob.exe", None),
        ];
        for (path, want) in table {
            assert_eq!(managed_by(Path::new(path), |_| false), want, "{path}");
        }
    }

    // frob:tests crates/frob/src/update/install.rs::managed_by
    #[test]
    fn a_virtualenv_bin_is_a_pip_install_with_a_pyvenv_cfg() {
        let exe = Path::new("work/.venv/bin/frob");
        assert_eq!(
            managed_by(exe, |p| p.ends_with("pyvenv.cfg")),
            Some(Managed::Pip)
        );
    }

    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    // frob:tests crates/frob/src/update/install.rs::managed_by
    #[test]
    fn a_windows_virtualenv_scripts_dir_is_a_pip_install_with_a_pyvenv_cfg() {
        let win = Path::new("work/.venv/Scripts/frob.exe");
        assert_eq!(
            managed_by(win, |p| p.ends_with("pyvenv.cfg")),
            Some(Managed::Pip)
        );
    }

    // frob:tests crates/frob/src/update/install.rs::managed_by
    #[test]
    fn a_virtualenv_bin_without_a_pyvenv_cfg_is_not_a_pip_install() {
        let exe = Path::new("work/.venv/bin/frob");
        assert_eq!(managed_by(exe, |_| false), None);
    }

    // frob:tests crates/frob/src/update/install.rs::Managed
    #[test]
    fn every_manager_names_itself_and_its_update_command() {
        for m in [Managed::Cargo, Managed::Pip, Managed::Brew, Managed::Nix] {
            assert!(!m.name().is_empty() && !m.remedy().is_empty());
        }
        assert!(Managed::Cargo.remedy().starts_with("cargo install"));
        assert_eq!(Managed::Pip.remedy(), "pip install --upgrade frob");
        assert_eq!(Managed::Brew.remedy(), "brew upgrade frob");
    }

    // frob:tests crates/frob/src/update/install.rs::parse_checksum_file
    #[test]
    fn a_checksum_file_yields_its_leading_hash() {
        let h = "ab".repeat(32);
        assert_eq!(
            parse_checksum_file(&format!("{h}  frob.zip\n")),
            Some(h.clone())
        );
        assert_eq!(
            parse_checksum_file(&format!("{}\n", h.to_ascii_uppercase())),
            Some(h.clone())
        );
        assert_eq!(parse_checksum_file(&format!("{h} *frob.zip")), Some(h));
        assert_eq!(parse_checksum_file("not a hash"), None);
        assert_eq!(parse_checksum_file(""), None);
    }

    // frob:tests crates/frob/src/update/install.rs::verify
    #[test]
    fn a_matching_download_verifies_against_every_published_hash() {
        let bytes = b"payload";
        let file = format!("{}  x.zip", hex(&Sha256::digest(bytes)));
        let got = verify(bytes, &asset_for(bytes, true), Some(&file)).expect("verified");
        assert_eq!(got.checked_against, ["checksum file", "API digest"]);
        let only_digest = verify(bytes, &asset_for(bytes, true), None).expect("digest only");
        assert_eq!(only_digest.checked_against, ["API digest"]);
    }

    // frob:tests crates/frob/src/update/install.rs::verify
    #[test]
    fn integrity_failures_each_refuse_with_their_own_error() {
        let bytes = b"payload";
        let bad = "00".repeat(32);
        let cut = verify(&bytes[..3], &asset_for(bytes, true), None);
        assert!(matches!(
            cut,
            Err(InstallError::SizeMismatch { got: 3, want: 7 })
        ));
        let wrong_file = verify(bytes, &asset_for(bytes, false), Some(&bad));
        assert!(matches!(
            wrong_file,
            Err(InstallError::ChecksumMismatch {
                source_name: "checksum file",
                ..
            })
        ));
        let mut tampered = asset_for(bytes, false);
        tampered.digest = Some(format!("sha256:{bad}"));
        let wrong_digest = verify(bytes, &tampered, None);
        assert!(matches!(
            wrong_digest,
            Err(InstallError::ChecksumMismatch {
                source_name: "API digest",
                ..
            })
        ));
        let none = verify(bytes, &asset_for(bytes, false), None);
        assert!(matches!(none, Err(InstallError::NoChecksum(_))));
    }

    // frob:tests crates/frob/src/update/install.rs::InstallError
    #[test]
    fn every_install_error_tells_the_user_what_to_do() {
        let errors = [
            InstallError::SizeMismatch { got: 1, want: 2 },
            InstallError::NoChecksum("a".into()),
            InstallError::NoBinary("frob".into()),
            InstallError::NotWritable("/x".into()),
            InstallError::SelfCheck("boom".into()),
        ];
        for e in errors {
            let text = e.to_string();
            assert!(
                ["retry", "install it by hand", "report", "rerun", "restored"]
                    .iter()
                    .any(|w| text.contains(w)),
                "{text}"
            );
        }
    }

    // frob:tests crates/frob/src/update/install.rs::exe_name
    #[test]
    fn the_executable_name_gains_exe_on_windows_only() {
        assert_eq!(exe_name("frob", true), "frob.exe");
        assert_eq!(exe_name("frob", false), "frob");
    }

    // frob:tests crates/frob/src/update/install.rs::extract
    #[test]
    fn extract_finds_the_executable_in_a_zip_and_in_a_tar_xz() {
        let exe = fake_exe(1);
        let zip = zip_with("frob-cli-x/frob.exe", &exe);
        assert_eq!(extract(&zip, "zip", "frob.exe").expect("zip"), exe);
        let txz = tar_xz_with("frob-cli-x/frob", &exe);
        assert_eq!(extract(&txz, "tar.xz", "frob").expect("tar.xz"), exe);
    }

    // frob:tests crates/frob/src/update/install.rs::extract
    #[test]
    fn extract_refuses_a_missing_binary_a_non_executable_and_garbage() {
        let zip = zip_with("README.md", b"MZ");
        assert!(matches!(
            extract(&zip, "zip", "frob.exe"),
            Err(InstallError::NoBinary(_))
        ));
        let text = zip_with("frob.exe", b"#!/bin/sh");
        assert!(matches!(
            extract(&text, "zip", "frob.exe"),
            Err(InstallError::NotExecutable(_))
        ));
        assert!(matches!(
            extract(b"junk", "zip", "frob.exe"),
            Err(InstallError::BadArchive(..))
        ));
        assert!(matches!(
            extract(b"junk", "tar.xz", "frob"),
            Err(InstallError::BadArchive(..))
        ));
    }

    // frob:ticket 01M9R5FKTHNX77TJ5K0SYCN078
    // frob:tests crates/frob/src/update/install.rs::unxz_bounded
    #[test]
    fn an_xz_stream_that_inflates_past_the_cap_is_refused_before_it_is_held() {
        let body = vec![0u8; 100_000];
        let mut xz = Vec::new();
        lzma_rs::xz_compress(&mut Cursor::new(&body), &mut xz).expect("xz");
        assert_eq!(unxz_bounded(&xz, 100_000).expect("fits"), body);
        let err = unxz_bounded(&xz, 99_999).expect_err("over the cap");
        assert!(err.contains("too large"), "{err}");
    }

    // frob:tests crates/frob/src/update/install.rs::looks_executable
    #[test]
    fn executable_magics_are_recognised() {
        assert!(looks_executable(b"MZ\x90"));
        assert!(looks_executable(b"\x7fELF\x02"));
        assert!(looks_executable(&[0xcf, 0xfa, 0xed, 0xfe, 0]));
        assert!(!looks_executable(b"#!/bin/sh"));
        assert!(!looks_executable(b""));
    }

    // frob:tests crates/frob/src/update/install.rs::with_suffix
    #[test]
    fn a_suffix_is_appended_to_the_whole_file_name() {
        assert_eq!(
            with_suffix(Path::new("/a/frob.exe"), ".old"),
            PathBuf::from("/a/frob.exe.old")
        );
    }

    // frob:tests crates/frob/src/update/install.rs::swap
    #[test]
    fn the_windows_swap_keeps_the_old_binary_aside_and_installs_the_new() {
        let dir = tempfile::tempdir().expect("dir");
        let target = dir.path().join("frob.exe");
        std::fs::write(&target, fake_exe(1)).expect("old");
        let done = swap(&target, &fake_exe(2), true, ok_check).expect("swap");
        assert_eq!(std::fs::read(&target).expect("new"), fake_exe(2));
        let backup = done.backup.expect("backup");
        assert_eq!(std::fs::read(&backup).expect("old"), fake_exe(1));
        assert!(!with_suffix(&target, ".new").exists());
        sweep_old(&target);
        assert!(!backup.exists());
    }

    // frob:tests crates/frob/src/update/install.rs::swap
    #[test]
    fn the_unix_swap_replaces_atomically_without_a_backup() {
        let dir = tempfile::tempdir().expect("dir");
        let target = dir.path().join("frob");
        std::fs::write(&target, fake_exe(1)).expect("old");
        let done = swap(&target, &fake_exe(2), false, ok_check).expect("swap");
        assert_eq!(done.backup, None);
        assert_eq!(std::fs::read(&target).expect("new"), fake_exe(2));
        assert!(!with_suffix(&target, ".new").exists());
    }

    // frob:tests crates/frob/src/update/install.rs::swap
    #[test]
    fn a_failed_self_check_rolls_back_in_both_modes() {
        for windows in [true, false] {
            let dir = tempfile::tempdir().expect("dir");
            let target = dir.path().join("frob");
            std::fs::write(&target, fake_exe(1)).expect("old");
            let err =
                swap(&target, &fake_exe(2), windows, |_| Err("no run".into())).expect_err("check");
            assert!(matches!(err, InstallError::SelfCheck(_)));
            assert_eq!(
                std::fs::read(&target).expect("restored"),
                fake_exe(1),
                "windows={windows}"
            );
            assert!(!with_suffix(&target, ".new").exists());
        }
    }

    // frob:tests crates/frob/src/update/install.rs::swap
    #[test]
    fn a_missing_target_directory_is_an_error_and_leaves_nothing_behind() {
        let dir = tempfile::tempdir().expect("dir");
        let target = dir.path().join("nope").join("frob");
        assert!(swap(&target, &fake_exe(2), true, ok_check).is_err());
    }

    // frob:tests crates/frob/src/update/install.rs::Swapped
    #[test]
    fn a_swap_without_a_backup_reports_none() {
        assert_eq!(Swapped { backup: None }.backup, None);
    }

    // frob:tests crates/frob/src/update/install.rs::Verified
    #[test]
    fn a_verified_download_names_its_hash() {
        let v = verify(b"x", &asset_for(b"x", true), None).expect("v");
        assert_eq!(v.sha256.len(), 64);
    }

    // frob:tests crates/frob/src/update/install.rs::sweep_old
    #[test]
    fn sweeping_with_no_backup_is_harmless() {
        let dir = tempfile::tempdir().expect("dir");
        let neighbour = dir.path().join("frob.exe");
        std::fs::write(&neighbour, fake_exe(1)).expect("neighbour");
        sweep_old(&neighbour);
        assert_eq!(std::fs::read(&neighbour).expect("kept"), fake_exe(1));
        assert!(!with_suffix(&neighbour, ".old").exists());
    }
}
