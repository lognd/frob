# crunk quickstart: init, check, fix, explain, suppress, CI

> **Status:** current | **Owner:** crunk | **Decisions:** none | **Audience:** user

Tutorial (Diataxis: learning). You will scaffold a crunk project, break a
stylesheet on purpose, read the findings, let `crunk check --fix` repair what it can,
understand and silence the rest, and wire the check into CI. It takes about five
minutes and needs `crunk` ([install](../../README.md#install); `pip install
crunk` works too). The full verb table is in [crunk.md](crunk.md).

Prefer the terminal? `crunk tutorial` prints short topics, offline, each ending in the next command to run.

Every `sh` block below is run by `crates/frob/tests/it/doc_commands.rs`, so it
stays true. They assume a POSIX shell; in PowerShell the `crunk` commands are the
same and only the `printf` lines differ (see [the end](#on-windows-powershell)).
Run step 1 in an empty directory.

## Words you need

- **Token**: a named design value (a palette colour, a spacing step) in
  `crunk.toml`, exported as a CSS custom property such as `var(--color-ink)`.
- **Rule family**: rules share an id prefix (`COLOR`, `SPACE`, `ORG`, ...).
  `--only` selects by family or by single id.
- **Finding**: one rule firing at `file:line:col`. **Unresolved** means a rule
  could not run; it is never reported as clean.
- **Waiver**: a `crunk:waive RULE reason="..."` comment that suppresses one
  finding and is counted in the report.

## 1. Scaffold

```sh
crunk init --text
crunk check --text
```

`init` writes `crunk.toml` (the default preset: a small palette, spacing, font
and radius scales), the token sheet `styles/tokens.css`, the bucket directories
(`base`, `components`, `layouts`, `utilities`) and a `.gitattributes` line. It is
a usage error (exit 2) when `crunk.toml` already exists; `--force` overwrites.
`crunk check` on the fresh project passes with nothing to report.

## 2. Break something

Write a component stylesheet with three mistakes: a colour close to a palette
colour, a margin off the spacing scale, and a colour that is not in the palette at
all.

```sh
printf '.card {\n  color: #b52318;\n  margin: 13px;\n}\n.card__logo {\n  color: #ff0000;\n}\n' > styles/components/card.css
crunk check --text || test $? -eq 1
```

`check` exits 1 when a finding is at or above `fail_on` (default `error`) and
prints one line per finding, `path:line:col: severity RULE message`:

```text
styles/components/card.css:2:10: error COLOR001 color #b52318 is not a palette color; nearest is --color-danger (distance 0.21)
styles/components/card.css:3:11: error SPACE001 margin: 13px is off the scale; between var(--space-12) and var(--space-16); nearest is var(--space-12) (suggestion only: `crunk check --fix` does not apply it, edit it by hand)
styles/components/card.css:6:10: error COLOR001 color #ff0000 is not a palette color; nearest is --color-danger (distance 14.84); beyond color_tolerance, so no automatic replacement
```

Pipe the output (or pass `--json`) for the `gob.sibling/1` JSON envelope; `--only
COLOR` looks at one family while you work.

## 3. Fix

```sh
crunk check --fix --dry-run --text || test $? -eq 1
crunk check --fix --text || test $? -eq 1
crunk check --text || test $? -eq 1
```

`fix` applies only the machine-applicable fixes: a colour that is within
`color_tolerance` of a palette colour and (checked against the palette) keeps its
contrast becomes `var(--color-danger)`. `--dry-run` prints the diff and writes
nothing. Both runs exit 1 here, because `check --fix` still reports what is left: the dry run
fixes nothing, and the real run leaves the two findings below. A length off the scale is only a suggestion: snapping `13px` to
`var(--space-12)` changes the rendered size, so `fix` leaves it, and the finding
says "suggestion only"; edit it by hand. There is no verb that applies
suggestions. So after `fix` the near-miss `#b52318` is replaced, `margin: 13px`
stays (`SPACE001`), and `#ff0000` is a different colour, so choosing a
replacement is a design decision and `COLOR001` stays. Step 5 edits the file to
resolve both.

What `check` reads: stylesheets (tokens, scales, palette, organisation, craft),
scene documents under `design/scenes` (contrast, target size, labels, layout),
and, with `[packs] crunk_web = true` in `crunk.toml`, the markup rules for HTML
(`A11Y`, `SEO`, `LAUNCH`, `WEBPERF`). Contrast, labels and target size are
judged only on scene documents, not on arbitrary HTML pages; `check` prints a
`not analyzed` warning on stderr when it sees HTML it did not read.

## 4. Explain

```sh
crunk explain COLOR001 --text
```

prints the rule's page offline: what it flags, why, the remedy and examples
(every rule has one under [../reference/rules/](../reference/rules/)). `crunk
explain color-ink` (a token name) prints a token's value, where it is defined
and its uses.

For `#ff0000` the remedy is either `var(--color-...)` or adding the colour to
`[palette]` in `crunk.toml` when it is a new brand colour.

## 5. Suppress

When the literal is intended, waive that one finding with a reason in a CSS, TSX
or HTML comment on the line before it (or trailing it):

```sh
printf '.card {\n  color: var(--color-danger);\n  margin: var(--space-12);\n}\n.card__logo {\n  /* crunk:waive COLOR001 reason="brand red from the logo" */\n  color: #ff0000;\n}\n' > styles/components/card.css
crunk check --text
```

The check passes and reports `suppressed: 1`. A waiver with no reason grants
nothing, and the organisation, waiver, token and gallery families cannot be
waived. To switch a rule off for the whole project, set it in `crunk.toml`
(`[lint]`, for example `SPACE001 = "off"`; a key may also be a family, `ORG =
"off"`).

## 6. In CI

`crunk check` is the gate: exit 0 passes, 1 is a finding at or above `--fail-on`
(`error` or `none`; `none` reports and never fails), 2 is a usage error, 3 is a
missing or malformed `crunk.toml`, 4 is an internal error. A GitHub Actions job:

```yaml
- uses: actions/checkout@v4
- run: pip install crunk
- run: crunk check --text
- run: crunk tokens --check   # fails when tokens.css drifted from crunk.toml
```

Next: [crunk.md](crunk.md) lists every verb (`crunk design list`, `crunk tokens rename`,
`crunk tokens`, `crunk design new`, ...); [the rules index](../reference/rules/README.md)
every rule.

## On Windows (PowerShell)

Only the two `printf` lines need replacing; every `crunk` command is identical.
Write the files with here-strings:

```powershell
Set-Content styles/components/card.css -Encoding ascii @'
.card {
  color: #b52318;
  margin: 13px;
}
.card__logo {
  color: #ff0000;
}
'@
crunk check --text   # exit 1; read it from $LASTEXITCODE
```

and for step 5 the same file with `color: var(--color-danger);`,
`margin: var(--space-12);` and the waiver comment before `color: #ff0000;`.
