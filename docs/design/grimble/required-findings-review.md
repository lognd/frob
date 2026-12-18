# Required findings: changes awaiting independent review

> **Status:** draft

Ticket 01MA45A8MS3CMK5RSMFZ087QGP. Nothing here was approved by its author; a separate reviewer approves or rejects each row.

## 1. Pure-dependency vouches (core-effects 1.8.0 to 1.9.0)

Mechanism: `[[pure_dependency]]` rows (`lang`, `crate`, `reason`) in `packs/core-effects/atoms.toml` (embedded copy identical). `grimble-bind` `caps/silent.rs` treats a listed root as vetted, like a crate with a vocabulary row. `core_effects::locked` pins each row as `pure:rust/<crate>` in `grimble.packs.lock`; the pack version is bumped and the lock regenerated with `GOB_REGEN_CORE_LOCK=1` (the explicit update path). Review question for every row: is the claim true for the crate as built in this workspace (feature set in `Cargo.toml`)?

| Finding | Change | Why true |
|---|---|---|
| CAP001 unvouched-dependency, all nodes | `tracing`, `tracing_core` pure | the macros hand an event to the process-global subscriber; stderr output is performed where `gob-log` installs it and is judged there |
| same | `serde`, `serde_json`, `serde_saphyr`, `toml`, `toml_edit`, `postcard`, `quick_xml` pure | in-memory (de)serialisation; `from_reader`/`to_writer` act only through the reader or writer the caller passes; `quick_xml`: the repo uses only in-memory readers, `from_file` is unused |
| same | `regex`, `strsim`, `similar`, `unicode_normalization`, `semver`, `sqlparser`, `syn`, `quote`, `proc_macro2`, `darling`, `error_set`, `schemars` pure | pure text, token or syntax-tree computation |
| same | `blake3`, `sha2` pure | hashing bytes; `blake3` `mmap` feature is off (workspace dependency is `blake3 = "1"`), so no function opens a path |
| same | `indexmap`, `petgraph`, `inventory` pure | in-memory containers; `inventory` iterates statics only |
| same | `anstyle`, `taffy` pure | style values and a layout solver over in-memory trees; `taffy` built with default features off |
| same | `jsonschema` pure | `default-features = false` in the workspace removes the file and network reference resolvers |

Superseded by section 1b (the real-effect crates below now have honest rows). Formerly not listed: `jiff` (clock), `ulid` (clock and rng), `clap` (argv, env), `which` (PATH, fs), `walkdir` (fs), `nix` (process, signals), `rusqlite` (fs, db), `tracing_subscriber` (stderr), `insta`, `proptest`, `criterion`, `gungraun`, `assert_cmd`, `trybuild`, `gix`, `zip`, `parley`, `cosmic_text`, `tree_sitter` (has dot-graph writers), `libfuzzer_sys`.

## 1b. Effect rows and pure rows (core-effects 1.9.0 to 1.11.0; 1.11.0 applies the independent review)

Each row names a real API and the atoms it really has; none is a silencing. A call to a vetted crate that is not named is no longer an unvouched dependency, so every name below is a statement a reviewer can check against the crate.

