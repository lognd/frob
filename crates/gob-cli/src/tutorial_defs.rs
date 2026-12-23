//! The definitions a tutorial topic depends on, and the digest lock d compares (docs/design/shared/tutorial.md 4a).
//!
//! A topic names commands, flags and rule ids. Each has a definition that someone can change while
//! the name stays: a command's help, a flag's help or default, a rule page. Those definitions are
//! digested here, and a topic records the digest of the ones it uses in its `defs:` frontmatter, so
//! touching a word fails the topic until it is read again and the line is updated.
// frob:ticket 01MA2PVZP3VY5YXE45S4QGXNXK

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::Cli;
use crate::tutorial_page::sha256_hex;

/// Hex characters of a `defs:` value.
pub const DEFS_LEN: usize = 16;

fn styled(text: Option<&clap::builder::StyledStr>) -> String {
    text.map(ToString::to_string).unwrap_or_default()
}

fn arg_text(arg: &clap::Arg) -> String {
    let mut out = format!(
        "{}|{}|{}|{}",
        styled(arg.get_help()),
        styled(arg.get_long_help()),
        arg.is_required_set(),
        arg.get_num_args().is_some_and(|r| r.takes_values())
    );
    for v in arg.get_default_values() {
        write!(
            out,
            "|default={}",
            gob_path::Shown::of(std::path::Path::new(v))
        )
        .ok();
    }
    for v in arg.get_possible_values() {
        write!(out, "|value={}", v.get_name()).ok();
    }
    out
}

fn cmd_text(cmd: &clap::Command) -> String {
    format!(
        "{}|{}|{}|{}",
        styled(cmd.get_about()),
        styled(cmd.get_long_about()),
        styled(cmd.get_after_help()),
        styled(cmd.get_after_long_help())
    )
}

/// Definition text of every verb (`cmd:PATH`) and long flag (`flag:PATH --name`, global ones as
/// `flag:--name`) of `cli`.
pub fn cli_definitions(cli: &Cli) -> BTreeMap<String, String> {
    let root = cli.build(false);
    let mut out = BTreeMap::new();
    for arg in root.get_arguments() {
        if let Some(long) = arg.get_long() {
            out.insert(format!("flag:--{long}"), arg_text(arg));
        }
    }
    let mut stack: Vec<(String, &clap::Command)> = vec![(String::new(), &root)];
    while let Some((path, cmd)) = stack.pop() {
        if !path.is_empty() {
            out.insert(format!("cmd:{path}"), cmd_text(cmd));
            for arg in cmd.get_arguments() {
                if let Some(long) = arg.get_long() {
                    out.insert(format!("flag:{path} --{long}"), arg_text(arg));
                }
            }
        }
        for sub in cmd.get_subcommands() {
            let next = if path.is_empty() {
                sub.get_name().to_owned()
            } else {
                format!("{path} {}", sub.get_name())
            };
            stack.push((next, sub));
        }
    }
    out
}

/// The definition of the used name `key` (`cmd:`, `flag:` or `rule:`), when it has one.
///
/// A flag a verb inherits from the root resolves to the root's definition.
pub fn lookup<'a>(defs: &'a BTreeMap<String, String>, key: &str) -> Option<&'a String> {
    if let Some(found) = defs.get(key) {
        return Some(found);
    }
    let flag = key.strip_prefix("flag:")?;
    let name = flag.rsplit_once(' ').map_or(flag, |(_, n)| n);
    defs.get(&format!("flag:{name}")).or_else(|| {
        defs.iter()
            .find(|(k, _)| k.starts_with("flag:") && k.ends_with(&format!(" {name}")))
            .map(|(_, v)| v)
    })
}

/// The `defs:` value for a topic that uses `keys`: the first [`DEFS_LEN`] hex characters of the
/// sha256 over each used name and its definition, sorted. `planned:` and `word:` names have no
/// definition and are left out (a word's existence is lock b).
pub fn defs_digest<'a>(
    defs: &BTreeMap<String, String>,
    keys: impl IntoIterator<Item = &'a String>,
) -> String {
    let mut lines: Vec<String> = keys
        .into_iter()
        .filter_map(|k| lookup(defs, k).map(|d| format!("{k}\n{d}\n")))
        .collect();
    lines.sort();
    sha256_hex(&lines.concat())[..DEFS_LEN].to_owned()
}
