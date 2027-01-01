# Check pipeline stages

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

The stages one `check` run goes through. `frob`, `grimble` and `crunk` share them: each binary is `gob_product::main::<Product>()` (`crates/frob/src/main.rs`, `crates/grimble/src/main.rs`, `crates/crunk/src/main.rs`), and the generic `check` verb calls `gob_check::run`. External `[[check.tool]]` stages are covered in [tool-stages.md](tool-stages.md). The design is in `docs/design/shared/rules.md` section 4.

| Stage | Where | What happens |
|---|---|---|
| Entry and discovery | `gob-product` (`workspace`, `check`), `gob-cli` | The no-config guard and workspace root are resolved in `gob_product::workspace`; flags become run options and the product's check runs. |
| Config | `gob-check` (`config`) | `run` loads the `[check]` and `[perf]` tables for the product; `--fix` without a scope is refused when `fix_requires_scope` is set. |
| Walk | `gob-check` (`core`, `walk_core`) | One walk of the tree honouring `[check] exclude` and `size_cap`; oversized files are reported as skipped. |
| Collect | `gob-check` (`Product::collect`) | The product builds its parsed or bound inputs once: frob in `frob-check`, grimble and crunk in their own crates. |
| Rules | `gob-check` (`pipeline`, `filecheck`, `repo`) | Per-file rules run in parallel against the findings cache, then repo rules against the repo-rule cache, then the product's scoped rules when a scope was asked for. A rule marked `must_measure` that examined nothing becomes an Unresolved finding (`required`). |
| Tool stages | `gob-check` (`tools`, `prereq`), `gob-exec` | Configured `[[check.tool]]` commands run and their output is parsed into findings; they are timed apart from the `[perf]` budget. |
| Exceptions | `gob-check` (`pipeline`) | The product resolves exceptions over the union of native and tool findings. |
| Fix (optional) | `gob-check` (`fix`, `fmt_fix`) | With `--fix`, deterministic fixes are written, formatters run, and the pipeline runs once more. |
| Finish | `gob-check` (`pipeline`, `telemetry`) | Findings are re-fingerprinted, sorted by file, line and rule, and timing is appended to telemetry unless disabled. |
| Report and exit | `gob-check` (`report`), `gob-product` (`check`) | `gob_product::sibling_check` prints the `gob.sibling/1` document (JSON) or a counts summary (text). Exit 1 when a finding reaches `fail_on` or an Unresolved finding fails `fail_on_unresolved`; usage, refusal and internal failures have their own codes. |

Findings are never dropped silently: a rule that cannot examine a subject yields Unresolved, and the gate reads the required mark on it (`docs/design/shared/cli-contract.md` section 2).
