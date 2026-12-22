//! Flag negation: `--/flag [VALUE]` is checked like `--flag [VALUE]`, then dropped.

use std::ffi::OsString;

use clap::error::ErrorKind;

/// The two argv lists a run with negated flags needs.
#[derive(Debug)]
pub(crate) struct Negated {
    /// Every `--/x` spelled `--x` (so clap checks its value); `--/help` and `--/version` are removed.
    pub validate: Vec<OsString>,
    /// Every negated flag and its value removed: the argv the verb actually runs with.
    pub effective: Vec<OsString>,
}

// frob:ticket 01MAFYPJJSFAR40ZEHM7R8JQG5
/// Split `argv` (program name first) into the validation and effective lists, or `None` when no token is negated.
///
/// Tokens after a `--` terminator are never negations. A valued flag drops its next token too, unless
/// it was written `--/x=value`; a flag with an optional value drops the next token only when it is not itself a flag.
pub(crate) fn split(root: &clap::Command, argv: &[OsString]) -> Option<Negated> {
    let (cmd, _) = crate::cli::deepest(root, argv);
    let mut validate = Vec::with_capacity(argv.len());
    let mut effective = Vec::with_capacity(argv.len());
    let mut found = false;
    let mut i = 0;
    while i < argv.len() {
        let tok = &argv[i];
        i += 1;
        if i == 1 {
            validate.push(tok.clone());
            effective.push(tok.clone());
            continue;
        }
        let text = gob_path::exact_text(tok).unwrap_or("");
        if text == "--" {
            validate.extend_from_slice(&argv[i - 1..]);
            effective.extend_from_slice(&argv[i - 1..]);
            break;
        }
        let Some(rest) = text.strip_prefix("--/").filter(|r| !r.is_empty()) else {
            validate.push(tok.clone());
            effective.push(tok.clone());
            continue;
        };
        found = true;
        let (name, inline) = match rest.split_once('=') {
            Some((n, _)) => (n, true),
            None => (rest, false),
        };
        if name == "help" || name == "version" {
            continue;
        }
        let arg = cmd
            .get_arguments()
            .chain(root.get_arguments())
            .find(|a| a.get_long() == Some(name));
        let mut values = 0;
        if let Some(a) = arg
            && a.get_action().takes_values()
            && !inline
        {
            let min = a.get_num_args().map_or(1, |r| r.min_values());
            values = if min == 0 {
                usize::from(
                    argv.get(i)
                        .is_some_and(|n| !gob_path::exact_text(n).unwrap_or("-").starts_with('-')),
                )
            } else {
                min
            };
        }
        validate.push(OsString::from(format!("--{rest}")));
        for v in argv.iter().skip(i).take(values) {
            validate.push(v.clone());
        }
        i += values.min(argv.len() - i);
    }
    found.then_some(Negated {
        validate,
        effective,
    })
}

/// True for the parse errors that mean a negated flag's own value or spelling is wrong.
///
/// Missing-required and conflict errors are left to the real parse, where the negated flag counts as absent.
pub(crate) fn is_flag_error(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::InvalidValue
            | ErrorKind::ValueValidation
            | ErrorKind::UnknownArgument
            | ErrorKind::InvalidUtf8
            | ErrorKind::WrongNumberOfValues
            | ErrorKind::TooFewValues
            | ErrorKind::TooManyValues
            | ErrorKind::NoEquals
    )
}
