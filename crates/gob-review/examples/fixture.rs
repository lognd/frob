//! A stand-in review runner for the launcher tests: it plays the mode its first argument names.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

use std::io::{Read, Write};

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
            print!("{}", doc.replace("{DIGEST}", digest));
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
                text.push_str(&format!("{k}={v}\n"));
            }
            let here = std::env::var("FROB_REVIEW_CHECKOUT").unwrap_or_default();
            let mut names: Vec<String> = std::fs::read_dir(&here)
                .map(|rd| {
                    rd.flatten()
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            text.push_str(&format!("LS={}\n", names.join(",")));
            let _ = std::fs::write(&args[2], text);
            print!("{{}}");
        }
        _ => print!("not json"),
    }
}
