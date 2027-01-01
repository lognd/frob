//! `next_command` on every outcome: the fill-in for errors that name no command, a usage error's
//! registry `example` turned into a runnable command, and the did-you-mean test that keeps a far
//! verb out of the remedy (docs/design/shared/discoverability.md section 5, rule 3, slice DS6).
// frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67

use gob_diagnostics::{EnvelopeError, RemedyCommand};

use crate::crumbs_check::command_words;

/// A verb's registry example: its text with the product word and, when it parses, its structure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Example {
    /// `frob ticket show <ticket>`.
    pub text: String,
    /// The same command as data; `None` when the example cannot be expressed as a [`RemedyCommand`].
    pub command: Option<RemedyCommand>,
}

/// What a failure is rendered with besides the error itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FailureCrumbs {
    /// The product's `next` verb, the fill-in when an error names no command.
    pub fallback: Option<RemedyCommand>,
    /// The failing verb's (or verb group's) registry example, for usage errors.
    pub example: Option<Example>,
}

impl FailureCrumbs {
    /// No fill-in and no example.
    pub(crate) const NONE: Self = Self {
        fallback: None,
        example: None,
    };
}

/// Give `body` its `next_command` (and a usage error its `example`) from `crumbs`.
///
/// A step only a person can take gets no fill-in: an agent must stop there, not run `next`.
pub(crate) fn fill(body: &mut EnvelopeError, usage: bool, crumbs: &FailureCrumbs) {
    if body.requires_human {
        return;
    }
    if usage
        && body.example.is_none()
        && let Some(example) = &crumbs.example
    {
        body.example = Some(example.text.clone());
        if body.next_command.is_none() {
            body.next_command.clone_from(&example.command);
        }
    }
    if body.next_command.is_none() {
        body.next_command.clone_from(&crumbs.fallback);
    }
    tracing::debug!(code = %body.code, has_next = body.next_command.is_some(), "next_command filled");
}

/// Parse `text`, a registry command without the product word, into a [`RemedyCommand`] of
/// `product`, using `root` to find the verb path and which flags take a value.
///
/// `None` when no verb path leads the text, a word is a short flag or unknown flag, or a bare
/// `--` would follow flags (a [`RemedyCommand`] renders its args before its flags).
pub(crate) fn example_command(
    root: &clap::Command,
    product: &str,
    text: &str,
) -> Option<RemedyCommand> {
    let words = command_words(text);
    let (verb, depth) = verb_prefix(root, &words);
    if depth == 0 {
        return None;
    }
    let mut command = RemedyCommand::new(product, &words[..depth].join(" "));
    let mut rest = words[depth..].iter();
    while let Some(word) = rest.next() {
        if word == "--" {
            command.args.push(word.clone());
            command.args.extend(rest.by_ref().cloned());
        } else if let Some(long) = word.strip_prefix("--") {
            command = with_flag(command, root, verb, long, &mut rest)?;
        } else if word.starts_with('-') {
            return None;
        } else {
            command.args.push(word.clone());
        }
    }
    let dash = command.args.iter().any(|a| a == "--");
    (!dash || command.flags.is_empty()).then_some(command)
}

/// The deepest subcommand of `root` the leading `words` name, and how many words it took.
fn verb_prefix<'a>(root: &'a clap::Command, words: &[String]) -> (&'a clap::Command, usize) {
    let mut cmd = root;
    let mut depth = 0;
    for word in words {
        match cmd.find_subcommand(word) {
            Some(sub) => {
                cmd = sub;
                depth += 1;
            }
            None => break,
        }
    }
    (cmd, depth)
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// Split `name=value` into the flag name and its inline value.
fn split_inline(long: &str) -> (&str, Option<&str>) {
    match long.split_once('=') {
        Some((name, value)) => (name, Some(value)),
        None => (long, None),
    }
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// The argument `verb` (or the root, for a global flag) declares with the long name `name`.
fn find_long_arg<'c>(
    root: &'c clap::Command,
    verb: &'c clap::Command,
    name: &str,
) -> Option<&'c clap::Arg> {
    verb.get_arguments()
        .chain(root.get_arguments())
        .find(|a| a.get_long() == Some(name))
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// Add the long flag `long` (`name` or `name=value`) to `command`, taking its value from `rest`
/// when `verb` (or the root, for a global flag) declares that it takes one; `None` for an unknown flag.
fn with_flag<'w>(
    command: RemedyCommand,
    root: &clap::Command,
    verb: &clap::Command,
    long: &str,
    rest: &mut impl Iterator<Item = &'w String>,
) -> Option<RemedyCommand> {
    let (name, inline) = split_inline(long);
    let arg = find_long_arg(root, verb, name)?;
    Some(apply_flag(command, arg, (name, long), inline, rest))
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// `command` with the flag: its inline value, else the next word when `arg` takes one, else a switch.
fn apply_flag<'w>(
    command: RemedyCommand,
    arg: &clap::Arg,
    (name, long): (&str, &str),
    inline: Option<&str>,
    rest: &mut impl Iterator<Item = &'w String>,
) -> RemedyCommand {
    if let Some(value) = inline {
        return command.flag(name, value);
    }
    if arg.get_action().takes_values()
        && let Some(value) = rest.next()
    {
        return command.flag(long, value.clone());
    }
    command.switch(long)
}

