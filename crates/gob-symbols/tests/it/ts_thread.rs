//! TypeScript `Worker` constructions resolve to the `thread` vocabulary rows.

// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD

use gob_symbols::path_uses;

fn has(src: &str, path: &str) -> bool {
    path_uses("typescript", src).iter().any(|u| u.path == path)
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn worker_constructions_resolve_to_thread_rows() {
    assert!(has(
        "import { Worker } from \"node:worker_threads\";\nnew Worker(\"./w.js\");\n",
        "worker_threads.Worker"
    ));
}
