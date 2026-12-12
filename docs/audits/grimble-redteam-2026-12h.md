# grimble red-team audit, December 2026 (pass h)

Status: current
Owner: grimble
Decisions: none
Audience: contributor

Method: a debug `grimble check --only CAP001` built from the `experimental` tip, run against about 400 throwaway one-file probes: Python (~140), TypeScript/JS (~80), Go (~55), Rust (~20), Java (36), C/C++ (13), plus edge file types, directive/waiver comments, grant arguments, false-positive decoys, shadowing and cross-node imports. Each repo had one `trusted` node owning `src/**` and no grants unless the probe tested grants. Every claim was reproduced with the binary.

## What held

- Python: aliased and star imports, `__import__`, `importlib.import_module`, constant `getattr` folding, dict-of-functions, `map`/`reduce`/threads/`atexit`/signal callbacks, decorators, `__del__`, class-level code, lambdas and default arguments all resolve. Shadowing by parameters, lambda parameters, nested defs, a local `class os`, a local `os = {...}`, `global` rebinding and a local `subprocess.py` is handled.
- Rust: aliases, globs, macros, `include!`, raw identifiers; a user `mod std` or user `Command` is correctly clean.
- Go: exec aliases, dot imports, function variables, goroutine/defer/closure, interface dispatch, reflect, plugin, `syscall`; a local type named `os` is correctly clean.
- TypeScript: cross-file named, default, namespace, class, static, re-export and `require` tracking.
- Unreadable or invalid files are reported as "cannot judge", never silently skipped. Odd extensions (`.mts`, `.cjs`, `.jsx`, `.cc`, `.hpp`, `.PY`, `.pyi`, names with spaces) are scanned.
- CAP001 cannot be waived by any comment form (13 directive tricks tried).
- Argument-restricted net grants reject subdomain suffix, userinfo `@`, other port and evil-host tricks, case-insensitively. Function-scoped grants (`file::fn`) are exact.
- Pass g's builtin `eval`/`exec` and parameter-shadowing findings are fixed.

## Findings

1. TypeScript aliasing is not tracked: `cp.exec.call(null, x)`, `[exec].forEach(e => e(x))`, `{run: exec}`, class fields, `setTimeout(exec, ..)`, `.then(exec)`, `promisify(exec)`, `const m = require; m("child_process")`, `(require as any)(..)`, `createRequire(..)`, `process.mainModule.require`. No finding at all; the Python equivalents are caught (ticket 01M9P03NJBW92ADG6RZ4Y596SK).
2. TypeScript: remote `import "https://.."`, Deno/Bun APIs, `(0,eval)`, and third-party clients (execa, shelljs, open, ky, pg, better-sqlite3, `Worker`) are silent (ticket 01M9P03PGCYY099GZ1Y6M0R44J).
3. Python cross-node submodule imports (`from lib.sh import run`, `import lib.sh`, `from lib import sh`, aliased forms, `import_module("lib.sh")`) give neither CAP001 nor SYS013, so the caller escapes its own grants. Only `from lib import run` and `import lib; lib.run` are attributed (ticket 01M9P03Q75Z8W7CCAYVTHZQM5A).
4. A dynamic or protocol-relative argument under an argument-restricted grant (`urlopen("https://" + h)`, `fetch("//evil.com")`) is only a non-required unresolved; the gate exits 0 (ticket 01M9P03QYDMMHG35W3KSBFJ39G).
5. False positive: Python loop variables, `except .. as`, comprehension variables and `case` captures that shadow a module name are flagged as the module (ticket 01M9P03RKTZKHYT2QVJYWWDBHP).
6. Python vocabulary gaps: `os.environ[..]` subscript, `spec_from_file_location` + `exec_module`, `yaml.load`, `logging.FileHandler`, `os.killpg`, `getpass`, `torch.load`/`joblib.load`, `eval` of a computed constant not reported as `code.eval` (ticket 01M9P03S8SXT6WZD5QNGG6RX67).
7. Java vocabulary gaps: `ObjectInputStream`, `XMLDecoder`, `Scanner(System.in)`, `DriverManager`, OkHttp, Apache `HttpClients`, `ClassLoader.loadClass`, `ServiceLoader`, `native` (ticket 01M9P03T9HA458ENKAF6TX132B).
8. C++ `std::ofstream` and inline-asm syscalls; Go cgo `C.system`, `sql.Open`, `rpc.Dial`, `zip.OpenReader` (ticket 01M9P03TX0HKYYQX3DKMPTAW0Z).
9. Rust `<std::process::Command>::new(..)` is not detected; a `std::process::*` glob yields a spurious exit unresolved (ticket 01M9P03VJX0XKQMR6BP2DF1J4Z).
10. `.ipynb`, `.pyw`, `.svelte`, `.vue` owned code carries only a "no detector" unresolved and the gate passes (ticket 01M9P03W9JNQ2CA1W3YNAJB2Q5).

## Repeats of earlier passes (not refiled)

- PEP 263 non-UTF-8 Python source passes the gate: still reproduces (12f, ~3WZFXM4).
- Browser sinks (`sendBeacon`, `new Image().src`, `new Worker`, `window.location`): 12f ~W1SV6NS, partly fixed (sendBeacon).
- `createRequire` silent: 12d. Go cgo `C.system`, `sqlite3.connect`, Java reflection `invoke`: 12d.
- Non-required unresolved passing the gate is a policy question already noted in 12f.
- Go `os.Exit`, stdio, `unsafe.Pointer`, `filepath.Walk` were judged out of vocabulary in 12d.

## Not verified

Shell, C#, config/manifest tricks (`build.rs`, `postinstall`, pyproject) and crash/performance attempts (deep nesting, huge files) were not probed this pass. Java `B03`/`B24` reflection probes were reported only as unresolved, not examined further.
