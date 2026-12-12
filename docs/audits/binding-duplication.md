# Language-binding duplication audit

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Tickets 01M9GT8PVCRGP9H1H94MSTVH4P (lexical scanning where a parse exists) and 01M9GT8WP8WABB5GEB0T4E3DC6
(repeated coverage-provider walks). Audit only: no behaviour changed.

Method: lines trimmed, blank and `//` lines dropped, then maximal runs of 8 identical consecutive lines
(5 for the small coverage crate) matched across files. Line numbers are source lines of the run start.
Scope: `gob-symbols` per-language adapters and `graph/*.rs`, `frob-evidence/src/coverage/*`,
`grimble-lints/src/**`, `frob-tests/src/node.rs`.

## 1. Lexical scanning where a real parse is available

| # | Site | What is scanned as text | Parse available |
|---|------|-------------------------|-----------------|
| 1 | `crates/frob-tests/src/node.rs:130` `imports_any` | JS/TS test file `lines()`, `starts_with("import")`, `contains("require(")` and a quoted specifier | tree-sitter TypeScript (`gob_symbols` already parses these files; import edges exist in `typescript/imports.rs`) |
| 2 | `crates/grimble-lints/src/err.rs:155,175,195,216` `strip_comments`, `split`, `catch_all`, `rethrows_or_logs` | handler span re-tokenised by hand: comment stripping, brace/colon split, `catch (...)` header words, log-word search | the handler is already a parsed node (`handler_site` gets a `Span`); header, body and comments are child nodes |
| 3 | `crates/grimble-lints/src/typing.rs:206` `scan_csproj` | `text.find("<Nullable>")` on XML | XML parser (none in the crate); `gob-symbols` has a `dotnet.rs` project reader |
| 4 | `crates/grimble-lints/src/typing.rs:229` `scan_pyproject` | hand-rolled TOML tables via `lines()` and `split_once('=')` | `toml` is already a workspace dependency; tree-sitter-toml-ng is built |
| 5 | `crates/grimble-lints/src/typing.rs:112-182` `strip_json_comments`, `json_value` | byte scanner for `tsconfig.json` (JSONC) | any JSON(C) parser; `json_value` re-implements key lookup |
| 6 | `crates/grimble-lints/src/unity_input.rs:103-118` | `replace(' ', "")` + `contains("Input=")` / `"usingstaticUnityEngine.Input;"` on using directives | the `using_directive` node's children (alias name, `static` flag) |
| 7 | `crates/grimble-lints/src/unity_physics.rs:131-152` | `split_whitespace().collect()` then `contains("isKinematic=true")` on a class body | assignment nodes in the parsed class |
| 8 | `crates/grimble-lints/src/testq/nondet_script.rs:67-69`, `testq/nondet_cs.rs:56` | `args.contains("Math")`, `"Date"`, `"setTimeout"` on whole call-argument text (substring: matches `MathUtils`, `Datetime`) | identifier/member-expression nodes of the argument |
| 9 | `crates/grimble-lints/src/testq.rs:373-376`, `unity_hot.rs:249,278`, `unity_pass.rs:41` | `contains("Skip")`, `"IEnumerator"`, `"null"`, `"UnityEngine"` on node text | node kinds and named fields |
| 10 | `crates/grimble-lints/src/{pass,pair_pass,res_pass,time_pass,typing_pass}.rs` | `f.text.lines().collect()` to map byte offsets back to line text, repeated in 6 passes | the parse already carries line starts (`LineIndex`-style); one shared helper suffices |

Counts: `gob-symbols/src/graph/*.rs` has 6 text-ish calls in total (`.lines()/starts_with/contains("`), all on
paths or names, not source text: the graph layer is clean. `grimble-lints` has 59 occurrences in 24 files;
rows 2-10 are the substantive ones, the rest are literal-shape checks on already-extracted strings.

## 2. Top 10 duplicated blocks across the per-language bindings

Paths relative to `crates/`. "Lines" is the maximal matched run (non-blank, non-comment lines). Rows 1-7 and 9-10
are ranked within `gob-symbols`; row 8 comes from the separate, smaller `frob-evidence` scan (13 lines, so it
would rank first overall).