| Crate and name | Atoms added | Why true |
|---|---|---|
| `jiff::Timestamp::now`, `Zoned::now` | clock | read the system clock |
| `jiff::tz::TimeZone::system` | clock, env.read, fs.read | resolves the zone from `TZ`, then `/etc/localtime` or the tz database |
| `jiff::tz::db`, `jiff::tz::TimeZone::get` | fs.read, env.read | open the tz database (`TZDIR`, `/usr/share/zoneinfo`) |
| `ulid::Ulid::new`, `Ulid::generate`, `Generator.generate` | clock, rng | a ULID is the current millisecond plus random bits |
| `gix::date::Time::now_utc` | clock | wall clock |
| `gix::discover`, `gix::open` / `gix::init` | fs.read / fs.write | open or create a repository on disk |
| `gix::lock::File::acquire_to_update_resource`, `gix::Repository.{write_object,write_blob,edit_reference,edit_references,edit_references_as,tag}`, `gix::object::tree::Editor.write`, `gix::index::File.write_to` | fs.write | the gix write APIs `gob-git` calls (ledger.rs:289, 437, 488, 608, 645, 839, 930; tag.rs:61). A row for any gix name vets the whole crate, so the review required the writers to be named too; `ledger.rs` holds the `fs.write` grant, `tag.rs` gets one below |
| `which::which*` | fs.read, env.read | walks `PATH` and stats candidates |
| `walkdir::WalkDir::new` | fs.read | the walk reads directories |
| `rusqlite::Connection::open*` | fs.read, fs.write | opens or creates the database file |
| `nix::sys::statvfs::statvfs` | fs.read | stats a path |
| `nix::sys::signal::kill`, `killpg` | process.spawn | acts on another process; kept on `process.spawn` as the nearest atom until a `process.signal` atom (child of `process`) exists: ticket 01MA43EM037C8YPHP2HZKTSA48, named in the atom doc |
| `clap::Command.get_matches`, `Parser::parse`, `parse_from`, `Error.exit` | env.read, stdio.write, exit | parse argv and the environment, print help or errors, and exit the process (`get_matches_from` and `parse_from` omit env.read) |
| `clap::Command.try_get_matches`, `Parser::try_parse` | env.read | read argv and the environment but return the error instead of printing or exiting; `try_get_matches_from` and `try_parse_from` stay pure |
| `clap::Command.print_help`, `clap::Error.print` | stdio.write | print help or the error to stdout or stderr |
| `tracing_subscriber::fmt`, `fmt::init` | stdio.write | the default fmt writer is stdout (`gob_log` redirects it to stderr; the atom is the same either way) |
| `tracing_subscriber::EnvFilter::from_env*` | env.read | reads `RUST_LOG` |
| `assert_cmd::Command::{new,cargo_bin}`, `cargo::cargo_bin` | process.spawn, env.read | runs a binary and locates it through cargo's environment |
| `insta::assert_*snapshot` | fs.read, fs.write, env.read | reads the snapshot, writes `.snap.new`, reads `INSTA_*` |
| `trybuild::TestCases::new` | fs.read, fs.write, env.read, process.spawn | compiles and runs fixtures under `target/` |
| `proptest` `TestRunner::{new,new_with_rng,default}` and the `proptest!` macro (36 uses) | rng, fs.read, fs.write, env.read | OS-seeded rng, failure-persistence files, `PROPTEST_*`; the macro expands to a `TestRunner` |
| `criterion::criterion_main` | clock, env.read, fs.write, stdio.write | times, reads env, writes reports, prints |
| `criterion::Criterion::default` | clock | only the clock (per the vocabulary); the harness entry `criterion_main` carries the rest |
| `gungraun::main` | process.spawn, fs.write, stdio.write, env.read | runs the benchmark under valgrind, writes its output files, prints, reads its environment |
| `zip::ZipArchive.extract`, `cosmic_text::FontSystem::new`, `fontdb::Database::load_system_fonts`, `parley::fontique::Collection::new` | fs.read (extract also fs.write; `FontSystem::new` and `Collection::new` also env.read) | read system fonts (and the locale and font-path environment), or unpack archives onto disk |
| `tree_sitter` (pure row) | none | the only writers are the dot-graph functions, which take a caller-opened file descriptor; nothing in the workspace calls them |
| `libfuzzer_sys` (pure row) | none | `fuzz_target!` expands to the harness entry point and has no effect of its own |

## 1c. New grants

