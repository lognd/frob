//! Where release facts come from: the [`ReleaseSource`] trait, its GitHub implementation, the
//! short-lived cache in front of it, and the picking of one release asset for this platform
//! (docs/design/frob/update.md sections 4 and 5). Tests use a fake source; nothing here is
//! reached over the network from a test except a loopback listener.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use ureq::Agent;
use ureq::http::{Request, header};

use super::identity::{DevRelease, Version};

/// GitHub API root.
pub const API_ROOT: &str = "https://api.github.com";
/// The repository releases are read from.
pub const REPO: &str = "lognd/frob";
/// The generic client name sent as User-Agent; no user data travels in any request.
pub const USER_AGENT: &str = "frob-update";
/// How long a cached release list is trusted without asking GitHub again, in seconds.
pub const CACHE_TTL_SECS: i64 = 600;
/// Tag of the rolling prerelease.
pub const DEV_TAG: &str = "dev";
/// Whole-call timeout.
const CALL_TIMEOUT: Duration = Duration::from_secs(60);
/// Upper bound for a release list or a checksum file body.
const SMALL_LIMIT: u64 = 8 * 1024 * 1024;

/// One downloadable file of a release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    /// File name (`frob-cli-x86_64-pc-windows-msvc.zip`).
    pub name: String,
    /// Where it downloads from.
    #[serde(rename = "browser_download_url")]
    pub url: String,
    /// Size in bytes as GitHub reports it.
    #[serde(default)]
    pub size: u64,
    /// `sha256:<hex>` as GitHub reports it, when it does.
    #[serde(default)]
    pub digest: Option<String>,
}

/// One GitHub release, reduced to what an update needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    /// Git tag (`frob-v0.533.4`, `dev`).
    pub tag_name: String,
    /// Display name.
    #[serde(default)]
    pub name: Option<String>,
    /// True for a prerelease.
    #[serde(default)]
    pub prerelease: bool,
    /// True for an unpublished draft.
    #[serde(default)]
    pub draft: bool,
    /// Files of the release.
    #[serde(default)]
    pub assets: Vec<Asset>,
}

/// The answer to a release-list request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fetched {
    /// The `ETag` sent still names the current list.
    NotModified,
    /// A new list.
    Fresh {
        /// Its `ETag`, to revalidate with next time.
        etag: Option<String>,
        /// Every release returned.
        releases: Vec<Release>,
    },
}

/// Why release facts could not be had; each variant carries the remedy the user should see.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SourceError {
    /// The network could not be reached.
    #[error(
        "cannot reach GitHub ({0}); check the connection and retry, or use `frob self update --check` later"
    )]
    Offline(String),
    /// GitHub refused with 403 or 429, almost always the unauthenticated rate limit.
    #[error(
        "GitHub refused the request (HTTP {0}), usually the rate limit; set GH_TOKEN or GITHUB_TOKEN and retry, or wait and retry"
    )]
    RateLimited(u16),
    /// A 404.
    #[error(
        "GitHub has no such release or file ({0}); check the version and the repository {REPO}"
    )]
    NotFound(String),
    /// Any other status.
    #[error("GitHub answered HTTP {0} for {1}")]
    Status(u16, String),
    /// A body that is not the expected JSON, or a download that is too large.
    #[error("unexpected response from GitHub: {0}")]
    Malformed(String),
}

/// Reads release facts and files; the one seam between the update logic and the network.
pub trait ReleaseSource {
    /// The repository's releases, newest first; `etag` is sent as `If-None-Match` when given.
    ///
    /// # Errors
    ///
    /// A [`SourceError`] naming what failed.
    fn releases(&self, etag: Option<&str>) -> Result<Fetched, SourceError>;

    /// The committer time of commit `sha`, as unix seconds.
    ///
    /// # Errors
    ///
    /// A [`SourceError`] naming what failed.
    fn commit_time(&self, sha: &str) -> Result<i64, SourceError>;

    /// The bytes at `url`, refusing more than `max` bytes.
    ///
    /// # Errors
    ///
    /// A [`SourceError`] naming what failed.
    fn download(&self, url: &str, max: u64) -> Result<Vec<u8>, SourceError>;
}

/// [`ReleaseSource`] over GitHub's REST API and release downloads, through `ureq` with rustls.
#[derive(Clone)]
pub struct GithubSource {
    agent: Agent,
    root: String,
    token: Option<String>,
}

