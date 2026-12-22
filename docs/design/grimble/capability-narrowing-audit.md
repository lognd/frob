# Capability narrowing audit: which atoms should narrow by a statically determined argument

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** partial (the named slots and the port wildcard are built, ticket 01M9ZXK665XDC0PHKZ00X4CCPM; the rest is planned)

One purpose: answer the owner's question "what other atoms should have narrowing capabilities, for example `net.connect` on a statically determined site, the way we already have for `process.spawn` on a statically determinable target". An audit; it changes no other page and no code. Ticket 01M9ZPGA34GV9C9S3SH8FJ34RE. Abbreviation: CAP [capabilities.md](capabilities.md).

Base: `origin/dev-next` at `0a8f06f34e`, fetched 2026-12-16. Line numbers are on that commit. "Probed" means checked by running `grimble 0.533.4+eeab84812` (`C:/tcoord/debug/grimble.exe`, older than the base) on a throwaway repository; every probe is listed in section 9. "Not verified" marks a claim read from code or docs but not exercised.

## 0. Headline

1. **Narrowing is not special to `process.spawn`.** One mechanism serves seven atoms: `fs.read`, `fs.write` (path glob), `net.connect`, `net.listen` (host[:port]), `env.read`, `env.write` (variable name) and `process.spawn` (program name). `net.connect` on a literal site already narrows today, with the same fail-closed rule, and is tested in Python, TypeScript and Go (section 1.5). The owner's example is shipped.
2. **This repository hardly uses it.** Of the 203 `may` grants under `design/`, 6 carry an argument, all `net.connect`: five `"*"` and one `"127.0.0.1"` (section 4). No `process.spawn` grant names a program.
3. **The gaps are about where the value lives, not which atom has a slot.** The repository's spawns and connections go through wrappers whose argument is a parameter: the gob-exec runner calls `Command::new(exe)` (`crates/gob-exec/src/runner.rs:387`, `:486`, `:535`), and the update and mirror clients call `agent.run(request)` on a request built from a `url: &str` parameter (`crates/frob/src/update/source.rs:173-199`, `crates/frob-mirror/src/github/http.rs:105-120`). A parameter never folds, so a narrowed grant there always fails closed. Section 5 ranks the fixes.
4. **There is a fail-open bug in the folding that all narrowing relies on** (probed, section 9 probe 2). A path-qualified Rust constant such as `crate::other::K` folds to a different same-named constant in the calling file, so `std::env::var(crate::other::K)` with `K = "AWS_SECRET_ACCESS_KEY"` in `other.rs` passes `may env.read("HOME")` when the calling file has `const K = "HOME"`. Cause: `crates/gob-symbols/src/call_args.rs:708-711`. Filed as bug 01M9ZPGD46DPXDW15RC0DZAK5N. Fix it before widening narrowing.
5. **Recommended first slice** (section 6): fix the bug, add the port wildcard `host="*"` (loopback listeners and test clients on runtime ports), fold `process.env.NAME` in TypeScript, and narrow the three spawn grants that already have literal programs. That is S+S+S with no new grammar beyond the named slots `host="..."` and `port="*"`. It narrows 4 of 4 `net.listen` grants and 1 or 2 of the 5 `net.connect("*")` grants.

## 1. How narrowing works today

### 1.1 Grant syntax

- `may ATOM("arg", ...)`: positional string arguments only (`crates/grimble-model/src/parse.rs:1405-1417`). Several arguments mean "any of these" (`crates/grimble-bind/src/caps.rs:3229-3237`).
- The named form `NAME="value"` is parsed in `may`, `provides`, `never ... uses` and `forbid ... except ATOM(ARGS)`. In a `forbid` its meaning is not defined, so it carves nothing out and fails closed (test `forbid_except_named_arg_fails_closed`, `caps.rs`). (Before ticket 01M9ZXK665XDC0PHKZ00X4CCPM only `forbid` parsed a named form, spelled with a colon, while CAP 2 specified `=`; owner question Q1 is resolved for `=`.)
- Each atom has at most one argument kind, taken from the core pack's `arg_kind` (`crates/grimble-model/src/args.rs:80-94`; `packs/core-effects/atoms.toml:74-184`): `path` for `fs*`, `host` for `net*`, `env_name` for `env*`, `binary` for `process*`. Every other atom has no kind, and a grant argument on it is MDL008 "takes no arguments" (`crates/grimble-model/src/check.rs:933-978`). A pack atom can declare `args = "path|host|name|string"` (`args.rs:62-73`). The core rows' comma lists (`args = "host,port,scheme,class"`, `atoms.toml:104`) are carried as metadata (`crates/gob-ir/src/core_pack.rs:214-217`). They do not create slots. Whether anything reads them is not verified.
- Validation (`args.rs:130-163`). A path is a glob with no `..`, braces or classes. A host is `host[:port]`, lowercase, with at most a `*.` prefix of two or more labels, and refused over shared-tenant suffixes (`args.rs:540-582`). An env name has no `=` or whitespace. A binary has no whitespace.
- Breadth rules (`check.rs:980-1003`). `may net.connect` with no argument is MDL008. The open host `"*"` needs `until=`.

