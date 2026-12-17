//! Run the `sh` fences of a tutorial topic in process, so a page is proven by the real tool.
//!
//! A fence line is `<product> args...` with an optional trailing `# exit N` (default `# exit 0`).
//! Any other line is refused: a tutorial example is a product command, nothing else.
// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use std::path::Path;

use crate::{Cli, run_for_test};

/// Split a command line into arguments: whitespace separates, double or single quotes group.
fn split_args(line: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for c in line.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => {
                quote = Some(c);
                started = true;
            }
            (None, c) if c.is_whitespace() => {
                if started || !cur.is_empty() {
                    args.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            (_, c) => cur.push(c),
        }
    }
    if started || !cur.is_empty() {
        args.push(cur);
    }
    args
}

/// The line without its trailing `# exit N`, and the expected code.
fn expected_exit(line: &str) -> Result<(&str, i32), String> {
    match line.rsplit_once("# exit ") {
        Some((command, code)) => code
            .trim()
            .parse::<i32>()
            .map(|n| (command.trim_end(), n))
            .map_err(|_| format!("`# exit {code}` is not a number")),
        None => Ok((line, 0)),
    }
}

/// Run every command line of `source` against `cli` in `cwd`; returns how many ran.
///
/// # Errors
/// A message naming the first line that is not a `product` command, or whose exit code was not
/// the expected one (with its output).
pub fn run_commands(cli: &Cli, product: &str, source: &str, cwd: &Path) -> Result<usize, String> {
    let prefix = format!("{product} ");
    let mut ran = 0;
    for line in source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let (command, want) = expected_exit(line)?;
        let Some(rest) = command.strip_prefix(&prefix) else {
            return Err(format!(
                "`{line}`: an example line is a `{product}` command"
            ));
        };
        let args = split_args(rest);
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let (code, stdout, stderr) = run_for_test(cli, &refs, cwd);
        if code != want {
            return Err(format!(
                "`{line}` exited {code}, wanted {want}\n{stdout}{stderr}"
            ));
        }
        ran += 1;
    }
    Ok(ran)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-cli/src/tutorial_run.rs::split_args
    #[test]
    fn quotes_group_and_empty_quotes_stay() {
        assert_eq!(split_args("a \"b c\" '' d"), ["a", "b c", "", "d"]);
    }

    // frob:tests crates/gob-cli/src/tutorial_run.rs::expected_exit
    #[test]
    fn the_exit_marker_is_split_off() {
        assert_eq!(expected_exit("x check # exit 1"), Ok(("x check", 1)));
        assert_eq!(expected_exit("x check"), Ok(("x check", 0)));
    }
}