impl std::fmt::Debug for GithubSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GithubSource")
            .field("root", &self.root)
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .finish_non_exhaustive()
    }
}

impl GithubSource {
    /// A source against the public API; `token` (from the environment, if any) lifts the rate limit and goes only to the API root.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    #[must_use]
    pub fn new(token: Option<String>) -> Self {
        Self::with_root(API_ROOT, token)
    }

    /// A source against `root` (no trailing slash); used by tests.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    #[must_use]
    pub fn with_root(root: impl Into<String>, token: Option<String>) -> Self {
        let agent: Agent = Agent::config_builder()
            .timeout_global(Some(CALL_TIMEOUT))
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            agent,
            root: root.into(),
            token,
        }
    }

    /// GET `url`; the token and the JSON accept header go only to this source's API root.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    // frob:ticket 01M9NHZMQGATQN45GACSSGPN1S
    fn get(
        &self,
        url: &str,
        etag: Option<&str>,
    ) -> Result<ureq::http::Response<ureq::Body>, SourceError> {
        let mut b = Request::builder()
            .method("GET")
            .uri(url)
            .header(header::USER_AGENT, USER_AGENT);
        if same_origin(url, &self.root) {
            b = b
                .header(header::ACCEPT, "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28");
            if let Some(t) = &self.token {
                b = b.header(header::AUTHORIZATION, format!("Bearer {t}"));
            }
        }
        if let Some(e) = etag {
            b = b.header(header::IF_NONE_MATCH, e);
        }
        let request = b
            .body(())
            .map_err(|e| SourceError::Malformed(format!("bad request: {e}")))?;
        let resp = self
            .agent
            .run(request)
            .map_err(|e| SourceError::Offline(e.to_string()))?;
        let status = resp.status().as_u16();
        match status {
            200..=299 | 304 => Ok(resp),
            403 | 429 => Err(SourceError::RateLimited(status)),
            404 => Err(SourceError::NotFound(url.to_owned())),
            other => Err(SourceError::Status(other, url.to_owned())),
        }
    }
}

/// The shape of `GET /commits/<sha>` that matters.
#[derive(Deserialize)]
struct CommitBody {
    commit: CommitInner,
}

/// `commit` object of a commit response.
#[derive(Deserialize)]
struct CommitInner {
    committer: CommitPerson,
}

/// `committer` object of a commit response.
#[derive(Deserialize)]
struct CommitPerson {
    date: String,
}

impl ReleaseSource for GithubSource {
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    fn releases(&self, etag: Option<&str>) -> Result<Fetched, SourceError> {
        let url = format!("{}/repos/{REPO}/releases?per_page=100", self.root);
        let mut resp = self.get(&url, etag)?;
        if resp.status().as_u16() == 304 {
            return Ok(Fetched::NotModified);
        }
        let new_etag = resp
            .headers()
            .get(header::ETAG)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let body = resp
            .body_mut()
            .with_config()
            .limit(SMALL_LIMIT)
            .read_to_vec()
            .map_err(|e| SourceError::Offline(e.to_string()))?;
        let releases = serde_json::from_slice::<Vec<Release>>(&body)
            .map_err(|e| SourceError::Malformed(e.to_string()))?;
        Ok(Fetched::Fresh {
            etag: new_etag,
            releases,
        })
    }

    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    fn commit_time(&self, sha: &str) -> Result<i64, SourceError> {
        let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_');
        if sha.is_empty() || sha.starts_with('.') || !sha.bytes().all(plain) {
            return Err(SourceError::Malformed(format!(
                "`{sha}` is not a commit id"
            )));
        }
        let url = format!("{}/repos/{REPO}/commits/{sha}", self.root);
        let mut resp = self.get(&url, None)?;
        let body = resp
            .body_mut()
            .with_config()
            .limit(SMALL_LIMIT)
            .read_to_vec()
            .map_err(|e| SourceError::Offline(e.to_string()))?;
        let parsed = serde_json::from_slice::<CommitBody>(&body)
            .map_err(|e| SourceError::Malformed(e.to_string()))?;
        parsed
            .commit
            .committer
            .date
            .parse::<gob_time::Stamp>()
            .map(gob_time::Stamp::unix)
            .map_err(|e| SourceError::Malformed(format!("commit date: {e}")))
    }

    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    // frob:ticket 01M9NHZMQGATQN45GACSSGPN1S
    fn download(&self, url: &str, max: u64) -> Result<Vec<u8>, SourceError> {
        let secure = url
            .parse::<ureq::http::Uri>()
            .is_ok_and(|u| u.scheme_str() == Some("https"));
        if !secure && !same_origin(url, &self.root) {
            return Err(SourceError::Malformed(format!(
                "refusing a download over a non-https url: {url}"
            )));
        }
        let mut resp = self.get(url, None)?;
        resp.body_mut()
            .with_config()
            .limit(max)
            .read_to_vec()
            .map_err(|e| SourceError::Malformed(format!("download of {url}: {e}")))
    }
}

