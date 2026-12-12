# Completeness and docs audit, December 2026

> **Status:** historical | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Provenance: an audit of crunk, grimble and frob at v0.533.4, done by running the
binaries (`--help`, small pilots in empty directories) and cross-checking the
generated references against them, not by reading text alone. A record: nothing
new is built from it; the open items are tickets.

## What was checked and how

| Check | Method | Result |
|---|---|---|
| Every top-level verb of the three binaries has a row in `reference/cli/*.md` | compared each binary's `--help` command list with the table rows | complete (`schema` and `serve` are in `any.md` by design) |
| Every flag a verb declares is in the flag tables | compared `--help` flags of eight verbs with the tables | complete |
| Every verb appears in a guide or the less-common-verbs page | grepped `docs/guides`, `docs/why`, the README for each `PRODUCT VERB` | gaps, fixed below |
| Verbs the docs name exist | extracted every `` `frob X` `` / `grimble X` / `crunk X` from user docs and compared with the verb lists | only the documented "planned, not built" verbs and the hidden `frob merge-driver` miss |
| Rule ids the user docs name have pages | compared ids with `docs/reference/rules` | gaps in compiler error codes and retired ids, below |
| Config knobs are read | for each of the 271 documented keys, counted the non-test source files that name it | one dead knob, below |
| Pilots run | `crunk init/check/doctor/map/outline/guidelines/query/tokens/cache/review/preview/export`; `grimble init/check/doctor/status/matrix/exceptions/fmt/compile/graph/rule catalog` | all behave as documented; `gallery` answers `E-GALLERY-NOT-BUILT` without its feature, as its summary says |

## Fixed in this change

- `docs/guides/less-common-verbs.md` now covers the verbs no guide mentioned:
  `frob requeue`, `config show|sync`, `migrate`, the ticket upkeep verbs
  (`comment`, `link`, `unlink`, `drop`, `reopen`, `closeout`, `usage`),
  `lease release|rekind`, `cycle list|plan|unassign|close`, `milestone
  list|show`, `agent status|digest`, `graph affects|why`, and
  `grimble explain` and `grimble exceptions list`.
- `README.md` links the grimble and crunk CLI tables, `any.md` and the crunk
  config reference, and says the frob config reference also covers `grimble.toml`.
- Design pages named generators that do not exist. `cargo dev scaffold-rule`
  is `cargo dev new-rule`; `gen adr-index`, `gen ts`, `gen editors` and `gen docs`
  are not built (there is no `web/` or `editors/` tree). `design/shared/documentation.md`,
  `cli-contract.md`, `rules.md`, `charter.md` and `grimble/grmb-lexical.md` now say
  planned or use the real command.
- The `[pm.classes] intangible_share` doc comment claimed PM035 checks it. No such rule
  exists, so it now says the knob is reserved (the generated config reference and
  schema follow).

## Open findings, as tickets

| Ticket | Finding | Points |
|---|---|---|
| 01M9M0DEMQA7CXVQV9SMMQKNSQ | `[pm.classes] intangible_share` is declared, defaulted, materialized into `frob.toml` and marked `enforcement`, but nothing reads it; PM035 (intangible-share) is designed in `design/frob/pm-and-releases.md` and never built. Build the rule or drop the knob. | 3 |
| 01M9M0DJ7GHA0W9MP7AGNDF5YN | The GRL compiler error codes GRL001 to GRL018 (except GRL016, a lint rule) print `= explain: grimble explain GRLnnn`, and `grimble explain` answers them, but they have no page under `reference/rules/` and `frob explain GRL011` is a usage error, so the generated reference is not the whole catalogue and the two binaries disagree. | 3 |

## Findings recorded without a ticket

- `FMT001` and `CAP003` appear in CONTRIBUTING.md as retired ids; that is correct, and
  `explain` rightly has no page for them.
- `GEN001` is a stage tag, not a rule: `frob explain GEN001` has no page and
  `ticket-branch.md` already says so.
- The 101-series ids (`SEC101`, `ROUTE101`, `SQL101`, `STORE101` and the like) are pack
  rules, documented in `docs/packs`, not in `reference/rules/`.
- `COV006` appears only as an example suppression inside rule pages' test snippets.
- `color_scheme` and `reduced_motion` (crunk `[platform.media]`) are read through
  serde into solver parameters, not by name, so a name search cannot prove them live;
  the crunk snapshot tests cover them.

## Facilities implemented but little used

- `frob agent digest` (store and summarize a long command output) is documented only
  in the generated reference until this change; no hook or guide wires it in.
- `crunk gallery` is feature-gated and the default install cannot run it; the
  quickstart does not say so.
