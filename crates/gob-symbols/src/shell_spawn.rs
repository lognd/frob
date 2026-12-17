//! What a spawned shell runs: the script of `bash -c SCRIPT`, `pwsh -Command SCRIPT`,
//! `cmd /c SCRIPT` and kin, read from the words of the spawn (ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ).
//!
//! A spawn of a shell carries the effects of the script it runs. [`classify`] says, from the
//! program and its argument words (`None` for a word built at run time), which of three things
//! the spawn is:
//!
//! - [`Spawned::Plain`]: no script from a string (a script file, an interactive shell, no shell);
//! - [`Spawned::Script`]: a POSIX shell script known in full, which the caller scans for uses;
//! - [`Spawned::PsScript`]: a PowerShell `-Command` script known in full, which the caller scans
//!   with the PowerShell scanner (ticket 01MA0EK0F7MTRYY6PHKJJFRS14);
//! - [`Spawned::CmdScript`]: a `cmd /c` script known in full, which the caller scans with the
//!   batch scanner (ticket 01MA1338J7JJFF79BJ63K9ATQF);
//! - [`Spawned::Poison`]: a script the analysis cannot read, with the cause and the reason. It is
//!   never silent: the shell scanner emits it as a [`POISON_ARBITRARY`] or [`POISON_OPAQUE`] use
//!   beside the spawn, and the capability pass reports it.
//!
//! Fail-closed reasons: a script body built at run time, an option word built at run time before
//! the script flag, PowerShell `-EncodedCommand`, `Invoke-Expression` / `iex`, a PowerShell script
//! read from standard input, a shell the scanner does not read (`fish -c`), a script that does
//! not parse (a `cmd /c` script the batch reader cannot follow included), and nesting deeper than
//! [`MAX_SPAWN_DEPTH`] layers.

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ

use gob_languages::{Language, ParseLimits, ParseResult, parse};

/// How many nested shell layers are scanned; one more is arbitrary execution.
pub const MAX_SPAWN_DEPTH: usize = 4;

/// The path a spawn whose script runs code the analysis cannot see is emitted under.
pub const POISON_ARBITRARY: &str = "unbounded-effect/arbitrary-execution";

/// The path a spawn whose script flag hides behind a value is emitted under.
pub const POISON_OPAQUE: &str = "unbounded-effect/opaque-value";

/// POSIX shells whose `-c` script the shell scanner reads.
pub const POSIX_SHELLS: &[&str] = &["bash", "sh", "zsh", "dash", "ksh", "ash", "mksh"];

/// Shells that take a `-c` script the scanner does not read.
const OTHER_SHELLS: &[&str] = &[
    "fish", "csh", "tcsh", "yash", "nu", "xonsh", "elvish", "rc", "es", "busybox",
];

/// PowerShell program names, compared without `.exe` and case.
const POWERSHELLS: &[&str] = &["pwsh", "powershell"];

/// PowerShell parameters that take a value as the next word.
const PS_VALUE_FLAGS: &[&str] = &[
    "executionpolicy",
    "workingdirectory",
    "configurationname",
    "configurationfile",
    "custompipename",
    "outputformat",
    "inputformat",
    "windowstyle",
    "settingsfile",
    "version",
    "psconsolefile",
];

/// Which unbounded cause a poisoned spawn has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Poison {
    /// The script runs code the analysis cannot see.
    Arbitrary,
    /// An option word is a value, so whether a script runs at all is not known.
    Opaque,
}

impl Poison {
    /// The path the shell scanner emits the poison under.
    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Poison::Arbitrary => POISON_ARBITRARY,
            Poison::Opaque => POISON_OPAQUE,
        }
    }
}

