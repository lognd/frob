//! The user's home directory, found the same way on every platform.

// frob:ticket 01M8M95EEP6NP60935DQ0Z4T07

use std::ffi::OsString;
use std::path::PathBuf;

/// The environment variables that name a home directory, in order: `HOME` (unix, and git-bash on
/// Windows), then `USERPROFILE` (native Windows).
const HOME_VARS: [&str; 2] = ["HOME", "USERPROFILE"];

/// The home directory read from the process environment: the first non-empty of `HOME` and `USERPROFILE`.
pub fn home_dir() -> Option<PathBuf> {
    home_dir_with(|name| std::env::var_os(name))
}

/// The home directory according to `lookup` (a variable name to its value); an empty value is skipped.
pub fn home_dir_with(lookup: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    HOME_VARS
        .iter()
        .filter_map(|name| lookup(name))
        .find(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| OsString::from(v))
        }
    }

    // frob:tests crates/gob-path/src/home.rs::home_dir_with
    #[test]
    fn home_wins_over_userprofile() {
        let got = home_dir_with(env(&[("HOME", "/h"), ("USERPROFILE", "/u")]));
        assert_eq!(got, Some(PathBuf::from("/h")));
    }

    // frob:tests crates/gob-path/src/home.rs::home_dir_with
    #[test]
    fn userprofile_is_the_native_windows_fallback() {
        let got = home_dir_with(env(&[("USERPROFILE", "/u")]));
        assert_eq!(got, Some(PathBuf::from("/u")));
    }

    // frob:tests crates/gob-path/src/home.rs::home_dir_with
    #[test]
    fn an_empty_home_falls_through_and_none_is_none() {
        let got = home_dir_with(env(&[("HOME", ""), ("USERPROFILE", "/u")]));
        assert_eq!(got, Some(PathBuf::from("/u")));
        assert_eq!(home_dir_with(env(&[])), None);
    }
}