### 1.2 What the binder extracts from a call

- `attach_args` runs only when some grant or `never` claim carries arguments (`caps.rs:2650-2664`). It parses each used file once with `gob_symbols::call_args` and matches each use to the one call on its line with the same last callee segment, or the same byte offset for an aliased spelling (`caps.rs:2719-2808`).
- `call_args` folds Rust, Python, TypeScript and Go only. Every other language returns nothing (`crates/gob-symbols/src/call_args.rs:81-90`). It folds string literals, literal concatenation, f-strings and templates without interpolation, tuples, lists and arrays, `Path::new` / `String::from` style wrappers, and names bound once to a foldable value. Constants are per file (`call_args.rs:105`, `:241-336`). An interpolated string keeps its literal head as `Prefix` (`call_args.rs:27-36`).
- Python subscripts such as `os.environ["HOME"]` are scanned as calls (`call_args.rs:71-77`).
- `observed_arg` turns the first argument into the compared string (`caps.rs:2510-2544`):
  - path, env name and host take a full string;
  - a host also takes a `Prefix` when the prefix already closes the authority (`host_of_prefix`, `caps.rs:2502-2506`), and a two-element `(host, port)` tuple;
  - a binary takes the first token of a shell string, or `None` when the string holds a shell metacharacter (`shell_program`, `caps.rs:2479-2484`), or the first element of an argv list.
  - Copies and renames pick the source or destination slot (`caps.rs:2516-2531`, `:2557-2601`).
- A receiver-style use (`.read_text`, a typed `Type.method`) has no argument except a Python `Path("lit").m()` (`caps.rs:2730-2779`). The exception is `net.connect`, which reads the method's first argument (`caps.rs:2733`). For `ureq::Agent.run(request)` that argument is a request, not a URL, so it never folds.
- A use carried into a calling node keeps the callee site's folded argument (`moved = u.clone()`, `caps.rs:2195`; `attach_args` runs before `propagate_cross_node`, `caps.rs:2004-2005`). A literal inside a helper therefore narrows its callers too. A parameter at the helper's site stays `None`: there is no parameter substitution. CAP 6.3's effect polymorphism is not implemented (no code found for it).

### 1.3 Judging

- `judge` compares the values (`args.rs:167-181`):
  - paths: a lexical glob, where `..` above the start never matches and a glob character in the observed value is Unknown (`args.rs:461-474`);
  - hosts: case-insensitive labels, the last `@` wins, and the default port comes from the scheme (`args.rs:585-634`);
  - names and binaries: exact equality.
- **A grant host with no port means port 443 only** (`args.rs:628-633`). An observed host with no known port is Unknown.
- `judge_use` returns Unknown when the use has no folded argument (`caps.rs:3214-3238`). The only exception is the open host `"*"`, which covers an unfolded host (`caps.rs:3218-3225`).
- `coverage` folds a node's grants into Covered, Mismatch or Unknown (`caps.rs:3241-3275`). A grant with no argument covers any argument.

### 1.4 Fail-closed rule

- A Mismatch is a decided CAP001 Error that names both the observed argument and the granted ones (`caps.rs:4014`).
- Unknown is CAP001 Unresolved with reason `UnresolvedArgument` (`caps.rs:3804-3812`). It is emitted with `required = true`, so it gates whatever the node's trust and whatever `[grimble] unknowns` says (`caps.rs:4043-4062`). The message reads "an argument-restricted grant cannot be checked against a dynamic argument".
- It passes only through a covering grant with the slot open, or an `accept CAP001 ... reason="unresolved-argument"` (`pass_hint`, `caps.rs:3817-3822`; CAP 4.4, `capabilities.md:165`). This already satisfies the owner rule "unknown fails closed". Every proposal below keeps it unchanged: a new slot whose value does not fold is `UnresolvedArgument`, never a pass.

