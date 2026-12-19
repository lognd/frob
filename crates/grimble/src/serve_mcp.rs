//! `grimble serve`: the read-only MCP server, taken before the generic root.
//!
//! The generic `serve` verb of `gob-cli` would offer every read verb; grimble overrides it here
//! with [`crate::serve_tools::launch`], its three model tools. The session is stdio, launched by
//! the harness: a token is required only when the harness set `GOB_SERVE_TOKEN`, since stdin and
//! stdout are a private pipe to it (a network transport keeps D29's mandatory token). Every
//! spelling of the verb is taken: `serve` and any global flag (`--cwd DIR`, `--json`, ...) ahead
//! of the verb. Only `serve --schema` and `serve --help` fall through to the generic root, which
//! prints and never serves.

// frob:ticket 01M3Z714XYJEHXHNWXKVXAYFQJ
// frob:ticket 01M8MR0JWR5J3HAR4YVGCTCC5T

use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Global flags that take the next argument as their value.
const VALUE_FLAGS: &[&str] = &["--format", "--color", "--cwd"];

/// The first word of `args` that is not a global flag or a flag value, if any.
fn first_word<S: AsRef<OsStr>>(args: &[S]) -> Option<&OsStr> {
    let mut it = args.iter().map(AsRef::as_ref);
    while let Some(a) = it.next() {
        if VALUE_FLAGS.iter().any(|f| a == *f) {
            it.next();
        } else if !a.as_encoded_bytes().starts_with(b"-") {
            return Some(a);
        }
    }
    None
}

/// True when `args` (without the program name) ask for the `serve` verb that would run the
/// server: the verb word comes first (after global flags) and the call is not `--schema`/`--help`.
pub fn requested<S: AsRef<OsStr>>(args: &[S]) -> bool {
    first_word(args).is_some_and(|w| w == "serve")
        && !args
            .iter()
            .any(|a| a.as_ref() == "--schema" || a.as_ref() == "--help" || a.as_ref() == "-h")
}

/// The directory `--cwd` names (last one wins, `--cwd DIR` and `--cwd=DIR`).
///
/// # Errors
///
/// A missing value, or a value after `--cwd=` that is not valid UTF-8; the caller must refuse to
/// serve rather than serve the wrong directory.
pub fn cwd_of<S: AsRef<OsStr>>(args: &[S]) -> Result<Option<PathBuf>, String> {
    let mut found: Option<PathBuf> = None;
    let mut it = args.iter().map(AsRef::as_ref);
    while let Some(a) = it.next() {
        if a == "--cwd" {
            let value = it.next().ok_or("--cwd needs a directory")?;
            found = Some(PathBuf::from(value));
        } else if let Some(rest) = a.as_encoded_bytes().strip_prefix(b"--cwd=") {
            let text = std::str::from_utf8(rest).map_err(|_| "--cwd is not valid UTF-8")?;
            found = Some(PathBuf::from(text));
        }
    }
    Ok(found)
}

/// Run the token-gated MCP server on stdio rooted at `--cwd` or the working directory; the exit code.
pub fn run() -> i32 {
    let args = process_args();
    let cwd = match cwd_of(&args) {
        Ok(cwd) => cwd,
        Err(e) => {
            tracing::error!(error = %e, "serve: bad --cwd");
            return 2;
        }
    };
    let root = match std::env::current_dir() {
        Ok(base) => cwd.map_or_else(|| base.clone(), |c| base.join(c)),
        Err(e) => {
            tracing::error!(error = %e, "serve: no working directory");
            return 1;
        }
    };
    serve_at(&root)
}

/// The token the harness chose in `GOB_SERVE_TOKEN`; `None` only when the variable is unset.
///
/// # Errors
///
/// A value that is not valid UTF-8, or is set but empty: the caller refuses to serve rather than
/// silently drop the token and serve tokenless. The text says how to fix it.
// frob:ticket 01MA5Z14BW21CHE88V079BX05T
// frob:ticket 01MA6VZ6TP348W9FBQP9ATNHTF
pub fn env_token(value: Option<&OsStr>) -> Result<Option<gob_serve::Token>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let text = std::str::from_utf8(value.as_encoded_bytes())
        .map_err(|_| format!("{} is not valid UTF-8", gob_serve::TOKEN_ENV))?;
    gob_serve::Token::from_value(text).map(Some).ok_or_else(|| {
        format!(
            "{} is set but empty; refusing to serve tokenless. Next: unset {0} to serve on a \
             private stdio pipe, or set it to a non-empty token",
            gob_serve::TOKEN_ENV
        )
    })
}

/// Serve the repository at `root` over stdio.
// frob:ticket 01M97P02WW0FD677P1HENMXPA7
// frob:ticket 01MA6VZ6TP348W9FBQP9ATNHTF
fn serve_at(root: &Path) -> i32 {
    let token = match env_token(std::env::var_os(gob_serve::TOKEN_ENV).as_deref()) {
        Ok(token) => token,
        Err(e) => {
            tracing::error!(error = %e, "serve: bad token variable");
            // frob:defer LOG001 because="stderr is handed to the MCP transport" ticket=01M79PWQP03T5YH7QVM72KW077
            let mut stderr = io::stderr().lock();
            // A failed write to stderr leaves nothing more to report; the exit code still refuses.
            writeln!(stderr, "grimble serve: {e}").ok();
            return 2;
        }
    };
    // frob:defer LOG001 because="stderr is handed to the MCP transport" ticket=01M79PWQP03T5YH7QVM72KW077
    let mut stderr = io::stderr().lock();
    match crate::serve_tools::launch(root, token, &mut stderr) {
        Ok(()) => 0,
        Err(e) => {
            tracing::error!(error = %e, "serve: transport failed");
            1
        }
    }
}

/// The process arguments after the program name.
pub fn process_args() -> Vec<std::ffi::OsString> {
    std::env::args_os().skip(1).collect()
}
