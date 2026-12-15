# Library reuse audit: how the workspace uses its own crates

> **Status:** audit (read-only) | **Date:** 2026-12-15 | **Tree:** `experimental` at `e8bc633304` (clean clone)

Scope: the 72 crates under `crates/`. Counts are over non-test source (files under `src/`,
cut at the first `#[cfg(test)]`): about 419,000 lines and about 16,100 `fn` items. Every
`file:line` below was read; sizes are the lines of the copied logic, not of the file.
This file changes no code. Paths are relative to `crates/`.

## 1. Summary

The workspace has good owners for most concerns and three working confinements
(process spawning, wall clock, path-to-text). Outside those three, reuse is by convention
only, and the convention is not holding:

- Small pure helpers are copied freely: 13 lexical `.`/`..` path joins, 5 hand-written glob
  matchers plus 7 crates on raw `globset`, 5 markdown `](` link scanners, 3 "is this a test
  attribute" predicates, 17 skip-directory lists, about 20 hand-rolled recursive
  `read_dir` walkers, 6 Cargo/npm workspace readers.
- Several copies already answer differently (section 3, "Divergence" column). The ones
  that matter are glob separator semantics on ticket scopes, `..` handling at the root,
  and test detection.
- The language layer has one universal model (`gob-ir` terms produced by `gob-symbols`
  adapters), but four other crates walk tree-sitter trees per language and each carries
  its own import and alias resolver (section 5).
- Our duplicate detector cannot see any of this. In this repository DUP001/DUP002 need
  300 tokens and 3 copies; DUP004/DUP005 need a 300-token function; the typical copy is a
  10 to 25 line function of 60 to 150 tokens with 2 copies. Tests are excluded, and no
  rule says "this API has an owner, call the owner" except the three confinements.

## 2. Layering and intended owners

Layer order is `docs/design/shared/charter.md` 4.6.1, enforced by
`gob-dev/tests/it/layering.rs` (direction only). The owner column is what the crate docs
and `docs/design/shared/architecture.md` state, or the de facto shared implementation.

| Concern | Intended owner | Enforced by |
|---|---|---|
| Host/repo/display paths, lexical joins | `gob-path` (`RelPath`, `Shown`, `lexical::normalize`, `slash_text`) | clippy `disallowed-methods` for path-to-text only; `gob-path/tests/it/confinement.rs` |
| Canonicalize, atomic write, capped read, retry | `gob-fs` | clippy for `canonicalize` only |
| File walking, ignore rules, generated dirs | `gob-walk` (`walk`, `walk_paths`, `GENERATED_DIRS`) | nothing |
| Selectors and globs | `gob-walk` (`selector::Glob`, `wildcard_match`); `gob-text::wildcard_match_ci` | nothing |
| Config and TOML loading | `gob-config` (`load`, `workspace_members`) | nothing |
| ULIDs and ticket ids | `frob-ledger::id::parse_ulid`; shape check `gob-directives::is_full_ulid` | nothing |
| Git | `gob-git` (gix in-process, `Repo::git` fallback) | PROC001; only `gob-git` depends on `gix` |
| Process spawning | `gob-exec::Runner` | PROC001 (`[check] process_spawners`) |
| JSON envelopes, finding rendering | `gob-diagnostics` (`envelope`, `render_text`) | PROC002 for printing |
| Hashing and hex | none (`gob-text::hex_lower` exists; 4 digest newtypes) | nothing |
| Time, dates, expiry | `gob-time` (`Clock`, `Stamp`, `Day`) | clippy for clock reads only |
| Test discovery | `gob-symbols::is_test_path` (+ per-language predicates) | nothing |
| Comments and directives | `gob-languages::parse_comment_spans`, `gob-directives` | nothing |
| Markdown | `gob-symbols::markdown` adapter, `gob-languages` link query | nothing |
| Workspace/package model | split: `gob-symbols::crates`, `gob-config::workspace` | nothing |
| Errors | per crate (`thiserror` in 54 crates) | n/a |