### 1.5 Tests that pin the behaviour

- Python, in `crates/grimble-bind/tests/it/caps.rs`:
  - path in and out, and `..` escapes: `:641-710`;
  - a dynamic host gates the run: `:715-730`;
  - a literal or protocol-relative granted host passes: `:735-742`;
  - the open host covers an unfolded host: `:747-752`;
  - tuple host and userinfo trick: `:769-783`;
  - env name: `:788-794`;
  - `subprocess.run(["git", ...])` against `process.spawn("git")` and `("curl")`: `:799-805`;
  - an argument-less grant covers everything: `:810-816`.
- TypeScript, in `crates/grimble-bind/tests/it/caps_langs.rs:231-345`: `fetch` with a literal, a constant, `new URL`, a foreign host, a computed URL, prefix hosts and protocol-relative URLs.
- Go: `caps_langs.rs:555+`.
- Copy direction: `tests/it/caps.rs:1498-1512`.
- Matching primitives: `crates/grimble-model/src/args.rs:640-898`.

## 2. Per-atom audit

"Static" is how often the narrowed value is decidable at the call, by adapter. **Callee-derived** means the value is fixed by which callee matched (the vocabulary row), not by an argument, so it is always decidable when the use itself is. **Argument-derived** means it depends on a literal at the call. Cost: S is up to about a day with tests, M a few days, L a design plus several slices.

| Atom | Narrowing now | Narrowable value | Rust | Python | TS/JS | Shell | Proposed grant | Cost |
|---|---|---|---|---|---|---|---|---|
| `fs.read` / `fs.write` | yes, path glob | path; later root (`tmp`, `home`, `repo`) and ops | argument-derived; about 1% literal in product code (section 3) | literal paths common in scripts | literal | none: no extraction | today `may fs.write("out/**")`; later rooted `may fs.write(tmp="**")` | rooted plus join folding: L |
| `net.connect` | yes, `host[:port]` | host, port, later scheme and class | literal URL or `(host, port)`; `ureq::Agent.run(req)` never | literal URLs common | `fetch` literal or prefix | none | add the port wildcard: `may net.connect(host="127.0.0.1", port="*")` | `port="*"` S; request-builder fold M; parameter flow L |
| `net.listen` | yes, same kind | bind address and port | `bind("127.0.0.1:0")`, `bind(("127.0.0.1", port))` | literal | literal | none | `may net.listen("127.0.0.1:*")` | S, same change |
| `env.read` | yes, exact name | variable name; secret class already derived | literal or same-file const; `current_dir` / `current_exe` have no name | literal and subscript | `process.env.NAME` detected but not folded (probe 3) | none | today `may env.read("HOME", "PATH")`; add the pseudo-names `"@cwd"`, `"@exe"` (Q3) | TS S; pseudo-names S |
| `env.write` | yes, exact name | variable name; cwd changes are not names | `set_var` literal; `set_current_dir(path)` judged as a name | `os.chdir(path)` the same | not detected | none | split cwd out: `may env.write("@cwd")` or a separate `env.cwd` atom (CAP 3.4) | S |
| `process.spawn` | yes, program | program; later argv prefix and `shell` | `Command::new("git")` literal; `Command::new(exe)` in the runner never | argv list literal common; `sys.executable` never | not verified | no argument extraction; `git` in a script is not even a use (`crates/gob-symbols/src/capvocab.rs:747-751`) | today `may process.spawn("git")`; add `shell="false"` (Q1) | `shell` slot M; runner projection L |
| `ffi` | no | symbol (Rust callee path) or library (Python loader literal) | callee-derived, 100% when resolved | `ctypes.CDLL("lib")` argument-derived | n/a | n/a | `may ffi("libc::O_NONBLOCK")`, `may ffi("lib:libc.so.6")` | M (new kind `symbol`) |
| `rng` | no | kind: `crypto` or `fast` | callee-derived | callee-derived (`secrets` vs `random`) | n/a | n/a | `may rng("crypto")` | M (row tag) |
| `clock` | no | kind: `wall`, `monotonic` or `sleep` | callee-derived | callee-derived | n/a | n/a | `may clock("monotonic")` | M (row tag, shared with rng) |
| `stdio.write` | no | stream: `stdout` or `stderr` | callee-derived (`println!` vs `eprintln!`) | `print` vs `sys.stderr.write` | n/a | n/a | `may stdio.write("stderr")` | M (row tag) |
| `stdio.read` | no | none useful (always stdin) | | | | | no | |
| `thread` | no | op (thread vs task); count from a literal pool size | callee-derived op; count rarely literal | `ThreadPoolExecutor(max_workers=4)` sometimes | | | `may thread("task")`; count not recommended | M |
| `exit` | no | exit code | literal usually | literal usually | | | not recommended: no security payoff | |
| `unsafe` | no | operation: transmute or asm | callee-derived | `ctypes.*`, `mmap` | | | `may unsafe("mem::transmute")` with the same `symbol` kind as ffi | M (rides on ffi) |
| `code.eval` | no | source text or kind | | eval source literal is rare, and a literal eval should be rewritten, not granted | `eval`, `Function` | `sh.eval` | not recommended; at most `kind` (CAP 3.5 `eval(kind)`) | |

