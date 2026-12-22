# GRL expressivity audit, December 2026

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Ticket 01MADYT7SWNW836KT6EVTF6C0Q. Reading audit only: no cargo, no `frob check`, no tests were run.
Sources: docs/design/shared/grl-spec.md, crates/gob-plan/src/{grl,check,lower,exec,examples,verbs},
crates/frob-check/src/grl.rs, crates/crunk-rules/src/grl_rules.rs, docs/reference/grl/catalog.md, the
shipped packs under packs/ and crates/*/embedded/packs.

## 1. Constructs: spec versus implementation

The spec names twenty constructs. The pipeline is parse, check (GRL001-GRL019), lower to Plan IR, execute.
Implemented end to end: kinds and fields, verbs, flags, `find` (plain kinds, snippets, positions),
`and/or/not`, `some/no/all` quantifiers, `inside`, `before/after`, `reaches ... via ... within`,
`certainly/possibly`, `count` (kinds only, compared with an integer, knob or another count),
`def`, `knob` (integer), `~` regex (literal or regex knob), glob (literal or knob), `in` (list literal,
knob, side column, vocab), `unresolved when`, `reads` side relations, `lang` and `as roles`,
mandatory `example fire/clean/notapplicable` (GRL011), `explain` with `## Remedy` (GRL012), polarity headers.

Parsed and checked but not honored:

- `fix` is parsed, checked (GRL008, GRL015), lowered and rendered in gob-plan tests only. No product
  shows or applies a GRL fix, and the example runner returns `Unsupported("fixed")` for `example ... fixed`.
- Headers `severity`, `must_measure`, `rollup` lower to nothing in the plan. Only `severity error` is in the
  grammar, so every GRL finding is an error. Spec 7.0.6 ("conditional fire capped at Advisory") does not match.
- `since` and `fidelity` only reach the rule list.

Restrictions found in lowering: side relations only in a top-level `find` (not inside quantifiers or
`count`); `find` alternatives must be plain kinds; `count` has no arbitrary expressions; decimals to 18
places; fix host arguments scalar only; regex and glob operands must be literal or knob.

## 2. What real rules can and cannot express

Shipped GRL rules (all positive polarity, severity error, none uses `knob`, `def`, `fix`, `count`,
`reaches`, `certainly/possibly`, `before/after` or a snippet `find`):

- crunk-web A11Y101-103, LAUNCH101-108, SEO101-103, WEBPERF101-108: element and attribute rules.
  Single-element heuristics only: A11Y101 ignores role and aria-hidden; WEBPERF106 flags any `.png/.jpg/.gif` src.
- grimble-sysdesign GRAMMAR101-104, STORE101-105, SYSDESIGN101-104: `reads model`, `model.nodes`,
  `model.selectors`, `unresolved when`.
- grimble-websec ROUTE101-107, SQL101-104, SEC101-104, PII101-103, COMPLY101, WEBPERF201-204: lean on
  `c.code ~ /regex/` over raw call text, python-flavored; ROUTE105/107 regex `fn.code` for decorators
  because no decorator or attribute relation exists. This is the main expressivity crutch.
- std TODO001; crunk-core LAYER001 and ORG002 (Rust parity tests).

Hardcoded Rust rules (about 490 ids; 25 families in KNOWN_EXCEPTIONS) classified:

- Snippet-able now: ERR, PATH, TIME, UNITY, LOG, TESTQ, PAIR, RES (grimble-lints, grimble-check).
- YAML key rules: CI001-017, DK001-004.
- Need a richer model side relation: SYS, CAP, FLOW, MDL, UNIT, PLAN, VMOD (grimble-model, grimble-bind).
  GRL exposes only model.nodes, model.selectors and cell; no flows, units, capabilities, grants, ports.
- Need whole-graph algorithms: CYCLE, DEAD, DUP, LARGE (grimble-arch); `reaches` may cover CYCLE
  (self-reach not verified).
- Need ticket, ledger or CI data with no side relation: PM, TICK, obligations, ledger rules.
- External data, not rules: grimble-vet; PACK and config rules in grimble-capabilities.
- crunk-rules (185: ORG, LAYER, COLOR, CONTRAST, TOKEN, TW) are numeric and token-table checks; many fit
  with config column side tables, contrast needs a computed function.

## 3. Gaps ranked by value

1. Fixes never applied or shown; `example fixed` unsupported. (ticket 01MADYTJKVFXH33RCN8T2D1028)
2. Side relations limited to top-level `find`; tiny side catalog; blocks cross-file joins, config columns,
   and every model rule family. (01MADYTK8PXCMRECGB0WGDSH79)
3. `frob check` does not execute repo `rules/*.grl` (only GRL016 examples); grimble and crunk do.
   (01MADYTKXNB3PQKJ5SWC9FK5ZW)
4. Single severity; ignored headers. (01MADYTMJ7RNB3BWW7R6XC3ENS)
5. Unused constructs have no field coverage; regex-on-code crutch. (01MADYTN683DVDMAKBH65VJBP7)
6. Two other declarative forms (GPOL `.grl.toml`, `[[policy]]`). (01MADYTNW7NZTTW6GPEGK2C4T9)
7. Count and aggregation limited to kinds; no sum, no group-by, no budgets over values.
8. Negation is sound (K3, GRL017) but `no row` over side relations is impossible (see 2).
9. Regex and glob must be literals; no computed patterns.
10. Snippets exist for non-web languages but no shipped rule uses them.
11. Docs drift. (01MADYTPKG86T6YENHSAA91V7Z)
12. Porting backlog. (01MADYTQ79566S34BZ5E5SPQDQ)

## 4. Parity with grimble features

grmb models capabilities, flows and units as first-class structures with their own rule families
(CAP, FLOW, UNIT). GRL sees only generic model nodes and selectors. Share one thing: a typed model
side-relation family (flows(from,to,kind), units(node,unit), capabilities(node,grant)) generated from
the same Rust structs that grimble-model uses, so a GRL rule and the Rust rule cannot disagree. Do not
share evaluation: grimble solves unit algebra and flow reachability with dedicated code; GRL should
call them as `def`-like host functions (like `glob`, `resolve`, `slug`), not reimplement them.

## 5. Decisions (for, against, decision)

D1. Apply GRL fixes in products now, or keep them test-only.
For: the spec promises fixes, rule authors write them, the work is done up to rendering.
Against: applying edits unattended is risky; no product asked for it.
Decision: apply. Show fixes in findings first, apply only machine-applicability fixes through an explicit
fix verb, and implement `example fixed` so fixes are tested.

D2. Allow side relations inside quantifiers and `count`.
For: it is the only way to write `no row: config.x where ...`; the restriction is a lowering limit, not semantic.
Against: join cost and harder budgets.
Decision: allow, with the existing `within` budget semantics (Unknown on exhaustion).

D3. Add warn and advisory severities, or delete the severity header.
For: Rust rules have severities; porting needs them. Against: the single-severity story is simple and the
header is already inert.
Decision: add `warn` and `advisory` and honor them; remove `must_measure` and `rollup` from the grammar
unless a ticket owner shows a use (pre-v1 free removal).

D4. Keep GPOL `.grl.toml` and `[[policy]]`.
For: authors already use ast-grep-shaped files. Against: contradicts one language, double the docs.
Decision: deprecate; GRL snippet rules replace GPOL.

D5. Port the Rust rule families wholesale to GRL.
For: one language, auditable, user-extensible. Against: performance, loss of Rust-only data access,
parity-test cost.
Decision: port only snippet-able and yaml-key families; keep graph, ledger and external-data families in
Rust and record the reason in the parity table.

D6. Regex over `.code` versus structured relations.
For: regex is cheap. Against: python-only, brittle, unsound under K3.
Decision: add decorator, keyword-argument and call-argument relations; ban new `.code ~` rules in packs.

## 6. Docs gaps

- Spec says `rule catalog`; CLI is `rule words` (crates/gob-plan/src/verbs/catalog.rs, docs/reference/cli/frob.md).
- Spec says `grimble rule new`; the verb lives under frob.
- Spec mentions config.invariants; the generated catalog lists no config tables.
- Catalog lists call fields `.code`, `.arg0`, `.kw` absent from the spec field table.
- GRL017 and GRL018 absent from the spec error table (noted in check/mod.rs).
- Spec section 12 claims ten rules; the corpus holds about seven.
- Newcomer test round 2 (spec section 13) was never run.
- docs/reference/rules has only GRL016; no explain pages for GRL001-GRL019.
- GRL tutorial exists only for grimble (docs/guides/grimble-scenarios-and-rules.md) and crunk
  (docs/tutorial/crunk/rules.md); none under frob.
- Agent breadcrumbs: `rule new` and `rule test` should print a next command; failure of project rule
  compilation in grimble is only a warning.

## 7. Not verified

Whether `frob check` runs repo rules anywhere besides GRL016; the GPOL wiring in a product; self-`reaches`
for cycles; P-, Pn, Pc executor behavior; knob override types beyond integer; the contents of
docs/tutorial/crunk/rules.md beyond its existence; nothing was compiled or run.