| Finding | Grant | Why true |
|---|---|---|
| CAP001 clock, gob_tools | `may clock at` the files that call the runner (`{changes,genrun,new_rule,profile,publish,wheel,wheel_smoke,ecosystem}.rs`, `{profile,ecosystem}/*.rs`; `ci.rs` and `main.rs` already hold a clock grant) | reached through the gob-exec runner deadline and poll sleep, the gob-git retry sleep and gob-time. Narrowed from `src/**` after review |
| CAP001 rng, gob_tools | `may rng at crates/gob-dev/src/{ecosystem/run,profile/fixture}.rs` | git retry jitter (RandomState) via `gob_git::run_git` |
| CAP001 stdio.write, gob_tools | `may stdio.write at crates/gob-dev/src/main.rs::main` | `gob_log::init` writes to stderr |
| CAP001 thread, gob_tools | `may thread at` the same runner-calling files plus `ci.rs` and `main.rs` | the gob-exec runner reads child output on a thread; gob-dev starts none. Narrowed from `src/**` after review |
| CAP001 stdio.write, gob_tests | `may stdio.write at crates/gob-product/tests/it/{generic_verbs,partial_flags,small_api}.rs` | `run_for_test` prints the envelope |
| CAP001 thread, grimble | `may thread at crates/grimble/src/agent_review.rs::git_out` | git runs through the gob-exec runner |
| CAP001 rng and stdio.write in tests (all nodes using the policy) | `test_scaffolding`: `may rng` on tests, benches, examples; `may stdio.write` on benches only | tests mint ULID ticket ids and run proptest; criterion_main prints the report |
| CAP001 clock, gob | `may clock at crates/gob-git/src/tag.rs::Repo[impl]` and `::Repo.create_annotated_tag` | stamps the tagger line with `now_utc`; the true user is `create_annotated_tag` (tag.rs:56), the `[impl]` grant is kept as the earlier author wrote it (not re-verified here: needed only if the checker reports the impl block as the enclosing symbol) |
| CAP001 fs.write, gob | `may fs.write at crates/gob-git/src/tag.rs::Repo[impl]` and `::Repo.create_annotated_tag` | `create_annotated_tag` writes the tag object and ref through `gix::Repository::tag` (tag.rs:61) |
| CAP001 fs.write, gob | `may fs.write at crates/gob-git/src/read.rs::Repo[impl]` and `::Repo.init` | `Repo::init` (read.rs:152) is the true user and creates a repository through `gix::init`; the `[impl]` grant is kept as written (not re-verified here) |
| CAP001 env.read, fs.read, gob | `may ... at crates/gob-time/src/wall.rs::local_zone` | jiff resolves the system zone |
| CAP001 env.read, fs.write, gob | `may ... at crates/gob-plan/src/grl/parse/tests/mod.rs` | insta in a src-tree test |
| CAP009 x3, crunk | removed three `accept CAP001 for rng` in model.grmb (crunk parity tests) | now covered by the test_scaffolding rng grant; the accepts silence nothing |
| CAP001 stdio.write, crunk | `may stdio.write at crates/crunk-gallery/tests/it/parity.rs::init_logging` | installs a tracing subscriber |
| CAP001 clock, rng, repo_support | `fuzz/fuzz_targets/ledger.rs` | mints a ULID ticket id |
| CAP001 stdio.write, repo_support | `notes/research/text-shaping-spike/src/main.rs::main` | tracing subscriber to stderr |

## 1d. Effect-polymorphism for opaque-value (decision: option B, a narrow sound rule; option A filed)

An opaque call through a function-typed parameter could be attributed to the closures passed in. That is sound only if every value reaching the parameter is a closure literal or fn item whose body is analysed. Values arriving through struct fields, forwarded parameters, return values, fn-pointer tables, trait objects, or callers outside the analysed tree reach the parameter with no creation site, and the edge carries no argument facts, so a whole-program argument-flow analysis (option A) needs new facts in gob-symbols. That is filed as a ticket and not built.

Option B (ticket 01MA45A8MS3CMK5RSMFZ087QGP, `gob-symbols` `fn_literals.rs` `private_params`, wired in `grimble-bind` `caps/silent.rs`): a call through a parameter `f` of a Rust function is decided when ALL of these hold, otherwise it stays Unresolved:

Option A (ticket 01MA45A9AK7Y48T6X7KBT9JMYR, `gob-symbols` `arg_flow.rs`, wired in `grimble-bind` `caps/arg_flow.rs`): the same decision made from every spelling of the function's name in the whole walked tree instead of its own file and the modules below it. `LiteralFunctions::param_site` names the function and parameter position; `name_uses` lists each spelling of the name in a file as a call (with a verdict per argument), a plain import, a definition, or a blocker; the caller binds each call's arguments by position (a call of another arity or a method call of a function with no `self` cannot be a call of it) and combines the files. A value reference, a macro token tree, a rename, a field of that name, a re-export, a file that does not parse, a crate that uses `include!` and a forwarded parameter still leave the site Unresolved. A plain `pub` function is decided only in a crate whose manifest says `publish = false` (68 of the 72 crates are published, so their `pub` functions keep their findings: outside callers are unknowable).