Per-atom notes, where the table is not enough:

- **`fs.*`**: the slot exists but is almost never satisfiable in Rust product code, because paths are built by `root.join(..)` from runtime roots. 2 literal out of 256 `fs.read` sites and 0 out of 179 `fs.write` sites (section 3). The payoff is high (CWE-22, CWE-73), but only after CAP 3.2's rooted globs and recognised root calls (`tempfile`, `dirs::home_dir`, `std::env::temp_dir`) with `join` folding. A `join` of a non-literal segment must stay Unresolved, never "inside the root", because a segment can hold `..` (CAP 3.2, `capabilities.md:87`).
- **`net.connect` / `net.listen`**: the loopback-on-a-runtime-port case is real in this repository. Four grant comments say it outright: "a host grant needs a static port" (`design/caps/crunk.grmb:44-46`). `judge_host` treats a missing port as Unknown and a grant without a port as 443 (`args.rs:628-633`). Port `0` (pick any) is refused in a grant (`args.rs:550`), so `TcpListener::bind("127.0.0.1:0")` cannot be granted by host at all. Proposal: `HOST:*` matches that host on any port, including an observed host with no port. `*:*` and `*.x:*` are refused, so the open-host rules do not get a wider spelling. A hostname under `:*` still needs `until=` (Q2). The design's `class` slot (CAP 3.1, `loopback`, `private`, `public`) is the general form. `127.0.0.1:*` and `[::1]:*` cover this repository without it. `localhost` is a name: CAP 3.1 says a class over a hostname is Unresolved (`capabilities.md:64`), so `localhost:*` is a textual host grant, not a class (Q2).
- **`env.read`**: `env::current_dir` and `env::current_exe` are `env.read` rows (`atoms.toml:315-316`) with no name argument. Once any `env.read` grant in a node names variables, every `current_dir()` call in that node becomes `UnresolvedArgument` and gates. 12 of the 37 `env.read` grants here mention the working directory or the executable, and 24 non-test Rust lines call them. Proposal: the binder reports the observed name `"@cwd"` / `"@exe"` for those two rows, so `may env.read("HOME", "@cwd")` is decidable. The alternative is to split them into CAP 3.4's `env.cwd` (Q3). Secret-class reads already escalate below `trusted` (`caps.rs:3754-3800`).
- **`process.spawn`**: the narrowing the owner cites is exactly `bin`. `argv`, `shell` and `env` are specified but not built (`capabilities.md:134`). `shell=false` is the highest-value missing slot (CWE-78). It is literal almost everywhere it is written (Python `shell=True` is a keyword literal), and `os.system` and `child_process.exec` are shell by row. Rust spawns in this repository all go through `gob_exec::Runner` with `Spec { program: Program::Git, .. }`. The program is a statically known enum variant at the caller (`Program::Git` 71 uses, `Program::Cargo` 17, `Program::Tool { name }` 72, from `grep -o`, test code included), but the binder only sees `Command::new(exe)` inside the runner. Narrowing the repository's spawns therefore needs a provider projection: CAP 5.3 "narrowing the carried use to the declared arguments", recorded as not implemented at `capabilities.md:230`. For example `provides process.spawn via "crates/gob-exec/src/runner.rs::Runner.run"` plus a pack row mapping `Program::Git -> "git"` and `Program::Cargo -> "cargo"`. `Tool { name }` and `Sibling { name }` fold only when `name` is a literal. That is L.
- **`ffi`**: every `may ffi` grant here (8) exists because `gob-fs` writes `libc::O_NONBLOCK` (`crates/gob-fs/src/ensure.rs:161`), a constant matched by the `libc::*` row (`atoms.toml:459`). A `symbol` kind would let those grants say `may ffi("libc::O_NONBLOCK")`, so a later `libc::system` or `dlopen` would be a decided CAP001. Better still, a `libc` constant should not be an ffi use at all (Q4). The 5 `ffi` accepts are `unresolved-edge` receiver mistyping and are unaffected.
- **`rng`, `clock`, `stdio.write`, `thread`, `unsafe`**: callee-derived kinds need a tag per vocabulary row (for example `[[vocab]] class = "rng" kind = "crypto"`). Then the value is always decidable once the use is, so the fail-closed rule only bites on a May use, as it does today. The payoff is policy (determinism, "crypto rng only for tokens", "logs to stderr") more than security, except `rng("crypto")` (CWE-338).
- **`exit`, `code.eval`, `stdio.read`**: no recommended narrowing. An exit code or an eval source in a grant would certify the wrong thing. `code.eval` should stay all or nothing.
- **Shell and GitHub Actions**: no argument extraction at all (`call_args.rs:81-90`), so any argument-scoped grant over a shell use fails closed. For shell `process.spawn` the command word is the program and is static except for `$c` (`crates/gob-symbols/src/shell_uses.rs:1-20`). But only shells and wrappers are spawn rows (`capvocab.rs:747-751`), so `git` in a script is not a use at all. That is a recall question before it is a narrowing one (Q5). For Actions, `gha.action` (`atoms.toml:588-595`) could narrow by action reference, which is always static. CI001 pinning already covers most of that.
- **Java, C#**: detectors exist (`atoms.toml:567-582`) but `call_args` returns nothing, so every argument-scoped grant fails closed there. Adding them to `call_args` is M per language.

