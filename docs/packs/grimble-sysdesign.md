# The grimble-sysdesign pack

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

`packs/grimble-sysdesign` is a data pack ([packs and plugins](../design/shared/packs-and-plugins.md) tier 1 manifest, GRL rules) that lints stores,
data and infrastructure design. It is embedded by `gob_packs::sysdesign` so it ships in the
binary.

## Layout

| Path | Reads | Content |
|---|---|---|
| `packs/grimble-sysdesign/pack.toml` | - | name, version, families, `provides.rules` |
| `packs/grimble-sysdesign/rules/STORE101.grl` | code (python, typescript) | STORE: Redis `KEYS` call, use `SCAN` |
| `packs/grimble-sysdesign/rules/store/STORE102.grl` | code (python) | STORE: Redis `FLUSHALL`/`FLUSHDB` (advisory) |
| `packs/grimble-sysdesign/rules/store/STORE103.grl` | code (python) | STORE: `SELECT *` query (advisory) |
| `packs/grimble-sysdesign/rules/store/STORE104.grl` | code (python) | STORE: `DELETE`/`UPDATE` without `WHERE` (advisory) |
| `packs/grimble-sysdesign/rules/store/STORE105.grl` | code (python) | STORE: Mongo `$where` operator (advisory) |
| `packs/grimble-sysdesign/rules/SYSDESIGN101.grl` | `.grmb` model (`lang -`, `model.selectors`) | SYSDESIGN: a node owning `**` |
| `packs/grimble-sysdesign/rules/sysdesign/SYSDESIGN102.grl` | `.grmb` model (`lang -`, `model.selectors`) | SYSDESIGN: a node owning a `tests` tree (advisory) |
| `packs/grimble-sysdesign/rules/sysdesign/SYSDESIGN103.grl` | `.grmb` model (`lang -`, `model.selectors`) | SYSDESIGN: a node owning a vendored or generated tree (advisory) |
| `packs/grimble-sysdesign/rules/sysdesign/SYSDESIGN104.grl` | `.grmb` model (`lang -`, `model.selectors`) | SYSDESIGN: an `owns` selector not anchored to a directory (advisory); an expression selector is Unresolved |
| `packs/grimble-sysdesign/rules/GRAMMAR101.grl` | `.grmb` model (`lang -`, `model.nodes`) | GRAMMAR: a node kind outside the core kinds |
| `packs/grimble-sysdesign/rules/grammar/GRAMMAR102.grl` | `.grmb` model (`lang -`, `model.nodes`) | GRAMMAR: a node name that is not lower snake_case |
| `packs/grimble-sysdesign/rules/grammar/GRAMMAR103.grl` | `.grmb` model (`lang -`, `model.nodes`) | GRAMMAR: a placeholder node name (`misc`, `tmp`) |
| `packs/grimble-sysdesign/rules/grammar/GRAMMAR104.grl` | `.grmb` model (`lang -`, `model.nodes`) | GRAMMAR: a node named after its own kind (advisory) |

Rules over store and infrastructure code join STORE, rules over the declared design join
SYSDESIGN, and rules over the model vocabulary itself join GRAMMAR. The model-reading rules use
`model` example inputs and `reads model`. Every rule has a firing and a clean example (the GRAMMAR102-104 rules also a not-applicable one) and an
`explain` with `## Remedy`; a rule without a firing and a clean example fails to compile
(GRL011).

## Lock

`sysdesign::locked(root, read)` returns the lock entry: the BLAKE3 tree digest over every file
under the pack directory. `sysdesign::verify_tree` refuses a tree that differs from the embedded
copy. `sysdesign::catalog()` yields the `grimble rule word list` rows, one per family.

## Design gaps recorded

- Family labels may be up to 12 letters (`SYSDESIGN`); the manifest family limit follows the
  rule id limit.
- A python call nested in `return` inside a `def` did not match `call` in the STORE101 firing
  example; the example uses a bare statement call.
- The pack is registered in code (`gob_packs::sysdesign`), like grimble-websec; `grimble.toml`
  enablement of GRL packs is not wired yet.
- GRAMMAR102 to GRAMMAR104 are the first slice of the family: naming discipline over `model.nodes`.
  Rules over fields and edges of the model language wait on richer model relations; GRL cannot put
  side relations inside quantifiers.
- SYSDESIGN102 to SYSDESIGN104 are the first SYSDESIGN slice and read `model.selectors` only. SYSDESIGN104
  carries the Unresolved path: a selector written as an expression (`lang(python)`) is not a path,
  so `unresolved when` reports it instead of calling it clean. The model parser already refuses
  absolute `owns` paths, so no rule is needed for them. Rules over node kinds joined to selectors
  (an external node that owns code, a store that owns nothing) wait on side relations inside
  quantifiers.

These rules have no page under `docs/reference/rules/` yet and `frob explain` does not print them: the
`explain` text lives in each rule's `.grl` file (ticket `01M96BFVH3QN8M4CT8Q0S4H0Q9` generates pages from the packs).
