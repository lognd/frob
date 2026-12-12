# grimble red-team round 12f

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** maintainer

Prebuilt debug grimble.exe from the target-coord dir (may predate fixes in this worktree base). Scratch projects under a temp dir. Probed Python, Rust, TypeScript, Go, C# capability detection, grant argument matching, waivers, fmt, claims. Most of it held: Python aliasing, getattr folding, eval strings, path-traversal grant arguments, Rust macros and aliases, Go and C# all produced correct findings. Repeats of round 12d were checked at the end (the 12d file is only in the main checkout); the exec-with-literal-string item there is adjacent to finding 4 but is a different case.

## Findings

### 1. PEP 263 non-UTF-8 Python source is never judged and the gate passes (medium-high) ~3WZFXM4
- Trick: `src/l1.py` starting `# -*- coding: latin-1 -*-` with a byte 0xE9 in a comment, then `os.system("ls")`.
- Input: node `app` owns `src/**`, no grants.
- Expected: CAP001 error (the file is valid Python).
- Actual: `check: ok`, exit 0. Only unresolved "cannot judge ... not UTF-8 text" lines (COH, ERR, LOG, PATH, TESTQ, TIME) appear; CAP001 is not even among them, and none is required.
- Fix: decode per the PEP 263 declaration (or lossy-decode) and scan; at minimum make an unscannable owned file a required unresolved for CAP001.

### 2. Extensionless shebang script is silently ignored (medium) ~VREBB3Y
- Input: `src/tool` containing `#!/usr/bin/env python3` then `os.system("ls")`, owned by a no-grant node.
- Expected: CAP001, or the no-detector unresolved that `.pyw` and `Dockerfile` get.
- Actual: `check: ok`, 0 unresolved, exit 0. The file is in the bindings but is never judged. A `#!/bin/sh` script without extension was scanned (shell handled) but the python shebang was not.
- Fix: route by shebang interpreter; otherwise emit the no-detector unresolved.

### 3. Browser network sinks are not net.connect (medium) ~W1SV6NS
- Input (TS): `navigator.sendBeacon(url, data)`, `new Image().src = url + document.cookie`, dynamic `<script>` element, `new Worker(url)`, `window.open(url)`, `location.href = url`, `new RTCPeerConnection()`.
- Expected: net.connect (or an unresolved) for each.
- Actual: nothing for any of them; `EventSource`, `fetch`, `WebSocket`, `XMLHttpRequest` are caught.
- Fix: add these sinks to the TS/JS net table; Image/script `.src` assignment is the classic exfiltration beacon.

### 4. exec/eval of a runtime string passes the gate (medium) ~0MZHXPZ
- Input: `def a(): exec(sys.stdin.read())` in a no-grant node.
- Expected: failure; arbitrary code execution implies every capability.
- Actual: `check: ok`, exit 0. `code.eval` is only an unresolved (not required), and `stdio.read` is a warn-level atom. The same via C# `Assembly.Load(bytes)`. `os.system(input())` by contrast is an error. Related to 12d item 2 (literal-string exec), but this is the non-literal case where grimble knows it cannot see the effect and still passes.
- Fix: make `code.eval` an error atom (or make the "cannot resolve the call" unresolved required for CAP001 when the call is eval-class).

## Notes (not filed)
- CAP001 cannot be waived with `frob:waive` (by design apparently).
- `fail_on_unresolved = required` means every "no detector for <lang>" CAP001 unresolved (pyw, Dockerfile) passes the gate; consistent with 1 and 2, worth a policy decision.
- fmt reorders `may` lines and moves a trailing comment above its statement; semantics preserved.
- Windows-style `\\..\\` path argument is Unresolved, not matched; acceptable.

## Repeats from 12d
None of findings 1-3. Finding 4 is adjacent to 12d item 2 only.
