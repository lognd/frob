//! CAP001 for TypeScript and JavaScript `stdio.read` and `stdio.write`: every vocabulary form has a
//! positive fixture, and local objects named `process` or `console`, strings and comments, and a
//! logger shadowing `console` have negative ones. `unsafe` is not applicable in TypeScript.

// frob:ticket 01MAF11STKN75KN4XPHYJDQTYD

use super::caps_langs::{cap001, has};

// stdio atoms are warn-level (CAP001 warn), so a denied use is Unresolved, not certain.
const POSITIVE: &[(&str, &str)] = &[
    ("process.stdin.on('data', (d) => d);", "stdio.read"),
    (
        "import * as readline from 'readline';\nreadline.createInterface({ input: process.stdin });",
        "stdio.read",
    ),
    (
        "import { createInterface } from 'node:readline';\ncreateInterface({ input: process.stdin });",
        "stdio.read",
    ),
    (
        "import * as fs from 'fs';\nconst b = Buffer.alloc(8);\nfs.readSync(0, b, 0, 8, null);",
        "stdio.read",
    ),
    ("Deno.stdin.read(new Uint8Array(8));", "stdio.read"),
    ("process.stdout.write('x');", "stdio.write"),
    ("process.stderr.write('x');", "stdio.write"),
    ("console.log('x');", "stdio.write"),
    ("console.error('x');", "stdio.write"),
    ("console.warn('x');", "stdio.write"),
    ("console.info('x');", "stdio.write"),
    ("console.assert(false, 'x');", "stdio.write"),
    ("console.group('x');", "stdio.write"),
    ("console.count('x');", "stdio.write"),
    ("console.time('t');", "stdio.write"),
    ("Bun.stdin.stream();", "stdio.read"),
    ("process.openStdin();", "stdio.read"),
    (
        "import * as fs from 'fs';\nfs.readFileSync(0, 'utf8');",
        "stdio.read",
    ),
    (
        "import * as fs from 'fs';\nfs.readFileSync('/dev/stdin', 'utf8');",
        "stdio.read",
    ),
    ("globalThis.console.log('x');", "stdio.write"),
    (
        "import * as fs from 'fs';\nfs.writeSync(1, 'x');",
        "stdio.write",
    ),
    (
        "import fs from 'node:fs';\nfs.writeSync(2, 'x');",
        "stdio.write",
    ),
    ("Deno.stdout.writeSync(new Uint8Array(1));", "stdio.write"),
];

const NEGATIVE: &[(&str, &str)] = &[
    // a local object named `process`
    (
        "const process = { stdin: 1, stdout: { write(s: string) {} } };\nprocess.stdout.write('x');\nprocess.stdin;",
        "stdio.write",
    ),
    (
        "const process = { stdin: { on() {} } };\nprocess.stdin.on();",
        "stdio.read",
    ),
    // a parameter shadows the global
    (
        "export function f(process: { stdout: { write(s: string): void } }) { process.stdout.write('x'); }",
        "stdio.write",
    ),
    // a logger named console in a shadowing scope
    (
        "export function f(console: { log(s: string): void }) { console.log('x'); }",
        "stdio.write",
    ),
    (
        "import console from './logger';\nconsole.log('x');",
        "stdio.write",
    ),
    (
        "const console = makeLogger();\nconsole.error('x');",
        "stdio.write",
    ),
    // strings and comments
    (
        "const s = 'console.log(1); process.stdout.write(2)';\nexport default s;",
        "stdio.write",
    ),
    (
        "// console.log('x'); process.stdout.write('y')\nexport const a = 1;",
        "stdio.write",
    ),
    (
        "/* process.stdin.on('data') */\nexport const a = 1;",
        "stdio.read",
    ),
    (
        "const s = `process.stdin and fs.readSync(0)`;\nexport default s;",
        "stdio.read",
    ),
    // a literal descriptor that is not a standard stream is not stdio
    (
        "import * as fs from 'fs';\nfs.writeSync(3, 'x');",
        "stdio.write",
    ),
];

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn typescript_and_javascript_stdio_forms_are_found() {
    for (ext, lang) in [("ts", "typescript"), ("js", "javascript")] {
        for (src, atom) in POSITIVE {
            let f = cap001(&format!("src/a.{ext}"), src);
            assert!(
                has(&f, atom, false),
                "{lang}: {src}: {atom} missing in {f:?}"
            );
        }
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn local_shadows_strings_and_comments_are_not_stdio() {
    for (ext, lang) in [("ts", "typescript"), ("js", "javascript")] {
        for (src, atom) in NEGATIVE {
            let f = cap001(&format!("src/a.{ext}"), src);
            assert!(
                !f.iter().any(|(a, _)| a == atom),
                "{lang}: {src}: {atom} wrongly found in {f:?}"
            );
        }
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_read_is_not_a_write() {
    let f = cap001("src/a.ts", "process.stdin.on('data', (d) => d);");
    assert!(has(&f, "stdio.read", false), "{f:?}");
    assert!(!f.iter().any(|(a, _)| a == "stdio.write"), "{f:?}");
    let f = cap001("src/a.ts", "console.log('x');");
    assert!(!f.iter().any(|(a, _)| a == "stdio.read"), "{f:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_non_literal_descriptor_is_an_unresolved_stream_use() {
    let f = cap001(
        "src/a.ts",
        "import * as fs from 'fs';\nexport function f(fd: number) { fs.writeSync(fd, 'x'); }",
    );
    assert!(
        f.iter().any(|(a, c)| a == "stdio.write/receiver" && !c),
        "{f:?}"
    );
}