/// True when clap's did-you-mean `suggested` is close enough to the `typed` word to run instead:
/// an edit distance (adjacent swaps count one) of at most one per four typed characters, plus one.
///
/// clap's own similarity is loose (it offers `export` for `next`), and a suggestion becomes the
/// structured `next_command` an agent runs, so a far one is dropped for the subcommand list.
pub(crate) fn close_enough(typed: &str, suggested: &str) -> bool {
    let limit = 1 + typed.chars().count() / 4;
    gob_text::edit_distance_swap(typed, suggested) <= limit
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{Arg, ArgAction};

    fn root() -> clap::Command {
        clap::Command::new("p")
            .arg(Arg::new("json").long("json").action(ArgAction::SetTrue))
            .subcommand(
                clap::Command::new("ticket").subcommand(
                    clap::Command::new("show")
                        .arg(Arg::new("events").long("events").action(ArgAction::SetTrue))
                        .arg(Arg::new("as").long("as").action(ArgAction::Set))
                        .arg(Arg::new("ticket")),
                ),
            )
            .subcommand(clap::Command::new("digest").arg(Arg::new("cmd").num_args(1..)))
    }

    // frob:tests crates/gob-cli/src/next_command.rs::example_command
    #[test]
    fn an_example_becomes_a_command_with_switches_and_valued_flags() {
        let c = example_command(&root(), "p", "ticket show <ticket> --events --as md --json")
            .expect("parses");
        assert_eq!(c.verb_path(), "ticket show");
        assert_eq!(c.render(), "p ticket show <ticket> --events --as md --json");
    }

    // frob:tests crates/gob-cli/src/next_command.rs::example_command
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[test]
    fn a_flag_written_with_an_equals_sign_keeps_its_value() {
        let eq = example_command(&root(), "p", "ticket show --as=md").expect("parses");
        assert_eq!(eq.flags[0].value.as_deref(), Some("md"));
    }

    // frob:tests crates/gob-cli/src/next_command.rs::example_command
    #[test]
    fn a_bare_double_dash_keeps_its_words_unless_flags_would_reorder_them() {
        let c = example_command(&root(), "p", "digest -- cargo test").expect("parses");
        assert_eq!(c.render(), "p digest -- cargo test");
        assert_eq!(
            example_command(&root(), "p", "digest --json -- cargo test"),
            None
        );
    }

    // frob:tests crates/gob-cli/src/next_command.rs::example_command
    #[test]
    fn an_unknown_verb_flag_or_short_flag_is_no_command() {
        assert_eq!(example_command(&root(), "p", "nope"), None);
        assert_eq!(example_command(&root(), "p", "ticket show --nope"), None);
        assert_eq!(example_command(&root(), "p", "ticket show -e"), None);
    }

    // frob:tests crates/gob-cli/src/next_command.rs::close_enough
    #[test]
    fn a_typo_is_close_and_a_different_verb_is_not() {
        assert!(close_enough("chekc", "check"));
        assert!(close_enough("pu", "put"));
        assert!(close_enough("tickets", "ticket"));
        assert!(!close_enough("next", "export"));
    }

    fn body(requires_human: bool) -> EnvelopeError {
        EnvelopeError {
            code: "E-X".to_owned(),
            message: "m".to_owned(),
            message_origin: gob_diagnostics::TextOrigin::Host,
            remedy: None,
            next_command: None,
            example: None,
            retryable: false,
            requires_human,
        }
    }

    fn crumbs() -> FailureCrumbs {
        FailureCrumbs {
            fallback: Some(RemedyCommand::new("p", "next")),
            example: Some(Example {
                text: "p ticket show <ticket>".to_owned(),
                command: Some(RemedyCommand::new("p", "ticket show").arg("<ticket>")),
            }),
        }
    }

    // frob:tests crates/gob-cli/src/next_command.rs::fill
    #[test]
    fn a_usage_error_takes_the_example() {
        let mut usage = body(false);
        fill(&mut usage, true, &crumbs());
        assert_eq!(usage.example.as_deref(), Some("p ticket show <ticket>"));
        assert_eq!(
            usage.next_command.map(|c| c.render()).as_deref(),
            Some("p ticket show <ticket>")
        );
    }

    // frob:tests crates/gob-cli/src/next_command.rs::fill
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[test]
    fn any_other_error_takes_the_fallback() {
        let mut other = body(false);
        fill(&mut other, false, &crumbs());
        assert_eq!(other.example, None);
        assert_eq!(
            other.next_command.map(|c| c.verb_path()).as_deref(),
            Some("next")
        );
    }

    // frob:tests crates/gob-cli/src/next_command.rs::fill
    #[test]
    fn a_step_for_a_person_gets_no_fill_in() {
        let mut human = body(true);
        fill(&mut human, false, &crumbs());
        assert_eq!(human.next_command, None);
    }
}
