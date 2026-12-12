# grimble pilot audit, December 2026

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Method: three small projects built in a temp directory (not committed), each with real effects (sockets, files, subprocess, logging, errors): a Python service, a TypeScript service and a Go service. Each got a hand-written model with `grimble init`, then `check`, `graph`, `matrix`, `status`, `why`, `shrink` and `doctor` ran against it with a debug build of v0.533.4. The Python and TypeScript projects also carry a "tricky" file: aliased imports (`import socket as sk`, `from subprocess import run as r`, `import { writeFileSync as wf }`), effect names inside comments and string literals, `eval`, and environment reads.

## What worked

- Detection is parsed, not lexical. Aliased imports resolve (`r(cmd)` is `subprocess.run`, `wf(...)` is `fs.writeFileSync`, `sk.create_connection` is `socket.create_connection`); `subprocess.run(` inside a comment and `fs.writeFileSync(` inside a string literal produced no finding.
- Sockets, files, subprocess and HTTP map to `net.listen`, `net.connect`, `fs.read`, `fs.write` and `process.spawn` in Python, TypeScript and Go, and each CAP001 names the narrowest grant to add.
- `shrink` and CAP002 did not flag the granted-and-used `net.listen` in the Python service, so used grants are recognised.
- Speed on the small projects: `check` took about 0.3 to 0.7 s each (debug build).
- LOG001 caught `console.log` and an uncaptured `subprocess.run`/`Popen`, and stayed quiet for `subprocess.run(..., capture_output=True)`.

## Defects

| Ticket | Finding | State |
|---|---|---|
| 01M9KTG9EXWBVMJMMQXVA410WG | `grimble why svc/nothere.py:3`, `why svc/server.py::nope` and `why bad` all print `allowed` and exit 0, so a typo reads as permission. | Fixed here: a target whose file is not in the repository is a usage error. A missing symbol in an existing file still answers `allowed`. |
| 01M9KTGD8N689709R0N16J3QAX | `grimble graph` on a model with `flow req : svc -> util` lists the flow as an entity but exports `"edges":[]` and the text view says `4 entities, 0 edges`; `--mermaid` prints an empty string. The declared flow is not an edge. | Open. |
| 01M9KTGG6CFSJ47GMBRH2GX60D | The SYS013 summary lists standard-library calls (`getLogger`, `Path`, `socket`, `create_connection`, aliased `r`) as "edges that cannot be placed between owners"; they are external and cannot be placed by definition, so the count (5 and 8 in the pilot) is noise. The user guide names Rust, Python, TypeScript, C#, CSS and HTML but Go files are analysed and judged too (12 unresolved rule pairs, CAP001 on `os.ReadFile`, `net.Listen`, `exec.Command`). | Open. |
| 01M9KTGKNPTY7V8G3FJ283V2TD | COH002 anchors at `svc/server.py:1:1` for a call deep in `main`, so the finding cannot be navigated to; and a model that owns only `svc/**` right after `grimble init` fails with SYS001 errors for `design/model.grmb`, `grimble.toml` and `.gitignore`, which `init` itself wrote. | Open. |

## Smaller observations (no ticket)

- `conn.sendall` on a socket from `s.accept()` tuple unpacking is reported as an unresolved `net.connect` use. The accepted connection belongs to `net.listen`, so the atom named in the message is misleading; the call is unresolved because the receiver type is lost through the unpacking.
- LOG001 on `cp.execSync("id").toString()` names the callee as `child_process.execSync.toString`, joining the chained method into the call path.
- A call through a parameter (`mod.writeFileSync(...)` with `mod: any`) is silently not reported; no unresolved CAP001 is raised for it.
- `shrink` prints a `WARN grimble_bind::shrink` tracing line to the terminal for the routine case "no node is near the unowned directory".
- Four rule and language pairs have no Python detector (`ERR003`, `PAIR001`, `RES001`, `TYPING004`) and the footer says so; the wording is clear.
- The full-repository `grimble check` of this repository on a debug build took 6 min 54 s wall time on a low-memory machine (almost no CPU time, so it waits on something: I/O or a subprocess), and printed one SYS013 line claiming 6211 unplaceable edges from `node/frob` (`... -> contains`, `-> iter`, `-> new`: method calls on std types). A release timing was not taken. This supports the SYS013 noise ticket above.
