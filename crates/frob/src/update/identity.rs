//! What a build is and which of two builds is newer, decided offline (docs/design/frob/update.md section 3).
//!
//! A build is a base version plus, for a dev build, the commit it was built from and that commit's
//! time. Stable builds order by semver; a dev build built from base `X.Y.Z` orders after stable
//! `X.Y.Z` and before stable `X.Y.(Z+1)`; two dev builds order by commit time. Nothing here touches
//! the network: the caller supplies the release facts it fetched.

use std::cmp::Ordering;
use std::fmt;

/// A strict `SemVer` 2.0 version, read and ordered by the version-literal owner (`gob-version`).
///
/// Ordering is `SemVer` precedence with build metadata as the final tie-break, so two versions are
/// equal only when their text is the same version.
#[derive(Debug, Clone)]
pub struct Version(gob_version::Version);

impl Version {
    /// Parse strict `MAJOR.MINOR.PATCH[-pre][+build]`; anything else (a `v` prefix, a partial, a PEP 440 spelling) is refused.
    ///
    /// # Errors
    ///
    /// The reason the text is not a strict `SemVer` version.
    // frob:ticket 01M9YR4XBVZZV3B24GC30RD5AP
    pub fn parse(text: &str) -> Result<Self, gob_version::VersionError> {
        gob_version::parse_semver(text).map(Self)
    }
}

/// Build metadata ordering: dot-separated identifiers, numbers before text, a prefix before its extension.
// frob:ticket 01M9YR4XBVZZV3B24GC30RD5AP
fn cmp_build(left: Option<&str>, right: Option<&str>) -> Ordering {
    let (Some(lhs), Some(rhs)) = (left, right) else {
        return left.is_some().cmp(&right.is_some());
    };
    let is_num = |id: &str| id.bytes().all(|byte| byte.is_ascii_digit());
    let mut lids = lhs.split('.');
    let mut rids = rhs.split('.');
    loop {
        let order = match (lids.next(), rids.next()) {
            (Some(lid), Some(rid)) => match (is_num(lid), is_num(rid)) {
                (true, true) => {
                    let (lid, rid) = (lid.trim_start_matches('0'), rid.trim_start_matches('0'));
                    lid.len().cmp(&rid.len()).then_with(|| lid.cmp(rid))
                }
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                (false, false) => lid.cmp(rid),
            },
            (lid, rid) => return lid.is_some().cmp(&rid.is_some()),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
}

impl Ord for Version {
    // frob:ticket 01M9YR4XBVZZV3B24GC30RD5AP
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .cmp_precedence(&other.0)
            .then_with(|| cmp_build(self.0.build.as_deref(), other.0.build.as_deref()))
    }
}

impl PartialOrd for Version {
    // frob:ticket 01M9YR4XBVZZV3B24GC30RD5AP
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Version {
    // frob:ticket 01M9YR4XBVZZV3B24GC30RD5AP
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl fmt::Display for Version {
    // frob:ticket 01M9YR4XBVZZV3B24GC30RD5AP
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.raw)
    }
}

/// Separator between the base version and the commit in a dev build's version text.
const DEV_MARK: &str = "-dev+";

/// The identity of an installed or running build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    /// The workspace version the build was made from (`0.533.4`).
    pub base: Version,
    /// True for a build that is not exactly a release tag (`<base>-dev+<sha>`).
    pub dev: bool,
    /// The commit the build was made from (short or full); empty when unknown.
    pub sha: String,
    /// Commit time as unix seconds; `None` when it is not known (no git checkout, or a sibling).
    pub commit_time: Option<i64>,
}

impl Build {
    /// Parse a build from its version text (`0.533.4` or `0.533.4-dev+abc123`), the full head commit and the commit time text.
    ///
    /// An empty `head` falls back to the sha inside the version text; an empty or malformed `time` is unknown.
    ///
    /// # Errors
    ///
    /// A message when the version text has no parseable base version.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    // frob:ticket 01M9YR4XBVZZV3B24GC30RD5AP
    pub fn parse(version: &str, head: &str, time: &str) -> Result<Self, String> {
        let (base_text, short) = match version.split_once(DEV_MARK) {
            Some((base, sha)) => (base, Some(sha)),
            None => (version, None),
        };
        let base = Version::parse(base_text.trim())
            .map_err(|e| format!("`{version}` is not a frob version: {e}"))?;
        let sha = if head.is_empty() {
            short.unwrap_or_default().to_owned()
        } else {
            head.to_owned()
        };
        Ok(Self {
            base,
            dev: short.is_some(),
            sha,
            commit_time: time.trim().parse::<i64>().ok().filter(|t| *t > 0),
        })
    }