## 3. How often the value is static: a census of this repository

This census was produced by regex (scratch script, not committed), not by the binder. It over-counts "literal" because it treats any `UPPER_CASE` identifier as a constant. The binder folds a constant only from the same file (section 1.2). The cut between product and test code is crude: Rust code after the first `#[cfg(test)] mod`, and `tests/`, `benches/` and `test_*` paths. Directories `target`, `.git`, `node_modules`, `.claude`, `conformance` and `notes` were skipped.

| Language | Atom | Product literal | Product computed | Test literal | Test computed |
|---|---|---|---|---|---|
| Rust | `env.read` (`env::var`, `env::var_os`) | 54 | 18 | 54 | 16 |
| Rust | `env.write` | 0 | 1 | 0 | 0 |
| Rust | `fs.read` (`fs::read*`, `File::open`, `read_dir`, `metadata`) | 2 | 254 | 6 | 796 |
| Rust | `fs.write` (`fs::write`, `create_dir*`, `remove*`, `rename`, `copy`, `File::create`) | 0 | 179 | 2 | 2075 |
| Rust | `net.connect` (direct `TcpStream::connect`, `ureq::get` and similar) | 0 | 0 | 0 | 9 |
| Rust | `net.listen` | 0 | 1 | 12 | 3 |
| Rust | `process.spawn` (`Command::new`, clap files excluded) | 2 | 9 | 102 | 40 |
| Python | `env.read` | 4 | 0 | 2 | 1 |
| Python | `fs.write` | 1 | 7 | 5 | 22 |
| Python | `process.spawn` | 1 | 2 | 3 | 3 |
| TS/JS | `env.read` / `fs.write` / `net.connect` / `process.spawn` | 0 / 0 / 0 / 0 | 0 / 2 / 0 / 1 | 1 / 0 / 1 / 0 | 0 / 0 / 1 / 0 |

A finer count of Rust `env::var` lines in non-`tests/` files (88 lines, `#[cfg(test)]` bodies and test strings included):

- 48 pass a string literal;
- 15 pass a bare `UPPER` constant, which folds only if it is defined in the same file;
- 5 pass a path-qualified constant, which folds wrongly or not at all (bug 01M9ZPGD46DPXDW15RC0DZAK5N);
- about 20 pass a computed name, for example `gob-term/src/caps.rs:41` iterating a list and `gob-cli/src/presence.rs:29` through a closure.

Reading: environment names are static in roughly 55 to 70% of Rust sites and nearly all Python sites. Network hosts in this repository's product code are never static at the call. Programs are static at the caller (`Program::Git`) but never at the spawn. Paths are essentially never static.

## 4. Effect on this repository's model

Grant counts are `may` lines in `design/**/*.grmb`: `clock` 31, `env.read` 37, `env.write` 1, `exit` 8, `ffi` 8, `fs.read` 34, `fs.write` 29, `net.connect` 6, `net.listen` 4, `process.spawn` 15, `rng` 4, `stdio.read` 8, `stdio.write` 18 (203 in all). No `forbid` exists.