What is clean today (verified by search): no `std::process::Command` outside `gob-exec`
and `gob-git`; no `gix::` outside `gob-git`; no `SystemTime::now` outside `gob-time`;
`write_atomic` copies in `frob-release/src/bump.rs:363`, `frob-release/src/lib.rs:220`
and `frob/src/agent/engine.rs:171` are thin wrappers over `gob_fs`. Each of these is
exactly a concern that has a machine-checked rule.

## 3. Duplication by concern

| # | Concern | Shared implementation | Re-implementations (file:line) | Copy size | Divergence |
|---|---|---|---|---|---|
| D1 | Lexical `.`/`..` join | `gob-path/src/lexical.rs:11` and `:27` | text form: `gob-frameworks/src/exports.rs:112`, `gob-symbols/src/crates.rs:46`, `gob-symbols/src/graph/typescript.rs:92`, `gob-symbols/src/graph.rs:826`, `gob-plan/src/exec/core/call.rs:49`, `grimble-bind/src/caps/rust_modules.rs:221`; `Path` form: `frob-check/src/filecheck.rs:26`, `frob-obligations/src/doc.rs:108`, `crunk/src/query.rs:171`, `crunk-ingest/src/tailwind/detect.rs:30`, `crunk-spec/src/model.rs:273`, `grimble/src/config_for.rs:116`, `gob-dev/src/ecosystem.rs:296` | 10-18 lines x 13 | `..` above the root: 6 return `None`, 5 drop it silently, 2 keep `..`. The `Path` forms keep a Windows drive prefix, the text forms do not |
| D2 | Glob matching | `gob-walk/src/selector/glob.rs` (path grammar, `:434` segment match) | own matchers: `crunk-ingest/src/glob.rs:141` (fnmatch), `gob-symbols/src/dotnet.rs:256` (MSBuild), `grimble-model/src/args.rs:434`, `gob-text/src/wildcard.rs:17`; raw `globset`: `frob-lease/src/overlap.rs:133`, `frob-obligations/src/coverage.rs:44`, `doc_citation.rs:222`, `inv.rs:88`, `gob-check/src/tools.rs:65` and `:1118`, `gob-packs/src/activation.rs:146`, `loader/read.rs:76`, `gob-plan/src/exec/core/mod.rs:262`, `rowkind.rs:33`, `grimble-ci/src/consistency.rs:403`, `frob-check/src/scope.rs:8` | 30-140 lines x 4, plus 12 builder sites | `frob-lease` and `grimble-ci` set `literal_separator(true)`; `frob-obligations`, `gob-check`, `gob-packs`, `gob-plan` do not. The same ticket scope glob `crates/*/x` matches one level for the lease and any depth for coverage |
| D3 | Directory walking | `gob-walk/src/lib.rs:341` and `:368` (honours ignore files) | recursive `read_dir`: `crunk/src/init/detect.rs:58`, `crunk/src/rename.rs:590`, `crunk/src/rewrite.rs:589`, `crunk-check/src/review.rs:187`, `crunk-ingest/src/walk.rs:359`, `frob-evidence/src/coverage/{rust.rs:21,python.rs:37,js.rs:48,js.rs:148,csharp.rs:49}`, `gob-dev/src/registry.rs:190`, `render/docs_index.rs:95`, `render/inline.rs:239`, `gob-packs/src/loader/read.rs:40`, `digest/mod.rs:118`, `gob-plan/src/verbs/mod.rs:30`, `gob-config/src/workspace.rs:178`; `walkdir`: `gob-exec/src/proc001.rs:52`, `gob-mdtest/src/coverage.rs:282`, `:340`, `run.rs:1056` | 12-25 lines x 20; 98 `read_dir(` sites in 28 crates | none honours `.gitignore`; symlink handling differs (`gob_fs::is_real_dir` in some, `is_dir` in others) |
| D4 | Skip-directory lists | `gob-walk/src/generated.rs:21` (`GENERATED_DIRS`) | 17 literal lists naming `node_modules`: `frob-evidence/src/coverage/{rust.rs:17,python.rs:19,js.rs:26,csharp.rs:26}`, `design.rs:90`, `crunk/src/init/detect.rs:15`, `rewrite.rs:21`, `crunk-check/src/review.rs:202`, `crunk-ingest/src/{walk.rs:32,jsx/project.rs:23,tailwind/detect.rs:27}`, `gob-check/src/core.rs:124`, `gob-frameworks/src/registry.rs:80`, `gob-plan/src/verbs/mod.rs:23`, `gob-symbols/src/nodejs.rs:198`, `:628`, `unity_project.rs:40`, `grimble/src/compile_cmd.rs:20` | 3-12 lines x 17 | every list is different (`.frob`, `.venv`, `dist`, `bin`/`obj` present in some only) |
| D5 | Test detection | `gob-symbols/src/test_path.rs:50` | attribute: `gob-symbols/src/rust.rs:612`, `frob-tests/src/catalog.rs:31`, `gob-check/src/proc002.rs:57`; files: `frob-evidence/src/coverage/python.rs:31` and the four `any_*_test` walkers; wrappers that add terms: `grimble-bind/src/caps.rs:2054`, `eval.rs:143`, `gob-directives/src/bind.rs:139`, `gob-plan/src/exec/core/kind.rs:346` | 5-25 lines x 9 | `frob-tests` accepts `rstest`/`test_case`, not `cfg(test)`; `gob-symbols` accepts `cfg(test)` and `x::test`, not `rstest`; PROC002 accepts neither `tokio::test` nor `rstest`, so prints in such tests are judged as product code |
| D6 | Markdown links | tree query `markdown_link_destinations` (used by `frob-doc/src/orphan.rs:68`) | `](` text scans: `frob-check/src/filecheck.rs:48`, `frob/src/tour_cmd.rs:63`, `gob-dev/src/files.rs:290`, `gob-symbols/src/markdown.rs:63`, `gob-text/src/citation.rs:264`; link resolve copies `frob-check/src/filecheck.rs:26` = `frob-obligations/src/doc.rs:108` | 15-28 lines x 5 | only `gob-dev` skips fenced code and inline code; only `frob-check` handles `<dest>`; only `tour_cmd` decodes `%20` |
| D7 | Workspace/package model | `gob-symbols/src/crates.rs:156` (Cargo), `gob-symbols/src/nodejs.rs` (npm), `gob-config/src/workspace.rs:31` | `gob-check/src/packages.rs:58` (packages and reverse deps), `frob-release/src/rel002.rs:118` and `:172` (member expansion), `frob-tests/src/catalog.rs:179`, `frob-evidence/src/coverage/js.rs:111-194` (pnpm/npm members), `frob-release/src/bump_js.rs:269`, `gob-dev/src/render/crate_map.rs:94`; 35 `"Cargo.toml"` and 32 `"package.json"` literals outside tests | 40-120 lines x 6 | member glob expansion written 3 times (`gob-config`, `rel002`, `coverage/js`) with different wildcard depth |
| D8 | Hashing and hex | none; `gob-text/src/hex.rs:8` | newtypes with the same body: `gob-walk/src/lib.rs:59` (`Digest`), `gob-ir/src/digest.rs:11`, `gob-ir/src/vocab/finding.rs:23`, `gob-symbols/src/model.rs:19`; `blake3:` tag: `gob-config/src/compute.rs:112` (helper), re-spelled at `gob-check/src/config.rs:361`, `gob-exec/src/pack.rs:56`, `gob-packs/src/lock/semantic.rs:13` and `:67`, `std/mod.rs:121`, `frob-check/src/packs.rs:52`, parsed by length at `frob-check/src/sibling/merge.rs:134`; plain hex: `frob-evidence/src/record.rs:277` = `frob-mirror/src/mapfile.rs:106`; `blake3` is a direct dependency of 23 crates | 3-20 lines x 14 | none found; the risk is a second algorithm or tag arriving in one place |
| D9 | ULID shape | `frob-ledger/src/id.rs:40` (strict, round-trip) | `gob-directives/src/ulid.rs:15`, `grimble-bind/src/vmodel_status.rs:247` | 5-8 lines x 2 | `grimble-bind` accepts a first character above `7` (an overflowing ULID); the other two reject it |
| D10 | Time arithmetic | `gob-time` (`Day::days_since`, `Stamp`) | `86_400` literal in 17 files (`frob-ledger`, `frob-pm`, `frob-metrics`, `frob-mirror`, `frob-worktree`, `gob-cache`); age text `frob-ledger/src/refresh.rs:213` = `frob-pm/src/board.rs:235`; `frob-metrics/src/forecast.rs:327` (`ymd`); `jiff` used directly in `frob-ack/src/eval.rs:237`, `frob-evidence/src/import_v1.rs:389`, `gob-dev/src/publish.rs:502` | 2-10 lines x 17 | none found |
| D11 | Git call wrappers | `gob-git/src/run.rs:174` (`Repo::git`) | `frob-land/src/git.rs:38`, `frob-worktree/src/gc/git.rs:19`, `evict.rs:305`, `work.rs:981`, `frob/src/init.rs:572`, `gob-dev/src/ecosystem/run.rs:57`, `profile/fixture.rs:42`, `wheel_smoke.rs:451`, `crunk-check/src/review.rs:51` | 6-14 lines x 9 | timeouts 30 s, 60 s and two crate constants; some trim stdout, some return merged text |
| D12 | Rule shells | `gob-rules` `#[rule]` macro | 330 files under `*/src/rules/` (16,486 lines) and 22 `rules/mod.rs` (1,738 lines); `grimble-ci/src/rules/ci001.rs` and `ci002.rs` differ only in id, slug and doc line | 29-35 lines x about 250 | none (generated-looking, hand-kept) |
| D13 | Test helpers (test trees) | `gob-testsupport` (fake sibling only) | under `crates/*/tests`: 99 `fn write(`, 85 `fn git(`, 59 `fn fixture(`, 33 `fn frob(`, 7 `fn rust_files(` | 5-20 lines x about 280 | not judged; any git-env fix must be made 85 times |
| D14 | Slash normalisation | `gob-path/src/shown.rs:88` (`slash_text`) | `replace('\\', "/")` at `crunk/src/rewrite.rs:550`, `frob-evidence/src/scrub.rs:219`, `gob-check/src/tools.rs:379`, `gob-symbols/src/actions.rs:41`, `dotnet.rs:218`, `:665`, `test_path.rs:51`; own relative-path text: `crunk/src/dtcg.rs:177`, `tokens.rs:166`, `render.rs:450`, `crunk-ingest/src/walk.rs:111`, `crunk-query/src/lib.rs:67`, `frob-release/src/pathtext.rs:10`, `gob-walk/src/lib.rs:182`, `gob-dev/src/render/docs_index.rs:117` | 1-8 lines x 15 | the crunk copies are the six crates still on the confinement `ALLOW` list |

