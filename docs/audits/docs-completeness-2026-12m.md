# Docs completeness audit, December 2026 (pass m)

Status: current
Owner: frob
Decisions: none
Audience: contributor

Provenance: a newcomer walk at v0.533.4 using freshly built debug binaries
(`frob-cli`, `grimble`, `crunk`) in scratch repositories (a one-function Rust
crate with `grimble init` and a guide-style model; an empty `crunk init`
project). The method was to compare every verb in `--help` with the guides and
README, then run the verbs that the prose describes. Findings of
`docs-accuracy-2026-12h.md` (tickets ~28TKCKE, ~XHR0P4X, ~3YQ4DRA) are not
repeated.

## Fixed in this pass (ticket ~XRGSBWY)

1. **Verbs with no mention in any user guide.** `frob ack`, `frob refresh`,
   `frob doc remap`, `frob ticket doable`, `frob ticket triage`,
   `frob ticket proposals`, and the grimble verbs `why`, `graph`, `show`,
   `config`, `compile` and `schema` appeared only in the generated CLI tables or
   design pages. `docs/guides/less-common-verbs.md` now has a row for each
   (descriptions taken from `--help` and run in the scratch repo: `grimble why
   src/lib.rs:3` prints `denied` plus the CAP001 finding once the model owns the
   file, `allowed` for an empty model).
2. **README understated grimble's language list.** It named Rust, Python,
   TypeScript, C#, CSS and HTML; `docs/reference/languages.md` also lists Go,
   Java, C, C++ and shell (fidelity F1). README now says so and links the page.

## Larger gap, ticketed

- ~0RY0K60: no tutorial covers the inbox triage flow, tracker proposals,
  planning scenarios (`grimble show --prose`, `trace`, which need a scenario in
  the model, and `show` errors "no scenario named" without one) or the GRL rule
  authoring loop (`rule new`, `test`, `check`, `why`).

## Observations, not fixed

- `frob init` prints `root: C:/...` with forward slashes while `frob doctor`
  and the sibling tools print backslashes on Windows; cosmetic.
- `crunk explain RULE` needs a `crunk.toml` (`E-NO-CONFIG` in an empty
  directory) although the crunk quickstart calls it "offline"; `crunk.md`
  records "needs crunk.toml: yes", so it is accurate but surprising.
  `crunk rule show RULE` is the config-free spelling only if it does not need
  the file either (not verified outside a project).
- `git` prints "LF will be replaced by CRLF" warnings on Windows for every
  generated file during the quickstart commits; harmless and not a frob matter,
  but a newcomer on Windows sees them on every step.

## Checked and accurate

- `crunk init` output matches the quickstart (`crunk.toml`, `styles/tokens.css`,
  bucket directories with `.gitkeep`, `styles/base/reset.css`,
  `.gitattributes`); `crunk map`, `outline`, `guidelines`, `preview`,
  `query unused`, `cache ls`, `rule catalog` and `tokens --check` run as the
  verb table says; `crunk init --preset mono` is accepted.
- The grimble guide step 4 result (CAP001 with the narrowest-grant hint,
  "4 rule/language pair(s) have no detector for rust") reproduces.
- `grimble compile`, `status`, `matrix`, `graph` and `config --for FILE` run on
  an empty model without error.

## Not verified

- Full frob ticket loop (covered by `doc_commands.rs`), PyPI installs,
  `crunk gallery`/`render --engine browser` (feature-gated), Tailwind runtime.
