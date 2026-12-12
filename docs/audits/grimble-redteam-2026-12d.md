# grimble red-team audit, 2026-12d

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

One purpose: record an adversarial pass over grimble's capability and effect resolution in every language it detects, with a model that grants nothing, and the tickets filed for each false negative or silent unresolved.

## Method

Scratch project under `C:/Users/logan/AppData/Local/Temp/redteam-grimble/p` (outside the repo): one node per language, `owns "<lang>/**"`, no grants. Run: `grimble check --format text`, read the `CAP001` lines, map each use to a trick by line. Binary: the coordinator's debug build. About 315 tricks across Rust, Python, TypeScript, Go, Java, C#, C and shell: aliased and renamed imports, re-exports, star and dot imports, wrapper functions, higher-order and method-group references, reflection, string-built names, macros, shadowing, decoy strings and comments, and one cross-node call chain.

Verdicts: caught (reported as a use), missed (false negative: no CAP001 and no Unresolved), spurious (false positive), unresolved (honestly reported `may` or unknown-callee, which is the designed outcome). Decoys that were correctly not flagged count as caught.

## Per language

| Language | Tricks | Caught | Missed | Spurious | Unresolved | Tickets |
| --- | --- | --- | --- | --- | --- | --- |
| Rust | 62 | 52 | 4 | 0 | 6 | ~B7DEW9J, ~0H8ZZ7X |
| Python | 56 | 40 | 5 | 1 | 10 | ~VGWCB0T, ~CP330EE, ~4DMMCB5 |
| TypeScript | 46 | 29 | 12 | 0 | 5 | ~AEWDCSE, ~EWYEFHB, ~DHCTPHQ, ~5VBRZ3E |
| Go | 45 | 40 | 4 | 0 | 1 | ~3EEDGY6 |
| Java | 30 | 17 | 2 | 0 | 11 | ~F9A6WAK |
| C# | 30 | 22 | 6 | 0 | 2 | ~CNFJ9K7, ~7E1W1RF |
| C | 20 | 13 | 2 | 0 | 5 | ~8P95W9A |
| Shell | 26 | 14 | 9 | 0 | 3 | ~3FB8M1B, ~H0PC8D0, ~Q81SYVN, ~WCDWA64 |
| Total | 315 | 227 | 44 | 1 | 43 | 18 tickets |

Counts are by trick and approximate in the second place: one root cause (the shadow poisoning below) hides several tricks at once, and those are counted as missed.

## Findings that matter most

1. Shadow poisoning (TypeScript ~AEWDCSE, C# ~CNFJ9K7, shell ~3FB8M1B). A function-local binding, or a shell function, that shares a name with an imported module or a command removes every use of that name in the whole file. One decoy `const fs = {}` in an unused function blinds the file. Rust, Python, Go and Java do not have this problem (tested: a shadow in one function left the sibling function's use reported). This is an evasion that costs an attacker one line.
2. Literal-argument eval is silently allowed in Python (~VGWCB0T): `exec("import os; os.system('ls')")` is `allowed` in `why`, while `eval(src)` is Unresolved. A literal can hold any effect.
3. Shell has no model for redirections, `$VAR` expansion, `find -exec` or interpreter `-c` (~H0PC8D0, ~Q81SYVN, ~WCDWA64).
4. TypeScript dynamic `import("fs")`, `createRequire`, re-exports and `setTimeout(string)` are silent (~EWYEFHB, ~DHCTPHQ).

## Honest unresolved (working as designed)

Unresolved is the answer for: Python `eval(var)`, `__import__(var)`, `importlib.import_module(var)`, `Path.write_text` on an unproven receiver; Rust `use std::fs::*` calls, trait-object dispatch and `reqwest::get`; Java constructors and methods on unproven receivers (`new FileWriter`, `new Socket`, `URL.openStream`, reflection); C macro-built callees (`#define RUN system`) and function-pointer tables; C# `dynamic`, `Assembly.Load`; shell `$cmd`, `eval` and command-substitution-built names; TypeScript `eval`, `new Function`, computed `require` names. Calls through `getattr(mod, "a" + "b")` across nodes surface only as SYS013 unresolved edges, with no CAP001 Unresolved on the effect itself; recorded here, not ticketed.

## Correct on decoys

Strings and comments holding look-alike calls (`"std::fs::write(..)"`, `# os.system("ls")`, `echo 'curl ..'`, heredoc bodies, `/* Process.Start */`) produced no finding in any language. A local module, class, struct or function shadowing a capability name (Rust `mod fs`, Python `class os2`, Go `exec := struct{}`, Java `String File`, C `int system`) correctly produced no finding. The one exception is Python `open = lambda ...` (~4DMMCB5), a spurious fs.read.

## Cross-node

A Python call into another node through `from py.lib import runner as r` and `L.runner(..)` is attributed to the caller node with the chain `caller -> lib.subprocess.run`. Both aliased forms were caught.

## Other missed items, ticketed

Rust `<Command>::new(..).status()` and `Command` passed as a parameter (~B7DEW9J); Rust `UnixStream::connect`, `hyper::Client` (~0H8ZZ7X); Python `sqlite3.connect` classified only as an Unresolved `net.connect`, `code.interact` (~CP330EE); Java `ScriptEngine.eval`, cast receiver `((Runtime) o).exec` (~F9A6WAK); Go cgo `C.system`, `syscall.Syscall`, map-held `os.Remove` (~3EEDGY6); C `fork`, inline `asm` (~8P95W9A); C# `CSharpCodeProvider` (~7E1W1RF); TypeScript `.call`, generic-typed module parameter, `Deno` (~5VBRZ3E).

Not ticketed (judged out of vocabulary rather than a bypass): `exit` and `stdio` atoms in Go and Java, `unsafe.Pointer` in Go, `http.Handle` as a listener, `filepath.Walk` as fs.read.