Not duplicated in a way worth acting on: error types (one `thiserror` enum per crate is
the intended shape; the repeated `Io { path, source }` variant and 13 local `fn io(`
constructors could share a `gob-fs` `PathIo` error for about 2 points), JSON envelopes
(`gob-diagnostics::envelope` is used; 13 hand-built `schema_version` objects are mostly
in `gob-testsupport` and `gob-dev`), finding text (`gob-diagnostics/src/text.rs:112` is
the only renderer).

## 4. Dependencies: parallel versions and wrapper bypass

- There is no `[workspace.dependencies]` table. Each crate states its own requirement:
  `thiserror = "2"` 54 times, `serde_json = "1"` 38 (three feature variants), `toml = "1"`
  31, `blake3 = "1"` 23, `globset = "0.4"` 7, `toml_edit = "0.25"` 5 (two spellings). No
  first-party requirement disagrees today; nothing but review keeps it so.
- `Cargo.lock` holds several transitive duplicates: `hashbrown` x4, `getrandom` x3, and
  two each of `bitflags`, `rand`, `rand_core`, `syn`, `windows-sys`, `foldhash`,
  `constant_time_eq`, `cpufeatures`. `deny.toml` has `multiple-versions = "warn"`, so
  this never fails.
- Wrapper bypass (a crate depends on the third-party crate the owner wraps):
  `globset` in 7 crates beside `gob-walk`'s grammar; `walkdir` in `gob-exec` and
  `gob-mdtest` beside `gob-walk` (`ignore`); `toml` in 31 crates and `toml_edit` in 5
  beside `gob-config`; `jiff` in `frob-ack`, `frob-evidence` and `gob-dev` beside
  `gob-time`; `ulid` in `frob-evidence` beside `frob-ledger`; `sha2` in `frob` and
  `crunk-gallery`; `tree-sitter` in 9 crates beside `gob-languages`/`gob-symbols`.
