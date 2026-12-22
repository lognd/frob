//! CAP001 receiver typing for Python (ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0): a receiver typed by an
//! annotation, a cursor taken from a typed connection, a pair returned by a function or a Path
//! gives the right fs/net/db use; an `os.open` flag folded through a lone local name picks read or
//! write; a receiver or flag that cannot be proven stays a May (unresolved) use, never silent.

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind_files(files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let model = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/**\";\n}\n";
    std::fs::write(dir.path().join("design/model.grmb"), model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let model = ModelFiles::new().with_file("design/model.grmb", model.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}
/// Sorted, de-duplicated "atom MUST|may" of every CAP001 finding in one Python file.
fn uses(src: &str) -> Vec<String> {
    let b = bind_files(&[("src/x.py", src)]);
    let mut v: Vec<String> = b
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001")
        .map(|f| {
            let a = f.anchor.trim_start_matches("cap/node/a/");
            let a = a.trim_end_matches("/receiver");
            let tag = if f.reason.is_none() { "MUST" } else { "may" };
            format!("{a} {tag}")
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:tests crates/grimble-bind/src/caps.rs::observe
#[test]
fn tuple_unpacked_pairs_type_each_name() {
    for (src, want) in [
        (
            "import socket\n\ndef pair():\n    return socket.socketpair()\n\ndef go():\n    a, b = pair()\n    a.send(b'x')\n",
            vec!["net.connect MUST"],
        ),
        (
            "import socket\n\ndef go():\n    [a, b] = socket.socketpair()\n    a.connect(('h',1))\n",
            vec!["net.connect MUST"],
        ),
        (
            "import socket\n\ndef go():\n    pair = socket.socketpair()\n    pair[0].send(b'x')\n",
            vec!["net.connect may"],
        ),
    ] {
        assert_eq!(uses(src), want, "{src}");
    }
}

// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:tests crates/grimble-bind/src/caps.rs::observe
#[test]
fn values_returned_by_functions_keep_a_declared_type() {
    for (src, want) in [
        (
            "import socket\n\ndef make() -> socket.socket:\n    return other()\n\ndef go():\n    s = make()\n    s.connect(('h',1))\n",
            vec!["net.connect MUST"],
        ),
        (
            "import socket\n\ndef make():\n    s = socket.socket()\n    return s\n\ndef go():\n    make().connect(('h',1))\n",
            vec!["net.connect may"],
        ),
        (
            "from pathlib import Path\n\ndef mk():\n    return Path('a')\n\ndef go():\n    mk().write_text('x')\n",
            vec!["fs.write may"],
        ),
    ] {
        assert_eq!(uses(src), want, "{src}");
    }
}

// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:tests crates/grimble-bind/src/caps.rs::observe
#[test]
fn annotations_type_parameters_and_variables() {
    for (src, want) in [
        (
            "import socket\n\ndef go(s: socket.socket):\n    s.connect(('h',1))\n",
            vec!["net.connect MUST"],
        ),
        (
            "import socket\n\ndef go():\n    s: socket.socket = get()\n    s.connect(('h',1))\n",
            vec!["net.connect MUST"],
        ),
        (
            "from pathlib import Path\n\ndef go(p: Path):\n    p.write_text('x')\n",
            vec!["fs.write MUST"],
        ),
        ("def go(p):\n    p.write_text('x')\n", vec!["fs.write may"]),
    ] {
        assert_eq!(uses(src), want, "{src}");
    }
}

// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:tests crates/grimble-bind/src/caps.rs::observe
#[test]
fn a_cursor_has_its_connections_type() {
    for (src, want) in [
        (
            "import sqlite3\n\ndef go():\n    con = sqlite3.connect('x')\n    cur = con.cursor()\n    cur.execute('select 1')\n",
            vec!["db.query MUST"],
        ),
        (
            "import sqlite3\n\ndef go(con: sqlite3.Connection):\n    cur = con.cursor()\n    cur.execute('select 1')\n",
            vec!["db.query MUST"],
        ),
        (
            "import sqlite3\n\ndef go():\n    con = sqlite3.connect('x')\n    with con.cursor() as cur:\n        cur.execute('drop table t')\n",
            vec!["db.ddl MUST"],
        ),
        (
            "import sqlite3\n\ndef go():\n    with sqlite3.connect('x') as con:\n        con.execute('delete from t')\n",
            vec!["db.exec MUST"],
        ),
    ] {
        assert_eq!(uses(src), want, "{src}");
    }
}

// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:tests crates/grimble-bind/src/caps.rs::observe
#[test]
fn open_and_popen_receivers_are_typed() {
    for (src, want) in [
        (
            "def go():\n    with open('a') as f:\n        f.read()\n",
            vec!["fs.read MUST"],
        ),
        (
            "def go():\n    with open('a','w') as f:\n        f.write('x')\n",
            vec!["fs.write MUST"],
        ),
        (
            "import subprocess\n\ndef go():\n    p = subprocess.Popen(['ls'])\n    p.communicate()\n",
            vec!["process.spawn MUST"],
        ),
    ] {
        assert_eq!(uses(src), want, "{src}");
    }
}

// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:tests crates/grimble-bind/src/caps.rs::observe
#[test]
fn os_open_flags_pick_read_or_write_through_a_lone_name() {
    for (src, want) in [
        (
            "import os\n\ndef go():\n    fl = os.O_WRONLY\n    os.open('a', fl)\n",
            vec!["fs.write MUST"],
        ),
        (
            "from os import open as oo, O_WRONLY\n\ndef go():\n    oo('a', O_WRONLY)\n",
            vec!["fs.write MUST"],
        ),
        (
            "import os\nfrom os import O_WRONLY\n\ndef go():\n    os.open('a', O_WRONLY)\n",
            vec!["fs.write MUST"],
        ),
        (
            "import os\n\ndef go():\n    fl = os.O_RDONLY\n    os.open('a', fl)\n",
            vec!["fs.read MUST"],
        ),
    ] {
        assert_eq!(uses(src), want, "{src}");
    }
}

// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:tests crates/grimble-bind/src/caps.rs::observe
#[test]
fn an_unprovable_os_open_flag_keeps_the_write_unresolved() {
    for (src, want) in [
        (
            "import os\n\ndef go(fl):\n    os.open('a', fl)\n",
            vec!["fs.read MUST", "fs.write may"],
        ),
        (
            "import os\n\ndef go():\n    fl = os.O_RDONLY\n    fl = os.O_WRONLY\n    os.open('a', fl)\n",
            vec!["fs.read MUST", "fs.write may"],
        ),
        (
            "import os\n\ndef flags():\n    return os.O_WRONLY\n\ndef go():\n    os.open('a', flags())\n",
            vec!["fs.read MUST", "fs.write may"],
        ),
    ] {
        assert_eq!(uses(src), want, "{src}");
    }
}

// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:tests crates/grimble-bind/src/caps.rs::observe
#[test]
fn move_and_rename_directions_and_path_methods() {
    for (src, want) in [
        (
            "from shutil import move\n\ndef go():\n    move('a','b')\n",
            vec!["fs.read MUST", "fs.write MUST"],
        ),
        (
            "import shutil as sh\n\ndef go():\n    sh.move('a','b')\n",
            vec!["fs.read MUST", "fs.write MUST"],
        ),
        (
            "import os\n\ndef go():\n    src='a'\n    os.rename(src, 'b')\n",
            vec!["fs.write MUST"],
        ),
        (
            "from pathlib import Path\n\ndef go():\n    p = Path('a')\n    p.rename('b')\n",
            vec!["fs.write MUST"],
        ),
        (
            "from pathlib import Path\n\ndef go():\n    Path('a').mkdir()\n",
            vec!["fs.write MUST"],
        ),
        (
            "from pathlib import Path\n\ndef go():\n    p = Path('a')\n    p.unlink()\n",
            vec!["fs.write MUST"],
        ),
        (
            "from pathlib import Path\n\ndef go():\n    Path('a').replace('b')\n",
            vec!["fs.write MUST"],
        ),
    ] {
        assert_eq!(uses(src), want, "{src}");
    }
}