There are 25 CAP001 accepts, all in `design/model.grmb`: `ffi` 6, `net.connect` 5, `env.read` 4, `clock` 3, `stdio.write` 3, `rng` 2, `process.spawn` 1, `unknown-callee` 1. All 25 carry `reason="unresolved-edge"` (by `grep -c`), from receiver typing or a mistyped `.get`. **No accept is about an argument, and none would be removed by any narrowing below.** Narrowing only tightens grants. It can add accepts where a narrowed grant meets a computed argument.

| Atom | Grants | Would narrow with the first slice | Would narrow later | Still broad, and why |
|---|---|---|---|---|
| `net.listen` | 4 | 4 with `"127.0.0.1:*"`: `crunk.grmb:44` (`server.rs:340` binds `("127.0.0.1", port)`), `crunk.grmb:47` (test sites not verified), `frob.grmb:53` (`http.rs:154`, `:238` bind `"127.0.0.1:0"`), `frob.grmb:56` (`source.rs:697`, `:875`) | | |
| `net.connect` | 6 (5 are `"*"`) | `crunk.grmb:46` (`gallery.rs:124` connects `("127.0.0.1", port)`) | `crunk.grmb:45` only if `addr` (`triage.rs:76`) folds (not verified) | `frob.grmb:52` and `:54`: the URL is a parameter fed to a request builder, so the request-builder fold is not enough and parameter flow (L) is needed. `model.grmb:87`: support scripts, not verified. `frob.grmb:55` is already `"127.0.0.1"`, so port 443 only; how its test uses pass today is not verified |
| `process.spawn` | 15 | 3 with no code change: `frob.grmb:59` (`crates/frob/build.rs:17` `Command::new("git")`), `gob.grmb:85` (`crates/gob-check/build.rs:15`), `repo_support.grmb:44` (`packaging/pypi/render.py:52` `["cargo", ...]`). Whether `build.rs` is scanned is not verified: `system-requirements.md:35` says it is not, yet the grants exist | 5 with runner projection (L): `crunk.grmb:50`, `frob.grmb:60`, `grimble.grmb:36-37`, `gob.grmb:86` | 7: script helpers taking `args` or `argv` (`cone-compare.py:50`, `frob-suggest.py:382`), `sys.executable`, test binaries through `env!("CARGO_BIN_EXE_..")`, and `test_scaffolding.grmb:16` |
| `env.read` | 37 | 0 safely: any computed read or `current_dir` in a grant's scope gates (section 2) | an estimated 15 to 20 file-scoped grants with literal names (for example `crunk.grmb:19` CI, `:20` NO_COLOR, `gob-log` FROB_LOG), after `@cwd` / `@exe` and the const fix. Not verified per grant | the 3 "reached through" grants, and the grants over computed reads (gob-term, gob-cli presence, gob-git read) |
| `env.write` | 1 | 0: `frob.grmb:36` is `set_current_dir`, which needs `@cwd` | 1 | |
| `ffi` | 8 | 0 | 8 with `symbol` (`"libc::O_NONBLOCK"`) | |
| `fs.read` / `fs.write` | 34 / 29 | 0 | few: rooted grants for temp-dir writers (tests, `repo_support.grmb:34`, `:40`) | most: paths under the checkout or the user cache dir built at runtime |
| `rng`, `clock`, `stdio.write` | 4 / 31 / 18 | 0 | all, as a kind tag (`rng("fast")` for retry jitter) | |

## 5. Ranking: security payoff times static determinability

Payoff is the CWE weight and how much authority the broad grant hands out. Determinability is from sections 2 and 3, for this repository and for typical consumer code.