- `gob-exec` uses `walkdir` because `gob-walk` is in the same layer (2). PROC001 itself is
  therefore a text scan with its own walker (`gob-exec/src/proc001.rs:52`).

## 5. Language-agnostic core and per-language adapters

### 5.1 The pattern as designed

`gob-languages` owns `Language`, grammars, parsing and comment spans. `gob-ir` owns the
universal term (`Term`, `ScopeGraph`, def-use, reach, name lookup). `gob-symbols` owns the
adapters: the seam is `trait Adapter` (`gob-symbols/src/adapter.rs:132`: `parse`, `fold`,
`capabilities`, `fidelity`), registered in `gob-symbols/src/registry.rs:190`, with the
capability matrix in `gob-caps`. Consumers are meant to ask the universal model
(`extract_file`, the symbol graph, `gob-plan` queries over terms) and never see a
language. `grimble-bind` code binding, `gob-plan`, `grimble-lints/src/fn_spans.rs` and
`gob-languages/src/comments.rs` (one owner, two consumers) follow this. A second, smaller
seam of the same shape is `CoverageProvider` in `frob-evidence/src/coverage/mod.rs`.

### 5.2 Where it is not followed

| # | Finding | Evidence | Shared core + facade it should be | Rule that keeps it |
|---|---|---|---|---|
| L1 | Import and alias resolution exists five times, each per language over raw tree-sitter trees | `gob-symbols` (`canon.rs` 2,866 lines Rust+Python; `go_uses.rs`, `java_uses.rs`, `c_uses.rs`, `shell_uses.rs`; `lookups.rs`; `graph/{python,typescript,csharp,go}.rs`); `grimble-check/src/log/lang_{rust,python,js,csharp,bash,c,java,zig}.rs` (about 4,800 lines); `grimble-bind/src/caps/{rust_modules,python_modules,rstype,csopen}.rs` (about 1,600 lines); `grimble-lints/src/testq/ctx.rs:152-394` (`use_tree`, `py_import`, `js_import`, `cs_using` in one struct). `grimble-check/src/log/universal.rs:1` says the `lang_*` scanners duplicate the universal answer and cross-checks them | one `PathUse` stream per file from the adapter (`gob_symbols::path_uses` generalised to every language, with cross-module re-export following from `caps/*_modules.rs` moved under it); LOG, CAP and TESTQ become vocabulary tables over that stream | architecture test: only `gob-languages` and `gob-symbols` may depend on `tree-sitter*` (9 crates do today), shrink-only allow list like the path confinement |
| L2 | Agnostic flow rules carry per-language tables inline | `grimble-lints/src/path/flow.rs` (24 language-variant references), `time/flow.rs` (12), `time/flow/escape.rs` (11), `testq/ctx.rs` (19), `testq/assert.rs` (13), `path/literal.rs` (11), `err.rs` (9) | one def-use pass over `gob_ir::defuse`; per-language data (conversion callees, clock callees, assertion callees) as vocabulary rows keyed by canonical path, in the pack format the capability vocabulary already uses | "no language name in core": a test that greps `Language::<Variant>` and `Lang::<Variant>` outside `gob-languages`, `gob-symbols`, `gob-caps` and files named `lang_*`/`vocab*`, shrink-only |
| L3 | Test discovery is per caller | D5 above; `gob-directives/src/bind.rs:139` calls `is_python_test_fn`, `is_csharp_test_fn` by name; `frob-obligations/src/cov.rs:44` and `frob-check/src/snapshot.rs:808` list the languages that have tests | `Adapter` already yields `SymbolRecord.test`; add `test_attributes` to the adapter and make `is_test_item(sym)` the only question; path conventions stay in `test_path.rs` | clippy `disallowed-methods` on the per-language `is_*_test_*` functions outside `gob-symbols`; the "no language name" test covers the lists |
| L4 | Coverage providers copy the agnostic half | `frob-evidence/src/coverage/{rust,python,js,csharp}.rs`: four `SKIPPED` lists and four recursive "any test file under dir" walkers (D3, D4) inside the per-language modules | provider declares `test_file(name) -> bool` and extra skip dirs; the trait's default `has_tests` walks once through `gob-walk` | architecture test: modules under `coverage/` import no `std::fs::read_dir` (disallowed-methods with a per-module expect) and no sibling provider |
| L5 | Agnostic core that names a language | `gob-plan/src/catalog/answer.rs` (38 `Lang::`/`Language::` references, an extension-to-language table beside `Language::detect`), `gob-check/src/applicability.rs` (4), `frob-check/src/snapshot.rs:849` (`Language::Rust` passed to the directive scan), `gob-check/src/proc002.rs:57` and `gob-exec/src/proc001.rs` (Rust-only text scans in product-neutral crates) | applicability from `gob_caps::MATRIX` rows; PROC001/PROC002 as GRL rules over `PathUse` (their own doc comments say "moves to a tree-sitter rule when gob-languages lands") | same "no language name in core" test |
| L6 | Per-ecosystem glob and manifest logic inside adapters | `gob-symbols/src/dotnet.rs:256` (MSBuild glob), `crunk-ingest/src/glob.rs:141` (fnmatch), `gob-symbols/src/nodejs.rs:198` and `:628` (skip lists), workspace readers of D7 | dialect flag on the one glob compiler (`**/` zero-dir, class syntax, case); one `Workspace` model with Cargo, npm and dotnet readers | covered by rules for D2 and D7 |

