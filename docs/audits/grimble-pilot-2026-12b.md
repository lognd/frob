# grimble pilot audit, December 2026 (second pass)

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Method: one small multi-language project built in a temp directory (not committed): a Python service (`api/`, sockets through an aliased import, `subprocess.run`, environment reads, file writes, a decoy comment and string), a TypeScript consumer (`web/`, `http.get` with a callback, `console.log`, aliased `readFileSync`) and a small second TypeScript node, with one model `design/model.grmb` (four nodes, a flow with producer and consumer, claims, extra unused grants) plus a deliberately broken `design/x/bad.grmb`. The loop ran with a debug build: `init` twice, `check` (text and JSON, `--only`, `--fail-on`), `fmt --check`, `ack` (dry run, real, refused), `ack --grants`, `shrink`, `status`, `matrix`, `graph`, `why`, `explain`, `config`, `doctor`, and exit codes for each. Detection was checked against parsed code, not text.

## What worked

- `init` is idempotent: a second run changes nothing and exits 0.
- CAP001 names the narrowest grant to add, and model positions are real (`design/model.grmb:6:3` for a Python CAP002), not `1:1`.
- Parsed detection held: the decoy comment and string produced no finding, `import socket as sk` and `subprocess.run(cmd, shell=True)` resolved, and `os.getenv("OTHER")` with a literal was flagged where the granted name was not.
- LOG001 and LOG002 fired on `console.log`; CLAIM001 refuted a false claim; MDL000, MDL011, MDL006 and MDL012 fired on the broken file at usable positions.
- `fmt --check` exits 1 on an unformatted file and skips a damaged one.
- `ack` needs a reason, supports a dry run, refuses a nonexistent symbol with a remedy (exit 3), and `ack --grants` refuses an agent with a clear remedy. Usage errors exit 2 with a message.

## Defects

| Ticket | Finding | State |
|---|---|---|
| 01M9ME7ESPYB7AY5NM236RE9JW | `grimble init` seeds `design/model.grmb` only when the walk finds no `.grmb` at all. A stray `model-v1.grmb` made it report ok with `model.changed:false` and no hint; the next `check` printed about five tracing WARN lines ("root file is not among the supplied files") and an unresolved MDL021. | Open. |
| 01M9ME7K5A7HM2ZQH5EY0WW65C | SYS004 for a flow with no producer or consumer said "neither end binds anything" and named no remedy. | Fixed here: the message names the `producer` and `consumer` lines to add. |
| 01M9ME7KMDP31968Q9XV26RYXP | MDL019, its rule page and the guide said to "include" an orphan model file, but `include` is deprecated and raises MDL012; the spelling is `use "path";`. | Fixed here: message, rule page and guide say `use`. |
| 01M9ME7M3DWVZN562GYQM0E10R | A node that owns a non-code data file such as `web/package.json` gets an `unknown` cell for every grant, so CAP002 and `shrink` never fire for it (`shrink` prints nothing, `matrix` shows `unknown` with no reason). The same node minus the file reports declared-unused correctly. The cause is the unseen-file test in `grant_cells_with` in `crates/grimble-bind/src/caps.rs`, which does not skip data extensions. | Open. |
| 01M9ME7MJ1T1AR5N6G0JW1MFBM | Literal arguments stay unresolved CAP001: Python `os.environ["API_TOKEN"]` (a subscript) and a TypeScript call through an aliased import, `rf("conf.json")`, while the unaliased `fs.readFileSync("conf.json")` resolves. | Open. |
| 01M9ME7N01YXMFCE45H9C6GW9Z | `grimble ack` writes `grimble.lock`, and the next `check` raised SYS001 "unowned file(s): grimble.lock" as an error unless a node owned it. The earlier init ticket covered `grimble.toml`, `.gitignore` and model files but not the lock. | Fixed here: `grimble.lock` is frob-owned. |
| 01M9ME7NEHBHKWFN97TNPDCX5R | `conn.sendall` on a socket from `s.accept()` tuple unpacking is an unresolved `net.connect` use; it also makes any `net.connect` grant `unknown`, which hides CAP002. | Open. |

The empty `graph` for a model with a flow (`5 entities, 0 edges`, `--mermaid` empty) is the open ticket 01M9KTGD8N689709R0N16J3QAX from the first pass; not refiled.

## Smaller observations (no ticket)

- LOG002 says "the javascript program" for a `.ts` file.
- Findings and suggested grants use the canonical `env.read` while the guide documents the alias `process.env`.
- `why api/app.py:99` (a line past the end of an existing file) answers `allowed`.
- There is no `outline` verb; the usage error lists the real subcommands.
- `explain` JSON on an unknown id gives `remedy:null` with no suggestions, while the text view suggests close ids.
- COH004 is unresolved on `serve`.
- In `doctor` the `language:` key sorts after its fields.
- CAP005 could not be exercised: the ledger needs a human at a terminal.