| # | Lines | A | B | What |
|---|-------|---|---|------|
| 1 | 17 | `gob-symbols/src/go_uses.rs:563` | `gob-symbols/src/java_uses.rs:414` | `declared` / `declared_in` parent-chain scope walk |
| 2 | 15 | `gob-symbols/src/go_uses.rs:252` | `gob-symbols/src/java_uses.rs:226` | alias-chain `resolve` with `MAX_ALIAS_DEPTH` guard |
| 3 | 12 | `gob-symbols/src/python.rs:1263` | `gob-symbols/src/python.rs:1329` | same-file twin (call-site collection) |
| 4 | 12 | `gob-symbols/src/typescript/fold.rs:452` | `gob-symbols/src/typescript/fold.rs:538` | same-file twin |
| 5 | 12 | `gob-symbols/src/go.rs:231` | `gob-symbols/src/java.rs:312` | `fn hole` (also `c.rs:407`, `shell.rs:227`: four copies) |
| 6 | 12 | `gob-symbols/src/python.rs:1416` | `gob-symbols/src/c.rs:422` | adapter tail: scope graph, view build, `base_file`, symbols/extras copy |
| 7 | 11 | `gob-symbols/src/c.rs:133` | `gob-symbols/src/shell.rs:109` | same adapter tail (also `go.rs:48`/`java.rs:47`) |
| 8 | 13 | `frob-evidence/src/coverage/python.rs:96` | `frob-evidence/src/coverage/rust.rs:87` | coverage provider test scaffolding |
| 9 | 10 | `gob-symbols/src/graph/csharp.rs:892` | `gob-symbols/src/csharp.rs:1507` | test fixture construction |
| 10 | 9 | `gob-symbols/src/graph/python.rs:104` | `gob-symbols/src/graph/typescript.rs:147` | graph build: per-symbol parent lookup into `g.index` |

Also material, but not a text-run match: the 15 `grimble-lints/src/rules/{err,pair,path,res,time,typing,unity}*.rs`
files are 35-line copies differing only in id, slug, struct name and doc line (diffed `err001.rs` vs `err002.rs`).
And the five coverage providers each repeat the recursive `read_dir` + skip-list walk:
`coverage/csharp.rs:49,75`, `coverage/js.rs:57,131`, `coverage/python.rs:36`, `coverage/rust.rs:22`, each with its
own `SKIPPED` const (`csharp.rs:25`, `js.rs:26`, `python.rs:17`, `rust.rs:17`; the Rust list is a strict subset
of the others). This is ticket ...DC6.

Overall duplication is moderate: no run exceeds 17 lines, and the dominant cost is repeated shape, not
copied bulk.

## 3. Rules that could be GRL instead of Rust

GRL packs today: `crunk-web`, `crunk-core`, `grimble-websec`, `grimble-sysdesign`, `std`. Rust-only rules that
are pure predicates over a parsed file or config key:

| Rule / scan | Why GRL fits | Blocker |
|-------------|--------------|---------|
| TYPING (tsconfig `strict`, csproj `Nullable`, pyproject mypy/pyright) | key presence and value tests on JSON/XML/TOML | GRL needs config-file (json/toml/xml) fact sources |
| ERR001 empty handler, ERR003 | node-shape query: catch node, empty or log-free body | GRL needs a catch-handler node query and a "body contains call named like log*" predicate |
| `unity_*` (UNITY201/202/301/302) | table-driven API-in-hot-path matches (`unity/table.rs`) | needs per-method scope (Update/FixedUpdate) as a GRL context |
| TIME001/TIME002 call-vocabulary parts | vocabulary tables in `time/flow/vocab.rs` | dataflow (`time/flow/*`) must stay Rust |
| testq nondet (`testq/nondet*.rs`) | call-name tests inside test functions | requires "inside a test function" context |

Stay Rust: PATH and RES flow analysis, PAIR (acquire/release pairing), the effect passes, anything needing
cross-statement dataflow.

## 4. Follow-up tickets

1. `imports_any` in `frob-tests/src/node.rs`: existing ticket 01M9GT8PVCRGP9H1H94MSTVH4P (use the parsed import list).
2. 01M9H5YCSAN41MXX1TAR4HQNZB (3 pts): ERR handlers classified from the parsed node, not `strip_comments`/`split`.
3. 01M9H5YHJHH8185AFDDF9XKN5J (3 pts): `typing.rs` config scans via `toml`, a JSON(C) parser and an XML read.
4. 01M9H5YHY4E6FRD7M7HZYQP5FZ (5 pts): share `hole`, adapter tail and scope-walk across `gob-symbols` adapters.
5. Coverage walk helper and shared skip-list: existing ticket 01M9GT8WP8WABB5GEB0T4E3DC6.
6. 01M9H5YJAJ7N6NEMGX3RV57Y0G (2 pts): collapse the 15 rule shim files with a macro or table.
7. 01M9H5YJPZ8TX9C8A0RZQ76NEV (3 pts): unity/testq substring matches on node text.
8. 01M9H5YK492XX3ZYABGCEDTR4B (5 pts): GRL for config and handler rules once fact sources exist.

No code was changed by this audit: every candidate above alters behaviour surface or needs tests, so none
qualified as trivial and clearly safe.