No adapter was found importing another adapter's private module; the coupling runs the
other way (consumers reaching past the seam).

## 6. Why our own tools did not catch it

| Tool | What it scans | Why it missed this |
|---|---|---|
| DUP001 / DUP002 (`grimble-arch/src/dup.rs`) | token windows of `dup_min_tokens`, classes of at least `dup_min_occurrences` | `grimble.toml` sets `dup_min_tokens = 300` (the default 50 exceeded `MAX_WINDOW_WORK`, `dup.rs:33`); occurrences default 3. A 15-line helper is 60-150 tokens and most have 2 copies in any one spelling. Copies also differ in statements (`parts.pop()?` vs `parts.pop();`), which a window hash treats as different |
| DUP004 (`dup_struct.rs:150`, `:183`) | sorted statement shapes per function, pairs allowed, changed files only | reuses `dup_min_tokens` as the minimum function size, so functions under 300 tokens are never fingerprinted; old pairs are never reported because no member is in the diff |
| DUP005 (nightly `.github/workflows/dup-scan.yml`) | DUP004 over every file | same 300-token floor (the design doc reports 1,512 functions examined, about 9% of the functions in the tree); not a gate; the 66 clusters found are muted in `frob-baseline.toml` under one ticket |
| All DUP rules | `dup.rs:254`, `dup_struct.rs:116` | test code is excluded by `is_test_unit`, so D13 is invisible; same-crate and cross-crate copies are not distinguished, and there is no notion of "a copy of an owner's function" |
| COH001-COH004 | one unit: independent jobs, decisions with effects, abstraction spread, vocabularies | cohesion inside a unit; nothing about two units doing the same job. 997 COH002 unresolved callees were silenced with a name list in `grimble.toml` |
| clippy `disallowed-methods` (`clippy.toml`) | 17 entries: canonicalize, clock and zone reads, path-to-text | covers three concerns only. No entry for `std::fs::read_dir`, `walkdir`, `globset::Glob::new`, `blake3::hash`, `toml::from_str`, `str::replace` of separators. No `disallowed-types`, no `disallowed-macros` |
| `gob-path/tests/it/confinement.rs` | crates carrying the path-to-text marker | path-to-text only; the six crunk crates on `ALLOW` hold 3 of the 13 D1 copies and 5 of the D14 copies |
| `gob-dev/tests/it/layering.rs` | `cargo metadata` edges against the charter table | direction only. It cannot say "depend on the owner instead of the raw crate", and it forces one bypass (`gob-exec` cannot reach `gob-walk`) |
| PROC001 / PROC002 | text scan for spawn APIs / print macros outside listed crates | work as designed (section 2). They are the proof that an owner list plus a scan holds; they exist for two APIs only |
| `cargo-deny` | advisories, licences, sources | `multiple-versions = "warn"`; no `[bans] deny` entries with `wrappers` for owned third-party crates |
| `cargo-shear` | unused dependencies | not about reuse |
| grimble self-model (`design/model.grmb`, 343 lines) | `owns` globs per component (26) | declares ownership of files, not of concerns or APIs; no rule relates a call to the owner of its concern |
| PATH001-003 (`grimble-lints`) | host path literals, separator on path-turned-text, path in command line | finds separator handling on tainted values, not a re-implemented join |

