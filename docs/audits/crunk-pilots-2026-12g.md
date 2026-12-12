# crunk pilots audit, December 2026, part g

> **Status:** current | **Owner:** crunk | **Decisions:** none | **Audience:** maintainer

Seven pilots with `crunk` 0.533.4 (release build of this branch), each a scratch project
outside the repo: a messy legacy site, a React/TSX app with a real `tailwindcss@3` install, a BEM
design system with the web pack, a 1.6 MB stylesheet for speed, waiver cases, hand-written config
errors, and a replica of the quickstart plus modern CSS. The MCP server (`crunk serve`) was driven
the way an agent would. Findings already recorded in `crunk-pilot-2026-12.md`,
`crunk-pilot-2026-12b.md`, `correctness-2026-12.md` and `completeness-2026-12.md` are not repeated
(READ001 on `node_modules`, one missing config section at a time, the doubled `WARN`, the opaque
`E-NEGATIVE`, the two colour distance metrics, the `--static` message, `color-mix` unreadable,
`query find` printing nothing, `@keyframes` skipped, TW001 column).

## Timings

| Step | Time |
| --- | --- |
| `init` | 0.06 s |
| `check`, messy site | 0.2 s |
| `check`, TSX with Tailwind runtime | 0.4 to 0.8 s |
| `check`, 1.6 MB / 20000 rules / 85922 findings | 7.3 s cold, 3.5 s text, 4.6 s JSON |
| `fix --dry-run`, `query dupes`, `map` on the same | 1.3 s, 2.7 s, 2.6 s |
| `query violations` on the same | 101 s |
| release build | 31 m 40 s |

## What worked

- The quickstart steps 1 to 3 match the real output.
- Nested CSS, dark-mode media queries and `@layer` alone parse and are checked.
- Waivers before, after and on the same line work; a waiver with no reason gives WAIVE001 and does
  not suppress.
- With a real Tailwind install, TW001 (`p-[13px]`, `bg-[#ff0000]`) and TW004 (`bg-blue-500`) fire.
- `fix` rewrote `#f5f5f5` and `#1a1a1b` to palette variables, and `#b52318` to `--color-danger`.
- `query uses`, `query outline` and `map` answered correctly over MCP.

## Findings, ranked

| # | Ticket | Pts | Finding |
| --- | --- | --- | --- |
| 1 | 01M9NMGBZ5P1QAF803MGXF50YB | 3 | The MCP `crunk_check` tool always fails: `E-USAGE: unexpected argument '--skip-tools'`. An agent cannot run check at all. |
| 2 | 01M9NMGJPVA6P3JXZVMFNB6J9H | 5 | `@container` nested inside `@layer` fails to parse (ORG006 at the block start); `@layer` alone, `@container` alone and `@media` inside `@layer` are fine. COLOR002 then says "definition set is incomplete" and blames other files' `var(--space-9)`. |
| 3 | 01M9NMGGDN3KVBCR012E8HEQ01 | 3 | `query violations` takes 101 s for 85922 findings; `check` takes 3.5 s. |
| 4 | 01M9NMGP6FAJ97JR5TANCP81XC | 3 | `init` ignores an existing `css/` dir, hardcodes `css_root = "styles"` and scaffolds `styles/`; no `--css-root`. Leftovers cause ORG005, EXPORT001 and TOKENS001. |
| 5 | 01M9NMGR5R6MNS1ERN94A2NCW7 | 5 | No baseline or changed-only mode (50 to 56 errors at once on the legacy site). `--base` and `--ticket-scope` are inert ("no rule diffs yet"), the guide does not say so, and a bad ref gives no error. |
| 6 | 01M9NMGSV6FQRHF74X2WE66NKK | 5 | No import of existing `:root` custom properties and no palette inference; project-defined `--ink` is invisible to `explain` and `query find`. |
| 7 | 01M9NMH1FMJTVS9R4QAGN58D6Y | 5 | No rules for legacy mess (`!important`, ID selectors, duplicate selectors, IE hacks); `query dupes` at 0.6 found nothing on overlapping sheets. |
| 8 | 01M9NMGZQRCJK8PKP7480SXV72 | 2 | `extract-token` leaves `tokens.css` unlinked (vars undefined at runtime, no warning) and does not rewrite `white` when `#fff` is extracted. |
| 9 | 01M9NMH68HJ20HSN3V8MXPQ67X | 3 | JSON findings have `fix: null` and `remedy: null`; the nearest token lives only in prose. "Suggestion only" gives no reason. |
| 10 | 01M9NMHGYF58T5TQHNV1PX4EAY | 3 | A waiver for an unknown rule id is silently ignored; a stale waiver is never reported. |
| 11 | 01M9NMH2Z7XZ5MMFWNB9GV158B | 2 | `rule catalog` lists only pack rules, yet errors point to it and to a `docs/` path an installed user lacks. |
| 12 | 01M9NMH9YB4F39Q353T1M86D3K | 2 | Tailwind arbitrary values stay unresolved without an install although they need none. |
| 13 | 01M9NMH86F3ZHEDN6ZARZ38RBF | 2 | `fix`, `rename`, `map`, `query unused` output is thin: byte-range hunks, no applied count, counts without names. |
| 14 | 01M9NMHFCA6Y0G5QZVSMS2NSS1 | 2 | WEBPERF107 flags the only stylesheet link and WEBPERF106 flags every `.png`, both as errors. |
| 15 | 01M9NMHJTZYW58EQ55761BJT8T | 2 | `.scss` ignored silently; `doctor` Tailwind noise and `ok` with no config; odd ORG003 name; generic `explain` page. |

## Removals proposed or applied by crunk

crunk proposed no deletions and applied none (no dead-rule or unused-class pruning ran). It applied
value rewrites only, each a literal replacement in a scratch file, judged safe by the colour
tolerance and contrast check: `#f5f5f5` and `#1a1a1b` in the TSX pilot, `#b52318` in the replica,
and three `extract-token` rewrites in the legacy site (`#0066cc`, `#004499`, `#fff`). The
`extract-token` rewrites could not prove runtime safety (finding 8).

## Not exercised

CRLF line endings, Tailwind v4, `crunk schema`, `rename` in real CSS.
