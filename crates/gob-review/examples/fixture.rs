//! A stand-in review runner for the launcher tests: it plays the mode its first argument names.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

use std::io::{self, Read, Write};
use std::process::ExitCode;
use std::time::Duration;

/// Write `text` to stdout (the runner protocol is stdout text).
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn say(text: &str) -> io::Result<()> {
    io::stdout().write_all(text.as_bytes())
}

/// The packet the runner wrote to stdin.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn read_packet() -> io::Result<String> {
    let mut packet = String::new();
    io::stdin().read_to_string(&mut packet)?;
    Ok(packet)
}

/// Print the verdict template at `template` with `{DIGEST}` replaced by `digest`.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn echo(template: &str, digest: &str) -> io::Result<()> {
    let doc = std::fs::read_to_string(template)?;
    say(&doc.replace("{DIGEST}", digest))
}

/// Write far more than any cap allows, until the reader goes away.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn flood() {
    let chunk = [b'x'; 4096];
    let mut out = io::stdout();
    for _ in 0..4096 {
        if out.write_all(&chunk).is_err() {
            break;
        }
    }
}

/// Outlive any test timeout.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn hang() {
    std::thread::sleep(Duration::from_secs(60));
}

/// The names in `dir`, sorted.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn listing(dir: &str) -> io::Result<Vec<String>> {
    let mut names: Vec<String> = gob_fs::dir_entries(std::path::Path::new(dir))?
        .into_iter()
        .map(|e| {
            gob_path::Shown::of(e.file_name().as_ref())
                .as_str()
                .to_owned()
        })
        .collect();
    names.sort();
    Ok(names)
}

/// Write the environment and the checkout's listing to `out`, then print an empty document.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn env_report(out: &str) -> io::Result<()> {
    let here = std::env::var("FROB_REVIEW_CHECKOUT").unwrap_or_default();
    let ls = format!("LS={}\n", listing(&here)?.join(","));
    let text: String = std::env::vars()
        .map(|(k, v)| format!("{k}={v}\n"))
        .chain([ls])
        .collect();
    std::fs::write(out, text)?;
    say("{}")
}

/// Play `mode` (with its one argument `arg`) against the packet on stdin.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn play(mode: &str, arg: &str) -> io::Result<ExitCode> {
    let packet = read_packet()?;
    let digest = packet
        .lines()
        .find_map(|l| l.strip_prefix("digest: "))
        .unwrap_or_default();
    match mode {
        "echo" => echo(arg, digest)?,
        "exit3" => return Ok(ExitCode::from(3)),
        "sleep" => hang(),
        "flood" => flood(),
        "env" => env_report(arg)?,
        _ => say("not json")?,
    }
    Ok(ExitCode::SUCCESS)
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    play(arg(1), arg(2)).unwrap_or(ExitCode::FAILURE)
}