    /// The build of the running executable, from the identity baked in by `build.rs`.
    ///
    /// # Errors
    ///
    /// A message when the baked version is not parseable (a packaging bug).
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    pub fn running() -> Result<Self, String> {
        Self::parse(
            env!("FROB_BUILD_VERSION"),
            env!("FROB_BUILD_HEAD"),
            env!("FROB_BUILD_COMMIT_TIME"),
        )
    }

    /// The build named by the first version-looking word of a tool's `--version` output (`grimble 0.533.4-dev+abc`).
    ///
    /// The commit time of a sibling is unknown here; the caller may look it up from its sha.
    ///
    /// # Errors
    ///
    /// A message when no word of `output` parses as a version.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    pub fn from_version_output(output: &str) -> Result<Self, String> {
        output
            .split_whitespace()
            .filter(|w| w.starts_with(|c: char| c.is_ascii_digit()))
            .find_map(|w| Self::parse(w, "", "").ok())
            .ok_or_else(|| format!("no version in `{}`", output.trim()))
    }

    /// Human text of this build (`0.533.4` or `0.533.4-dev+abc123456`).
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    pub fn label(&self) -> String {
        if self.dev {
            format!("{}{DEV_MARK}{}", self.base, short(&self.sha))
        } else {
            self.base.to_string()
        }
    }
}

/// The first nine characters of a sha, the length `--version` prints.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
pub fn short(sha: &str) -> &str {
    sha.get(..9).unwrap_or(sha)
}

/// Whether two commit ids (either may be abbreviated, at least seven characters) name the same commit.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
pub fn same_commit(a: &str, b: &str) -> bool {
    const MIN: usize = 7;
    a.len() >= MIN && b.len() >= MIN && (a.starts_with(b) || b.starts_with(a))
}

/// Which release stream an update follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Channel {
    /// The latest non-prerelease release.
    Stable,
    /// The rolling `dev` prerelease.
    Nightly,
    /// Exactly this stable version (`--version`).
    Pinned(Version),
}

/// The facts of the rolling dev release the decision needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevRelease {
    /// The commit it was built from (12 characters).
    pub sha: String,
    /// That commit's time as unix seconds, when it was resolved.
    pub commit_time: Option<i64>,
}

/// Why a decision came out as it did; the stable machine-readable `reason` of the JSON output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// A newer version exists on the channel.
    Newer,
    /// The installed build is exactly the release.
    UpToDate,
    /// The installed stable build is newer than the latest stable release (unreleased).
    AheadOfStable,
    /// The installed dev build is at or past the latest stable release; stable would be a downgrade.
    DevAheadOfStable,
    /// The installed build is the same commit as the dev release.
    SameCommit,
    /// The dev release is not newer than the installed build.
    DevNotNewer,
    /// The pinned version is older than the installed build.
    PinnedOlder,
    /// The channel has no release for this platform.
    NoRelease,
    /// A commit time is missing, so the order cannot be decided.
    NoTimestamp,
}

impl Why {
    /// The `reason` text.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    pub const fn code(self) -> &'static str {
        match self {
            Self::Newer => "newer-release",
            Self::UpToDate => "up-to-date",
            Self::AheadOfStable => "ahead-of-stable",
            Self::DevAheadOfStable => "dev-ahead-of-stable",
            Self::SameCommit => "same-commit",
            Self::DevNotNewer => "dev-not-newer",
            Self::PinnedOlder => "pinned-older",
            Self::NoRelease => "no-release",
            Self::NoTimestamp => "no-timestamp",
        }
    }
}

/// What to do about an installed build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Install the release: it is newer.
    Upgrade,
    /// Install the release although it is older: only a pinned `--version` asks for this.
    Downgrade,
    /// Nothing to do.
    Current(Why),
    /// The order cannot be decided; nothing is installed.
    Unknown(Why),
}

