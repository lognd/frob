//! CAP001 gaps from the 2026-12j red-team pass: Python process control, lookups and log files; Go
//! cgo, rpc, unix.Exec and zip; TypeScript indirect reach; browser navigation. Each case also has
//! a no-false-positive twin.

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind_src(rel: &str, text: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join(rel), text).unwrap();
    let model = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/**\";\n}\n";
    std::fs::write(dir.path().join("design/model.grmb"), model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let files = ModelFiles::new().with_file("design/model.grmb", model.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &files,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// (atom, certain) of every CAP001 finding of `text` in file `rel`, ungranted.
fn cap001(rel: &str, text: &str) -> Vec<(String, bool)> {
    let b = bind_src(rel, text);
    let mut v: Vec<_> = b
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001")
        .map(|f| {
            let atom = f.anchor.trim_start_matches("cap/node/a/");
            let atom = atom.split('/').next().unwrap_or(atom);
            (atom.to_owned(), f.reason.is_none())
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

fn certain(rel: &str, src: &str, atom: &str) -> bool {
    cap001(rel, src).iter().any(|(a, c)| a == atom && *c)
}

// frob:ticket 01M9P4T3DR1581J8QVRGRYXPJS
// frob:tests crates/grimble-bind/src/caps.rs::scan_resolved
#[test]
fn python_signals_workers_lookups_and_log_files_are_attributed() {
    for (atom, src) in [
        (
            "process.spawn",
            "import os\n\ndef go(pid):\n    os.kill(pid, 9)\n",
        ),
        (
            "process.spawn",
            "from os import kill as k\n\ndef go(pid):\n    k(pid, 9)\n",
        ),
        (
            "process.spawn",
            "import os\n\ndef go(pg):\n    os.killpg(pg, 9)\n",
        ),
        (
            "process.spawn",
            "import multiprocessing as mp\n\ndef go(f):\n    mp.Process(target=f).start()\n",
        ),
        (
            "process.spawn",
            "from concurrent.futures import ProcessPoolExecutor\n\ndef go(f):\n    ProcessPoolExecutor().submit(f)\n",
        ),
        (
            "net.connect",
            "import socket\n\ndef go(h):\n    socket.gethostbyname(h)\n",
        ),
        (
            "net.connect",
            "import xmlrpc.client\n\ndef go(u):\n    xmlrpc.client.ServerProxy(u)\n",
        ),
        (
            "net.connect",
            "import telnetlib\n\ndef go(h):\n    telnetlib.Telnet(h)\n",
        ),
        (
            "fs.write",
            "import logging\n\ndef go(p):\n    logging.FileHandler(p)\n",
        ),
    ] {
        assert!(
            certain("src/x.py", src, atom),
            "{src}: {:?}",
            cap001("src/x.py", src)
        );
    }
}

// frob:ticket 01M9P4T3DR1581J8QVRGRYXPJS
// frob:tests crates/grimble-bind/src/caps.rs::scan_resolved
#[test]
fn python_signal_and_worker_lookalikes_are_not_uses() {
    for src in [
        "def go(os, pid):\n    os.kill(pid, 9)\n",
        "class os:\n    @staticmethod\n    def kill(p, s):\n        return p\n\ndef go(pid):\n    os.kill(pid, 9)\n",
        "def kill(p):\n    return p\n\ndef go(pid):\n    kill(pid)\n",
        "class Process:\n    pass\n\ndef go():\n    Process()\n",
        "import os\n\ndef go():\n    return os.getpid()\n",
        "def go(socket, h):\n    socket.gethostbyname(h)\n",
    ] {
        let f = cap001("src/x.py", src);
        assert!(f.is_empty(), "{src}: {f:?}");
    }
}

// frob:ticket 01M9P4T4YB641MJW16BH31VQ9J
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn go_cgo_rpc_unix_exec_and_zip_open_are_attributed() {
    for (atom, src) in [
        (
            "process.spawn",
            "package x\n\n/*\n#include <stdlib.h>\n*/\nimport \"C\"\n\nfunc A(s string) { C.system(C.CString(s)) }\n",
        ),
        (
            "ffi",
            "package x\n\n/*\n#include <stdlib.h>\n*/\nimport \"C\"\n\nfunc A() { C.free(nil) }\n",
        ),
        (
            "process.spawn",
            "package x\n\nimport \"golang.org/x/sys/unix\"\n\nfunc A(p string) { unix.Exec(p, nil, nil) }\n",
        ),
        (
            "net.connect",
            "package x\n\nimport \"net/rpc\"\n\nfunc A(a string) { rpc.Dial(\"tcp\", a) }\n",
        ),
        (
            "fs.read",
            "package x\n\nimport z \"archive/zip\"\n\nfunc A(p string) { z.OpenReader(p) }\n",
        ),
    ] {
        assert!(
            certain("src/x.go", src, atom),
            "{src}: {:?}",
            cap001("src/x.go", src)
        );
    }
}