| Rank | Change | Payoff | Determinable | Cost | Why this place |
|---|---|---|---|---|---|
| 0 | Fix the path-qualified const fold (bug 01M9ZPGD46DPXDW15RC0DZAK5N) | high: a fail-open in every narrowed grant | n/a | S | a prerequisite: narrowing that can pass the wrong value is worse than none |
| 1 | `port="*"` wildcard (built) for `net.connect` and `net.listen` | high (CWE-918, CWE-668): replaces `"*"` and unscoped listen grants with loopback only | high: the host is a literal, only the port is runtime | S | narrows 5 of 10 network grants here; no new grammar beyond the named slots |
| 2 | `process.spawn` `shell` slot (`shell="false"`) | high (CWE-78) | high: the keyword literal, or shell by row | M (named-slot grammar, Q1) | the most common injection shape |
| 3 | `env.read` / `env.write`: `@cwd` / `@exe` pseudo-names, and TS `process.env.NAME` folding | medium (CWE-526; secret class already escalates) | 55-70% in Rust, high in Python and TS | S + S | makes the existing slot usable in nodes that also read the cwd |
| 4 | `ffi` / `unsafe` `symbol` kind (callee-derived) | medium-high (CWE-111, CWE-119): turns 8 open ffi grants into one constant | 100% callee-derived | M | high certainty, small blast radius |
| 5 | `process.spawn` provider projection (`Program::Git -> "git"`) | high (CWE-78) for this repository's product code | high at callers (enum variant), zero at the spawn | L | needs CAP 5.3 argument narrowing on `provides`, or CAP 6.3 polymorphism |
| 6 | `net.connect` through request builders and parameters | high for product hosts (frob self update, mirror) | low here: the URL is a parameter | L | needs parameter flow; a request-builder fold alone does not reach these sites |
| 7 | `fs.*` rooted globs plus join folding | high (CWE-22, CWE-73) | very low in Rust (about 1%); better for `tmp` roots | L | specified in CAP 3.2; worth doing for the `tmp` root first |
| 8 | Callee-derived kind tags: `rng`, `clock`, `stdio.write`, `thread` | low to medium (`rng("crypto")`, CWE-338) | 100% | M (one mechanism for all four) | policy value rather than security value |
| 9 | Java and C# in `call_args`; shell spawn recall | medium for consumers | varies | M each | today every argument grant there fails closed, which is safe but useless |
| no | `exit` code, `code.eval` source, `stdio.read` | none | | | a grant would certify the wrong thing |

## 6. Recommended first slice

One ticket each, landing in this order. Every item keeps "unknown fails closed": a value that does not fold stays `UnresolvedArgument` with `required = true` (`caps.rs:4043-4062`).

1. **Bug 01M9ZPGD46DPXDW15RC0DZAK5N** (S). In `eval_rust`, a `scoped_identifier` folds only when its path names the current module (`self::`, or a bare name), or when it resolves through the file's own `use` to a constant this file defines. Anything else is `None`. Regression: probe 2 of section 9 as a `call_args` test plus a `grimble-bind` CAP001 test.
2. **`port="*"`** (S, built: ticket 01M9ZXK665XDC0PHKZ00X4CCPM).
   - `validate_host` accepts a `:*` port suffix on a canonical pattern when the host is a literal IP or a name, and refuses `*:*`; the written form is the slot `port="*"`.
   - `judge_host` matches the host on any port, including an observed host with no port.
   - `suggest_arg` proposes `host="127.0.0.1", port="*"` when the observed port is `0` or unfolded and the host is loopback.
   - A hostname with `port="*"` does not need `until=`; only the open host `host="*"` does.
   - Tests: `bind("127.0.0.1:0")`, `bind(("127.0.0.1", port))`, `connect(("127.0.0.1", port))` and a Python f-string URL with a computed port (probe 1 and 3 shapes). Each passes under `host="127.0.0.1", port="*"` and stays a decided mismatch under `host="10.0.0.1", port="*"`.
   - Then narrow `crunk.grmb:44`, `:46`, `:47` and `frob.grmb:53`, `:56` in the same change.
3. **TS `process.env.NAME`** (S). Report the property name, or a literal bracket key, as the observed name. A computed key stays `None`. Probe 3 shows the use is detected and the argument is not.
4. **Narrow the three literal spawn grants** (model-only, no code): `may process.spawn("git")` at `frob.grmb:59` and `gob.grmb:85`, and `may process.spawn("cargo")` at `repo_support.grmb:44`. This first confirms that `build.rs` uses are seen (section 4).

Expected effect: 5 of the 10 network grants and 3 of the 15 spawn grants become argument-scoped. No accept is added if the census holds. If an accept is needed, that is the signal the census missed a computed site. Next, in order: the `@cwd` / `@exe` pseudo-names and env grants, then the `shell` slot (after Q1), then the `ffi` `symbol` kind, then the runner projection.

## 7. Open owner questions