/// The scheme, lowercase host and port (default filled in) of `url`, or `None` when it is not an absolute http(s) URL.
// frob:ticket 01M9NHZMQGATQN45GACSSGPN1S
fn origin_of(url: &str) -> Option<(String, String, u16)> {
    let uri: ureq::http::Uri = url.parse().ok()?;
    let scheme = uri.scheme_str()?.to_ascii_lowercase();
    let port = match (uri.port_u16(), scheme.as_str()) {
        (Some(p), _) => p,
        (None, "https") => 443,
        (None, "http") => 80,
        _ => return None,
    };
    Some((scheme, uri.host()?.to_ascii_lowercase(), port))
}

/// Whether `url` has exactly the scheme, host and port of `root`; a prefix match is not enough.
// frob:ticket 01M9NHZMQGATQN45GACSSGPN1S
fn same_origin(url: &str, root: &str) -> bool {
    match (origin_of(url), origin_of(root)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// What is kept between runs: the release list, its `ETag`, and commit times (which never change).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheState {
    /// Unix seconds when `releases` was last confirmed current.
    #[serde(default)]
    pub fetched_at: i64,
    /// `ETag` of `releases`.
    #[serde(default)]
    pub etag: Option<String>,
    /// The cached release list.
    #[serde(default)]
    pub releases: Vec<Release>,
    /// Commit sha to committer time.
    #[serde(default)]
    pub commits: BTreeMap<String, i64>,
}

/// Release facts for one run: a [`ReleaseSource`] behind the cache file.
///
/// The fast path (design section 5): a list younger than [`CACHE_TTL_SECS`] makes no request; an
/// older one is revalidated with `If-None-Match`, so an unchanged list costs a 304 and no body.
pub struct Catalog<'a> {
    source: &'a dyn ReleaseSource,
    file: Option<PathBuf>,
    state: CacheState,
    now: i64,
    loaded: bool,
}

impl<'a> Catalog<'a> {
    /// A catalog over `source`, caching in `file` (`None` disables the cache), as of unix time `now`.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    #[must_use]
    pub fn open(source: &'a dyn ReleaseSource, file: Option<PathBuf>, now: i64) -> Self {
        let state = file
            .as_ref()
            .and_then(|f| std::fs::read(f).ok())
            .and_then(|b| serde_json::from_slice::<CacheState>(&b).ok())
            .unwrap_or_default();
        Self {
            source,
            file,
            state,
            now,
            loaded: false,
        }
    }

    /// The releases, from the cache while it is fresh, else revalidated or fetched. `refresh` skips the freshness check.
    ///
    /// # Errors
    ///
    /// A [`SourceError`] when the list is stale or absent and cannot be fetched.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    pub fn releases(&mut self, refresh: bool) -> Result<&[Release], SourceError> {
        if !self.loaded {
            let fresh = !refresh
                && !self.state.releases.is_empty()
                && (0..CACHE_TTL_SECS).contains(&(self.now - self.state.fetched_at));
            if !fresh {
                let etag = self
                    .state
                    .etag
                    .as_deref()
                    .filter(|_| !self.state.releases.is_empty());
                match self.source.releases(etag)? {
                    Fetched::NotModified => {}
                    Fetched::Fresh { etag, releases } => {
                        self.state.etag = etag;
                        self.state.releases = releases;
                    }
                }
                self.state.fetched_at = self.now;
                self.save();
            }
            self.loaded = true;
        }
        Ok(&self.state.releases)
    }

    /// Commit time of `sha`, from the cache or one API call (then cached; a commit never changes).
    ///
    /// # Errors
    ///
    /// A [`SourceError`] when it is not cached and cannot be fetched.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    pub fn commit_time(&mut self, sha: &str) -> Result<i64, SourceError> {
        if let Some(t) = self.state.commits.get(sha) {
            return Ok(*t);
        }
        let t = self.source.commit_time(sha)?;
        self.state.commits.insert(sha.to_owned(), t);
        self.save();
        Ok(t)
    }

    /// Write the cache; a failure only costs the next run a request, so it is logged and dropped.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    fn save(&self) {
        let Some(file) = &self.file else { return };
        let Ok(bytes) = serde_json::to_vec(&self.state) else {
            return;
        };
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).ok();
        }
        if let Err(e) = gob_fs::write_atomic_private(file, &bytes) {
            tracing::debug!(error = %e, "update cache not written");
        }
    }
}

