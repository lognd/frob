//! The commands of a `run:` script, read through gob-symbols' `shell_script` (plain data, no
//! tree-sitter node reaches this crate).

// frob:ticket 01M9YGV1WZ9A10JTQSY01XZ34S

use gob_symbols::shell_script;
pub(crate) use gob_symbols::{ShellEnv as Env, ShellFlow as Flow};

/// What reading one script found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Script {
    /// Every simple command as its words (program first), in source order, nested ones after the
    /// command that holds them.
    pub commands: Vec<Vec<String>>,
    /// Every place the output of some commands is read by another command: a pipe stage into the
    /// next, or a `$( )`, backtick or `<( )` substitution into the command that holds it.
    pub flows: Vec<Flow>,
    /// True when a heredoc opened and the script ended before its delimiter.
    pub open_heredoc: bool,
    /// False when the grammar could not produce a tree (too large or too deeply nested), so
    /// `commands` is empty and the script was not read; callers report that, never treat it as clean.
    pub parsed: bool,
}

// frob:ticket 01M9YGV1WZ9A10JTQSY01XZ34S
/// Parse `script` and list its commands; `env` supplies literal values for `$NAME`.
pub(crate) fn parse_script(script: &str, env: &Env) -> Script {
    match shell_script(script, env) {
        Ok(s) => Script {
            commands: s.commands,
            flows: s.flows,
            open_heredoc: s.open_heredoc,
            parsed: true,
        },
        Err(reason) => {
            tracing::warn!(?reason, "run script not parsed");
            Script::default()
        }
    }
}
