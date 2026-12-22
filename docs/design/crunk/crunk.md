# crunk: an agent-first design tool where every interface is batch-checkable (D108-D117)

> **Status:** draft | **Owner:** crunk | **Decisions:** D108-D117, D96 | **Audience:** contributor

crunk is a member of this Cargo workspace (`crates/crunk*`, one lockstep version
with frob and grimble; docs/design/shared/charter.md part 3), not a separate
repository. The legacy Python crunk repo is archived history.

Provenance: accepted direction, owner request 2026-10-08: "crunk needs to
mirror modern graphic design tools like Figma, but in a manner easy to
use for an agent, and every design/user interface needs to be
batch-checkable and lintable"; "not just Figma, the modern UX/UI/GX
design cycle". Evidence: notes/research/crunk-design-2026-10-08.md and its sourcing
pass notes/research/crunk-design-2026-10-08.md (391 fetched sources;
11 corrections applied here)
(Figma inventory of 78 capabilities, 30 comparable tools and specs, the
Python crunk port matrix, the hullbreach consumer, the design cycle and
game UX). The owner delegated the decisions; they are recorded here and
in the README decision log.

Scope of this file: what crunk models, its files, verbs, check tiers,
lint families, game and Unity support, the design-cycle artifacts, and
the build order. docs/design/shared/charter.md section 1 (crunk judges the front-end
design system; it never knows what a ticket is) and shared/charter.md stay
authoritative for placement. Parsing of TS/TSX/CSS/HTML and USS is a
gob fact (shared/code-model.md, D96); crunk holds design judgements.

## 1. Principle (D108)