/// A product whose archive an update installs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Product {
    /// The command name (`frob`).
    pub command: &'static str,
    /// The archive stem in release asset names (`frob-cli`).
    pub stem: &'static str,
}

/// The three products, frob first.
pub const PRODUCTS: [Product; 3] = [
    Product {
        command: "frob",
        stem: "frob-cli",
    },
    Product {
        command: "grimble",
        stem: "grimble",
    },
    Product {
        command: "crunk",
        stem: "crunk",
    },
];

/// The release target triple of this build, when it is one the project publishes.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub const fn host_target() -> Option<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("x86_64-pc-windows-msvc")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("aarch64-apple-darwin")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some("x86_64-apple-darwin")
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        Some("aarch64-unknown-linux-gnu")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("x86_64-unknown-linux-gnu")
    } else {
        None
    }
}

/// The archive extension for `target`: zip on Windows, `tar.xz` elsewhere.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub fn archive_ext(target: &str) -> &'static str {
    if target.contains("windows") {
        "zip"
    } else {
        "tar.xz"
    }
}

/// A release chosen for a product: its version or commit, and the archive to download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    /// The archive.
    pub asset: Asset,
    /// The `.sha256` file published beside it, when there is one.
    pub checksum: Option<Asset>,
    /// A human label of what was picked (`0.533.4` or `dev 0123456789ab`).
    pub label: String,
}

/// The version a tag names: `frob-v0.533.4`, `crunk-v1.2.3` and `v1.2.3` all parse.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
// frob:ticket 01M9YR4XBVZZV3B24GC30RD5AP
#[must_use]
pub fn tag_version(tag: &str) -> Option<Version> {
    let rest = tag
        .rsplit_once("-v")
        .map_or(tag.strip_prefix('v'), |(_, r)| Some(r))?;
    Version::parse(rest).ok()
}

/// The archive and its checksum file in `release` for `stem` on `target`, for the stable naming.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn stable_assets(release: &Release, stem: &str, target: &str) -> Option<(Asset, Option<Asset>)> {
    let name = format!("{stem}-{target}.{}", archive_ext(target));
    pair(release, &name)
}

/// The archive called `name` in `release` and its `<name>.sha256`.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn pair(release: &Release, name: &str) -> Option<(Asset, Option<Asset>)> {
    let asset = release.assets.iter().find(|a| a.name == name)?;
    let sum = format!("{name}.sha256");
    let checksum = release.assets.iter().find(|a| a.name == sum);
    Some((asset.clone(), checksum.cloned()))
}

/// The newest stable release that carries `stem` for `target`, and its pick.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub fn latest_stable(releases: &[Release], stem: &str, target: &str) -> Option<(Version, Pick)> {
    releases
        .iter()
        .filter(|r| !r.draft && !r.prerelease)
        .filter_map(|r| Some((tag_version(&r.tag_name)?, stable_assets(r, stem, target)?)))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(v, (asset, checksum))| {
            let label = v.to_string();
            (
                v,
                Pick {
                    asset,
                    checksum,
                    label,
                },
            )
        })
}

/// The stable release of exactly `version` that carries `stem` for `target`.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub fn pinned_stable(
    releases: &[Release],
    version: &Version,
    stem: &str,
    target: &str,
) -> Option<Pick> {
    releases
        .iter()
        .filter(|r| !r.draft && !r.prerelease && tag_version(&r.tag_name).as_ref() == Some(version))
        .find_map(|r| stable_assets(r, stem, target))
        .map(|(asset, checksum)| Pick {
            asset,
            checksum,
            label: version.to_string(),
        })
}

