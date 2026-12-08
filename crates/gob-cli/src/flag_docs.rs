//! The documented flags of every verb, read off the clap tree, for the generated CLI reference.

use std::collections::BTreeMap;

use crate::cli::Cli;

/// One flag as the reference page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagDoc {
    /// The long name, without the leading dashes.
    pub long: String,
    /// The one-letter alias, when the flag has one.
    pub short: Option<char>,
    /// The value placeholder (`DIR`), `None` for a switch.
    pub value: Option<String>,
    /// The first line of the flag's help text.
    pub help: String,
}

/// Every flag of a product: the global ones, and the ones each verb adds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlagDocs {
    /// Flags every verb accepts.
    pub globals: Vec<FlagDoc>,
    /// Verb path (`config show`) to the flags that verb declares itself, sorted by name.
    pub verbs: BTreeMap<String, Vec<FlagDoc>>,
}

// frob:ticket 01M9BEDR1XAM9A0R53M03EKZKX
/// The documentation of one clap argument, or `None` for an argument with no long name or a hidden one.
fn flag_doc(arg: &clap::Arg) -> Option<FlagDoc> {
    if arg.is_hide_set() {
        return None;
    }
    let long = arg.get_long()?.to_owned();
    let value = if arg.get_action().takes_values() {
        let names = arg.get_value_names()?;
        Some(
            names
                .iter()
                .map(|n| n.as_str().to_owned())
                .collect::<Vec<_>>()
                .join(" "),
        )
    } else {
        None
    };
    let help = arg
        .get_help()
        .map(ToString::to_string)
        .and_then(|h| h.lines().next().map(str::to_owned))
        .unwrap_or_default();
    Some(FlagDoc {
        long,
        short: arg.get_short(),
        value,
        help,
    })
}

// frob:ticket 01M9BEDR1XAM9A0R53M03EKZKX
/// The documented flags of `cmd` itself (propagated globals excluded), sorted by long name.
fn own_flags(cmd: &clap::Command, globals: &[FlagDoc]) -> Vec<FlagDoc> {
    let mut out: Vec<FlagDoc> = cmd
        .get_arguments()
        .filter_map(flag_doc)
        .filter(|f| !globals.iter().any(|g| g.long == f.long))
        .collect();
    out.sort_by(|a, b| a.long.cmp(&b.long));
    out
}

impl Cli {
    // frob:ticket 01M9BEDR1XAM9A0R53M03EKZKX
    /// The flags of every live verb, for the generated reference: hidden verbs and flags are left out.
    pub fn flag_docs(&self) -> FlagDocs {
        let root = self.build(false);
        let mut globals: Vec<FlagDoc> = root.get_arguments().filter_map(flag_doc).collect();
        globals.sort_by(|a, b| a.long.cmp(&b.long));
        let mut verbs = BTreeMap::new();
        let mut stack: Vec<(String, &clap::Command)> = vec![(String::new(), &root)];
        while let Some((path, cmd)) = stack.pop() {
            let subs: Vec<_> = cmd.get_subcommands().filter(|s| !s.is_hide_set()).collect();
            if subs.is_empty() && !path.is_empty() {
                verbs.insert(path, own_flags(cmd, &globals));
                continue;
            }
            for sub in subs {
                let next = if path.is_empty() {
                    sub.get_name().to_owned()
                } else {
                    format!("{path} {}", sub.get_name())
                };
                stack.push((next, sub));
            }
        }
        FlagDocs { globals, verbs }
    }
}