/// Decide what the `channel` offers to `installed`.
///
/// `stable` is the latest stable version for the product (or the pinned release's version) and `dev`
/// the dev release; either may be absent. A build is never moved to an older one unless the channel
/// is [`Channel::Pinned`], and a missing commit time never guesses.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
pub fn decide(
    installed: &Build,
    channel: &Channel,
    stable: Option<&Version>,
    dev: Option<&DevRelease>,
) -> Verdict {
    match channel {
        Channel::Stable => stable.map_or(Verdict::Unknown(Why::NoRelease), |s| {
            stable_verdict(installed, s)
        }),
        Channel::Nightly => dev.map_or(Verdict::Unknown(Why::NoRelease), |d| {
            nightly_verdict(installed, d)
        }),
        Channel::Pinned(want) => pinned_verdict(installed, want),
    }
}

/// `installed` against the latest stable `latest`.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn stable_verdict(installed: &Build, latest: &Version) -> Verdict {
    match (latest.cmp(&installed.base), installed.dev) {
        (std::cmp::Ordering::Greater, _) => Verdict::Current(Why::Newer).upgrade(),
        (std::cmp::Ordering::Equal, false) => Verdict::Current(Why::UpToDate),
        (std::cmp::Ordering::Equal | std::cmp::Ordering::Less, true) => {
            Verdict::Current(Why::DevAheadOfStable)
        }
        (std::cmp::Ordering::Less, false) => Verdict::Current(Why::AheadOfStable),
    }
}

/// `installed` against the dev release `dev`: same commit is current, otherwise commit time orders.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn nightly_verdict(installed: &Build, dev: &DevRelease) -> Verdict {
    if same_commit(&installed.sha, &dev.sha) {
        return Verdict::Current(Why::SameCommit);
    }
    match (installed.commit_time, dev.commit_time) {
        (Some(have), Some(offered)) if offered > have => Verdict::Upgrade,
        (Some(_), Some(_)) => Verdict::Current(Why::DevNotNewer),
        _ => Verdict::Unknown(Why::NoTimestamp),
    }
}

/// `installed` against an explicitly requested stable version.
// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn pinned_verdict(installed: &Build, want: &Version) -> Verdict {
    match (want.cmp(&installed.base), installed.dev) {
        (std::cmp::Ordering::Equal, false) => Verdict::Current(Why::UpToDate),
        (std::cmp::Ordering::Greater, _) => Verdict::Upgrade,
        // A dev build of base X is after stable X, so pinning X (or older) moves it back.
        _ => Verdict::Downgrade,
    }
}

