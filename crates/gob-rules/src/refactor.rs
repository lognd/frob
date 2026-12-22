//! Hand-made moves (REFAC001): a path moved with `mv` or `git mv` that still carries pins.

// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y

/// A file or directory that was moved by hand while something still pins its old path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandMove {
    /// The old path (a directory when `files` is above one).
    pub from: String,
    /// The new path.
    pub to: String,
    /// True when the moved content is byte-identical, so `frob refactor move` carries every pin.
    pub pure: bool,
    /// Pins (lock rows, doc targets, directive targets) that still name the old path.
    pub pins: usize,
    /// How many files the move covers.
    pub files: usize,
}

/// What REFAC001 reads from the product host.
pub trait RefactorHost {
    /// The hand-made moves of this run that left pins behind, in path order.
    fn hand_moves(&self) -> &[HandMove];
}

impl HandMove {
    /// The exact command that carries the pins along: `frob refactor move FROM TO`.
    #[must_use]
    pub fn command(&self) -> String {
        format!("frob refactor move {} {}", arg(&self.from), arg(&self.to))
    }
}

/// `path` as one shell word: quoted only when it holds whitespace.
fn arg(path: &str) -> String {
    if path.chars().any(char::is_whitespace) {
        format!("\"{path}\"")
    } else {
        path.to_owned()
    }
}

/// The `FROM TO` words of a `frob refactor move` command inside `message`, when it holds one.
///
/// The rule writes the command in backticks; `frob next` reads it back with this.
#[must_use]
pub fn move_command_words(message: &str) -> Option<(String, String)> {
    let rest = message.split("`frob refactor move ").nth(1)?;
    let args = rest.split('`').next()?;
    let mut words = args.split(' ').map(|w| w.trim_matches('"'));
    let (from, to) = (words.next()?, words.next()?);
    (words.next().is_none() && !from.is_empty() && !to.is_empty())
        .then(|| (from.to_owned(), to.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mv(from: &str, to: &str) -> HandMove {
        HandMove {
            from: from.to_owned(),
            to: to.to_owned(),
            pure: true,
            pins: 1,
            files: 1,
        }
    }

    // frob:tests crates/gob-rules/src/refactor.rs::HandMove.command
    #[test]
    fn the_command_names_both_paths() {
        let cmd = mv("src/a.rs", "src/b.rs").command();
        assert_eq!(cmd, "frob refactor move src/a.rs src/b.rs");
    }

    // frob:tests crates/gob-rules/src/refactor.rs::move_command_words
    #[test]
    fn the_command_reads_back_from_a_message() {
        let msg = "moved by hand; run `frob refactor move src/a.rs src/b.rs` now";
        assert_eq!(
            move_command_words(msg),
            Some(("src/a.rs".to_owned(), "src/b.rs".to_owned()))
        );
        assert_eq!(move_command_words("no command here"), None);
    }
}
