# crunk pilot audit, December 2026, part two

> **Status:** current | **Owner:** crunk | **Decisions:** none | **Audience:** maintainer

A second pass over `crunk` 0.533.4, covering what the first pilot (`crunk-pilot-2026-12.md`)
did not: CSS with nesting, custom properties and `@media`, a TSX component set, a Tailwind
config with a real `tailwindcss@3` install, the gallery verbs and the exit codes. The sample
project was built in a scratch directory with `crunk init` and is not committed.

## Method

`crunk init`, then `check` (text and JSON), `explain`, `query`, `fix` (dry run and applied),
`tokens`, `doctor`, `config` experiments, `new screen`, `render`, and the `gallery` verbs of a
build with the `gallery` feature. Every finding position in the JSON output was compared with
the byte offset in the source by a small parser script, so positions are verified, not guessed.

## What worked

- COLOR, SPACE, TYPE, RADIUS, LAYER and SIZE findings carry the right line and column in CSS,
  in nested rules, inside `@media`, `@layer`, `@supports`, `@container`, in minified one line
  sheets and in TSX `style={{ }}` props.
- Strings containing `}` or a hex colour, and data URLs, are not flagged.
- A `crunk:waive` comment before a TSX element suppresses the named rule only.
- `fix --dry-run` and `fix` print the same diff; a second `fix` reports nothing to apply.
- Exit codes: usage errors 2, bad or missing config 3, `--fail-on none` 0, findings 1.
- `explain` prints rule pages and token facts, with a did-you-mean on a misspelling.
- Gallery without the feature gives `E-GALLERY-NOT-BUILT` (3); with it, a missing manifest and a
  missing playwright each give a named error with a remedy.
- Speed: `check` takes about 0.2 s without Tailwind, 5.4 s on the first real Tailwind run and
  0.5 s once cached; `init` about 1.2 s.

## Status of the first pilot

The CSS syntax error case (01M9KRRKE1CH0C32G3VTZ7CM80) now surfaces as ORG006 at 1:1, so a
warning exists but it carries no line of the error in its position. The gradient and `var()`
fallback skip (01M9KRRJWHY29EW2QE7PHV5D5M) and the `rgba` message that shows a hex form
(01M9KRRM0A3BMEF082CJQ6PAAG) still reproduce.

## Findings

| Ticket | Points | State | Finding |
| --- | --- | --- | --- |
| 01M9MHPVRMWHG18PBFNQ25VB1N | 2 | fixed here | TW001 flagged `p-[var(--space-8)]`, `mt-[calc(var(--space-8)*2)]` style values as "a unit that cannot be compared to the px scale". A length read through `var()` is now left alone. |
| 01M9MHQ3T6BDADDZSM8PPFYW02 | 1 | fixed here | The COLOR001 page said `fix` applies within `color_tolerance`; the machine ceiling is a distance of 2.0 plus a contrast check. The page now says so. The suggestion text still gives no reason. |
| 01M9MHQ25W3TDT3TFVTJ0580BN | 3 | open | TW001 and TW004 findings sit at column 1 of the line with a zero width range, even for a class deep in a multi line `className`. The position should be the class token. |
| 01M9MHQ2K1WSQENR08NBBZNM9Z | 2 | open | A file over 4 MiB under `node_modules` (a real `tailwindcss@3` install has one) fails the gate with a required READ001 finding unless `.gitignore` lists `node_modules/`. The remedy does not suggest excluding the directory. |
| 01M9MHQ30JXC9NWETMHCC0RZMN | 2 | open | `doctor` prints `ok` for a `crunk.toml` that `check` refuses with E-CONFIG (unknown key, missing section). |
| 01M9MHQ3DRMB4TB8HFAAX7RE6X | 1 | open | `crunk query uses --color-ink` is rejected as an unexpected argument and suggests `--color`; `query uses color-ink` and `explain --color-ink` work. |
| 01M9MHQ474VEDFFTPP99RZ1BM5 | 3 | open | `@keyframes` contents are not ingested, so an off scale length or a literal colour inside a keyframe is never checked. Only a debug log line records the skip. |
| 01M9MHQ4KB4CE2HK2EC2GGMF3S | 5 | open | Silent false negatives: a colour in a `var(--x, #f00)` fallback, `calc(13px + 2px)`, a TSX ternary inside `style`, a style object built outside the prop. `color-mix(in srgb, #f00 50%, white)` instead reports an unreadable literal with no literal and no reason, which is inconsistent with the silent cases. |
| 01M9MHQ50SPN9PB6HP9YW8C588 | 2 | open | Noise and clarity: the `--static` run still says to install node and Tailwind; each unresolved utility repeats a long absolute path reason; E-CONFIG for an unknown key names no file line; the empty file error is E-CONFIG while the docs say E-NO-CONFIG; config errors surface one missing section at a time; a doubled `WARN` precedes `error[E-CONFIG]`. |

## Smaller observations, not ticketed

- `crunk render` with a screen but no scenes says only that no cell matches the filters.
- `crunk new screen home` writes `entry = ""` and `check` does not object.
- `gallery enumerate` with no cells prints nothing.
- `query color` ranks by a redmean distance (1.64) while COLOR001 uses deltaE_OK (0.21) for the
  same colour; both are documented, the pair is confusing.
- `schema check` fails because `schema` takes no verb argument; the guide says it prints the
  schema of a verb's output (the flag form is `--schema`).
- `query find` with no match still prints nothing (noted in the first pilot).

## Not exercised

`gallery triage` (needs renders and playwright), `serve`, the cache verbs, the web pack with an
HTML page (covered by the first pilot) and `tokens` write and Tailwind export.
