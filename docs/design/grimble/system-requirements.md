# grimble: system requirements

Status: draft
Owner: grimble
Decisions: none
Audience: user, contributor
Implementation: implemented

One purpose: what a machine, a toolchain and a repository must provide for grimble to run, and what grimble guarantees in return (determinism, hermeticity, a bounded security surface, performance budgets, a compatibility promise). Normative for the rows whose id starts with `R-`; the rest is informative. Every `R-` row is also a `requirement_spec` vmodel in [design/requirements.grmb](../../../design/requirements.grmb), which is the machine-checked copy: `grimble check` reports a row with no satisfied need or no evidence, and the test `every_requirement_row_has_a_vmodel` in `crates/grimble-check/tests/it/design_docs.rs` fails when a row here has no vmodel there (or the reverse). Edit both together.

How to read a figure. Each number is marked **measured** (taken from a run on the machine in section 1, with the command named) or **estimated** (derived from a budget, a pin or a reading of the code, not timed). The measured machine: Intel Core i7-10850H, 12 logical CPUs, 15.8 GB RAM, Windows 11 Pro, debug build `target/debug/grimble.exe` (90 MB).

## 1. Platform and toolchain

| id | requirement | basis | evidence |
|---|---|---|---|
| R-PLAT-1 | grimble builds and its tests run on Linux (x86_64, aarch64) and Windows (x86_64); release archives and wheels are built for five targets: aarch64-apple-darwin, aarch64-unknown-linux-gnu, x86_64-apple-darwin, x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc (`dist-workspace.toml:25`). | estimated: CI tests Linux and Windows (`.github/workflows/ci.yml` matrix, `ubuntu-latest` and `windows-latest`); macOS is built and smoke-tested, not test-run | manual: the CI matrix |
| R-TOOL-1 | The Rust toolchain is pinned to 1.98.0 (`rust-toolchain.toml`), edition 2024, `rust-version = "1.98"`. The minimum supported Rust version is the pin: a newer stable is expected to work, an older one is unsupported. | estimated: read from the files | manual: `rust-toolchain.toml` is the single source |
| R-TOOL-2 | grimble needs no external tool at run time. Git history is read in process (gix); no verb spawns a subprocess. Optional: a git checkout for `--trust-from` and history rules. | measured: no `Command::new` in `crates/grimble*/src` outside a doc page, and `design/caps/grimble.grmb` holds no `process.spawn` grant for a grimble source file | manual: the CAP001 rule over `design/model.grmb` |

Install paths. `cargo install grimble` (builds from source with the pinned toolchain); `uv tool install grimble` or `pip install grimble` (a prebuilt wheel per target, `packaging/pypi/products.toml`); a release archive of the `grimble` tag (cargo-dist, same five targets). All three install the same lockstep version (section 5).

## 2. Resources and inputs

| id | requirement | basis | evidence |
|---|---|---|---|
| R-RES-1 | Memory: a full `grimble check` of this repository (about 2,200 owned files after excludes, 490 capability grants) peaked at 5.9 GB resident in a debug build in about 640 s. A release build is expected to need well under half of that; plan for 8 GB RAM for a repository of this size and 2 GB for one a tenth the size. | measured (debug, one run, `grimble check --json`); the release figure is estimated | manual: measured run, no enforcing test |
| R-RES-2 | Disk: the binary is about 90 MB in a debug build (measured) and under 30 MB stripped in release (estimated). grimble writes nothing outside the repository except the cache directory it is given; `check` is read-only. CPU: one core is enough, the work parallelises across the available cores. | measured (binary size), estimated (the rest) | manual |
| R-RES-3 | Size limits: an input larger than its cap is refused or folded as one opaque unit, never read whole. The code parser caps a file at 2 MiB and 2 s (`ParseLimits::default`); a capped read refuses directories, symlinks and oversize files (`read_regular_capped`); an oversize ledger, pack file, `grimble.toml` or `frob.toml` is an error or unavailable, not a read. | measured: the cap is a constant in code, each refusal has a test | `capped_read_refuses_directories_and_oversize_and_tolerates_absence`, `an_oversized_pack_file_is_unavailable_not_read`, `an_oversized_ledger_is_an_error_not_a_read` |
| R-ENC-1 | Encoding: a `.grmb` file is UTF-8 without a byte-order mark, with LF or CRLF line ends. A BOM, a NUL byte, invalid UTF-8 or a bare CR makes the file opaque with one MDL000 finding and nothing else is read from it; `grimble fmt` writes LF and one final newline (grmb-lexical.md 2.1). Source files in other languages are parsed as UTF-8 and folded as one opaque unit on failure. | measured: the rule is a code path with a test | `bare_cr_and_bom_are_opaque`, `a_crlf_worktree_folds_to_the_symbol_spans_of_its_lf_twin` |

## 3. Determinism, hermeticity and security

