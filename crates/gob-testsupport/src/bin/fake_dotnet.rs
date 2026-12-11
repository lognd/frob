//! A stand-in `dotnet` executable for the dotnet evidence provider tests.
//!
//! `--version` prints a version and exits 0. `test ...` reads `fake-dotnet.trx` in the working
//! directory and copies it to `<--results-directory>/<LogFileName of --logger trx;LogFileName=...>`
//! (no such file means no report, as when a filter matches nothing), echoes its argument vector to
//! stdout (a `fake-dotnet.coverage` file is also copied to `<--results-directory>/run/coverage.info`) and exits with the number in `fake-dotnet.exit` (0 when that file is absent).

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a fake CLI fixture: stdout/stderr is the protocol under test"
)]

use std::path::PathBuf;
use std::process::ExitCode;

/// The value following `flag` in `args`.
fn value_of<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let at = args.iter().position(|a| a == flag)?;
    args.get(at + 1).map(String::as_str)
}

/// Write the canned `trx` where the `--logger` and `--results-directory` arguments point.
fn put_report(args: &[String], trx: &[u8]) -> std::io::Result<()> {
    let file = value_of(args, "--logger")
        .and_then(|l| l.split(';').find_map(|p| p.strip_prefix("LogFileName=")))
        .unwrap_or("fake.trx");
    let dir = PathBuf::from(value_of(args, "--results-directory").unwrap_or("."));
    std::fs::write(dir.join(file), trx)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--version") {
        println!("8.0.100");
        return ExitCode::SUCCESS;
    }
    println!("fake-dotnet args: {}", args.join(" "));
    if let Ok(lcov) = std::fs::read("fake-dotnet.coverage") {
        let dir = PathBuf::from(value_of(&args, "--results-directory").unwrap_or(".")).join("run");
        if let Err(e) = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(dir.join("coverage.info"), lcov))
        {
            eprintln!("fake-dotnet: cannot write the coverage report: {e}");
            return ExitCode::from(2);
        }
    }
    if let Ok(trx) = std::fs::read("fake-dotnet.trx") {
        if let Err(e) = put_report(&args, &trx) {
            eprintln!("fake-dotnet: cannot write the report: {e}");
            return ExitCode::from(2);
        }
    } else {
        println!("No test matches the given testcase filter");
    }
    let code = std::fs::read_to_string("fake-dotnet.exit")
        .ok()
        .and_then(|t| t.trim().parse::<u8>().ok())
        .unwrap_or(0);
    ExitCode::from(code)
}