/// The rolling dev release for `stem` on `target`: its commit (read from the asset name
/// `<stem>-<target>-<sha>.<ext>`) and its pick. The commit time is resolved separately.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
#[must_use]
pub fn dev_release(releases: &[Release], stem: &str, target: &str) -> Option<(DevRelease, Pick)> {
    let release = releases
        .iter()
        .find(|r| r.tag_name == DEV_TAG && !r.draft)?;
    let prefix = format!("{stem}-{target}-");
    let suffix = format!(".{}", archive_ext(target));
    let asset = release.assets.iter().find(|a| {
        a.name.starts_with(&prefix) && a.name.ends_with(&suffix) && !a.name.ends_with(".sha256")
    })?;
    let sha = asset
        .name
        .strip_prefix(&prefix)?
        .strip_suffix(&suffix)?
        .to_owned();
    if sha.is_empty() || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let (asset, checksum) = pair(release, &asset.name.clone())?;
    let label = format!("dev {sha}");
    Some((
        DevRelease {
            sha,
            commit_time: None,
        },
        Pick {
            asset,
            checksum,
            label,
        },
    ))
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::io::{Read, Write};
    use std::net::TcpListener;

    use super::*;

    const TARGET: &str = "x86_64-pc-windows-msvc";

    fn asset(name: &str) -> Asset {
        Asset {
            name: name.into(),
            url: format!("https://example.invalid/{name}"),
            size: 3,
            digest: None,
        }
    }

    fn release(tag: &str, prerelease: bool, names: &[&str]) -> Release {
        Release {
            tag_name: tag.into(),
            name: None,
            prerelease,
            draft: false,
            assets: names.iter().map(|n| asset(n)).collect(),
        }
    }

    fn stable_release(tag: &str) -> Release {
        release(
            tag,
            false,
            &[
                "frob-cli-x86_64-pc-windows-msvc.zip",
                "frob-cli-x86_64-pc-windows-msvc.zip.sha256",
                "crunk-x86_64-pc-windows-msvc.zip",
            ],
        )
    }

    fn dev_rel(sha: &str) -> Release {
        let a = format!("frob-cli-{TARGET}-{sha}.zip");
        let s = format!("{a}.sha256");
        release("dev", true, &[a.as_str(), s.as_str()])
    }

    /// A source answering from memory and counting its calls.
    #[derive(Default)]
    struct Fake {
        list: RefCell<Vec<Release>>,
        etag: Option<String>,
        seen_etag: RefCell<Vec<Option<String>>>,
        commit_calls: Cell<u32>,
    }

    impl ReleaseSource for Fake {
        fn releases(&self, etag: Option<&str>) -> Result<Fetched, SourceError> {
            self.seen_etag.borrow_mut().push(etag.map(str::to_owned));
            if etag.is_some() && etag == self.etag.as_deref() {
                return Ok(Fetched::NotModified);
            }
            Ok(Fetched::Fresh {
                etag: self.etag.clone(),
                releases: self.list.borrow().clone(),
            })
        }

        fn commit_time(&self, _sha: &str) -> Result<i64, SourceError> {
            self.commit_calls.set(self.commit_calls.get() + 1);
            Ok(777)
        }

        fn download(&self, _url: &str, _max: u64) -> Result<Vec<u8>, SourceError> {
            Err(SourceError::Offline("fake".into()))
        }
    }

    fn fake() -> Fake {
        Fake {
            list: RefCell::new(vec![stable_release("frob-v0.533.4")]),
            etag: Some("\"e1\"".into()),
            ..Fake::default()
        }
    }

    /// Serve one canned response on loopback; returns the root and the request text it saw.
    fn serve(response: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let l = TcpListener::bind("127.0.0.1:0").expect("bind");
        let root = format!("http://{}", l.local_addr().expect("addr"));
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().expect("accept");
            let mut buf = Vec::new();
            let mut chunk = [0u8; 1024];
            loop {
                let n = s.read(&mut chunk).expect("read");
                buf.extend_from_slice(&chunk[..n]);
                if n == 0 || buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            s.write_all(response.as_bytes()).expect("write");
            String::from_utf8_lossy(&buf).into_owned()
        });
        (root, h)
    }

    // frob:tests crates/frob/src/update/source.rs::GithubSource.releases
    #[test]
    fn github_releases_parse_and_carry_the_etag_and_a_generic_agent() {
        let body = r#"[{"tag_name":"frob-v0.533.4","prerelease":false,"assets":[{"name":"a.zip","browser_download_url":"https://x/a.zip","size":5,"digest":"sha256:ab"}]}]"#;
        let response: &'static str = Box::leak(
            format!(
                "HTTP/1.1 200 OK\r\nETag: \"abc\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .into_boxed_str(),
        );
        let (root, seen) = serve(response);
        let got = GithubSource::with_root(root, None)
            .releases(Some("\"old\""))
            .expect("releases");
        let Fetched::Fresh { etag, releases } = got else {
            panic!("expected a fresh list")
        };
        assert_eq!(etag.as_deref(), Some("\"abc\""));
        assert_eq!(releases[0].assets[0].digest.as_deref(), Some("sha256:ab"));
        let lower = seen.join().expect("join").to_ascii_lowercase();
        assert!(lower.contains("if-none-match: \"old\""));
        assert!(lower.contains("user-agent: frob-update"));
        assert!(!lower.contains("authorization"));
    }

    // frob:tests crates/frob/src/update/source.rs::GithubSource.with_root
    #[test]
    #[allow(clippy::type_complexity)]
    fn github_status_codes_map_to_the_error_with_its_remedy() {
        let table: [(&'static str, fn(&SourceError) -> bool); 4] = [
            (
                "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                |e| matches!(e, SourceError::RateLimited(403)),
            ),
            (
                "HTTP/1.1 429 Too Many\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                |e| matches!(e, SourceError::RateLimited(429)),
            ),
            (
                "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                |e| matches!(e, SourceError::NotFound(_)),
            ),
            (
                "HTTP/1.1 500 Oops\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                |e| matches!(e, SourceError::Status(500, _)),
            ),
        ];
        for (response, check) in table {
            let (root, h) = serve(response);
            let err = GithubSource::with_root(root, None)
                .releases(None)
                .expect_err("error status");
            h.join().expect("join");
            assert!(check(&err), "{err:?}");
        }
    }

    // frob:tests crates/frob/src/update/source.rs::GithubSource.new
    #[test]
    fn github_not_modified_is_reported_and_a_token_goes_to_the_api_only() {
        let (root, seen) = serve("HTTP/1.1 304 Not Modified\r\nConnection: close\r\n\r\n");
        let source = GithubSource::with_root(root, Some("tok".into()));
        assert_eq!(
            source.releases(Some("\"e\"")).expect("304"),
            Fetched::NotModified
        );
        let lower = seen.join().expect("join").to_ascii_lowercase();
        assert!(lower.contains("authorization: bearer tok"));
        let public = GithubSource::new(Some("tok".into()));
        assert!(format!("{public:?}").contains("redacted"));
        assert!(!format!("{public:?}").contains("tok\""));
    }

    // frob:tests crates/frob/src/update/source.rs::GithubSource.download
    #[test]
    fn github_download_refuses_a_plain_http_url_off_the_api_root() {
        let (root, _seen) =
            serve("HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nabcd");
        let source = GithubSource::with_root("https://api.invalid", Some("tok".into()));
        let err = source
            .download(&format!("{root}/file"), 100)
            .expect_err("http refused");
        assert!(matches!(err, SourceError::Malformed(_)));
    }

    // frob:ticket 01M9NHZMQGATQN45GACSSGPN1S
    // frob:tests crates/frob/src/update/source.rs::same_origin
    #[test]
    fn same_origin_is_exact_on_scheme_host_and_port() {
        let root = "https://api.github.com";
        assert!(same_origin("https://api.github.com/repos/x", root));
        assert!(same_origin("https://API.github.com:443/x", root));
        assert!(!same_origin("https://api.github.com.evil.example/x", root));
        assert!(!same_origin("https://api.github.com@evil.example/x", root));
        assert!(!same_origin("http://api.github.com/x", root));
        assert!(!same_origin("https://api.github.com:8443/x", root));
        assert!(!same_origin("not a url", root));
        let local = "http://127.0.0.1:5361";
        assert!(same_origin("http://127.0.0.1:5361/a.zip", local));
        assert!(!same_origin("http://127.0.0.1:53613/a.zip", local));
        assert!(!same_origin("http://127.0.0.1:536/a.zip", local));
    }

    // frob:ticket 01M9NHZMQGATQN45GACSSGPN1S
    // frob:tests crates/frob/src/update/source.rs::GithubSource.get
    #[test]
    fn github_get_sends_no_token_to_a_host_the_root_merely_prefixes() {
        let (other, seen) =
            serve("HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nabcd");
        // The root's text is a strict prefix of the listener's url (the port loses its last digit).
        let prefix = &other[..other.len() - 1];
        let source = GithubSource::with_root(prefix, Some("tok".into()));
        source.get(&format!("{other}/a.zip"), None).expect("get");
        assert!(
            !seen
                .join()
                .expect("join")
                .to_ascii_lowercase()
                .contains("authorization")
        );
    }

    // frob:tests crates/frob/src/update/source.rs::GithubSource.download
    #[test]
    fn github_download_refuses_a_body_over_the_limit() {
        let (root, _served) =
            serve("HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nabcd");
        let source = GithubSource::with_root(root.clone(), Some("tok".into()));
        let err = source
            .download(&format!("{root}/file"), 2)
            .expect_err("too big");
        assert!(matches!(err, SourceError::Malformed(_)));
    }

    // frob:tests crates/frob/src/update/source.rs::GithubSource.commit_time
    #[test]
    fn github_commit_time_reads_the_committer_date_and_refuses_a_non_sha() {
        let body = r#"{"commit":{"committer":{"date":"2026-01-02T03:04:05Z"}}}"#;
        let response: &'static str = Box::leak(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .into_boxed_str(),
        );
        let (root, h) = serve(response);
        let source = GithubSource::with_root(root, None);
        assert_eq!(source.commit_time("abc123").expect("time"), 1_767_323_045);
        h.join().expect("join");
        assert!(matches!(
            source.commit_time("../x"),
            Err(SourceError::Malformed(_))
        ));
    }

    // frob:tests crates/frob/src/update/source.rs::SourceError
    #[test]
    fn an_unreachable_host_is_offline_with_a_remedy() {
        let l = TcpListener::bind("127.0.0.1:0").expect("bind");
        let root = format!("http://{}", l.local_addr().expect("addr"));
        drop(l);
        let err = GithubSource::with_root(root, None)
            .releases(None)
            .expect_err("refused");
        assert!(matches!(err, SourceError::Offline(_)));
        assert!(err.to_string().contains("retry"));
        assert!(
            SourceError::RateLimited(403)
                .to_string()
                .contains("GH_TOKEN")
        );
    }

    // frob:tests crates/frob/src/update/source.rs::Catalog.releases
    #[test]
    fn a_fresh_cache_makes_no_request_and_a_stale_one_revalidates_with_the_etag() {
        let dir = tempfile::tempdir().expect("dir");
        let file = dir.path().join("update-cache");
        let src = fake();
        // First run: nothing cached, one request without an ETag.
        let mut c = Catalog::open(&src, Some(file.clone()), 1000);
        assert_eq!(c.releases(false).expect("list").len(), 1);
        // Second run within the TTL: served from the file, no request.
        let mut c = Catalog::open(&src, Some(file.clone()), 1000 + CACHE_TTL_SECS - 1);
        assert_eq!(c.releases(false).expect("list").len(), 1);
        assert_eq!(src.seen_etag.borrow().len(), 1);
        // Third run past the TTL: one conditional request that comes back 304.
        let mut c = Catalog::open(&src, Some(file), 1000 + CACHE_TTL_SECS + 1);
        assert_eq!(c.releases(false).expect("list").len(), 1);
        let seen = src.seen_etag.borrow();
        assert_eq!(seen.as_slice(), [None, Some("\"e1\"".to_owned())]);
    }

    // frob:tests crates/frob/src/update/source.rs::Catalog.releases
    #[test]
    fn refresh_bypasses_a_fresh_cache() {
        let src = fake();
        let dir = tempfile::tempdir().expect("dir");
        let file = dir.path().join("c");
        Catalog::open(&src, Some(file.clone()), 5)
            .releases(false)
            .expect("one");
        Catalog::open(&src, Some(file), 6)
            .releases(true)
            .expect("two");
        assert_eq!(src.seen_etag.borrow().len(), 2);
    }

    // frob:tests crates/frob/src/update/source.rs::Catalog.open
    #[test]
    fn a_corrupt_cache_file_is_ignored_not_fatal() {
        let dir = tempfile::tempdir().expect("dir");
        let file = dir.path().join("c");
        std::fs::write(&file, b"{not json").expect("write");
        let src = fake();
        let mut c = Catalog::open(&src, Some(file), 5);
        assert_eq!(c.releases(false).expect("list").len(), 1);
    }

    // frob:tests crates/frob/src/update/source.rs::Catalog.commit_time
    #[test]
    fn a_commit_time_is_looked_up_once_then_cached_forever() {
        let dir = tempfile::tempdir().expect("dir");
        let file = dir.path().join("c");
        let src = fake();
        assert_eq!(
            Catalog::open(&src, Some(file.clone()), 5)
                .commit_time("abc1234")
                .expect("t"),
            777
        );
        assert_eq!(
            Catalog::open(&src, Some(file), 99_999)
                .commit_time("abc1234")
                .expect("t"),
            777
        );
        assert_eq!(src.commit_calls.get(), 1);
    }

    // frob:tests crates/frob/src/update/source.rs::tag_version
    #[test]
    fn tags_parse_with_or_without_a_product_prefix() {
        let table = [
            ("frob-v0.533.4", Some("0.533.4")),
            ("crunk-v1.2.3", Some("1.2.3")),
            ("v2.0.0", Some("2.0.0")),
            ("dev", None),
            ("frob-vnext", None),
        ];
        for (tag, want) in table {
            assert_eq!(
                tag_version(tag).map(|v| v.to_string()).as_deref(),
                want,
                "{tag}"
            );
        }
    }

    // frob:tests crates/frob/src/update/source.rs::latest_stable
    #[test]
    fn the_latest_stable_ignores_prereleases_drafts_and_releases_without_this_platform() {
        let mut draft = stable_release("frob-v9.0.0");
        draft.draft = true;
        let no_asset = release(
            "frob-v8.0.0",
            false,
            &["frob-cli-aarch64-apple-darwin.tar.xz"],
        );
        let list = vec![
            dev_rel("0123456789ab"),
            draft,
            no_asset,
            stable_release("frob-v0.533.2"),
            stable_release("frob-v0.533.4"),
            stable_release("frob-v0.532.0"),
        ];
        let (v, pick) = latest_stable(&list, "frob-cli", TARGET).expect("stable");
        assert_eq!(v.to_string(), "0.533.4");
        assert_eq!(pick.asset.name, "frob-cli-x86_64-pc-windows-msvc.zip");
        assert!(pick.checksum.is_some());
        assert!(latest_stable(&list, "grimble", TARGET).is_none());
    }

    // frob:tests crates/frob/src/update/source.rs::pinned_stable
    #[test]
    fn a_pinned_version_picks_exactly_that_release() {
        let list = vec![
            stable_release("frob-v0.533.4"),
            stable_release("frob-v0.533.2"),
        ];
        let want = Version::parse("0.533.2").unwrap();
        assert_eq!(
            pinned_stable(&list, &want, "frob-cli", TARGET)
                .expect("pick")
                .label,
            "0.533.2"
        );
        let missing = Version::parse("0.1.0").unwrap();
        assert!(pinned_stable(&list, &missing, "frob-cli", TARGET).is_none());
    }

    // frob:tests crates/frob/src/update/source.rs::dev_release
    #[test]
    fn the_dev_release_names_its_commit_by_its_asset() {
        let list = vec![stable_release("frob-v0.533.4"), dev_rel("0123456789ab")];
        let (dev, pick) = dev_release(&list, "frob-cli", TARGET).expect("dev");
        assert_eq!(dev.sha, "0123456789ab");
        assert!(pick.checksum.is_some());
        assert!(dev_release(&list, "crunk", TARGET).is_none());
        assert!(dev_release(&[stable_release("frob-v0.533.4")], "frob-cli", TARGET).is_none());
    }

    // frob:tests crates/frob/src/update/source.rs::archive_ext
    #[test]
    fn windows_ships_zip_and_everything_else_tar_xz() {
        assert_eq!(archive_ext("x86_64-pc-windows-msvc"), "zip");
        assert_eq!(archive_ext("aarch64-apple-darwin"), "tar.xz");
    }

    // frob:tests crates/frob/src/update/source.rs::host_target
    #[test]
    fn this_host_is_a_published_target() {
        assert!(host_target().is_some());
    }

    // frob:tests crates/frob/src/update/source.rs::PRODUCTS
    #[test]
    fn frob_comes_first_among_the_products() {
        assert_eq!(PRODUCTS[0].command, "frob");
        assert_eq!(PRODUCTS.len(), 3);
    }

    // frob:tests crates/frob/src/update/source.rs::CacheState
    #[test]
    fn the_cache_state_round_trips_through_json() {
        let state = CacheState {
            fetched_at: 4,
            etag: Some("\"x\"".into()),
            releases: vec![stable_release("frob-v1.0.0")],
            commits: BTreeMap::from([("abc".to_owned(), 9)]),
        };
        let back: CacheState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        assert_eq!(back, state);
    }
}