Structural reasons behind the table:

1. Every working confinement here is an allow list keyed on an API name. Duplicate
   detection by similarity was expected to cover the rest, but the similarity floor was
   raised 6x for cost and never came back down.
2. The copies are small, pure and local, so each passed review as "a helper".
3. Owners arrived after their copies (`gob-path::lexical` ticket ~9GT8Z53,
   `is_test_path` ticket ~9AEK1Q5, `gob-text::wildcard_match_ci` ticket ~97P02CD). Each
   merge ticket folded the copies its author knew of and added no rule, so the remaining
   and later copies stayed legal.
4. Baselines (66 DUP005 clusters, the COH002 name list) turn a finding class into silence
   with one ticket id, so the count does not ratchet down.

## 7. Top 10 by value of merging

Value weighs the chance of two code paths disagreeing on the same input (worst on
Windows paths and on gate decisions) over lines saved. Points use the repository scale
(1, 2, 3, 5, 8, 13).

| Rank | Item | Merge target | Rule that would have prevented it | Cost |
|---|---|---|---|---|
| 1 | D2 glob semantics (scope globs match differently for lease overlap and coverage) | one `gob_walk::Glob`/`GlobSet` front with an explicit dialect (`Path`, `Fnmatch`, `MsBuild`, `CaseInsensitive`); `globset` becomes a private dependency of `gob-walk` | `deny.toml` `[bans] deny = [{ name = "globset", wrappers = ["gob-walk"] }]`; clippy `disallowed-methods` for `globset::Glob::new` and `GlobBuilder::new`; one table-driven test that runs every dialect over the shared cases at `gob-walk/src/selector/glob.rs:445` | 8 |
| 2 | L1 import/alias resolution x5 | `gob_symbols::path_uses` for every language, cross-module following included; LOG, CAP, TESTQ read it | architecture test "only `gob-languages` and `gob-symbols` link `tree-sitter*`", shrink-only list starting with the 7 other crates; `deny.toml` wrappers entry for `tree-sitter` | 13 (epic; one child of 5-8 per consumer) |
| 3 | D1 lexical joins x13 | `gob_path::lexical::{normalize, normalize_keeping_parents}` plus a `Path`-typed twin and `relative(dir, target)` (from `frob-doc/src/rewrite.rs:37`) | new DUP rule "owner clone": fingerprint the public functions of listed owner crates at a 30-token floor and report any function elsewhere with the same shape (2 members is enough); clippy cannot express this one | 5 |
| 4 | D5 + L3 test detection | `gob_symbols::is_test_item` / `test_attributes()` on the adapter; `frob-tests`, PROC002 and coverage providers call it | clippy `disallowed-methods` for `is_python_test_fn`, `is_csharp_test_fn`, `is_typescript_test_fn` outside `gob-symbols`; a shared corpus test (`#[tokio::test]`, `#[rstest]`, `#[cfg(test)] mod`) asserted through every caller | 5 |
| 5 | D3 + D4 + L4 walking and skip lists | `gob_walk::walk_paths` with `WalkConfig` presets (`source`, `any_file_named`, `children`); `GENERATED_DIRS` the only list; a no-ignore child lister in `gob-fs` for state directories | clippy `disallowed-methods` for `std::fs::read_dir` and `walkdir::WalkDir::new` with a shrink-only allow list (the `confinement.rs` mechanism reused); `deny.toml` wrappers for `walkdir`; move `gob-walk` to layer 1 or PROC001 out of `gob-exec` | 8 |
| 6 | L2 + L5 language names in agnostic code | vocabulary rows keyed by canonical path; applicability from `gob_caps::MATRIX` | "no language name in core" architecture test (grep for `Language::<Variant>` outside the adapter crates and `lang_*` files), shrink-only | 8 |
| 7 | D6 markdown links | `gob_languages` link query (already used by `frob-doc`) plus one `resolve_link(base, dest)` in `gob-path` | owner-clone rule (rank 3); clippy `disallowed-methods` cannot match `find("](")`, so add a GRL text rule for the literal `"]("` outside `gob-languages`/`gob-symbols`/`gob-text` | 3 |
| 8 | D7 workspace model | `gob_symbols::Workspace` (Cargo, npm, dotnet members, package of a file, reverse deps); `gob-config::workspace_members` delegates | GRL rule: the string literals `"Cargo.toml"`, `"package.json"`, `"pnpm-workspace.yaml"` outside listed owner files; `deny.toml` wrappers for `toml_edit` | 8 |
| 9 | D8 hashing | `gob-text` (or a new layer-0 `gob-hash`): `Digest` newtype, `tagged()` and `parse_tagged()`; the four newtypes become aliases | `deny.toml` wrappers for `blake3` and `sha2`; clippy `disallowed-methods` for `blake3::hash` and `blake3::Hasher::new` | 5 |
| 10 | D9 + D10 + D11 + D14 small owners (ULID shape, day arithmetic, git wrapper, slash text) | `gob-directives::is_full_ulid` everywhere; `gob_time::Span::days(n)` and `Shown` age text; `Repo::git_text(cwd, args, timeout)`; `gob_path::slash_text` | clippy `disallowed-methods` for `str::replace` is too broad, so use the owner-clone rule plus a GRL literal rule for `86_400` and `'\\\\', "/"`; `deny.toml` wrappers for `jiff` and `ulid` | 5 |

