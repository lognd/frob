//! A stand-in review runner for the launcher tests: it plays the mode its first argument names.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

use std::fmt::Write as _;
use std::io::{Read, Write};

/// Write `text` to stdout (the runner protocol is stdout text).
fn say(text: &str) {
    let _ = std::io::stdout().write_all(text.as_bytes());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut packet = String::new();
    let _ = std::io::stdin().read_to_string(&mut packet);
    let digest = packet
        .lines()
        .find_map(|l| l.strip_prefix("digest: "))
        .unwrap_or_default();
    match args.get(1).map(String::as_str) {
        Some("echo") => {
            let doc = std::fs::read_to_string(&args[2]).unwrap_or_default();
            say(&doc.replace("{DIGEST}", digest));
        }
        Some("exit3") => std::process::exit(3),
        Some("sleep") => std::thread::sleep(std::time::Duration::from_secs(60)),
        Some("flood") => {
            let chunk = [b'x'; 4096];
            let mut out = std::io::stdout();
            for _ in 0..4096 {
                if out.write_all(&chunk).is_err() {
                    break;
                }
            }
        }
        Some("env") => {
            let mut text = String::new();
            for (k, v) in std::env::vars() {
                let _ = writeln!(text, "{k}={v}");
            }
            let here = std::env::var("FROB_REVIEW_CHECKOUT").unwrap_or_default();
            let mut names: Vec<String> = std::fs::read_dir(&here)
                .map(|rd| {
                    rd.flatten()
                        .map(|e| {
                            gob_path::Shown::of(e.file_name().as_ref())
                                .as_str()
                                .to_owned()
                        })
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            let _ = writeln!(text, "LS={}", names.join(","));
            let _ = std::fs::write(&args[2], text);
            say("{}");
        }
        _ => say("not json"),
    }
}
