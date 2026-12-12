# crunk pilot audit, December 2026, part nine

Status: current
Owner: crunk
Decisions: none
Audience: maintainer

Scratch pilots with `crunk` 0.533.4 on a plain HTML/CSS shop, a small React/TSX app and a
Vue plus Svelte pair. Findings already filed in earlier pilots (HTML `<style>`/`style=""` not
parsed, colours inside gradients skipped, `doctor` printing ok for a refused config, `query color`
distance units, machine-fix ceiling versus `color_tolerance`) were reproduced and dropped.

## New findings

| Ticket | Pts | State | Finding |
| --- | --- | --- | --- |
| 01M9P1374SXM0E6T21XCPXEET7 | 3 | open | `.vue` and `.svelte` files are skipped without a word: `check: ok`, empty `map`. |
| 01M9P137XPNEYC3BP0NYGKMRXH | 1 | fixed here | COLOR001 flagged `transparent` (nearest `--color-ink`, "fix preserves alpha"). |
| 01M9P13GDJ17VTYE8XCJQRMBQX | 2 | open | `extract-token '#ff0000'` rewrote 0 TSX references, added a palette entry named `cff0000`, and COLOR001 then went green. |
| 01M9P13GX9NAEMRB4C0Y84J9PT | 2 | open | The init preset declares Inter, yet SLOP010 fires on Inter; messages print `inter`. |
| 01M9P13HE32P6GTJW36279BWA9 | 2 | open | WEBPERF107 (any stylesheet link without media) and WEBPERF106 (png) are errors on ordinary pages. |
| 01M9P13HXSB6W5338QXCSV46FG | 2 | open | `crunk:waive` silences every declaration on its line, not one declaration. |
| 01M9P13JD605CJZB8D87RVHNY8 | 2 | open | `grid-gap`, `scroll-margin` and `em` font sizes are unchecked. |

## Smaller observations (not ticketed)

- Fixing ORG005 (CSS outside `css_root`) is a two-phase job: that finding alone hides every
  COLOR/SPACE finding in the file until it is moved.
- `crunk fix` says only "no fixes to apply" when the project has many suggestion-only findings.
- An unreadable-UTF-8 CSS file prints a raw tracing WARN line on stderr in text mode.
- With `[packs] crunk_web = true` the "HTML not analyzed" warning disappears, though inline
  styles are still not judged for COLOR/SPACE.
- A malformed `crunk:waive` (`--` in place of `reason="..."`) surfaces as ORG006 "could not be
  parsed" plus WAIVE001, which is accurate but does not show the correct syntax.
- Clean code behaved well: a hand-written accessible HTML page produced only image-size findings,
  and a token-based BEM stylesheet produced only font and `transparent` findings.
- Speed: every check of a pilot project took under 0.3 s.
