//! TypeScript `Worker` constructions resolve to the `thread` vocabulary rows.

// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
// frob:ticket 01M9Y6ANK3D211XYPH9N51QHSZ

use gob_symbols::path_uses;

fn has(lang: &str, src: &str, path: &str) -> bool {
    path_uses(lang, src).iter().any(|u| u.path == path)
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn worker_constructions_resolve_to_thread_rows() {
    assert!(has(
        "typescript",
        "import { Worker } from \"node:worker_threads\";\nnew Worker(\"./w.js\");\n",
        "worker_threads.Worker"
    ));
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn ambient_dom_workers_resolve() {
    for lang in ["typescript", "javascript"] {
        assert!(
            has(lang, "new Worker(\"w.js\");", "Worker"),
            "{lang} Worker"
        );
        assert!(
            has(lang, "new SharedWorker(\"w.js\");", "SharedWorker"),
            "{lang} SharedWorker"
        );
        assert!(
            has(lang, "new window.Worker(\"w.js\");", "Worker"),
            "{lang} window.Worker"
        );
        assert!(
            has(lang, "new globalThis.Worker(\"w.js\");", "Worker"),
            "{lang} globalThis.Worker"
        );
    }
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn program_bound_worker_is_not_the_dom_constructor() {
    assert!(!has(
        "typescript",
        "class Worker {}\nnew Worker();\n",
        "Worker"
    ));
    assert!(!has(
        "typescript",
        "import { Worker } from \"./mine\";\nnew Worker();\n",
        "Worker"
    ));
}
