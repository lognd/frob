//! `frob init --agent`: the project Claude Code settings, the agent block in `AGENTS.md` and
//! `CLAUDE.md`, and the step that follows (slice DS10 of docs/design/shared/discoverability.md).

// frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC
// frob:ticket 01MA5Z14BW21CHE88V079BX05T

use std::path::Path;

use gob_cli::CliError;
use gob_diagnostics::RemedyCommand;

use super::{BARE_PROGRAM, Step, exe_for_shell, is_running_frob, resolve_program, running_exe};
use crate::agent::Emitter;
use crate::agent::project::McpServer;
use crate::agent::{block, claude::Claude, project};
use crate::agent_cmd::agent_refusal;

/// What `--agent` touched: the project settings file and one step per agent block file.
pub(super) struct AgentSetup {
    /// `.claude/settings.json`.
    pub(super) settings: Step,
    /// `AGENTS.md` and `CLAUDE.md`, in [`block::FILES`] order.
    pub(super) files: Vec<Step>,
}

/// The program the MCP server entry starts: bare `frob` when `PATH` finds the running frob, else its absolute path.
fn mcp_program() -> Result<String, CliError> {
    let exe = running_exe()?;
    Ok(match resolve_program(BARE_PROGRAM) {
        Some(p) if is_running_frob(&p, &exe) => BARE_PROGRAM.to_owned(),
        found => {
            tracing::info!(
                on_path = found.is_some(),
                "frob on PATH is not this one; MCP command is absolute"
            );
            exe_for_shell(&exe)
        }
    })
}

/// The sibling products `init --agent` registers as MCP servers when the repository uses them.
const SIBLINGS: [&str; 2] = ["grimble", "crunk"];

/// True when `a` and `b` name the same file once canonical.
fn same_file(a: &Path, b: &Path) -> bool {
    let canon = |p: &Path| gob_exec::canonical(p).unwrap_or_else(|_| p.to_path_buf());
    canon(a) == canon(b)
}

/// The program that starts sibling `name`, by frob's own rule: the copy frob would spawn
/// (beside it first, then on `PATH`), bare when `PATH` finds that same copy, else its absolute
/// path; `None` when there is none, so no entry points at a missing program.
fn sibling_program(name: &str) -> Option<String> {
    let found = gob_exec::find_sibling(name)
        .inspect_err(
            |e| tracing::info!(name, error = %e, "sibling not found; MCP server not registered"),
        )
        .ok()?;
    let bare = resolve_program(name).is_some_and(|p| same_file(&p, &found.path));
    Some(if bare {
        name.to_owned()
    } else {
        exe_for_shell(&found.path)
    })
}

/// The MCP servers to register under `root`: frob, then each sibling the repository uses
/// (`grimble` with a model, `crunk` with `crunk.toml`), as frob check decides it.
fn mcp_servers(root: &Path) -> Result<Vec<McpServer>, CliError> {
    let mut servers = vec![McpServer {
        name: BARE_PROGRAM.to_owned(),
        program: mcp_program()?,
    }];
    let used = SIBLINGS
        .into_iter()
        .filter(|name| frob_check::sibling_configured(root, name));
    for name in used {
        if let Some(program) = sibling_program(name) {
            servers.push(McpServer {
                name: name.to_owned(),
                program,
            });
        }
    }
    Ok(servers)
}

/// A step for `root/rel`.
fn step(root: &Path, rel: &str, changed: bool) -> Step {
    Step {
        target: gob_path::forward_slashes(&root.join(rel)),
        changed,
    }
}

/// Write the project settings and the agent block files under `root` (or say what would change).
///
/// # Errors
/// The agent refusal for a settings file that is not valid JSON or has the wrong shape, or an agent
/// file whose block is unclosed; each such file is left untouched.
pub(super) fn ensure(root: &Path, dry_run: bool) -> Result<AgentSetup, CliError> {
    let servers = mcp_servers(root)?;
    let changed =
        project::configure_servers(root, &servers, dry_run).map_err(|e| agent_refusal(&e))?;
    let settings = step(root, project::PROJECT_SETTINGS, changed);
    let files = block::FILES
        .iter()
        .map(|f| {
            block::write(root, f, dry_run)
                .map(|changed| step(root, f, changed))
                .map_err(|e| agent_refusal(&e))
        })
        .collect::<Result<_, _>>()?;
    Ok(AgentSetup { settings, files })
}

/// True when Claude Code's user settings already register every native `frob agent hook` handler.
fn hooks_installed() -> bool {
    let Some(home) = Claude.default_home() else {
        return false;
    };
    Claude
        .install_native(&home, true)
        .is_ok_and(|report| !report.changed)
}

/// The step after `init --agent`: install the session hooks when they are missing, else the gate.
pub(super) fn next_command() -> RemedyCommand {
    if hooks_installed() {
        crate::next_steps::after_init()
    } else {
        RemedyCommand::new("frob", "agent install")
    }
}