impl Verdict {
    /// `Verdict::Upgrade` when `self` is the placeholder `Current(Why::Newer)`, else `self`.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    const fn upgrade(self) -> Self {
        match self {
            Self::Current(Why::Newer) => Self::Upgrade,
            other => other,
        }
    }

    /// The reason text: `newer-release` for an upgrade, `pinned` for a downgrade, else the [`Why`].
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    pub const fn reason(self) -> &'static str {
        match self {
            Self::Upgrade => Why::Newer.code(),
            Self::Downgrade => "pinned-version",
            Self::Current(w) | Self::Unknown(w) => w.code(),
        }
    }

    /// True when installing would change the binary.
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    pub const fn installs(self) -> bool {
        matches!(self, Self::Upgrade | Self::Downgrade)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(t: &str) -> Version {
        Version::parse(t).unwrap()
    }

    fn stable(t: &str, time: Option<i64>) -> Build {
        Build {
            base: v(t),
            dev: false,
            sha: "aaaaaaaaaaaa".into(),
            commit_time: time,
        }
    }

    fn dev(t: &str, sha: &str, time: Option<i64>) -> Build {
        Build {
            base: v(t),
            dev: true,
            sha: sha.into(),
            commit_time: time,
        }
    }

    fn dev_release(sha: &str, time: Option<i64>) -> DevRelease {
        DevRelease {
            sha: sha.into(),
            commit_time: time,
        }
    }

    // frob:tests crates/frob/src/update/identity.rs::Build.parse
    #[test]
    fn parse_reads_stable_and_dev_version_text() {
        let table = [
            ("0.533.4", "", "", false, ""),
            ("0.533.4-dev+abc123456", "", "", true, "abc123456"),
            (
                "0.533.4-dev+abc123456",
                "abc123456789",
                "17",
                true,
                "abc123456789",
            ),
        ];
        for (text, head, time, dev, sha) in table {
            let b = Build::parse(text, head, time).unwrap();
            assert_eq!((b.base, b.dev, b.sha.as_str()), (v("0.533.4"), dev, sha));
        }
    }

    // frob:tests crates/frob/src/update/identity.rs::Build.parse
    #[test]
    fn parse_treats_a_missing_or_bad_commit_time_as_unknown() {
        for time in ["", "0", "-3", "soon"] {
            assert_eq!(Build::parse("0.1.0", "", time).unwrap().commit_time, None);
        }
        assert_eq!(
            Build::parse("0.1.0", "", "99").unwrap().commit_time,
            Some(99)
        );
    }

    // frob:tests crates/frob/src/update/identity.rs::Build.parse
    #[test]
    fn parse_rejects_text_that_is_not_a_version() {
        assert!(Build::parse("frob", "", "").is_err());
    }

    // frob:tests crates/frob/src/update/identity.rs::Build.running
    #[test]
    fn the_running_build_parses() {
        assert!(Build::running().is_ok());
    }

    // frob:tests crates/frob/src/update/identity.rs::Build.from_version_output
    #[test]
    fn version_output_names_the_build_after_the_product_word() {
        let b = Build::from_version_output("grimble 0.533.4-dev+abc123456\n").unwrap();
        assert_eq!((b.dev, b.sha.as_str()), (true, "abc123456"));
        assert!(Build::from_version_output("grimble (no version)").is_err());
    }

    // frob:tests crates/frob/src/update/identity.rs::Build.label
    #[test]
    fn the_label_shows_the_short_sha_for_a_dev_build_only() {
        assert_eq!(stable("1.2.3", None).label(), "1.2.3");
        assert_eq!(
            dev("1.2.3", "abcdef0123456", None).label(),
            "1.2.3-dev+abcdef012"
        );
    }

    // frob:tests crates/frob/src/update/identity.rs::short
    #[test]
    fn short_keeps_nine_characters_and_tolerates_less() {
        assert_eq!(short("abcdef0123456"), "abcdef012");
        assert_eq!(short("abc"), "abc");
    }

    // frob:tests crates/frob/src/update/identity.rs::same_commit
    #[test]
    fn same_commit_accepts_abbreviations_of_at_least_seven_characters() {
        let table = [
            ("abcdef012345", "abcdef012", true),
            ("abcdef0", "abcdef012345", true),
            ("abcdef0", "abcdeg0", false),
            ("abc", "abc", false),
            ("", "", false),
        ];
        for (a, b, want) in table {
            assert_eq!(same_commit(a, b), want, "{a} vs {b}");
        }
    }

    // frob:tests crates/frob/src/update/identity.rs::decide
    #[test]
    fn a_dev_build_newer_than_stable_is_never_downgraded_to_stable() {
        let table = [
            // dev built from base 0.533.5 against latest stable 0.533.4
            (dev("0.533.5", "bbbbbbbbbbbb", Some(9)), "0.533.4"),
            // dev built from the same base as stable: it is after that stable
            (dev("0.533.4", "bbbbbbbbbbbb", Some(9)), "0.533.4"),
        ];
        for (installed, latest) in table {
            let got = decide(&installed, &Channel::Stable, Some(&v(latest)), None);
            assert_eq!(
                got,
                Verdict::Current(Why::DevAheadOfStable),
                "{installed:?}"
            );
        }
    }

    // frob:tests crates/frob/src/update/identity.rs::decide
    #[test]
    fn an_older_dev_build_upgrades_to_a_stable_that_overtook_it() {
        let installed = dev("0.533.3", "bbbbbbbbbbbb", Some(9));
        let got = decide(&installed, &Channel::Stable, Some(&v("0.533.4")), None);
        assert_eq!(got, Verdict::Upgrade);
    }

    // frob:tests crates/frob/src/update/identity.rs::decide
    #[test]
    fn an_older_dev_build_upgrades_to_a_newer_dev_release_with_nightly() {
        let installed = dev("0.533.4", "bbbbbbbbbbbb", Some(100));
        let got = decide(
            &installed,
            &Channel::Nightly,
            None,
            Some(&dev_release("cccccccccccc", Some(200))),
        );
        assert_eq!(got, Verdict::Upgrade);
    }

    // frob:tests crates/frob/src/update/identity.rs::decide
    #[test]
    fn stable_with_nightly_upgrades_only_when_the_dev_release_is_newer() {
        let installed = stable("0.533.4", Some(100));
        let table = [
            (Some(101), Verdict::Upgrade),
            (Some(100), Verdict::Current(Why::DevNotNewer)),
            (Some(99), Verdict::Current(Why::DevNotNewer)),
            (None, Verdict::Unknown(Why::NoTimestamp)),
        ];
        for (offered, want) in table {
            let got = decide(
                &installed,
                &Channel::Nightly,
                None,
                Some(&dev_release("cccccccccccc", offered)),
            );
            assert_eq!(got, want, "offered {offered:?}");
        }
    }

    // frob:tests crates/frob/src/update/identity.rs::decide
    #[test]
    fn nightly_is_current_on_the_same_commit_without_any_timestamp() {
        let installed = dev("0.533.4", "cccccccccccc999", None);
        let got = decide(
            &installed,
            &Channel::Nightly,
            None,
            Some(&dev_release("cccccccccccc", None)),
        );
        assert_eq!(got, Verdict::Current(Why::SameCommit));
    }

    // frob:tests crates/frob/src/update/identity.rs::decide
    #[test]
    fn nightly_without_an_installed_timestamp_does_not_guess() {
        let installed = stable("0.533.4", None);
        let got = decide(
            &installed,
            &Channel::Nightly,
            None,
            Some(&dev_release("cccccccccccc", Some(5))),
        );
        assert_eq!(got, Verdict::Unknown(Why::NoTimestamp));
    }

    // frob:tests crates/frob/src/update/identity.rs::decide
    #[test]
    fn stable_against_stable_upgrades_only_to_a_newer_version() {
        let table = [
            ("0.533.3", "0.533.4", Verdict::Upgrade),
            ("0.533.4", "0.533.4", Verdict::Current(Why::UpToDate)),
            ("0.533.5", "0.533.4", Verdict::Current(Why::AheadOfStable)),
            ("0.532.9", "0.533.0", Verdict::Upgrade),
            ("1.0.0", "0.999.9", Verdict::Current(Why::AheadOfStable)),
        ];
        for (have, latest, want) in table {
            let got = decide(
                &stable(have, None),
                &Channel::Stable,
                Some(&v(latest)),
                None,
            );
            assert_eq!(got, want, "{have} vs {latest}");
        }
    }

    // frob:tests crates/frob/src/update/identity.rs::decide
    #[test]
    fn a_missing_release_is_unknown_not_an_update() {
        let installed = stable("0.533.4", None);
        for channel in [Channel::Stable, Channel::Nightly] {
            let got = decide(&installed, &channel, None, None);
            assert_eq!(got, Verdict::Unknown(Why::NoRelease));
        }
    }

    // frob:tests crates/frob/src/update/identity.rs::decide
    #[test]
    fn a_pinned_version_installs_exactly_that_version() {
        let table = [
            (stable("0.533.3", None), "0.533.4", Verdict::Upgrade),
            (
                stable("0.533.4", None),
                "0.533.4",
                Verdict::Current(Why::UpToDate),
            ),
            (stable("0.533.5", None), "0.533.4", Verdict::Downgrade),
            (
                dev("0.533.4", "bbbbbbbbbbbb", None),
                "0.533.4",
                Verdict::Downgrade,
            ),
        ];
        for (installed, want_v, want) in table {
            let got = decide(&installed, &Channel::Pinned(v(want_v)), None, None);
            assert_eq!(got, want, "{installed:?} pinned {want_v}");
        }
    }

    // frob:tests crates/frob/src/update/identity.rs::Why.code
    #[test]
    fn every_reason_has_a_distinct_code() {
        let all = [
            Why::Newer,
            Why::UpToDate,
            Why::AheadOfStable,
            Why::DevAheadOfStable,
            Why::SameCommit,
            Why::DevNotNewer,
            Why::PinnedOlder,
            Why::NoRelease,
            Why::NoTimestamp,
        ];
        let codes: std::collections::BTreeSet<_> = all.iter().map(|w| w.code()).collect();
        assert_eq!(codes.len(), all.len());
    }

    // frob:tests crates/frob/src/update/identity.rs::Verdict.reason
    #[test]
    fn a_verdict_reason_names_why() {
        assert_eq!(Verdict::Upgrade.reason(), "newer-release");
        assert_eq!(Verdict::Downgrade.reason(), "pinned-version");
        assert_eq!(Verdict::Current(Why::UpToDate).reason(), "up-to-date");
    }

    // frob:tests crates/frob/src/update/identity.rs::Verdict.installs
    #[test]
    fn only_an_upgrade_or_a_pinned_downgrade_installs() {
        assert!(Verdict::Upgrade.installs());
        assert!(Verdict::Downgrade.installs());
        assert!(!Verdict::Current(Why::UpToDate).installs());
        assert!(!Verdict::Unknown(Why::NoTimestamp).installs());
    }
}
