# Required findings: changes awaiting independent review

Ticket 01MA3XCEY692ZD9GCT9QWTAZKM. Nothing here was approved by its author; a separate reviewer approves or rejects each row.

## 1. Pure-dependency vouches (core-effects 1.8.0 to 1.9.0)

Mechanism: `[[pure_dependency]]` rows (`lang`, `crate`, `reason`) in `packs/core-effects/atoms.toml` (embedded copy identical). `grimble-bind` `caps/silent.rs` treats a listed root as vetted, like a crate with a vocabulary row. `core_effects::locked` pins each row as `pure:rust/<crate>` in `grimble.packs.lock`; the pack version is bumped and the lock regenerated with `GOB_REGEN_CORE_LOCK=1` (the explicit update path). Review question for every row: is the claim true for the crate as built in this workspace (feature set in `Cargo.toml`)?

| Finding | Change | Why true |
|---|---|---|
| CAP001 unvouched-dependency, all nodes | `tracing`, `tracing_core` pure | the macros hand an event to the process-global subscriber; stderr output is performed where `gob-log` installs it and is judged there |
| same | `serde`, `serde_json`, `serde_saphyr`, `toml`, `toml_edit`, `postcard`, `quick_xml` pure | in-memory (de)serialisation; `from_reader`/`to_writer` act only through the reader or writer the caller passes |
| same | `regex`, `strsim`, `similar`, `unicode_normalization`, `semver`, `sqlparser`, `syn`, `quote`, `proc_macro2`, `darling`, `error_set`, `schemars` pure | pure text, token or syntax-tree computation |
| same | `blake3`, `sha2` pure | hashing bytes; `blake3` `mmap` feature is off (workspace dependency is `blake3 = "1"`), so no function opens a path |
| same | `indexmap`, `petgraph`, `inventory` pure | in-memory containers; `inventory` iterates statics only |
| same | `anstyle`, `taffy` pure | style values and a layout solver over in-memory trees; `taffy` built with default features off |
| same | `jsonschema` pure | `default-features = false` in the workspace removes the file and network reference resolvers |

Deliberately not listed (real effects): `jiff` (clock), `ulid` (clock and rng), `clap` (argv, env), `which` (PATH, fs), `walkdir` (fs), `nix` (process, signals), `rusqlite` (fs, db), `tracing_subscriber` (stderr), `insta`, `proptest`, `criterion`, `gungraun`, `assert_cmd`, `trybuild`, `gix`, `zip`, `parley`, `cosmic_text`, `tree_sitter` (has dot-graph writers), `libfuzzer_sys`.

## 2. Findings still required after this change (before: 42 in the local run, after the listed rows: see report)

Each needs a design decision or a resolver improvement; none is drafted as an accept because the sites are many and an accept is per site.

| Finding | Needed | Why not drafted |
|---|---|---|
| CAP001 unvouched-dependency x7 (crunk, frob, gob, grimble, gob_tools, gob_tests, repo_support) | effect rows (honest atoms) for `jiff`, `ulid`, `clap`, `which`, `walkdir`, `nix`, `rusqlite`, `tracing_subscriber` and the test crates, then grants for the true uses | each row makes real uses visible and each needs a narrow reviewed grant |
| CAP001 opaque-value x7 | function-value parameters (`f`, `read`, `is_sep`, `say`, ...) are true opaque calls; honest forms are a rewrite to a named function or a per-function accept | hundreds of sites |
| CAP001 thread, clock, rng, stdio.write on grimble, gob_tools, gob_tests | grants such as `may thread at "crates/gob-exec/src/runner.rs"` | true uses reached through `Runner.run` and `gob_log::init`; grant paths need owner choice |
| SYS013 x6, SYS014 x8, FLOW006 x2 | unresolved edges: `<call on a receiver of unknown type or an ambiguous name>` and `<dynamic>` fan-outs, edges from test files into other nodes | resolver precision (receiver typing); not fixable by a model edit |
| TOOL001 x5 | environment only: untrusted `cargo` digest, `uvx` missing | local machine, not repo state |