- **Q1. Named-slot spelling. Resolved (owner, 2026-12-16): `NAME="value"`.** One spelling everywhere an argument is named, `forbid ... except` included, to match the `KEY="value"` of `because=`, `at=` and `until=`. The colon form was removed, not aliased. See LANGUAGE.md 7.1. Slot names: `host`, `port` (net), `program` (process.spawn), `name` (env), `path` (fs).
- **Q2. Port wildcard and loopback. Resolved for the wildcard: `port="*"`.** The `class="loopback"` slot stays open.
  - Is `port="*"` acceptable, or do you want the CAP 3.1 `class="loopback"` slot instead?
  - Should a hostname such as `localhost` with `port="*"` be allowed? It is DNS-resolved, so it is not provably loopback.
  - Should a hostname with `port="*"` need `until=`, as the open host does?
- **Q3. Cwd and executable reads.** Should they become the pseudo-names `"@cwd"` / `"@exe"` inside `env.read` / `env.write` (smaller change), or separate atoms `env.cwd` and `process.self` (cleaner; a pack minor bump with migration of 12+1 grants)?
- **Q4. `libc` constants.** Should `libc::O_NONBLOCK` (a constant, not a call) stop being an `ffi` use? That would retire all 8 `ffi` grants here outright, without a `symbol` kind.
- **Q5. Shell recall.** Should every shell command word be a `process.spawn` use, so `may process.spawn("git")` is meaningful for scripts? That raises the use count of every script sharply.
- **Q6. Provider projection versus polymorphism.** For the gob-exec runner, should grimble learn a pack-declared projection (`Program::Git -> "git"`), or the general CAP 6.3 parameter substitution? The projection is smaller and specific to this repository. Polymorphism also fixes `net.connect` through `get(url)` helpers.
- **Q7. Ratchet.** Once the first slice lands, should `grimble status` or a lint flag an argument-less `may` on an atom whose observed uses all fold, so narrowing is suggested and not only possible? `shrink` already proposes the narrowest grant text (`caps.rs:3418` area, not verified in depth).

## 8. Not verified

- How `frob.grmb:55` `net.connect("127.0.0.1")` passes the update tests today. Port 443 is implied, and the URLs carry runtime ports.
- Whether `build.rs` files are scanned as capability uses.
- Whether `crunk.grmb:45`'s `addr` (`triage.rs:76`) folds.
- Whether `model.grmb:87`'s support scripts have literal hosts.
- TS and JS `process.spawn` argument extraction (`child_process.spawn("git")`). The binary path in `observed_arg` should apply, but it was not probed.
- The per-grant `env.read` estimate (15 to 20) in section 4.
- Whether the core pack's comma `args` metadata (`core_pack.rs:214-217`) is read anywhere.
- Every census figure in section 3 (regex, not binder).

## 9. Probes

Each probe ran `grimble check --json` in a fresh `git init` plus `grimble init` repository under the session scratch directory, with one `node probe : trusted { kind component; owns "src/**"; ... }`. CAP001 findings were read from `data.findings`.

1. **Rust, grants `net.listen("127.0.0.1:8080")`, `net.connect("127.0.0.1:8080")`, `process.spawn("git")`, `env.read("HOME")`.**
   - Passed: `TcpListener::bind("127.0.0.1:8080")`, `Command::new("git")` and `env::var("HOME")`.
   - Each gated as CAP001 "argument that cannot be resolved statically" (`required`, although the node is `trusted`):
     - `TcpListener::bind(("127.0.0.1", port))`;
     - `TcpStream::connect(("127.0.0.1", port))`;
     - `Command::new(exe)` with `exe` a parameter;
     - `env::var(k)` with `k` a parameter.
2. **Rust fail-open.**
   - Setup: `src/other.rs` has `pub const K: &str = "AWS_SECRET_ACCESS_KEY";`, and `src/lib.rs` has `const K: &str = "HOME";` with `env::var(K)` and `env::var(crate::other::K)`.
   - Under `may env.read("HOME")` there was no CAP001.
   - Under `may env.read("PATH")` there was one CAP001 reporting observed argument `"HOME"` for both `lib.rs:5` and `lib.rs:6`.
   - So `crate::other::K` is folded to the local `K`.
3. **Python and TypeScript, grants `env.read("HOME")`, `process.spawn("git")`, `net.connect("127.0.0.1:8080")`.**
   - Passed: `subprocess.run(["git", "status"])` and `os.environ["HOME"]`.
   - Gated as Unresolved:
     - `os.system("git status; rm -rf /")` (shell metacharacter);
     - `urlopen(f"http://127.0.0.1:{port}/x")` (port unknown);
     - TypeScript `process.env.HOME` and `process.env["HOME"]` (detected, argument not extracted).