| id | requirement | basis | evidence |
|---|---|---|---|
| R-DET-1 | Determinism: the same repository state and the same grimble version give the same findings in the same order, and `grimble fmt` is idempotent. The model is order independent across files (grmb-lexical.md 3.3). Wall-clock time, randomness and the environment do not change a result, except through the inputs named in R-HERM-1. | estimated: stated design, with the idempotence test as the one direct check | `prints_canonical_text_and_is_idempotent`, `formatting_a_commented_arm_is_idempotent` |
| R-HERM-1 | Hermeticity: `grimble check` opens no network connection, starts no process, and writes nothing. It reads the working tree, the git object store, and a small set of environment variables (`design/caps/grimble.grmb`, atom `env.read`). The only `net.*` grants in the repository are `frob-mirror` (api.github.com), `crunk-gallery` (a local listener) and tests that use loopback; no grimble node holds one. | measured: read from `design/caps/*.grmb`, which the checker proves minimal (a `net.*` use without a grant is CAP001) | manual: the CAP001 rule over `design/model.grmb` |
| R-SEC-1 | Security model: a malicious `.grmb`, pack or workspace file can make grimble report, refuse or time out; it cannot make grimble run code, open a socket or write a file. Rule packs are data (GRL patterns), not plugins that execute. Every read of untrusted input is size-capped (R-RES-3), symlinks are refused where a path is trusted (`a_symlinked_ledger_is_an_error`, `a_symlinked_pack_file_is_unavailable`), and a grant, an ack and an exception are keyed to a reviewed identity so a rename does not carry trust silently. What it cannot defend against: a hostile build (`build.rs`, proc-macros and tests run code at build or test time and are outside the checker), a hostile toolchain, and a repository whose own `[check] exclude` hides files from every rule. | estimated: stated design; the individual refusals are tested | `an_oversized_pack_file_is_unavailable_not_read`, `a_symlinked_model_file_is_refused_and_its_target_is_left_alone` |
| R-SEC-2 | Capability boundary: the model is deny by default (CAP001 on any ungranted use) and its grants are the narrowest path that uses each atom (capabilities.md 1). Blind spots, reported rather than hidden: ffi is seen only through libc symbols and callee chains, `build.rs` and proc-macros are not seen as uses, cfg-gated code for another target or feature is not seen, and `[check] exclude` plus `frob-baseline.toml` mute findings by decision. | measured: the narrowing run of this repository | `ungranted_open_exec_and_listen_are_cap001_errors`, `a_grant_or_a_parent_grant_silences_cap001` |

## 4. Performance and compatibility

| id | requirement | basis | evidence |
|---|---|---|---|
| R-PERF-1 | Performance budgets: `cargo dev profile` runs every grimble leaf command against `crates/gob-dev/profile.toml` and fails when a warm median or cold run exceeds `budget_ms * --budget-factor` (CI uses factor 2). Budgets on the profile fixture: `grimble check` 2900 ms warm and 4000 ms cold, `graph` and `matrix` 2900 ms, `status` 3000 ms, `fmt --check` 1600 ms, `doctor` 1300 ms, `compile`, `init`, `ack` and `schema` 500 ms. The plan executor is held to 1.3x of handwritten Rust by the scheduled bench (`bench.yml`), and per-PR instruction counts are commented by `bench-pr.yml` (non-blocking). | estimated: the budgets are configured values; this segment did not re-run them. Measured separately: the debug full-repository check in R-RES-1 is far outside them, which is why the budgets are set on the fixture and on release builds | manual: `cargo dev profile` in CI |
| R-COMPAT-1 | Compatibility: the products frob, grimble and crunk release in lockstep at one version (`Cargo.toml` `[workspace.package]`); a `.grmb` file declares `grimble = "2"` and only major 2 is read (MDL007), so a major bump is the only breaking change to the language. Within major 2 new syntax is additive: a token or keyword that was an error before may gain a meaning, an existing meaning does not change (grmb-lexical.md 3.4). | estimated: stated policy | manual: the version-header rule, `docs/design/grimble/grmb-lexical.md` section 3.4 |
| R-COMPAT-2 | Platform behaviour: paths in findings and models use `/` on every OS; CRLF working trees fold to the same symbol spans as LF (`a_crlf_worktree_folds_to_the_symbol_spans_of_its_lf_twin`); on a case-insensitive file system two paths that differ only by case are one file to the OS but two identities to grimble, so a model that names `Crates/x` and `crates/x` is checked as written. | estimated: read from the code and the test | `a_crlf_worktree_folds_to_the_symbol_spans_of_its_lf_twin` |

## 5. Versioning policy

Lockstep: `frob`, `grimble`, `crunk` and every `gob-*` crate carry one version, cut together at the version in `Cargo.toml` `[workspace.package]`. A language change that needs a new major is a new `grimble = "3"` header and a new reader; the old major keeps being read until it is removed by a decision, and `grimble fmt` never rewrites a file to another major.

## 6. Open items

Figures not yet measured: the release-build memory and time of a full check of this repository; the memory of a check of a small repository; the time of each leaf command on this machine. The profile budgets are the only enforced numbers; the requirement rows above that read `manual` have no automated test and are the ones to promote first.