/// What a spawn of `program args..` runs from a string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spawned {
    /// No script from a string.
    Plain,
    /// A POSIX shell script known in full.
    Script(String),
    /// A PowerShell script known in full.
    PsScript(String),
    /// A `cmd /c` batch script known in full (ticket 01MA1338J7JJFF79BJ63K9ATQF).
    CmdScript(String),
    /// A script the analysis cannot read, and why.
    Poison(Poison, String),
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The program name a spawn runs, without directory, `.exe` and case.
#[must_use]
pub fn base_name(program: &str) -> String {
    let base = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let lower = base.to_ascii_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_owned()
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// What the spawn of `program` with `args` runs from a string. `None` is a word built at run time.
#[must_use]
pub fn classify(program: &str, args: &[Option<String>]) -> Spawned {
    let base = base_name(program);
    if POSIX_SHELLS.contains(&base.as_str()) || OTHER_SHELLS.contains(&base.as_str()) {
        posix_like(&base, args)
    } else if POWERSHELLS.contains(&base.as_str()) {
        powershell(&base, args)
    } else if base == "cmd" {
        cmd(args)
    } else {
        Spawned::Plain
    }
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The `-c` script of a shell with POSIX options; a known shell's is returned for scanning.
fn posix_like(base: &str, args: &[Option<String>]) -> Spawned {
    let mut dynamic = false;
    let mut i = 0;
    while let Some(w) = args.get(i) {
        let Some(flag) = w.as_deref() else {
            dynamic = true;
            i += 1;
            continue;
        };
        if flag == "--" || flag.len() < 2 || !flag.starts_with(['-', '+']) {
            return Spawned::Plain;
        }
        if flag.starts_with('-') && !flag.starts_with("--") && flag[1..].contains('c') {
            if dynamic {
                return Spawned::Poison(
                    Poison::Opaque,
                    format!("a {base} option built at run time stands before -c"),
                );
            }
            return script_operand(base, args, script_after_options(args, i + 1));
        }
        i += option_width(flag);
    }
    if dynamic {
        // a value may be `-c` followed by the script itself
        return Spawned::Poison(
            Poison::Opaque,
            format!("a {base} argument built at run time may be a -c script"),
        );
    }
    Spawned::Plain
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The words an option takes, itself included (`-o NAME` takes two).
fn option_width(flag: &str) -> usize {
    if matches!(flag, "-o" | "+o" | "-O" | "+O") {
        2
    } else {
        1
    }
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The index of the script word from `from` on, past further options and a `--`.
fn script_after_options(args: &[Option<String>], from: usize) -> usize {
    let mut at = from;
    while let Some(Some(flag)) = args.get(at) {
        if flag == "--" {
            return at + 1;
        }
        if flag.len() < 2 || !flag.starts_with(['-', '+']) {
            break;
        }
        at += option_width(flag);
    }
    at
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The script word at `at` of a `-c` shell.
fn script_operand(base: &str, args: &[Option<String>], at: usize) -> Spawned {
    match args.get(at) {
        None => Spawned::Plain,
        Some(None) => Spawned::Poison(
            Poison::Arbitrary,
            format!("a {base} -c script built at run time"),
        ),
        Some(Some(_)) if OTHER_SHELLS.contains(&base) => Spawned::Poison(
            Poison::Arbitrary,
            format!("a {base} -c script, a shell the capability scanner does not read"),
        ),
        Some(Some(script)) => Spawned::Script(script.clone()),
    }
}

/// A PowerShell parameter word as the shell reads it.
enum PsFlag {
    /// `-Command`: the rest of the words are the script.
    Command,
    /// `-EncodedCommand`: a base64 script.
    Encoded,
    /// `-File`: a script file; nothing from a string.
    File,
    /// A parameter taking the next word.
    Value,
    /// A switch.
    Switch,
    /// Not a parameter: the first positional word.
    Positional,
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// What a PowerShell argument word is; parameters match by unambiguous prefix, ignoring case.
fn ps_flag(word: &str) -> PsFlag {
    let Some(name) = word.strip_prefix(['-', '/']) else {
        return PsFlag::Positional;
    };
    let name = name.to_ascii_lowercase();
    if name.is_empty() {
        return PsFlag::Positional;
    }
    if name.starts_with("ex") || name.starts_with("ea") {
        return PsFlag::Value;
    }
    if name.starts_with('e') {
        return PsFlag::Encoded;
    }
    if "command".starts_with(&name) {
        return PsFlag::Command;
    }
    if "file".starts_with(&name) {
        return PsFlag::File;
    }
    if PS_VALUE_FLAGS.iter().any(|f| f.starts_with(&name)) {
        return PsFlag::Value;
    }
    PsFlag::Switch
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The script a PowerShell spawn runs: a literal `-Command` script for the PowerShell scanner, or
/// arbitrary execution with the most specific reason.
fn powershell(base: &str, args: &[Option<String>]) -> Spawned {
    let mut i = 0;
    while let Some(w) = args.get(i) {
        let Some(word) = w.as_deref() else {
            return Spawned::Poison(
                Poison::Arbitrary,
                format!("a {base} argument built at run time may be a script"),
            );
        };
        match ps_flag(word) {
            PsFlag::Command => return ps_script(base, &args[i + 1..]),
            PsFlag::Encoded => {
                return Spawned::Poison(
                    Poison::Arbitrary,
                    format!("a {base} -EncodedCommand script"),
                );
            }
            PsFlag::Value => i += 2,
            PsFlag::Switch => i += 1,
            // `powershell` runs a positional script; `pwsh` takes it as a file
            PsFlag::Positional if base == "powershell" => return ps_script(base, &args[i..]),
            PsFlag::File | PsFlag::Positional => return Spawned::Plain,
        }
    }
    Spawned::Plain
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
/// The PowerShell `-Command` script made of `words`: returned for the PowerShell scanner when it
/// is literal and parses, else the poison naming why it cannot be read.
fn ps_script(base: &str, words: &[Option<String>]) -> Spawned {
    let Some(parts) = words.iter().cloned().collect::<Option<Vec<String>>>() else {
        return Spawned::Poison(
            Poison::Arbitrary,
            format!("a {base} -Command script built at run time"),
        );
    };
    let script = parts.join(" ");
    let reason = if script.trim() == "-" {
        "a {base} -Command script read from standard input"
    } else if invokes_expression(&script) {
        "Invoke-Expression in a {base} -Command script"
    } else if !powershell_parses(&script) {
        "a {base} -Command script that does not parse"
    } else {
        return Spawned::PsScript(script);
    };
    Spawned::Poison(Poison::Arbitrary, reason.replace("{base}", base))
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// True when a PowerShell script names `Invoke-Expression` or its alias `iex`.
fn invokes_expression(script: &str) -> bool {
    script
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .any(|w| w.eq_ignore_ascii_case("iex") || w.eq_ignore_ascii_case("invoke-expression"))
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// True when `script` parses as PowerShell with no error node.
fn powershell_parses(script: &str) -> bool {
    match parse(Language::PowerShell, script, &ParseLimits::default()) {
        ParseResult::Parsed(tree) => !tree.root().has_error(),
        ParseResult::Unresolved(_) => false,
    }
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The script of a `cmd /c`, `/k` or `/r`: returned for the batch scanner when it is literal,
/// else the poison naming why it cannot be read.
fn cmd(args: &[Option<String>]) -> Spawned {
    for (i, w) in args.iter().enumerate() {
        let Some(word) = w.as_deref() else {
            return Spawned::Poison(
                Poison::Arbitrary,
                "a cmd argument built at run time may be a /c script".to_owned(),
            );
        };
        let lower = word.to_ascii_lowercase();
        if lower == "/c" || lower == "/k" || lower == "/r" {
            return cmd_script(&args[i + 1..]);
        }
        if !lower.starts_with('/') {
            return Spawned::Plain;
        }
    }
    Spawned::Plain
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The `cmd /c` script made of `words`: one pair of quotes around the whole of it is dropped,
/// as cmd.exe does. Parsing is left to the batch scanner, which names a script it cannot read.
fn cmd_script(words: &[Option<String>]) -> Spawned {
    let Some(parts) = words.iter().cloned().collect::<Option<Vec<String>>>() else {
        return Spawned::Poison(
            Poison::Arbitrary,
            "a cmd /c script built at run time".to_owned(),
        );
    };
    let script = parts.join(" ");
    let trimmed = script.trim();
    let inner = trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(trimmed);
    Spawned::CmdScript(inner.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(ws: &[&str]) -> Vec<Option<String>> {
        ws.iter()
            .map(|w| (*w != "$").then(|| (*w).to_owned()))
            .collect()
    }

    fn reason(program: &str, ws: &[&str]) -> (Poison, String) {
        match classify(program, &words(ws)) {
            Spawned::Poison(p, r) => (p, r),
            other => panic!("{program} {ws:?}: {other:?}"),
        }
    }

    #[test]
    fn a_literal_dash_c_script_is_returned() {
        let s = Spawned::Script("curl x".to_owned());
        assert_eq!(classify("bash", &words(&["-c", "curl x"])), s);
        assert_eq!(classify("/bin/sh", &words(&["-ec", "curl x"])), s);
        assert_eq!(classify("bash", &words(&["-c", "--", "curl x"])), s);
        assert_eq!(
            classify("bash", &words(&["-o", "pipefail", "-c", "curl x"])),
            s
        );
        assert_eq!(classify("bash", &words(&["x.sh"])), Spawned::Plain);
        assert_eq!(classify("curl", &words(&["-c", "x"])), Spawned::Plain);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn a_posix_script_built_at_run_time_is_named() {
        let (p, r) = reason("bash", &["-c", "$"]);
        assert_eq!(
            (p, r.as_str()),
            (Poison::Arbitrary, "a bash -c script built at run time")
        );
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn a_posix_option_built_at_run_time_before_dash_c_is_named() {
        let (p, r) = reason("sh", &["$", "-c", "ls"]);
        assert_eq!(p, Poison::Opaque);
        assert!(r.contains("option built at run time"), "{r}");
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn a_posix_argument_built_at_run_time_that_may_be_dash_c_is_named() {
        let (p, r) = reason("bash", &["$"]);
        assert_eq!(p, Poison::Opaque);
        assert!(r.contains("may be a -c script"), "{r}");
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn a_shell_the_scanner_does_not_read_is_named() {
        let (p, r) = reason("fish", &["-c", "ls"]);
        assert_eq!(p, Poison::Arbitrary);
        assert!(r.contains("does not read"), "{r}");
    }

    #[test]
    fn each_powershell_reason_is_named() {
        let cases: &[(&str, &[&str], &str)] = &[
            ("powershell.exe", &["-c", "iex $x"], "Invoke-Expression"),
            (
                "pwsh",
                &["-Command", "Invoke-Expression 'x'"],
                "Invoke-Expression",
            ),
            ("pwsh", &["-EncodedCommand", "SQBFAFgA"], "-EncodedCommand"),
            ("pwsh", &["-enc", "SQBFAFgA"], "-EncodedCommand"),
            ("pwsh", &["-Command", "$"], "built at run time"),
            ("pwsh", &["$"], "built at run time"),
            ("pwsh", &["-Command", "if ("], "does not parse"),
            ("pwsh", &["-Command", "-"], "standard input"),
        ];
        for (program, ws, want) in cases {
            let (p, r) = reason(program, ws);
            assert_eq!(p, Poison::Arbitrary, "{program} {ws:?}");
            assert!(r.contains(want), "{program} {ws:?}: {r}");
        }
        assert_eq!(
            classify("pwsh", &words(&["-File", "a.ps1"])),
            Spawned::Plain
        );
        assert_eq!(classify("pwsh", &words(&["a.ps1"])), Spawned::Plain);
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    #[test]
    fn a_literal_powershell_script_is_returned_for_the_scanner() {
        let s = Spawned::PsScript("Get-Item x".to_owned());
        assert_eq!(
            classify("pwsh", &words(&["-NoProfile", "-Command", "Get-Item x"])),
            s
        );
        assert_eq!(
            classify(
                "powershell",
                &words(&["-ExecutionPolicy", "Bypass", "Get-Item x"])
            ),
            s
        );
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    #[test]
    fn a_literal_cmd_script_is_returned_for_the_batch_scanner() {
        assert_eq!(
            classify("cmd.exe", &words(&["/C", "del x"])),
            Spawned::CmdScript("del x".to_owned())
        );
        assert_eq!(
            classify(
                "cmd",
                &words(&["/d", "/s", "/c", "\"\"C:\\a b\\x.exe\" y\""])
            ),
            Spawned::CmdScript("\"C:\\a b\\x.exe\" y".to_owned())
        );
        let (_, r) = reason("cmd", &["/c", "$"]);
        assert!(r.contains("built at run time"), "{r}");
        assert_eq!(classify("cmd", &words(&["x"])), Spawned::Plain);
    }
}