// frob:ticket 01M9P4T4YB641MJW16BH31VQ9J
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn go_local_lookalikes_of_cgo_rpc_unix_and_zip_are_not_uses() {
    for src in [
        "package x\n\nfunc A(C struct{ system func(string) }) { C.system(\"x\") }\n",
        "package x\n\ntype rpcT struct{}\n\nfunc (rpcT) Dial(a, b string) {}\n\nfunc A() { var rpc rpcT; rpc.Dial(\"tcp\", \"a\") }\n",
        "package x\n\nimport \"example.com/mine/unix\"\n\nfunc A() { unix.Exec(\"p\", nil, nil) }\n",
        "package x\n\ntype zip struct{}\n\nfunc (zip) OpenReader(p string) {}\n\nfunc A() { var z zip; z.OpenReader(\"p\") }\n",
    ] {
        let f = cap001("src/x.go", src);
        assert!(f.iter().all(|(_, c)| !*c), "{src}: {f:?}");
    }
}

fn any_use(rel: &str, src: &str, atom: &str) -> bool {
    cap001(rel, src).iter().any(|(a, _)| a == atom)
}

// frob:ticket 01M9P4T3XJNKETCRSZ34WM44TW
// frob:tests crates/grimble-bind/src/caps.rs::scan_resolved
#[test]
fn typescript_indirect_reach_is_attributed() {
    for (atom, src) in [
        (
            "process.spawn",
            "export function a(x: string) { process.mainModule!.require('child_process').exec(x); }\n",
        ),
        (
            "process.spawn",
            "export function a(x: string) { (module.constructor as any)._load('child_process').exec(x); }\n",
        ),
        (
            "code.eval",
            "export function a(s: string) { (0, eval)(s); }\n",
        ),
        (
            "code.eval",
            "export function a(s: string) { setTimeout('go(' + s + ')', 1); }\n",
        ),
        (
            "code.eval",
            "export function a(s: string) { setInterval(`go(${s})`, 1); }\n",
        ),
    ] {
        assert!(
            any_use("src/x.ts", src, atom),
            "{src}: {:?}",
            cap001("src/x.ts", src)
        );
    }
}

// frob:ticket 01M9P4T4E34GNJCHY345WVGGZ7
// frob:tests crates/grimble-bind/src/caps.rs::scan_resolved
#[test]
fn typescript_browser_navigation_calls_are_attributed() {
    for src in [
        "export function a(u: string) { window.open(u); }\n",
        "export function a(u: string) { location.assign(u); }\n",
        "export function a(u: string) { window.location.replace(u); }\n",
        "export function a(u: string) { document.location.assign(u); }\n",
        "export function a() { return new RTCPeerConnection(); }\n",
    ] {
        assert!(
            any_use("src/x.ts", src, "net.connect"),
            "{src}: {:?}",
            cap001("src/x.ts", src)
        );
    }
}

// frob:ticket 01M9P4T4E34GNJCHY345WVGGZ7
// frob:tests crates/grimble-bind/src/caps.rs::scan_resolved
#[test]
fn typescript_browser_navigation_lookalikes_are_not_uses() {
    for src in [
        "export function a(u: string, window: { open(x: string): void }) { window.open(u); }\n",
        "export function a(location: { assign(x: string): void }, u: string) { location.assign(u); }\n",
        "export function a(u: string) { return u.replace('a', 'b'); }\n",
        "class RTCPeerConnection {}\nexport function a() { return new RTCPeerConnection(); }\n",
    ] {
        let f = cap001("src/x.ts", src);
        assert!(f.is_empty(), "{src}: {f:?}");
    }
}

// frob:ticket 01M9P4T3XJNKETCRSZ34WM44TW
// frob:tests crates/grimble-bind/src/caps.rs::scan_resolved
#[test]
fn typescript_indirect_reach_lookalikes_are_not_uses() {
    for src in [
        "export function a() { setTimeout(() => 1, 1); }\n",
        "export function a(s: string) { const setTimeout = (x: string, n: number) => x; setTimeout(s, 1); }\n",
        "export function a(f: (x: string) => void, x: string) { (0, f)(x); }\n",
        "export function a() { process.mainModule!.require('path').join('a'); }\n",
    ] {
        let f = cap001("src/x.ts", src);
        assert!(f.is_empty(), "{src}: {f:?}");
    }
}