Not ranked but cheap: D12 rule shells (generate the 250 shell files from the `#[rule]`
table or a `rules!` macro, 5 points, removes about 9,000 lines and the largest DUP001
clusters, which is what blocks lowering `dup_min_tokens`); D13 test helpers (a
`gob-testsupport::repo` module with `git`, `write`, `fixture`, `frob`, 5 points, and
turn DUP on for test code at a higher floor).

### 7.1 The three rules that cover most of the list

1. **Owner list for third-party crates** (`deny.toml` `[bans] deny` with `wrappers`):
   `globset`, `walkdir`, `ignore`, `gix`, `jiff`, `ulid`, `blake3`, `sha2`,
   `tree-sitter*`, `toml_edit`. One file, checked by the existing `cargo-deny` stage.
   Start with today's users as wrappers and shrink. Cost 2.
2. **Owner list for std APIs** (extend `clippy.toml` `disallowed-methods` and generalise
   `gob-path/tests/it/confinement.rs` into a table of `(marker, owner, ALLOW)`):
   `std::fs::read_dir`, `globset::Glob::new`, `blake3::hash`, `toml::from_str` outside
   `gob-config`-style loaders. Cost 3.
3. **Owner-clone rule** (new, `DUP006`): for crates listed in `[grimble] dup_owners`
   (`gob-path`, `gob-fs`, `gob-text`, `gob-time`, `gob-walk`), fingerprint every public
   function with the DUP004 statement-shape hash at a floor of about 30 tokens and report
   any function outside the owner with the same shape. The owner set is small, so the
   cost is linear in the tree and independent of `MAX_WINDOW_WORK`. Separately, give
   DUP004/DUP005 their own floor (`dup_min_fn_tokens`, 60) instead of reusing the
   300-token window size. Cost 5.

## 8. Method and limits

- Searches were regular expressions over non-test source, then each hit was read. A copy
  that shares no name, literal or loop shape with its owner was not found; the lists are
  lower bounds.
- "Divergence" is from reading the code, not from running it. D2 and D5 should be
  confirmed with one failing test each before the merge tickets are sized.
- Nothing was built or run; DUP figures are from `docs/design/dup.md`, `grimble.toml`
  and the rule sources.
- Crates not examined in depth: `crunk-layout`, `crunk-rules`, `crunk-tokens`,
  `frob-mirror`, `gob-plan` internals.
