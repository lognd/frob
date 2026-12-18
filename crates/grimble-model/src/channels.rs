//! The class-to-channels table: which realization kinds an actor of a class may be reached through.
//!
//! One TOML file (`data/channels.toml`, embedded with `include_str!`) holds one row per actor class.
//! A pack fragment may add a row or extend an existing one with more kinds; it cannot remove a
//! kind. An actor's own `channel` clause overrides its class row (language-v3-exploration.md 4).

// frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG

use std::collections::BTreeMap;
use std::sync::OnceLock;

use thiserror::Error;

const CORE: &str = include_str!("../data/channels.toml");

/// Why a channel table did not load.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ChannelError {
    /// The TOML did not parse or a row is malformed.
    #[error("channel table: {0}")]
    Malformed(String),
    /// The core table named a class twice.
    #[error("channel table: class `{0}` is declared twice")]
    Duplicate(String),
}

/// Class word to the channel kinds of that class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelTable {
    rows: BTreeMap<String, Vec<String>>,
}

impl ChannelTable {
    /// Load the core table, then merge each pack fragment (a new class is added, an existing one is
    /// extended with the kinds it lacks).
    ///
    /// # Errors
    /// A malformed table, or a duplicate class inside one document.
    // frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
    pub fn load(core: &str, fragments: &[&str]) -> Result<Self, ChannelError> {
        let mut t = Self {
            rows: BTreeMap::new(),
        };
        t.merge(core)?;
        for f in fragments {
            t.merge(f)?;
        }
        Ok(t)
    }

    fn merge(&mut self, text: &str) -> Result<(), ChannelError> {
        let bad = |m: String| ChannelError::Malformed(m);
        let doc: toml::Table = text.parse().map_err(|e| bad(format!("{e}")))?;
        let mut seen = Vec::new();
        let rows = match doc.get("class") {
            None => return Ok(()),
            Some(toml::Value::Array(a)) => a,
            Some(_) => return Err(bad("`class` must be an array of tables".to_owned())),
        };
        for row in rows {
            let name = row
                .get("name")
                .and_then(toml::Value::as_str)
                .ok_or_else(|| bad("a class row needs a string `name`".to_owned()))?;
            let kinds = row
                .get("channels")
                .and_then(toml::Value::as_array)
                .ok_or_else(|| bad(format!("class `{name}` needs a `channels` array")))?;
            if seen.contains(&name) {
                return Err(ChannelError::Duplicate(name.to_owned()));
            }
            seen.push(name);
            let slot = self.rows.entry(name.to_owned()).or_default();
            for k in kinds {
                let k = k
                    .as_str()
                    .ok_or_else(|| bad(format!("class `{name}`: channels are strings")))?;
                if !slot.iter().any(|x| x == k) {
                    slot.push(k.to_owned());
                }
            }
        }
        Ok(())
    }

    /// The channels of the actor class `class`, or `None` when the class has no row.
    #[must_use]
    pub fn channels(&self, class: &str) -> Option<&[String]> {
        self.rows.get(class).map(Vec::as_slice)
    }

    /// The classes that have a row.
    #[must_use]
    pub fn classes(&self) -> Vec<&str> {
        self.rows.keys().map(String::as_str).collect()
    }
}

/// The built-in table, parsed once.
///
/// # Panics
/// Never at run time: a malformed `data/channels.toml` fails the unit tests.
// frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
pub fn builtin() -> &'static ChannelTable {
    static T: OnceLock<ChannelTable> = OnceLock::new();
    T.get_or_init(|| ChannelTable::load(CORE, &[]).expect("data/channels.toml is valid"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble-model/src/channels.rs::builtin
    #[test]
    fn default_table_is_todays_hard_coded_rows() {
        let t = builtin();
        assert_eq!(t.channels("human").unwrap(), ["ui", "cli", "api"]);
        assert_eq!(t.channels("external").unwrap(), ["handler", "api"]);
        assert_eq!(t.channels("device").unwrap(), ["isr", "driver"]);
        assert_eq!(t.channels("timer").unwrap(), ["handler", "isr"]);
        assert!(t.channels("service").is_none());
    }

    // frob:tests crates/grimble-model/src/channels.rs::ChannelTable.load
    #[test]
    fn a_pack_fragment_adds_a_row_and_extends_one() {
        let t = ChannelTable::load(
            CORE,
            &[
                "[[class]]\nname = \"robot\"\nchannels = [\"driver\"]\n",
                "[[class]]\nname = \"human\"\nchannels = [\"voice\", \"cli\"]\n",
            ],
        )
        .unwrap();
        assert_eq!(t.channels("robot").unwrap(), ["driver"]);
        assert_eq!(t.channels("human").unwrap(), ["ui", "cli", "api", "voice"]);
    }

    // frob:tests crates/grimble-model/src/channels.rs::ChannelTable.load
    #[test]
    fn a_duplicate_class_in_the_core_is_an_error() {
        let two = "[[class]]\nname=\"a\"\nchannels=[]\n[[class]]\nname=\"a\"\nchannels=[]\n";
        assert!(matches!(
            ChannelTable::load(two, &[]),
            Err(ChannelError::Duplicate(_))
        ));
    }

    // frob:ticket 01MA3FPV5ECN1KAM7MHWW68XQM
    // frob:tests crates/grimble-model/src/channels.rs::ChannelTable.classes
    #[test]
    fn classes_lists_every_row() {
        let t = ChannelTable::load(CORE, &[]).unwrap();
        let c = t.classes();
        for k in ["human", "external", "device", "timer"] {
            assert!(c.contains(&k), "{k}");
        }
    }
}
