# crunk pilot audit, December 2026

> **Status:** historical | **Owner:** crunk | **Decisions:** none | **Audience:** maintainer

A correctness and completeness pass over `crunk` and its supporting crates, driven by
two small real sample projects (an HTML page with a stylesheet and a script, and an
HTML page exercising the `crunk-web` pack) checked with a freshly built `crunk`. The
samples lived in a scratch directory and are not committed.

## Method

`crunk init`, then `crunk check --text`, `crunk query` and `crunk map` on the samples,
reading the findings against the source by hand. HTML and CSS are parsed (the pack
rules run over a parsed element tree); nothing here relies on text matching.

## What worked

- Tag names fold case (`<IMG>`, `<A>`, `<HTML>` are found by the pack rules).
- Markup inside HTML comments and inside script string literals is not reported.
- `media="print"` stylesheets are not flagged render-blocking, `media="all"` is.
- `defer`, `async` and `type="module"` scripts are exempt from WEBPERF104.
- Off-scale lengths and near-palette colours carry a nearest token and say when a fix
  is suggestion-only.
- `crunk check` prints one `not analyzed` warning when it sees HTML outside a scene.

## Findings

| Ticket | Finding | State |
|---|---|---|
| 01M9KRR82APT8K0G75WDT3NTE2 | Class selectors inside `:is()`, `:not()`, `:where()`, `:has()` were not ingested, so `crunk query component` and `unused` undercounted. | fixed |
| 01M9KRRBEM790K835K1VN40BA6 | WEBPERF106 missed `HERO.PNG` and `hero.jpg?v=2`. | fixed |
| 01M9KRRHFMZ5R87A43D5TFYG26 | Pack rules compare attribute values exactly: `rel="Canonical"`, `rel="shortcut icon"`, `rel="preload stylesheet"`, `name="Description"` and `type="MODULE"` are missed or misjudged. `rel` is a token list and these values are case-insensitive in HTML. Needs a token-aware, case-folding `has attribute` in the rule engine. | open |
| 01M9KRRJ6BN7RYQN5Y8BHF1DG2 | `<style>` blocks and `style=""` attributes in HTML are not parsed as CSS: WEBPERF108 (`@font-face` without `font-display`) and every CSS rule never see inline styles. The only signal is the generic `not analyzed` warning. | open |
| 01M9KRRJWHY29EW2QE7PHV5D5M | Colour literals inside other functions (`linear-gradient(135deg, #667eea, #764ba2)`, `calc()`) are skipped by design (`value_facts`), silently, so COLOR001 passes off-palette gradients. | open |
| 01M9KRRKE1CH0C32G3VTZ7CM80 | An unterminated CSS block (`.x { color: red` at end of file) produces no warning or finding; the last declaration is dropped. | open |
| 01M9KRRM0A3BMEF082CJQ6PAAG | COLOR001 on `rgba(0,0,0,.1)` says `#0000001a`, not the literal in the source, which is confusing. | open |

## Smaller observations, not ticketed

- `<a name="top">` (a legacy named anchor) trips SEO101 (anchor has no href).
- LAUNCH101 also fires on a `title` attribute containing placeholder text, at the
  attribute column; arguably right, but the message does not say it is an attribute.
- `crunk check` over a failing project ends with `error[E-NEGATIVE]: 18 error(s)`;
  the code name is opaque to a new user next to the findings it summarises.
- `crunk query find` with no match prints nothing in text mode.
- The `crunk.toml` written by `init` has no `[packs]` section, and a hand-written
  one with only `[packs]` is refused (`missing required section [project]`); the
  quickstart does not say how to turn the web pack on from scratch.

## Not exercised

`crunk render --engine browser`, `gallery`, `serve`, Tailwind resolution and the
JSX/TSX ingest were out of scope for this pass.