- the function is private (no `pub`, `pub(crate)`, `pub(super)`), defined once in the file, a free function, an inherent method or a nested fn, carrying no attribute other than `inline`, `must_use`, lint levels, `track_caller`, `cold`, `doc` (so no `cfg` split, `test`, `no_mangle`);
- every spelling of its name in the file is the callee of a call (`f(..)`, `x.f(..)`, `T::f(..)`, `f::<T>(..)`): a value reference, a macro token tree, a re-export, a same-named local or field is a failure;
- every call passes, at the parameter's position, a closure literal (or `&` of one), or a name or path rooted in no local value (a fn item, an import) or in a local the holding scopes bind only to literals; a forwarded parameter, an alias of a parameter and any computed argument is a failure;
- no Rust file in a module below the file (the only other places a private item is visible) spells the name.

Pinned by `fn_literals.rs` unit tests and `caps_unbounded_effect.rs`: a forwarded parameter, a `pub` function, a function used as a value, a cfg-split / attributed / trait method and a function a child module names all stay Unresolved. The same change fixes a precision bug: an assignment to an element or field (`synth[at(i)] = b' '`) used to bind every name in its target as an opaque local, which made a closure `at` undecided; it binds nothing now (Rust, Python, TypeScript).

Result on this repository (`grimble check --only CAP`, sites = unique file, line, name): crunk 166 to 116, frob 292 to 217, gob 186 to 138, grimble 185 to 132, gob_tools 86 to 62, gob_tests 108 to 75, repo_support 62 to 42; 1085 to 782 sites. All seven findings remain (one per node). The residue is 234 distinct functions (137 `pub`/`pub(crate)`/`pub(super)`, 95 private, 2 non-Rust) whose parameter is a true opaque call: callers in other files or crates, a forwarded parameter, a trait method, a value reference. Known limitation: `Cli::parse()` through a derive on a repo type (gob-dev main.rs:206, frob-docgen main.rs:37) is not matched by the `clap::Parser::parse` row.

No `accept` is drafted for the residue: 234 per-function accepts would each assert, unchecked, that every caller passes a closure whose body is analysed, which is exactly what option A computes and an accept cannot. Rewrites were not reasonable at this count either (the sites are generic callbacks such as `wanted`, `pick`, `fits`, `with_reader`, `f`). The residue stays Unresolved and fail-closed until option A lands.

Residue (decision 2026-12-18): a declared callback bound, `callback PARAM bound ATOMS|none at "PATH::FN" because="..."`, for the functions left after options A and B. Design and soundness in callback-bounds.md (ticket 01MA47BVQD5JWEAD49N429W1R8); every row written for the residue is listed here, and an unverified row needs independent approval.

## 2. Findings still required after this change (before: 42 in the local run, after the listed rows: see report)

Each needs a design decision or a resolver improvement; none is drafted as an accept because the sites are many and an accept is per site.

| Finding | Needed | Why not drafted |
|---|---|---|
| CAP001 unvouched-dependency x7 (crunk, frob, gob, grimble, gob_tools, gob_tests, repo_support) | effect rows (honest atoms) for `jiff`, `ulid`, `clap`, `which`, `walkdir`, `nix`, `rusqlite`, `tracing_subscriber` and the test crates, then grants for the true uses | each row makes real uses visible and each needs a narrow reviewed grant |
| CAP001 opaque-value x7 | 782 sites (234 functions) after the private-function rule of section 1d; the rest needs argument-flow analysis (option A ticket) | an accept per function would be an unchecked claim |
| CAP001 thread, clock, rng, stdio.write on grimble, gob_tools, gob_tests | grants such as `may thread at "crates/gob-exec/src/runner.rs"` | true uses reached through `Runner.run` and `gob_log::init`; grant paths need owner choice |
| SYS013 x6, SYS014 x8, FLOW006 x2 | unresolved edges: `<call on a receiver of unknown type or an ambiguous name>` and `<dynamic>` fan-outs, edges from test files into other nodes | resolver precision (receiver typing); not fixable by a model edit |
| TOOL001 x5 | environment only: untrusted `cargo` digest, `uvx` missing | local machine, not repo state |