Mirror Figma's concepts, not its canvas. Everything a designer or an
agent edits is a text file that diffs, merges, validates against a JSON
Schema and addresses every node by a stable id; everything visual is
derived (rendered, solved, exported). A design is therefore a program
crunk can check in batch, like code: `crunk check` over the whole
`design/` tree and every implementation file (TSX, CSS, USS, generated
C#) in one run, with JSON output, stable exit codes and per-file cache.

Consequences:

- One source of truth per fact. Tokens, component specs, screens,
  flows, copy and platform profiles live under `design/`; Tailwind
  themes, CSS variables, USS sheets, C# token classes and Figma
  variables are generated and checked for drift (TOKENS001, EXPORT).
- Design-versus-build is a lint, not a review step: the implementation
  (TSX className, CSS, USS, prefab generator inputs) is checked against
  the design files, so drift such as hullbreach's HUD `ThrustRed`
  (#e63326) against the web `stress-fail` (#ff4d4f), which the config
  claims mirror each other, fires a finding.
- Agents edit by patch, never by pixel: structured edits return the
  diff and the findings for the touched nodes only.
- Visual tools stay usable: Figma and Penpot are import/export targets
  (variables, components as data), not the source of truth. Penpot
  (MPL-2.0, native DTCG tokens, an MCP server) and Excalidraw (MIT) are
  the preferred interop targets; tldraw needs a production licence key.
- Where crunk differs from Figma (sourcing pass 2026-10-08): Figma now
  has a built-in lint, Check designs (Organization and Enterprise, no
  LLM), a contrast checker and a screen-reader mode, and its MCP server
  (GA October 2025) can write to the canvas on a Full seat. crunk's
  ground is what those do not cover: headless batch checks in CI,
  user-authored rules, text diffs and merges, drift across targets
  (CSS, Tailwind, USS, C#, Figma variables), and the human review lock.

Non-goals (v1): vector path editing, boolean operations, a plugin
ecosystem of its own, real-time multiplayer, prototype variable logic,
a visual canvas editor. A human who wants a canvas uses Figma or Penpot
through `crunk import` and `crunk export`; a stateless GUI over the
verbs is shared/charter.md's later GUI work.

## 2. Source files (D109, D110)

All under `design/` (root configurable in `crunk.toml`, which keeps
policy: scales, tolerances, rule configuration). Every file kind has a
JSON Schema generated through gob-config (the ConfigTable derive), so
editors and agents validate before crunk runs.

| Kind | File | Holds | Figma analogue |
|---|---|---|---|
| tokens | `design/tokens/*.toml` | primitives, semantic and component tiers; aliases; composites (typography, shadow, border, transition); modes (light/dark, density, brand, platform, colour-blind safe); scopes (which property kinds a token may bind) | variables, collections, modes, styles |
| components | `design/components/<name>.component.toml` | anatomy (a scene subtree), props (bool, enum/variant, text, slot with accepted instances and min/max layers, instance swap), the variant matrix, states (default, hover, focus-visible, active, disabled, loading, error, empty), token bindings, an a11y contract (role, accessible-name source, keyboard map, minimum target), responsive rules, the code mapping as a list per framework (`[[code]]` with framework, path, export), status (`draft | ready | changed | completed`; crunk's content hash includes resolved token values, stricter than Figma's) | components, variants, component properties, Code Connect |
| scenes | `design/scenes/*.scene.html` | layout in a restricted HTML and CSS dialect (section 3) | frames, auto layout, constraints |
| screens | `design/screens/<id>.screen.toml` | today's `[[screen]]` model extended: entry route or scene root, states with overrides and mock or session ids, platforms, expected landmarks and headings, copy keys, status and content hash | pages, frames marked ready |
| flows | `design/flows/*.flow.toml` | nodes are `screen:state`, edges are trigger (click, key, `gamepad:south`, timeout) plus action; transitions reference motion tokens | prototype connections, flows |
| content | `design/content/*.toml` | copy keys with length budgets, tone rules, glossary, locales; scenes reference keys, never literals | text, (no real analogue) |
| profiles | `design/profiles.toml` | platform profiles: web viewports and breakpoints, mobile targets (44 pt Apple, 48 dp Android, 24 CSS px WCAG), TV or console (safe area, minimum text at distance, focus rules), game HUD (reference resolution, scaler match) | device frames |
| fonts | `design/fonts.toml` | font files by hash with licence ids; metric-compatible substitutes recorded when a face cannot be bundled | fonts |

Tokens (D109): authored in a TOML dialect (comments, terse values such
as `ink = "#e6e8ef"`, existing `crunk.toml` `[palette]`/`[scales]`
tables keep working as a view), compiled to the W3C Design Tokens
Community Group format as the canonical interchange: DTCG 2025.10, a
Final Community Group Report of 28 October 2025, with the resolver
module for modes and `$extends`; crunk pins the version it reads and
writes. Token types include timing and easing (DTCG duration and
cubicBezier; Figma's Timing and Easing variables). Scopes are enforced
by crunk (a TOKEN rule), because Figma's scopes only filter its pickers
and do not stop binding through its API; scopes, per-platform code
syntax names and publishing visibility round-trip. `crunk export
figma-variables` checks the plan's mode limit per collection (`[figma]
plan`: 10 on Professional, 20 on Organization, unlimited through
extended collections on Enterprise). `crunk import dtcg` and `crunk
export dtcg` round-trip; `crunk export` also targets CSS custom
properties, the Tailwind theme, USS custom properties, a C# token class
(engine-free floats so a Unity assembly with no engine reference can
use it) and Figma-variables JSON. One token source serves the web
platform and the Unity game.

Screen spec files (`design/screens/*.screen.toml`) extend the `[[screen]]`
table with `kinds` (interactive, data_bound, form, game), `landmarks`,
`headings`, `copy_keys`, a `status` (draft, ready, changed, completed)
and a `content_hash`. Old `[[screen]]` tables still load unchanged. The
STATE rules read them: STATE001 (interactive), STATE002 (data_bound),
STATE003 (form) and STATE006 (game) require the states each kind needs;
STATE007 fires when a ready or completed screen's `content_hash` is
missing or no longer matches the screen's content. STATE004 fires for
each screen state with no render-ledger entry on a platform it applies
to; the gallery manifest feeds the ledger. STATE005 fires when the
ledger's measured pixel difference between two states of a screen on a
platform is under the minimum (one percent of pixels).

Component spec files (`design/components/*.component.toml`) carry `name`,
`kinds`, `status`, `content_hash`, an `[anatomy]` node list, `[[props]]`
(bool, enum, text, slot, instance_swap; an enum with `axis = true` spans
the variant matrix), `[[variants]]` cells, `[[states]]`, `[[bindings]]`
(node, property, optional state, and a `token` or a literal `value`), an
`[a11y]` contract and `[[code]]` mappings. A component node is identified
as `<component>/<node>`. STATE001, STATE002, STATE003 and STATE006 judge
component files by the same `kinds` rule as screens. COMP001 (props),
COMP002 (variant matrix coverage), COMP003 (states), COMP004 (a literal
where a token belongs), COMP005 (binding to an unknown node, state or
token), COMP006 (a11y contract of interactive components, minimum target
24 px), COMP007 (code mapping present for ready or completed), COMP008
(code props against spec props) and COMP009 (content hash of a ready or
completed component, including the resolved values of the tokens it
binds) read them. Rendering every variant, validating anatomy against a
solved scene, responsive-section rules and code-path existence are
follow-ups.

Content keys (CONTENT family, T0). Copy lives in `design/content/*.toml`: a
file has an optional `locale` and `[[key]]` tables with `id`, `text` and an
optional `max_chars` budget. A scene references a key with `data-copy="id"` on
an element (its text is then a stand-in render) or `data-copy-<attribute>="id"`
for `alt`, `aria-label`, `title` and `placeholder`. CONTENT001 flags literal
copy in a scene (text or those attributes with at least one letter; numbers
and punctuation pass) and suggests a key named from the scene and element.
CONTENT002 flags key text over its `max_chars` (counted in characters).
CONTENT003 flags a reference to a key no content file defines. The voice file
`design/content/voice.toml` may carry a `banned` list and `[[term]]` glossary
entries (`preferred` and an `avoid` list); CONTENT005 flags key text using an
avoided variant and CONTENT006 flags key text using a banned word, both as
whole words ignoring case. A voice file with no such lists passes. The I18N
tier (pseudo-locale expansion, RTL) and per-locale completeness are follow-up
work.

## 3. Scenes and the layout engine (D111, D113)

SCENE001 reads `design/scenes/*.scene.html` and flags each CSS property outside
the supported dialect, naming the property, the element and the line.

The scene format is a restricted HTML and CSS dialect: elements carry
a stable `data-id`, component instances are tags (`<Button
variant="primary">`), styles reference tokens only (`var(--space-4)`),
and the allowed CSS is the subset the layout solver implements
(block, flex with wrap in both directions, grid with tracks, cells and
spans, absolute positioning, gap, padding, min and max sizes, aspect
ratio). Figma-only effects with no CSS or USS equivalent (glass, noise,
texture, shaders, some blend modes) are flagged by a PORT rule family
when they appear in imports. Reasons: agents are fluent in HTML and CSS; the
browser renders it unchanged; it maps directly to Tailwind classes and
to UXML/USS; gob already parses HTML and CSS (D96). The dialect is the
restriction: an unsupported property is a finding (SCENE001), not a
silent approximation. UXML is an export target, not a source.

The `crunk-scene` crate reads the dialect through the gob HTML adapter:
`parse_scene_html` gives elements (tag as written, so `<Button>` is a
component and lowercase tags are HTML or unknown; `data-id`; parent) and
every CSS declaration from `<style>` bodies and inline `style`
attributes. `unsupported_properties` yields SCENE001 findings: custom
properties (`--x`) pass, vendor prefixes and unlisted shorthands are
flagged. SCENE002 flags a missing, blank or repeated `data-id`, SCENE003 an
unknown lowercase tag and SCENE004 any at-rule other than `@media`
(`data_id_problems`, `unknown_tags`, `unsupported_at_rules`); `svg` content
and the html, head, body, style and script tags are exempt from the first two. Rule page: `crates/crunk-scene/src/scene001.md`.

Style mapping (D111, D113): `crunk_layout::style` turns each element's
inline `style` into a taffy style (display block, flex, grid and none;
absolute positioning; sizes, spacing, flex and grid properties) with
tokens resolved through `var()`. It is strict where CSS is lenient: an
undefined token is an error naming the element and line, an unmapped
property is an `UnmappedProperty` finding, and out-of-range values clamp
with a `NegativeValue` finding instead of passing silently. `<style>`
rules and `@media` are not applied yet. The full property list and the
solver rules are in docs/guides/crunk.md (Style mapping).

Layout (D113): two engines with a parity test.

- T1 solve: taffy (block, flexbox, grid) in-process, with text measured
  by parley 0.12 over the bundled fonts (DejaVu Sans as the fallback,
  Liberation Serif, Lato; `crunk_layout::text::TextMeasurer`, driven by
  `crunk_layout::solve::solve_scene_html`; chosen by
  the spike in notes/research/text-shaping-spike.md; taffy
  0.14 provides block, flex and grid with a measure callback). Blitz
  (Stylo, Taffy, Parley, Vello; beta) is a second parity oracle between
  taffy alone and Chromium. Output is a layout-solve JSON: boxes, text runs and
  overflow, tab and focus order, computed token bindings. It is fast,
  deterministic and needs no browser, so most layout lints run in batch
  in CI on every PR.
- T2/T3 render: Playwright through gob-exec (the gallery renderer the
  Python crunk already has: fonts ready, animations off, fixed clock,
  network idle, settle) for pixels, rendered contrast over images, live
  DOM accessibility (axe-core) and real focus behaviour.
- Parity: CI renders a corpus of scenes both ways and fails when the
  solver and the browser disagree by more than a configured number of
  pixels, which also measures how far T1 can be trusted.
- Baselines: layout-solve JSON baselines are committed (small, diffable);
  PNGs stay CI artifacts by default, as in the Python crunk.

## 4. Check tiers (D112)

Every lint declares the minimum tier that can decide it; `crunk check`
runs up to a configured tier (`--tier`, default T1 locally and in PR
CI) and reports anything above it as not run, never as clean
(shared/universal-model.md: undecidable is Unresolved, not green).

| Tier | Needs | Decides |
|---|---|---|
| T0 static | the files | tokens, schema, naming, references, contrast of declared pairs, component and state coverage, copy budgets, flow graphs, design-vs-build literal drift |
| T1 solve | layout solver and fonts | overflow, overlap, clipping, safe areas, touch target size, focus order, responsive breakpoints, text fit per locale |
| T2 render | pixels | visual regression, rendered contrast over images and gradients, flashing frames |
| T3 live | a browser or the Unity editor | axe-core, real keyboard and gamepad focus, real fonts |
| T4 human | a person | taste, soul, usability observation; a person's ack is recorded in `crunk.lock` against the subject's content hash (section 4.1); a subject changed since its ack is Advisory in check and CI and blocks only the release gate |

`--tier` takes `T0` to `T4` (default `T1`); clap exits 2 and lists the
choices for any other value. The check document's section 4 is
`not_run`: `{"tier": <the tier the run went up to>, "rules": [...]}`.
Each entry has `rule`, `family`, `tier` (the tier the rule declares),
`ran_to`, `status` (`not_run`, or `unresolved` for a `must_measure`
rule) and a one-line `reason`. Findings of rules above the tier are
dropped, so a green T1 run says nothing about T2 to T4 rules.

<!-- frob:ticket 01M4DYPH29YAN8DBKAKKCDWQGX -->
A rule flagged `must_measure` that examines zero subjects is never silent.
A spec-only project (a valid `crunk.toml`, no stylesheet, JSX or HTML to
ingest) therefore gets one required Unresolved finding per such rule
("examined zero subjects; it is flagged must_measure, so silence is not a
pass"), starting with COLOR001, and `crunk check` does not pass until
sources exist or the rule is set to `off` in `[lint]`. Ingest stays to
`css_root` plus the `[jsx]` globs; a file outside them is ungoverned and
belongs to the organisation rules (ORG), not to a per-file waiver.

### 4.1 Human review lock (owner requirement 2026-10-08)

The human tier is enforced the way `frob ack` enforces symbol review
(D28), with the same shared crate (gob-lock) and a new entry kind, not a
second mechanism. `crunk.lock` (TOML, sorted, byte-stable) holds one
`[[review]]` entry per human-reviewed subject: a screen state on a
platform, a component variant, a flow, a copy deck, a token mode.

- Subject digest: a hash over everything that can change what a person
  would see: the subject's source files, the resolved tokens it uses (per
  mode), the fonts manifest entries, the scene and component specs it
  instantiates, and, when the subject has a T2 render, the render digest
  under the pinned renderer version. The inputs are listed in the entry
  so a reviewer sees what the ack covered.
- Entry fields: subject id, digest, verdict (`approved`, `rejected`
  with a reason), reviewer identity, timestamp, optional note, and the
  render artifact reference that was looked at.
- HUMAN001 (for subjects marked `review = "human"` in their spec or by
  `[review]` policy in `crunk.toml`): the live digest differs from the
  acked one, or no ack exists. The finding names the
  inputs that changed, so a token tweak that touches forty screens
  lists forty subjects with the token as the cause. HUMAN002: a
  `rejected` verdict is still current.
- Severity by gate (owner decision 2026-10-08): HUMAN001 and HUMAN002
  are release-only (`gates = [release]`): they do not run at the local or
  ci gates, so design work and agents are never blocked waiting for a
  person, and they are plain Errors at release. The mechanism is
  general, not crunk-specific: a rule may declare `gates` (optional
  `#[rule]` field; shared/rules.md 6.1.5) and runs only at the gates it lists. `frob release status`
  gains a readiness item "release-tier findings clean" that runs the
  products' checks with release severities (siblings through
  `--gate release`), and `frob release cut` refuses while any is open,
  like every other readiness item (`--override --reason` records an
  event). A project without frob gets the same gate from `crunk check
  --gate release` in its release job.
- `crunk ack SUBJECT... --verdict approved|rejected [--note]` shows the
  diff of inputs (and the before and after renders when available) and
  writes the entries; `crunk review` lists the stale subjects in a
  queue, which is the gallery triage view of the Python crunk.
- A person, not an agent: an ack is recorded with the git identity of
  the commit that adds it, and `[review] reviewers` lists who may ack.
  `crunk ack` refuses without an interactive terminal unless
  `--non-interactive` is given, and in that case the entry is marked as
  such. The enforceable guarantee is `[review] require_signed = true`:
  HUMAN001 then also fires for an entry whose introducing commit is not
  signed by a key listed for a reviewer (gob-trust holds the keys).
  Agents may prepare the review queue and the renders, never the ack;
  the agent briefs and the PROC rules say so.
- Provenance: every spec carries `provenance = "human" | "agent"`;
  agent-authored subjects default to `review = "human"`, because
  generation now outpaces evaluation (NN/g on the custodial era of UX
  and on design systems needing an enforcer with veto).
- As built: reviewers and the signature policy live in `crunk.toml`
  `[review]` (`reviewers` with `key` fingerprints, `require_signed`), since
  gob-trust holds no signature keys. `crunk check --gate release` raises
  HUMAN001/HUMAN002 to Error (`--gate check` is the default); findings are
  anchored at `crunk.toml`. `crunk review` lists stale subjects, `crunk ack
  SUBJECT... | --all-stale` records `[[review]]` rows in `crunk.lock` and
  refuses with `E-ACK-NO-TTY` without a terminal unless `--non-interactive`.
  `require_signed` is judged from `git log -S<digest> -- crunk.lock`, the
  commit that introduced the entry, so an ack is not valid until committed.
  `frob release status` runs `crunk check --gate release` when `crunk.toml`
  exists and reports HUMAN errors as `release-tier` blockers.

- Mass changes stay reviewable: a re-ack may cover many subjects at once
  (`crunk ack --all-stale`), each still recorded with its own
  digest.

## 5. Verbs (D114)

All verbs have `--json` with the shared envelope and stable exit codes.

| Group | Verbs |
|---|---|
| author | `crunk new component|screen|flow|token NAME [--from ...]`, `crunk design edit FILE --patch PATCH.json` (RFC 6902 operations addressed by stable id, validated against the schema, returns the diff and the findings of the touched nodes), `crunk tokens rename ID NEW` (rewrites every reference), `crunk extract-token LITERAL` (promote a literal to a token and rewrite its uses) |
| render | `crunk render` (screen, state, platform or component, variant; `--engine solve|browser`) writes PNG and layout-solve JSON; `crunk snapshot [--update]`; `crunk tokens diff OTHER` (token diff of this project against another spec; layout drift is `crunk snapshot`; visual and a11y diffs are planned, not shipped) |
| check | `crunk check [--only FAMILY] [--tier T] [--base REF]`, `crunk fix [--dry-run]` on gob-fix with tiered applicability, `crunk explain RULE`, `crunk query` (a `measure A B` verb is planned, not shipped) |
| interop | `crunk export css|tailwind|uss|csharp|dtcg|figma-variables`, `crunk import dtcg` (shipped; penpot, figma-variables and css imports are planned, Penpot first), `crunk serve` (MCP from verb metadata like frob serve, ~MQ1NM4Q; token-economy pattern after Figma's: a sparse outline first, then drill into nodes; search over the design system; the code map; an agent-guidelines file; the patch tool later) |
| review | `crunk review` (the queue of subjects whose digest moved since their ack), `crunk ack SUBJECT... --verdict` (person only, section 4.1) |
| process | `crunk handoff ready ID` (refuses unless the screen's lints are green at its tier; records the content hash so a later change marks it `changed`), `crunk gallery ...` (enumerate, render, triage, check; the Python gallery, ported) |

## 6. Lint families (D115)

Family names and the tier of each proposal; the full proposed catalogue
(about 120 ids, with the 30 Python ids marked) is section E3 of the
research note. Rule ids follow shared/rules.md and are authored per
shared/rules.md (D107); new families ship as GRL where GRL can express
them (D76).

| Family | Examples | Tiers |
|---|---|---|
| TOKEN, TOKENS | schema, alias cycles, unused, naming tiers, mode completeness, scope violation, near-duplicates, deprecated, generated output drift | T0 |
| COLOR, CONTRAST | literal colour not a token, palette distance, contrast for declared pairs in every mode (the gate is the WCAG 2.2 ratio; APCA is planned, to be opt-in through a future `contrast_model` key, since WCAG 3.0, a Working Draft of 10 September 2026, has not chosen its algorithm), colour-only meaning | T0, T2 |
| TYPE, SPACE, RADIUS, SIZE, LAYER, ORG | scale steps, type ramp, z-index layers, organisation (the Python families, ported) | T0 |
| LAYOUT, RESP | overflow, overlap, clipping, safe area, target size per profile and standard (WCAG 2.2 AA 24x24 CSS px, Apple 44x44 pt, Android 48x48 dp with 8 dp spacing), breakpoint coverage | T1 |
| COMP, STATE | every variant combination renders, required states present, props bound to tokens, code mapping exists and matches the exported props | T0, T1 |
| A11Y | names, roles, landmarks, heading order, focus order and visibility, keyboard map, target size, reduced-motion twin. JSX/TSX goes through bound eslint-plugin-jsx-a11y; own GRL rules cover HTML, Vue, USS and cross-file checks | T0, T1, T3 |
| MOTION | durations and easings from tokens, reduced-motion alternative, flash threshold | T0, T2 |
| CONTENT, I18N | literal copy in scenes, length budgets, pseudo-locale expansion fits, RTL mirroring | T0, T1 |
| VIS, THEME, EXPORT | visual regression thresholds, theme completeness, export parity across targets (Tailwind against USS against C#) | T0, T2 |
| GX | gamepad focus graph complete (every focusable reachable, no traps, default selection), glyph per device family, remap conflicts, HUD in safe area at every profile, minimum text body height measured on the glyph, not the CSS size (Xbox Accessibility Guidelines: console 26 px at 1080p, 52 at 4K; PC 18 px at 1080p; scalable to 200 percent), text contrast 4.5:1 (3:1 large or inactive, 7:1 high-contrast mode), flash limits, colour-blind mode coverage, subtitle size, hold alternatives; plus the N24 items of lint-catalogue-2026-10-08 | T0, T1 |
| UX, PROC | design-cycle traceability (section 8), ready gate, flows without dead ends or missing error paths | T0 |
| web pack (D88/D89) | A11Y, SEO, LAUNCH, WEBPERF over markup and assets (crunk-web, existing tickets) | T0 |

Known limitations of the first TOKEN and EXPORT rules (GKXE3V8):

- EXPORT002 anchors its findings at `crunk.toml`, not at the diverging file, because the
  `Divergence` record carries token names, targets and values but no file path.
- EXPORT001 overlaps TOKENS001 by design: both report a missing or drifted generated file;
  EXPORT001 adds the export target's name, TOKENS001 stays the target-agnostic gate.

## 7. Game UI and Unity (D116)

- Unity UI Toolkit: USS, UXML and TSS are parsed in gob as a CSS dialect
  and a markup language (the `style` and `markup` capabilities of D96),
  so every token and declaration rule applies to USS unchanged; USS-only
  properties (`-unity-font`, `-unity-text-align`) are known to the
  dialect. `crunk export uss` writes the token sheet and pre-resolves
  what USS lacks: no `var()` inside functions (so no `rgba(var(--c),
  a)`) and no arithmetic on variables, hence separate alpha tokens. TSS
  (plain USS with `@import`) carries platform and language variants.
- uGUI prefabs (machine-written YAML with GUIDs) are not a source. When
  a project generates its prefabs from code (hullbreach's
  `HudPrefabBuilder.cs`), crunk checks the generator's inputs through the
  C# adapter (literals must be generated token constants) and audits the
  prefab YAML read-only for colour and font-size literals. A `.prefab` file is detected as YAML:
  a numeric `m_Color` flow mapping or `m_FontSize` is a GX014 finding; an
  alias, block mapping, malformed or non-numeric value, or a binary-serialized
  prefab, is Unresolved. `.unity` and `.asset` files are not audited.
- New game UI should use UI Toolkit; crunk's game profile and GX family
  apply to both.
- The gamepad focus graph comes from scenes and flows (directional
  neighbours, default selection, wrap), so GX checks run at T0/T1
  without the editor; T3 runs the Unity editor in batch mode through the
  unity evidence provider (shared/code-model.md).
  Scene documents author it with `data-focus-default` (the control
  selected on open), `data-focus-group` with `data-focus-axis`
  (`vertical` or `horizontal`) and `data-focus-wrap` (`clamp` or
  `wrap`), and `data-nav-up|down|left|right="<data-id>"` overrides
  (`none` blocks a move). Rules: GX002 unreachable, GX003 trap, GX004
  default selection, GX005 dangling or invalid focus attributes.
- Colour-blind support is a token mode (`stress.default`,
  `stress.cb-safe`), so every colour and contrast lint runs in both.

## 8. The design cycle as checkable artifacts (D117)

crunk stays ticket-agnostic (shared/charter.md); frob tracks the work. What
crunk adds is that each phase of the UX/UI/GX cycle can leave a text
artifact whose mechanical properties are lintable, all optional and
enabled per project:

| Phase | Artifact | Mechanical checks |
|---|---|---|
| project phase | `phase = "discovery | alpha | beta | live"` in `crunk.toml` (GOV.UK service phases, each ending in an assessment) | selects a lint profile: alpha structure lints only, beta the full A11Y set and HUMAN001, live adds metrics and experiments |
| research | `design/research/*.md` with front matter, `personas/*.toml`, `journeys/*.toml` | schema; every persona and journey cites evidence; every screen cites a persona or job; stale research flagged |
| information architecture | `design/ia/sitemap.toml`, `content-model.toml` | every route has a screen and every screen a route (checked against gob-frameworks routes in code); depth; label uniqueness; reachability from home |
| flows and wireframes | flow files, scenes at `fidelity = "wire"` | reachability, dead ends, error paths, every decision branch present; wire scenes use no brand tokens |
| UI design | tokens, components, screens, content | sections 2 to 6 |
| prototyping | flows with triggers, motion tokens | targets exist, timing within token bounds, reduced-motion twins; flows replay headlessly at T3 and assert the reached state |
| usability and design QA | `design/qa/heuristics/*.toml` (the ten NN/g heuristics as an enum), `qa/walkthrough/*.toml` (the four cognitive-walkthrough questions per step; a step fails when any answer is no) | evidence present, every major finding has an owner reference, heuristic coverage per screen; design-vs-build parity (VIS) |
| handoff | `crunk handoff ready ID`, `design/review/*.toml` anchored comments | ready refuses with open blocking comments, stale exports, missing code mapping or red lints; a change after ready marks the screen changed |
| post-launch | `design/metrics/*.toml` (HEART goals, signals and metrics fields), `experiments/*.toml` | every flow step has a defined analytics event; experiment variants exist as declared component variants; guardrail metrics declared; stale experiments flagged |
| game (GX) | `hud/*.toml`, `input.toml`, `ftue.toml`, `feedback.toml`, `gx-a11y.toml` keyed to Game Accessibility Guidelines items | HUD in safe area, input glyph and remap coverage, every mechanic has onboarding or an explicit none, feedback events with accessibility toggles, guideline coverage with evidence |

Human judgement (taste, usability sessions, playtests) is recorded as
acks in `crunk.lock` (section 4.1) that crunk checks for currency
against content hashes, never simulated.

## 9. Build order

Hullbreach is the first consumer (its platform runs the Python crunk in
CI today; its game shares a palette with the web that has drifted).

1. Parity with the Python crunk for hullbreach: crunk-ingest (CSS,
   JSX className, Tailwind), the token model and `crunk tokens` with
   exporters and TOKENS001, the rule registry, CONTRAST/COLOR/TYPE/
   SPACE/TW/BP/LAYER/ORG ports, `crunk check` end to end, `crunk fix`,
   the parity harness. Exit: hullbreach platform CI switches from
   `uv run crunk` to the Rust crunk with a reasoned divergence list.
2. DTCG and modes: the TOML dialect compiles to DTCG with the resolver;
   modes (dark, colour-blind safe); timing and easing tokens; scope
   enforcement; USS and C# exporters with the Figma plan-limit check;
   EXPORT parity; `crunk serve` read tools (outline, search,
   guidelines), so agents use the design system early.
   Exit: one token source drives hullbreach web and the Unity HUD, and
   the ThrustRed drift fires until resolved.
3. Component and screen specs, content keys, `crunk new`, `edit
   --patch`, `rename`, `extract-token`, the serve patch tool; COMP, STATE,
   CONTENT lints at T0.
4. Scenes and the T1 solver (taffy plus the text spike), layout-solve
   JSON and baselines; LAYOUT, RESP, VIS, A11Y-T1, GX focus graph.
   T1 LAYOUT/RESP and VIS come ahead of SLOP (F-UI-RENDER evidence,
   lint-catalogue-2026-10-08); SLOP stays Advisory, as the deslop
   research already says.
5. Render and gallery (Playwright), T2/T3 lints, the solver-browser
   parity test, visual regression.
6. GX pack and Unity UI Toolkit (USS/UXML in gob), uGUI audit; design
   cycle artifacts (section 8) as an opt-in pack.

Phase 1 is the existing epic ~X0SN72M; phases 2 to 6 are filed as
epics under it with this file as their design reference.

## Decision records

The decisions homed here, moved from the old design/README.md log. The index is [docs/decisions/README.md](../../decisions/README.md), generated from decisions.toml.

### D108

Owner 2026-10-08: crunk mirrors Figma's concepts, not its canvas: every design artifact is a schema-validated text file with stable ids, everything visual is derived, design-versus-build drift is a lint, agents edit by id-addressed patch; Figma and Penpot are import/export targets; v1 non-goals: vector editing, boolean ops, multiplayer, canvas

### D109

Tokens: a TOML authoring dialect compiled to DTCG 2025.10 with the resolver module for modes; exporters css, tailwind, uss, csharp (engine-free), dtcg, figma-variables; one token source for web and Unity

### D110

Component, screen, flow, content, profile and font-manifest spec files under design/, JSON Schemas generated through gob-config

### D111

Scenes are a restricted HTML/CSS dialect (data-id, component tags, token-only styles); unsupported CSS is SCENE001; UXML is an export target

### D112

Check tiers T0 static, T1 solve, T2 render, T3 live, T4 human; each lint declares its minimum tier; above-tier lints report not run, never clean

### D113

Layout: taffy in-process for T1 with a shaping library chosen by spike (cosmic-text default), Playwright for T2/T3, a solver-browser parity test in CI; layout-solve baselines committed, PNGs CI-only

### D114

crunk verbs: author (new, edit --patch, rename, extract-token), render, snapshot, diff, check, fix, explain, export, import, serve (MCP from verb metadata), review, approve, handoff ready, status, gallery

### D115

crunk lint families incl. TOKEN, COLOR, CONTRAST, LAYOUT, RESP, COMP, STATE, A11Y, MOTION, CONTENT, I18N, VIS, THEME, EXPORT, GX, UX, PROC, HUMAN and the de-slop SLOP/CRAFT pairs (notes/research/deslop-research-2026-10-08.md)

### D116

Game UI: USS/UXML/TSS parsed in gob; uGUI prefabs audited read-only and their generators checked; gamepad focus graph from scenes and flows; colour-blind support is a token mode

### D117

Design-cycle artifacts (research, IA, flows, QA heuristics, handoff, metrics, GX) are optional checkable text files; human judgement is recorded as content-hashed acks in crunk.lock (gob-lock, D28): HUMAN001/002 release-only through the general rule field gates (shared/rules.md 6.1.5), plain Errors at the release gate; acks by listed reviewers, optionally signed

Also logged against: 8.
