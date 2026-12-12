# Docs accuracy audit, December 2026 (pass h)

Status: current
Owner: frob
Decisions: none
Audience: contributor

Provenance: a newcomer walk of the README, quickstart, grimble guide,
less-common-verbs and the rule pages at v0.533.4, run against freshly built
`frob`, `grimble` and `crunk` binaries in a scratch polyglot repository
(CSS under `web/`, Python under `svc/` and `vendor/`). Only reproduced
problems are listed. Findings already in `docs-2026-12g.md` (trunk-ledger
warning, `frob doctor` listing node, grimble step 5 SYS013 and CAP005) are not
repeated.

## Findings

1. **A repo with `grimble.toml` and no functions fails `frob check`.** After
   `frob init` and `grimble init` in a repo whose only code is CSS and a Python
   file without functions, `frob check` exits 1 (E-NEGATIVE) on a required
   unresolved: `DUP004 examined zero subjects; it is flagged must_measure`.
   Removing `grimble.toml` passes. `docs/reference/rules/DUP004.md` says the
   rule "is never Unresolved" and is not applicable without a base ref; the
   README says a fresh check passes and unresolved does not fail the gate.
   `--base main` and a `[check] exclude` in `grimble.toml` do not change it.
   Ticket ~28TKCKE.
2. **`frob check --explain` and `frob explain` disagree, and neither covers
   grimble rules.** The quickstart says `frob check --explain RULE` prints the
   same page as `frob explain RULE`. `frob check --explain COV001` is E-USAGE
   (no remedy) while `frob explain COV001` prints the page; `LOG001` and
   `DUP004` are refused by both with unrelated suggestions, though
   `grimble explain DUP004` works. Ticket ~XHR0P4X.
3. **`frob init` does more than the docs say.** README and quickstart list
   `frob.toml`, the merge-driver attributes line and the `.frob/` ignore.
   The real run also installs `post-checkout` and `post-merge` hooks and an eol
   pin (documented only in `hooks.md`). `frob doc remap`, `frob refresh` and
   `frob schema` appear in no guide, and `less-common-verbs.md` omits them.
   Ticket ~3YQ4DRA.

## Checked and accurate

- The "verbs that do not exist" list in `less-common-verbs.md` (fleet, fix,
  coverage, worktree, forecast, hook, `mirror status`, grimble packs, explore
  and select all give E-USAGE).
- `crunk check` with no `crunk.toml` exits 3 E-NO-CONFIG with the documented
  remedy; `crunk doctor` works without a config.
- `[check] exclude` is accepted in `grimble.toml` and takes effect.
- The E-GIT-IDENTITY refusal prints a usable remedy.

## Not verified

- PyPI and release-archive install claims (no network).
- The 9m31s `frob check` timing in `dev-loop.md`.
- Crunk waiver-family claims, `crunk init --preset`, the crunk CI snippet,
  `grimble serve` tool count, `frob baseline adopt` on a large tree.
- The README claims about `uv`/`uvx` (TOOL001) and TypeScript coverage (COV004).
