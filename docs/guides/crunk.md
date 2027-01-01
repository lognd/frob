# crunk user guide

> **Status:** current | **Owner:** crunk | **Decisions:** none | **Audience:** user

crunk is the CSS and design-token product of the goblin family, and it is part of this repository (the frob monorepo): its crates, docs and releases live here beside frob and grimble. It ships the `crunk` binary,
the `crunk-check` crate with the rule set listed in [the rules index](../reference/rules/README.md), the
`crunk.toml` schema ([config reference](../reference/config/crunk.md)) and a design-token exporter (`crunk tokens`).

## Verbs

| Verb | Needs `crunk.toml` | What it does |
|---|---|---|
| `crunk check` | yes | Runs the rule set and prints the `gob.sibling/1` document with `product = "crunk"` (`--json`), or a count summary. `--only` and `--fail-on` as for `grimble check`. `--changed` narrows the findings to files changed since `--base` (and, with `--ticket-scope`, under those paths); a bad ref or a directory that is no git repository is an `E-CHECK-BASE` usage error. Without `--changed`, `--base` and `--ticket-scope` never narrow the run, so `frob check` stays whole-project. Known findings are adopted into `crunk-baseline.toml` with `crunk baseline adopt`. `--json` data carries `schema_version: "gob.sibling/1"`. `--report markdown` adds `report_markdown`, `--report json` adds the v2 machine report under `report` (`version: 2`, counts, findings), `--report slop` the slop evidence vector, and `--contrast` a `contrast` table of every role pair in every mode. |
| `crunk baseline adopt RULE --reason R --ticket ~H`, `crunk baseline prune` | yes (prune) | Writes or shrinks the `[crunk.<RULE>]` tables of `<host>-baseline.toml` after one full unscoped check; `adopt` records the standing Error findings of RULE with their subject text and takes the ticket handle by format only (BASE002 judges it); other products' tables are kept byte for byte. |
| `crunk baseline list [RULE]` | yes | Prints every baselined key of `<host>-baseline.toml` with the finding text recorded at adopt or prune, optionally of one rule; read-only. |
| `crunk cache ls`, `crunk cache prune [--all] [--age N]` | yes | Lists the shared check cache (path, size, row counts) or deletes rows no run of this build can hit (`--all`: every row; `--age N`: every row stored more than N days ago); `--dry-run` reports only. |
| `crunk doctor` | no | Reports the crunk version, the repository root and the state of `crunk.toml`. |
| `crunk tokens` | yes | Writes, previews (`--target`, see [Token exports](#token-exports)) or drift-checks (`--check`) the generated token files. |
| `crunk design list KIND [ARG]` | yes | Read-only questions: `find NAME` (exact, then prefix, then substring, with use counts), `component NAME` (BEM structure; unknown is exit 2), `dupes [--threshold 0.6]` (sheet pairs repeating declarations), `unused` (tokens nothing references), `uses TOKEN` (`var()` sites), `color HEX` (every palette color by redmean distance), `violations [--only ID] [--path GLOB]` (check findings, always exit 0). `--no-cache` is accepted and a no-op: queries always ingest fresh. |
| `crunk import dtcg INPUT [--store PATH]` | no | Validates a W3C DTCG token file (names, a resolvable `$type` per token, value shapes, `{a.b}` references without cycles) and stores it losslessly (default `design/tokens.dtcg.json`); `--dry-run` validates only. A bad file is a refusal (`E-DTCG`). |
| `crunk export css [--out PATH]` | no | Prints the CSS custom-property export, or writes it to `--out`. Same render as `crunk tokens --target css`; an unknown target exits 2 naming the valid ones. |
| `crunk export tailwind [--out PATH]` | no | Prints the Tailwind theme export, or writes it to `--out`. Same render as `crunk tokens --target tailwind`; an unknown target exits 2 naming the valid ones. |
| `crunk export uss [--out PATH]` | no | Prints the Unity USS variable sheet, or writes it to `--out`. Same render as `crunk tokens --target uss`; an unknown target exits 2 naming the valid ones. |
| `crunk export csharp [--out PATH]` | no | Prints the C# constants export, or writes it to `--out`. Same render as `crunk tokens --target csharp`; an unknown target exits 2 naming the valid ones. |
| `crunk export figma [--out PATH]` | no | Prints the Figma variables JSON export, or writes it to `--out`. Same render as `crunk tokens --target figma-variables`; an unknown target exits 2 naming the valid ones. |
| `crunk export dtcg [--from PATH] [--out PATH]` | no | Prints the stored DTCG document, or writes it to `--out`; import then export equals the input up to key order. |
| `crunk tokens rename ID NEW` | no | Renames a `[palette]` colour, a `[layers]` token, a `[typography.stacks]` font family (`--font-family-mono` to `--font-family-code`) or a custom token defined in `design/tokens/*.toml` (`--brand-ink` to `--brand-text`; the new name must stay in the same group, and `{brand.ink}` aliases are retargeted, dotted and quoted keys included) and rewrites every reference in one all-or-nothing write: the `crunk.toml` key and role names, stylesheets under `css_root`, `[jsx] globs` sources, `design/**/*.toml` specs, `var(...)` uses in `design/**/*.html` scenes, and the regenerated token exports. CRLF files keep their line endings. Comments and unrelated strings are left alone and `--color-ink-bg` is not touched by renaming `--color-ink`. `--dry-run` previews. Derived tokens (colour `-rgb` channels, the base font stack, `--space-N` and `--font-size-N` scale steps) are refused with `E-RENAME-DERIVED` and a reason naming the source to change instead. Refusals: `E-RENAME-NAME`, `-MISSING`, `-SAME`, `-EXISTS`, `-KIND`, `-DEF`, `-DERIVED`. |
| `crunk design edit FILE --patch PATCH.json` | no | Applies an RFC 6902 JSON Patch to a `*.screen.toml`, `*.component.toml` or `design/content/*.toml` file. Array elements are addressed by `id` (else `name`), e.g. `/key/home.title/text`. The patch is applied in memory, the result is re-validated by the file's schema and written atomically; the output carries a unified diff and the findings of a fresh check restricted to the touched ids. Only the keys the patch changes are rewritten: comments, spacing, key order and line endings elsewhere stay byte-identical, and a file that is not valid TOML is refused unchanged. `--dry-run` previews (no findings). Refusals: `E-EDIT-PATH`, `-READ`, `-PATCH`, `-SCHEMA`, `-WRITE`. |
| serve patch tool `crunk_edit_patch` | yes | The same engine as `crunk design edit`, available as an opt-in write tool object (`crunk::serve_patch::PatchTool`) that a host embeds; `crunk serve` itself is read-only and does not list it: arguments `file`, `patch` (an array of RFC 6902 operations) and optional `dry_run`. The reply is the diff and the findings of the touched nodes only; a target whose real path (symlinks and junctions followed) is outside the project root is refused with `E-EDIT-PATH`; a patch or schema failure returns an error result (`code`, `file`, located `message`, `written: false`) and writes nothing. In a read-only session the tool is not listed and a call is refused as an unknown tool. |
| `crunk design new component\|screen\|flow\|token NAME [--from FILE\|TOKEN]` | no | Scaffolds one design file under `design/components`, `screens`, `flows` or `tokens` (`NAME.component.toml`, `NAME.screen.toml`, `NAME.flow.toml`, `NAME.toml`). NAME is a lowercase identifier (`a-z`, digits, `-`, `_`, starting with a letter, 64 characters at most); a token NAME may be dotted (`color.brand`, written to `color-brand.toml`). For a token, a `--from` that is not a file but names an existing token (`--from color.base`) creates a token aliasing it (`value = "{color.base}"`). A flow's `name` is its identity and equals NAME. An existing target or bad name exits 2. The skeleton, or the `--from` copy of an existing file of the same kind with its `name`/`id` set to NAME and `status`/`content_hash` dropped, is validated by the kind's schema before anything is written (a flow file is `name`, `nodes` as unique `screen:state` strings and `edges` with `from`, `to`, `trigger` and optional `action` and `motion`; a flow error names its code and key path, for example `E-FLOW-DANGLING at edges[1].to`, and cycles are allowed). An existing target is never overwritten; a refusal writes nothing. `--dry-run` previews. Refusals: `E-NEW-NAME`, `-EXISTS`, `-FROM`, `-PATH`, `-SCHEMA`, `-WRITE`. A file created in the instant between the existence check and the atomic rename can be replaced. |
| `crunk tokens extract LITERAL [--name KEY] [--scale SCALE]` | no | Promotes a hex colour (`#abc` or `#aabbcc`, any case) to a `[palette]` token (default key `c<hex>`), a px/rem length (`16px`, `1rem`) to a `[scales]` step (`--scale spacing` (default), `font-sizes` or `radii`; rem is stored as px via `root_font_size`), or an `ms`/`s` duration (`200ms`, `0.2s`) to a `[scales] durations` step in milliseconds (token `--duration-200`; `--name` and `--scale` do not apply), and rewrites its uses in stylesheets and JSX sources to `var(--TOKEN)`. Lengths match the same unit only (`16px` does not rewrite `1rem`) and normalise case and number form (`16PX`, `1.0rem`, `.5rem`); negatives, identifier fragments, `url(...)`, `@media`/`@container`/`@supports`/`@import` preludes, comments and strings are skipped. `--dry-run` previews. Refusals: `E-EXTRACT-LITERAL`, `-NAME`, `-EXISTS`, `-DEF`, `-SCALE` (flag with a colour), `-UNIT` (`%`, `em`, ...), `-ZERO`, `-NEGATIVE`. |
| `crunk design show [--node ID]` | yes | Token-economy outline of the design system (screens, components, tokens); `--node` zooms to one node, `kind:id` disambiguates. Read-only, also served as the MCP tool `crunk_outline`. |
| `crunk agent brief` | yes | Prints `design/guidelines.md` when present, else the built-in default guidelines. Read-only, also served as `crunk_guidelines`. |
| `crunk design list stylesheets` | yes | The style inventory bucketed by `[org] buckets` order, plus strays. |
| `crunk tutorial [TOPIC]` | yes | A short offline walkthrough: the menu, or one topic with the commands to run. Works without `crunk.toml`; an unknown topic exits 2 and lists close matches. |
| `crunk next [--all] [--ci] [--for agent\|human]` | yes | The adoption steps still open in this repository for crunk, by priority: the first three and a count of the rest (`--all` lists every one, `--ci` prints the CI workflow step). Read-only. |
| `crunk explain NAME` | yes | Value, group, definition file, `var()` sites and utilities of one token; an unknown name exits 2 and lists close matches. |
| `crunk gallery enumerate` | yes | Opt-in (`gallery` feature): lists the spec's `(screen, state, platform)` cells; `--screen`, `--state`, `--platform` narrow it. |
| `crunk gallery render` | yes | Opt-in: renders the selected cells to PNGs under `--out` (default `gallery/renders`) and records path and SHA-256 in the manifest; a changed image clears that cell's verdict. |
| `crunk gallery triage` | no | Opt-in: serves a local contact sheet on `127.0.0.1` (`--port`, default 8765) and saves keyboard verdicts (`a` approve, `r` reject, `p` pending, arrows move, Finish saves) to the manifest as v3 with `--reviewer` and optional `--expires-in DAYS`. Blocking std-only server, no async runtime; every API request needs the per-run token (compared in constant time) and a loopback `Host`. The token is never served by the page: crunk prints `http://127.0.0.1:PORT/#t=TOKEN` to stderr, and the page reads the token from the URL fragment (a browser never sends a fragment to any server), removes it from the address bar and sends it in the `X-Triage-Token` header; open that URL from the launching terminal only. `CRUNK_TRIAGE_TOKEN` (32 or more letters and digits) supplies the token from the environment instead of a random one; it is never an argument, since other processes can list arguments. |
| `crunk gallery check` | yes | Opt-in (`cargo install crunk --features gallery`): checks `gallery/manifest.json` (`--manifest`) against the spec's cells with GALLERY001 to GALLERY005 (`--route` repeats, feeding GALLERY005). The default build refuses with `E-GALLERY-NOT-BUILT` and that remedy. |
| `crunk design show --sheet` | yes | Prints the palette, spacing, font-size and radius scales, font stacks and layers as a terminal sheet. `--color always` adds truecolor swatches; `NO_COLOR` set suppresses every escape code. |
| `crunk tokens diff OTHER` | yes | Compares the generated tokens with those of the spec in directory (or file) `OTHER`: `+ NAME VALUE` added, `- NAME VALUE` removed, `~ NAME CURRENT -> OTHER` changed, or `no differences`. Always exit 0. |
| `crunk render` | yes | Solves each screen/state/platform scene (`design/scenes/<screen>.<state>.scene.html`, else `<screen>.scene.html`) and writes one layout-solve JSON per cell under `--out` (default `.crunk/render`). `--engine solve` is the default. `--engine browser` (gallery feature) also loads each scene in Playwright and writes `<platform>.png` (its SHA-256 is in the data as `sha256`) and `<platform>.boxes.json` (the browser boxes in the layout-solve shape, one node per solved id) beside `<platform>.layout.json`; a solved id missing from the page fails that cell. A build without the gallery feature exits 2 with `E-GALLERY-NOT-BUILT` and `cargo install crunk --features gallery`; a missing Node or Playwright exits 2 with `E-PLAYWRIGHT-MISSING` and the install command, writing nothing. A screen with no scene file exits 2 naming it. Output order is the same for every `--jobs`. When a cell fails the run exits 1 with `ok: false`, the first cell and its cause in `error.message` and every failure listed in the text view and in `warnings`; the cells that did solve stay in `data`. Paths in the JSON use `/` on every platform. |
| `crunk snapshot` | no | Solves the same cells and compares them with the baselines under `--baselines` (default `design/baselines`). A missing baseline fails naming its path; a differing one lists each changed node id with field deltas. `--update` writes only the baselines whose bytes changed. |
| `crunk handoff stamp [ID...]` | no | Writes `content_hash` into `ready` and `completed` screen files (the hash folds in the resolved value of every token), keeping comments, key order and line endings. Draft screens are skipped and an unknown id is refused. `--dry-run` previews. |
| `crunk init [--preset default\|mono] [--force]` | no | Scaffolds `crunk.toml` (the preset plus detected `[jsx]` and `[tailwind]` sections), the `[org] buckets` directories under `css_root`, a starter `base/reset.css` and the token files; the result passes `crunk check`. An existing `crunk.toml` is a usage error (exit 2) without `--force`. |
| `crunk check --fix [--dry-run]` | yes | Applies the machine-applicable (Tier A) fixes of `crunk check` to stylesheets; `--dry-run` prints the diff and writes nothing. |
| `crunk design list reviews` | yes | Lists the screen states that need a human review and what changed since the last ack. |
| `crunk approve [SUBJECT]...` | yes | Records a human review of screen states (`screen/<id>/<state>` or a screen id) into `crunk.lock`; needs a terminal unless `--non-interactive`; `--dry-run` reports only. |
| `crunk status ID` | yes | Reports `draft`, `ready` or `changed` and marks a handed-off screen whose content moved as `changed`. `--dry-run` previews. |
| `crunk handoff ready ID` | yes | Refuses, naming every reason, while the screen has an open blocking comment (`design/review/*.toml`), a stale export, no code mapping (`sources`) or red lints; otherwise it records the content hash as a `[[ready]]` row in `crunk.lock` and locks the screen file. Comments anchored to a deleted state are reported as orphaned and never block. Never writes a human ack. `--dry-run` previews. |
| `crunk fmt [--check]` | yes | Rewrites every `*.json` under `design/` as sorted-key, two-space JSON with one final newline, keeping the line endings; `--check` reports and exits 1 instead of writing. |
| `crunk rule list` | yes | Lists the std pack rules that `[packs]` in `crunk.toml` switches on. |
| `crunk schema` | no | Built-in: the JSON Schema of a verb's output. |

Query output is the gob envelope: `data` holds `{kind, results}` (`query`), `{buckets, strays}` (`map`)
or `{results}` (`explain`); the Python `version` field is dropped, rows are otherwise identical.
`query violations` omits unresolved findings (rules that could not run), marks a suppressed finding
`waived` and carries the waiver's reason as `waiver_reason`, reports line 0 for a
finding anchored at the start of a file, and words its messages as the Rust rules do. `dupes`
scores whole sheets by shared `(property, value)` declarations over the smaller sheet.

## Token exports

`crunk tokens` renders the token set of `crunk.toml` through one exporter per target (the
`Exporter` trait in `crunk_tokens::export`). `--target` takes `css`, `tailwind`, `json`, `uss`,
`csharp`, `dtcg` or `figma-variables`; it replaces the Python crunk's `--format`, which is the
global output format here. Without `--target` or `--check`, `crunk tokens` writes the configured
files.

| Target | File (from `crunk.toml`) | Drift compare |
|---|---|---|
| `css` | `[project] tokens_file`, resolved against `css_root`; always written | byte for byte |
| `tailwind` | `[tailwind] tokens_file`, resolved against the project root; skipped when unset | parsed JSON |
| `json` | `[tokens] json_file`, resolved against the project root; skipped when unset | parsed JSON |

- Output is byte-identical to the Python crunk (same header passthrough, banner, `-rgb` companions,
  sorted two-space JSON with ASCII escapes).
- Writes are atomic (temp file, fsync, rename). `--dry-run` lists the files without writing.
- `--check` compares the files on disk with the render, writes nothing and exits 1 on drift. It
  reads files with universal newlines, so a checkout that converts to CRLF is clean.
- A `crunk.toml` that does not load as a design spec is refused with `E-SPEC` (exit 3).
- Bare scale keys that collide with Tailwind v3 default theme keys are reported as warnings (and in
  `data.collisions`) unless `[tailwind] namespace_keys` is on.
- `TOKENS001` takes its input from `crunk_tokens::export::check` (`DriftReport`), or from
  `render_managed` plus `compare` over text it read itself.

## Tailwind runtime

Tailwind's truth (which class compiles to which CSS, what the merged theme holds) exists only in
Tailwind, so the `runtime` feature of `crunk-tailwind` runs the project's own `tailwindcss` (v3) or
`@tailwindcss/node` (v4) through `node` and a shipped helper. Node is a runtime dependency of this
bridge and nowhere else.

- Safety: `crunk check` and `crunk doctor` never execute repository JavaScript by default: the engine is static, so a clone-and-check of an untrusted repository spawns no node, and `crunk doctor` shows an `execution` row saying so. The helper (which runs the project's Tailwind config and plugins with node) runs only when `[tailwind] engine = "node"` is set AND the run is trusted by the user through `--trust-node-tailwind` or `CRUNK_TRUST_NODE_TAILWIND=1`; `crunk.toml` alone, which a pull request head can edit, never switches it on. `--static` forces static whatever else is set. The `tailwindcss` install is searched from the project root upward only as far as the repository root (the nearest `.git`), never above it. Every spawn goes
  through `gob-exec` with a scrubbed environment (`PATH`, `HOME`, `NODE_PATH`, `NODE_ENV`; never a
  secret-shaped variable), the project root as working directory, a 20 s timeout and an 8 MiB output
  cap. A helper over either limit is killed and the error names the limit.
- First-run notice (opt-in node runs only; the default static path prints none): before a given
  config first runs for a project on this machine, a notice names
  the config, the node binary and the opt-outs (`--static`, `[tailwind] engine = "static"`). The
  acknowledgement is recorded under `$XDG_STATE_HOME/crunk/exec-notice/`, never in the repository,
  and replays only when the resolved config path changes. `CRUNK_QUIET_EXEC_NOTICE=1` hides the
  text, not the record.
- Unresolved, never clean: no node on `PATH`, no `node_modules/tailwindcss`, static mode, an
  unsupported version or a missing v4 CSS entry yield `unresolved-by-tailwind`. Nothing crashes and
  nothing is skipped silently.
- Caching: results are cached per (Tailwind version, config content) in one universe entry that
  merges candidates across runs; the key also covers the relative files the config and CSS entry
  import, so regenerating a theme JSON invalidates the entry.
- Tests run the real helper under real node against stub Tailwind modules, so they need `node` but
  no npm install; without node they skip loudly unless `CRUNK_REQUIRE_NODE=1`.
  `CRUNK_REAL_TAILWIND_PROJECT` and `CRUNK_REAL_TAILWIND_CSS` point one test at a real project.

Global flags (`--json`, `--text`, `--format`, `--color`, `-v`, `--version`) come from
`gob-cli`; `--version` prints the workspace lockstep version.

## Information architecture (opt-in UX pack)

`design/ia/sitemap.toml` lists the project's routes: `home` (default `/`), `max_depth` (default 3, home
is depth 0) and `[[pages]]` with `route`, `label`, optional `screen` (a screen id; without it the
screen whose `entry` has the same route shape serves the page), optional `parent` and `links`.
A dynamic segment is `:id`, `[id]` or `{id}`; only the position of dynamic segments matters.
`design/ia/content-model.toml` lists content `[[types]]` with `name` and `fields`.

The UX IA checks (`crunk_rules::ux::ia::check_ia`) report a route without a screen, a screen
without a route, a code route absent from the sitemap, a page deeper than `max_depth` (once per
deepest path), sibling labels equal ignoring case, and pages unreachable from home over parent and
`links` edges. A parent cycle is a schema error (`E-IA-CYCLE`). When routes in code cannot be
discovered the code comparison is reported as unresolved, never clean. A project with no sitemap
gets no IA findings.

## Prototyping (opt-in UX pack)

The UX prototyping checks (`crunk_rules::ux::motion::check_motion_rules`) read the flow files'
edges: an edge from or to an undeclared node, a `motion` that is a duration literal (`200ms`)
instead of a token, a motion token longer than `[tokens] max_duration_ms`, and a motion without a
reduced-motion twin fire. The twin is the token's `reduced` mode or a `<token>-reduced` sibling
token; a zero-length twin is valid, one longer than the bound fires. With motion in use but no
duration tokens declared the result is unresolved, never clean.

## Exit codes (docs/design/shared/cli-contract.md section 2)

| Code | Meaning here |
|---|---|
| 0 | ok |
| 1 | `check` found findings at or above `--fail-on` |
| 2 | usage error |
| 3 | `E-NO-CONFIG`: no `crunk.toml` at or above the working directory (run `crunk init` to write one; an empty file is refused), or `E-CONFIG` for a malformed one |
| 4 | internal error |

## Rules

Rules are declared with `#[rule]` in `crunk-rules` (two files per rule, `src/rules/<id>.rs` and
`<id>.md`, the index generated by `cargo dev gen rules-index`); the registry page is
[the rules index](../reference/rules/README.md). Families and their shared metadata (check tiers, whether a
waiver applies, the severity at the release gate) are `crunk_rules::family::FAMILIES`.

- `[lint]` of `crunk.toml` sets a rule to `error` or `off`; `off` drops the rule's findings. crunk has no
  warning level: `"warn"` is still accepted but is read as `error` (findings fail the run, and
  `check` notes it in its warnings), and `--fail-on warn` is refused. A key is a rule id (`GX002 = "off"`) or a whole family (`GX = "off"`); a rule's own entry beats
  its family's. `crunk explain GX002` prints the rule page.
- The gamepad rules (GX002 to GX005) apply only to a project that declares a `[game]` table; a web
  project gets no focus-graph findings. A flow transition names a screen (`cart`) and joins that
  screen's state scenes (`cart.default`, `cart.empty`).
- `crunk:waive RULE reason="why"` in a CSS, TSX or HTML comment suppresses that rule at the
  declaration it trails or precedes (an `accept` exception, counted in the report). A waiver with
  no reason (or a blank one) grants nothing and is WAIVE001; organisation (ORG), waiver, token and
  gallery families cannot be waived. This differs from the Python crunk, where a reasonless waiver
  still silenced its rule.
- Organisation rules (intentional extensions over the Python crunk): `[org] ignore` globs exempt only
  files outside `css_root` (ORG005), never a stray inside it (ORG001) or the ORG002/ORG004 checks;
  ORG001 is inapplicable under `[org] model = "utility-first"`; ORG004 is inapplicable (reported) when
  `[org] tokens_only_custom_props = false` and always exempts the tokens sheet; ORG002 applies under
  every model.
- Findings are reported ordered by file, then position, then rule.

## CI

<!-- frob:ticket 01M43ARWT173GKANZ322H41VF1 -->
Path-filtered jobs and the optional node job: [crunk in CI](#crunk-in-ci). Moving from the Python crunk, verb by verb: [from the Python crunk](../migration/crunk-from-python.md). Switching a consumer from the Python
crunk (CI step), with the reasoned divergence list: [the divergence list](../migration/crunk-python-divergences.md).

## Boundary

No frob crate is a dependency of `crunk` or `crunk-check` (`crates/crunk/tests/it/boundary.rs`).

## Gallery (opt-in)

The `gallery` cargo feature of `crunk` pulls in `crunk-gallery`; it is off by default so the default
binary and the PyPI wheel stay small. The crate holds the manifest (v1 per-screen approvals, v2
per-state cells with a hashed render, v3 attributed verdicts that can expire; schemas
`docs/schemas/crunk-gallery-manifest-v{1,2,3}.json`), the cell enumeration (screens, then states,
then platforms, in spec order; `applies_to` on a state narrows its screen's, `tag:<name>` expands
to tagged platforms) and the check report (`docs/schemas/crunk-gallery-check-v1.json`).

| Rule | Severity | Meaning |
|---|---|---|
| GALLERY001 | error | a cell has no render |
| GALLERY002 | error | a render is not approved (no verdict, or pending) |
| GALLERY003 | error | an approval's `expires_at` is before today |
| GALLERY004 | error | a render was rejected |
| GALLERY005 | warn | a router route has no `[[screen]]` with that entry (query and one trailing slash ignored; `*` never needs a screen) |

Not yet verified: the manifest shapes and cell order were rebuilt from the design notes and the
shipped fixtures because the Python source is not in this checkout; the parity check is tracked as
a follow-up ticket. Rendering is separate work (render orchestration).

## Browser rendering (opt-in)

`crunk render --engine browser` loads each scene in a real browser and writes a PNG and a boxes
JSON beside the layout-solve output. It needs three things the default install lacks:

1. The `gallery` feature. The release archives and the PyPI wheel are built without it, so a
   prebuilt `crunk` answers `--engine browser` with `E-GALLERY-NOT-BUILT`; build one with a Rust
   toolchain: `cargo install crunk --features gallery`. Until then `crunk render` (the default
   `--engine solve`) still writes the solved layout JSON, just no PNG.
2. Playwright with Chromium: `npm install --save-dev playwright && npx playwright install chromium`.
3. For the accessibility tier, axe-core next to Playwright: `npm install --save-dev axe-core`.

Exit codes: a build without the gallery feature exits 2 with `E-GALLERY-NOT-BUILT`; a missing Node
or Playwright exits 2 with `E-PLAYWRIGHT-MISSING` and the install command. Neither writes output or
reports a pass: a tier that could not run is reported as not run, never as green.

## Scene ingest and layout solve

The T1 solver corpus lives in `crates/crunk-layout/tests/corpus/`: scenes (`*.scene.html`) are solved twice at 375 and 1280 px, must be byte-identical, and must match the committed `baselines/<scene>.<width>.layout.json`. LAYOUT001/002 findings come from `crunk_layout::findings` (`child_overflows`, `sibling_overlaps`; both skip `position:absolute|fixed` nodes, which overlay by design, and treat a container with `overflow` other than `visible` as a clip), the same functions the crunk-rules LAYOUT001/002 rules call on the solver output of each `design/scenes/*.scene.html`, so the rules and the corpus cannot disagree; they are compared, with the RESP root-width and GX002-005 findings, against `baselines/<scene>.findings.json`. No browser is involved. Rewrite baselines with `CRUNK_UPDATE_BASELINES=1 cargo nextest run -p crunk-layout -E 'test(corpus::)'`.

Solver-vs-browser parity is a separate gate: `crates/crunk-gallery/src/parity.rs` compares the solver's boxes with the browser's by node id within a 1.0 px tolerance and names every node that differs or is missing on one side. It is deliberately not a CI job; run it locally (`cargo nextest run -p crunk-gallery --test parity`). It skips when Playwright is unavailable, and `CRUNK_REQUIRE_PLAYWRIGHT=1` turns that skip into a failure.

`crunk-ingest::scene` reads a JSON scene description of boxes and text runs and solves it with taffy into a layout-solve JSON. The LAYOUT and RESP rules read that solve; it does not render anything.

### Scene format

```json
{ "viewport": { "width": 320, "height": 480 },
  "root": { "id": "page", "kind": "box", "style": { "direction": "column", "padding": 16 },
            "children": [ { "id": "title", "kind": "text", "text": { "content": "Hello", "font_size": 20 } } ] } }
```

- `kind` is `box` or `text`; ids are unique strings.
- `style` keys: `display` (`flex`, `block`, `none`), `direction` (`row`, `column`), `wrap`, `gap`, `padding`, `margin`, `width`, `height` (pixels, `"auto"` or `"N%"`), `grow`, `shrink`. Unknown keys are rejected.
- `interactive` (default false) marks a pointer or touch target; LAYOUT005 sizes it and LAYOUT004 keeps it inside the safe area. A scene's top-level `safe_area` (pixels, default 0) is the inset from every viewport edge that text and targets must stay inside.
- Project scene files live at `design/scenes/*.scene.json`; LAYOUT003-005 solve each one. LAYOUT001-003, LAYOUT005 and RESP001 also read the crunk-layout solve of the HTML scene documents at `design/scenes/*.scene.html` (LAYOUT003 judges a node against the viewport unless a clipping ancestor holds it, LAYOUT005 sizes every native or role-marked control, disabled ones excepted); RESP001 solves each at every `[breakpoints]` width. LAYOUT004 (safe area) reads only `.scene.json`, because an HTML scene has no safe-area declaration yet.
- CONTRAST002 judges the text of each HTML scene against its background (4.5, or 3.0 for large text), per palette mode; A11Y001 flags a control with no accessible name; A11Y002 flags a skipped heading level or a second `h1`.
- A `text` node carries `text.content`, `text.font_size`, optional `line_height` (default 1.2) and `max_width`.

### HTML scene documents

- Authored scenes live at `design/scenes/**/*.scene.html`: nested directories are searched, the suffix matches in any case, and ignore files are honored. Each file is read as bytes and parsed through `crunk_scene::parse_scene_bytes`; results are ordered by project-relative path.
- A file that cannot be loaded is never a crash. SCENE005 reports it as a finding at the file: unreadable, over the 4 MiB size cap, not UTF-8, no elements (empty, blank or comments only), an unterminated tag (named with its byte offset and line), or a name (file name without the suffix, case-insensitive) already used by an earlier file. The loadable files are still checked by the other SCENE rules.

### Style mapping

`crunk_layout::style` maps the inline `style` attribute of each scene element to a taffy style and builds a taffy tree keyed by `data-id`. It measures no text: nodes with text get a measure hook from the text measurer. `<style>` rules and `@media` are not applied yet, because the scene parser does not tie rules to elements.

- Supported properties: `display` (block, flex, grid, none), `position` (static, relative, absolute; `fixed` is laid out as absolute), `top/right/bottom/left/inset`, `width/height`, `min-*`, `max-*`, `margin`, `padding`, `border` widths, `gap/row-gap/column-gap`, `flex-direction/wrap/flow/flex/grow/shrink/basis`, `align-*`, `justify-*`, `aspect-ratio`, `box-sizing`, `grid-template-columns/rows` (px, %, fr, auto, min/max-content, `minmax()`, `repeat()`), `grid-auto-*` and `grid-column/row` (lines, spans). Units are `px`, `rem` (16px), `%` and unitless `0`.
- Not mapped yet: `grid-template-areas`, `grid-area`, `order` and `place-*` yield an `UnmappedProperty` finding. Paint and text properties are ignored.
- Defaults: `box-sizing` is border-box and `display` is block. The scene dialect is border-box by default (the universal reset every design system starts from, and scenes cannot carry a global `*` rule); the browser engine applies `*,*::before,*::after{box-sizing:border-box}` to the scene so solve and browser agree. Write `box-sizing:content-box` on an element to opt out.
- `var(--x, fallback)` resolves recursively; an undefined token without a fallback is a `StyleError::UndefinedToken` naming the element and line and where to define it. The token map is the `crunk.toml` tokens plus every compiling `design/tokens/*.toml` token (`crunk render` and the scene rules both build it that way), and TOKEN004 counts a `var(--name)` in a scene as a use.
- SCENE001 and SCENE003 name the nearest supported property or tag (or the allowed set) in their message. Inline text tags (`strong`, `em`, `b`, `br`, `select`, `option`, `table`, `figure`, `hr`, `picture`, `video` and kin) are in the dialect, as are the paint and interaction properties the solver ignores (`cursor`, `text-transform`, `text-overflow`, `white-space`, `object-fit`, `outline`, `transition`, `visibility`, `transform`). When a scene does not solve, the rules that need the solve say so briefly and the cause is logged once per scene. `box-shadow` and a `background` of one plain colour are accepted as paint the solver ignores for layout; SCENE006 flags a `data-copy` element with no text and no children (a void element such as `img` or `input` is exempt), which solves to zero size because `data-copy` only names the content key.
- `display:none` keeps the `data-id` in `LayoutTree::hidden` and out of the tree, with its descendants.
- A negative padding, gap or border width clamps to 0 and a negative size becomes auto, each as a `NegativeValue` finding. A `min-*` above its `max-*` raises the max to the min.
- A percentage size is auto when the parent axis is indefinite. The width axis is definite when the parent has a length or definite percentage width, or an auto width in flow under a definite grandparent; the height axis only for a length or definite percentage height.
- `aspect-ratio` is ignored when both width and height are set.
- Grid spans are not clamped, so spans past the explicit tracks create implicit tracks.
- Opposing absolute insets with no size keep the size auto, which taffy stretches.

### Text metrics

There is no font engine, so the solve is identical everywhere: a character is `0.6 * font_size` wide, a line is `font_size * line_height` tall, and a run wraps at `max_width`.

### Layout-solve JSON

`viewport_width`, `viewport_height` and `nodes` in document order. Each node has `id`, `parent`, `kind`, absolute `x`, `y`, `width`, `height` in whole pixels, and `text` (`content`, `font_size`, `lines`) for text runs. Serialization is stable: the same scene yields byte-identical output.

### Not yet

Grid layout, per-side padding and margin, CSS-derived styles and a CLI verb are follow-up work.

## GRL file attributes

`crunk_rules::file_attrs` is the host side of the GRL input bridge. `stamp_styles` (and
`host_stamped_files` for a `CrunkHost`) yields one `StampedFile` per ingested sheet and per
ungoverned `.css` file, carrying `file.bucket`, `file.component` and `file.outside_css_root`
(from `crunk_ingest::attrs`). The ORG001/003/004/005 GRL ports read these; the config tables and
the generated-module runner are follow-up work.

## The crunk-web pack

The `crunk-web` std pack holds crunk's web markup and asset rules in GRL (design D89). It is
opt-in: the `[packs] crunk_web` switch is off by default, and `crunk_check::packs::PacksSwitch`
is read from `crunk.toml` by `crunk_spec` (`DesignSpec::packs`) and listed by `crunk rule list`.

### Families

| Family | Rule | Checks |
|--------|------|--------|
| A11Y | A11Y101 | `img` elements carry an `alt` attribute |
| A11Y | A11Y102 | the `html` element carries a `lang` attribute |
| A11Y | A11Y103 | `iframe` elements carry a `title` attribute |
| A11Y | A11Y104 | a client route sets a document title and moves focus or announces the change (a Rust rule over the `gob-frameworks` routes, not GRL; Next.js needs only the title) |
| SEO | SEO101 | `a` elements carry an `href` attribute |
| SEO | SEO102 | a `link rel="canonical"` carries an `href` attribute |
| SEO | SEO103 | a `meta name="description"` carries a `content` attribute |
| LAUNCH | LAUNCH101 | no lorem-ipsum placeholder text ships |
| LAUNCH | LAUNCH102 | a favicon `link rel="icon"` carries an `href` attribute |
| LAUNCH | LAUNCH103 | a `link rel="manifest"` carries an `href` attribute |
| LAUNCH | LAUNCH104 | a `meta property="og:image"` carries a `content` attribute |
| LAUNCH | LAUNCH105 | an `href` is not a `javascript:` URL |
| LAUNCH | LAUNCH106 | a `target="_blank"` link carries `rel="noopener"` (or `noreferrer`) |
| LAUNCH | LAUNCH107 | a `script` `src` does not load over `http://` |
| LAUNCH | LAUNCH108 | an HTML element carries no inline `on*` event handler attribute |
| WEBPERF | WEBPERF101 | `img` elements carry a `width` attribute |
| WEBPERF | WEBPERF102 | `img` elements carry a `height` attribute |
| WEBPERF | WEBPERF103 | `img` elements carry a `loading` attribute (lazy loading) |
| WEBPERF | WEBPERF104 | an external classic `script` carries `async` or `defer` (no render-blocking) |
| WEBPERF | WEBPERF105 | a font `link rel="preload"` carries `crossorigin` |
| WEBPERF | WEBPERF106 | an `src` attribute does not name a legacy image (`.png`, `.jpg`, `.jpeg`, `.gif`); serve WebP or AVIF |
| WEBPERF | WEBPERF107 | a stylesheet `link` carries a `media` query that scopes it (no render-blocking; `media="all"` does not count) |
| WEBPERF | WEBPERF108 | every `@font-face` declares a `font-display` |

Each family ships worked rules; more land under the same prefixes. WEBPERF1xx covers markup and
assets only (server-side WEBPERF lives in grimble-websec, 2xx). A file type with no adapter (for
example markdown) is reported NotApplicable by each rule's `notapplicable` example, never clean.

### What crunk does not analyse yet

The pack and the CSS rules read text, not a rendered page. They do not yet check:

- CSS text against its background colour (contrast of a stylesheet's `color` over `background`;
  tracked as ticket 01M963NN6KS2NW4RWHNR4QF44G). CONTRAST001 judges the declared role pairs of
  `[palette.roles]`, not what a stylesheet actually pairs.
- Heading order (an `h4` after an `h2`), form labels (an `input` with no `label`), `tabindex`
  values, or whether a focus outline is removed (`outline: none`).
- Anything that needs the DOM after script runs; `crunk render` (the browser check) is the route.

A clean `crunk check` therefore does not mean the page passes an accessibility audit.

### Configuring the pack

- `[lint]` accepts the pack's rule ids (`SEO101 = "off"`) and families (`WEBPERF = "off"`), like any
  other rule. Every pack finding is an error or off: gob has no warning level, so `"warn"` is
  read as `error`.
- `crunk:waive SEO101 reason="why"` waives a pack rule. In HTML it goes in a comment on the line
  before the element (the waiver covers the whole element, tags included); in CSS it goes before
  the rule or the `@font-face` it covers.
- A bad key in `[lint]` does not switch the pack off, and `--only` still selects pack rules.

### Output and exit status

`crunk check --text` writes the findings to stdout and the one-line verdict to stderr. In `--json`
mode `ok` is true when the run completed and the document is the answer, even if error findings
exist (the exit code 1 carries the verdict); gate CI on the exit code, not on `ok`. crunk does not write SARIF.

### Layout

- `packs/crunk-web/pack.toml`: the manifest (name, version, families, rule globs).
- `packs/crunk-web/rules/*.grl`, `rules/a11y/*.grl`, `rules/seo/*.grl` and `rules/webperf-assets/*.grl`: one rule per file, each with a firing, a clean and a
  not-applicable example. A rule without a firing and a clean example fails to compile (GRL011).

### Embedding and lock

`crates/crunk-check/src/packs.rs` embeds the manifest and rules with `include_str!`.
`packs::plans()` compiles them, `packs::catalog()` yields the `crunk rule list` rows
(pack, family, rule; empty when the switch is off), and `packs::locked(root)` returns the lock
entry after `verify_tree(root)` confirms the tree on disk equals the embedded sources. The lock
digest is the gob-packs tree digest of `packs/crunk-web`.

## crunk in CI

`.github/workflows/ci.yml` starts with a `changes` job that maps the diff to job sets
(`.github/scripts/plan-jobs.py`, tested by `crates/gob-dev/tests/it/ci_plan.rs`). The mapping is data in
`crates/gob-dev/changes.toml`, read by both the script and `gob_dev::changes` (`cargo dev changes`,
`cargo dev ci --since <base>`), with one unit test per class. It is a job-level
filter, never a workflow `paths:` filter: a workflow that never starts leaves the commit with no
checks, and a skipped job counts as passing.

| Change | `rust` (whole workspace, Linux and Windows) | `crunk` | `crunk-node` (optional) |
|---|---|---|---|
| only `changelog.d/`, `notes/`, `docs/design|decisions|migration/` | skipped | skipped | skipped (the `docs-only` job runs fmt, gen check and frob check instead) |
| only `crates/crunk*` or `docs/guides/crunk*.md` | skipped | runs | when the node runtime changed |
| anything else, including every `crates/gob-*` crate | runs (all three products) | skipped | no |

- The `crunk` job runs rustfmt, clippy, rustdoc and nextest for the crunk packages only (the
  `CRUNK_PACKAGES` list, kept equal to the `crates/crunk*` directories by a test) and the
  one `cargo dev gen all --check`, which covers all three products. frob and grimble tests do not
  run for a crunk-only change.
- The `crunk-node` job runs the node Tailwind runtime tests with `CRUNK_REQUIRE_NODE=1` (a missing
  node fails instead of skipping). It is `continue-on-error`, nothing lists it in `needs`, and it
  must never be a required check, so red or skipped never blocks a merge or the dev channel. The
  playwright gallery tests run in the separate optional playwright job.
- The `docs-only` job runs only when every changed path is in a docs class; any other change
  (including a workflow edit, which also sets the `workflows` output) selects the full set.
- An unreadable diff base runs everything.
- A crunk-only push does not refresh the dev channel (the dev jobs wait for `rust`, and a skipped
  job skips its dependants); the next change outside crunk does.
- A frob-only or grimble-only change still runs the whole workspace; scoping the workspace job by
  product needs a package filter in `cargo dev ci` and is tracked separately.

## The design-cycle pack

The design-cycle pack checks the artifacts of the UX design cycle (docs/design/crunk/crunk.md
section 8). It is opt-in: `[packs] design_cycle = true` in `crunk.toml` switches it on, and it is
off by default, so a project that has not opted in sees no UX findings. The rules are Rust rules
over `crunk_rules::ux`, run by `crunk check` through `crunk_check::design_cycle`.

| Family | Rule | Checks |
|--------|------|--------|
| UX | UX001 | every route of `design/ia/sitemap.toml` has a screen (named by `screen = "id"` or sharing a screen's `entry` route); an unparseable sitemap is Unresolved (`sitemap-invalid`) |
| UX | UX002 | every state of a `design/flows/*.flow.toml` flow has an outgoing edge; a state named `done`, `end`, `exit`, `complete`, `completed` or `success` ends the flow on purpose; an unparseable flow file is Unresolved (`flow-file-invalid`) |
| UX | UX003 | every state of a flow is reachable from the flow's first state |
| UX | UX004 | every `motion` on a flow edge is a duration token within `[tokens] max_duration_ms` with a reduced-motion twin, and every edge targets a declared state; Unresolved (`motion-tokens-missing`) when motion is used but no duration token exists |
| UX | UX005 | QA artifacts under `design/qa/`: no failed walkthrough step, an owner on every major heuristic finding, evidence on every finding, heuristic coverage of every screen; an unparseable QA file is Unresolved (`qa-file-invalid`) |
| UX | UX006 | every state a flow lists in `fallible` has an edge into an `error*` or `fail*` state |
| UX | UX007 | every trigger a flow lists for a `[decisions]` state has an outgoing edge |
| UX | UX008 | every persona and journey under `design/personas` and `design/journeys` cites research that exists under `design/research`, and a journey names a persona that exists; an unparseable file is Unresolved (`research-file-invalid`) |
| UX | UX009 | no research note is more than 365 days old, judged against the date of the run's clock |
| UX | UX010 | at `phase = "live"`, every step of a flow has a metric under `design/metrics` that names an analytics `event` for it; an unparseable file is Unresolved (`metric-file-invalid`) |
| UX | UX011 | at `phase = "live"`, every experiment under `design/experiments` names a `guardrail` that is a declared metric |
| UX | UX012 | at `phase = "live"`, no experiment has run past its `max_age_days`, judged against the date of the run's clock |

UX009 and UX012 compare a date, so `crunk check` reads the clock once per run (the system clock; a
test or an embedding caller passes `CheckOptions::clock`) and a run with no clock leaves them silent.
Not checked yet, because the design files do not carry the input: that a screen cites a persona or
job, that a metric's `goal` is a declared goal and that an experiment variant is a declared
component variant. The remaining checks in `crunk_rules::ux` (screen without route, depth, labels
and wire-fidelity brand tokens) are not yet surfaced as rules: they need author annotations the
flow and scene formats do not carry yet.
