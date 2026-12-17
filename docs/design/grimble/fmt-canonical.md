# The canonical order `grimble fmt` enforces

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** partial (owner decision 2026-12-17, ticket 01MA2F1V97T4VZ1C1FVV57PKD3)

Normative for the printer in `crates/grimble-model/src/fmt.rs` and `fmt/order.rs`; the guarantees (idempotent, digest-preserving) stay in
[code-model.md 9.3](../shared/code-model.md#93-what-grimble-fmt-guarantees).

`grimble fmt` normalises a file between blocks (declaration order) and inside blocks (clause order, spacing,
indentation, wrapping, one clause per line, comment attachment). The order reads like the V, broad to narrow, top to
bottom: needs, specs, use cases, design, grants, verification. Nothing here changes grammar or semantics: a printed
file parses to the same model as its source, in a different order.

## 1. File-level order

| Section | Items | Ordered inside the section by |
|---|---|---|
| 0 | `module` / `part of`, then `use` / `include` | path, then mount |
| 1 | `pack` | name |
| 2 | `namespace` (its body is ordered by this same table) | name |
| 3 needs | `artifact ... : requirements` | tree (2) |
| 4 specs | `artifact ... : requirement_spec`, then `system_spec` | tree (2) |
| 5 use cases | `system`, `actor`, `goal`, `scenario`, `step`, `page` | goal and step: tree (2); scenario: position of the first goal it realizes; the rest by name |
| 6 design | `decision`, `artifact` at `system_design`, then `component_design`, then `node`, `flow`, `contract`, `claim`, `boundary`, `template` | node: tree (2); flow: position of its source node, then name; artifact: tree (2); the rest by name |
| 7 grants | `policy`, top-level `accept` / `waive` exceptions, `ceiling` | rule or name, then text |
| 8 verification | `impl` (by the position of its step, then target), then test-level artifacts from unit to acceptance: `component_unit_test`, `subsystem_integration_test_plan`, `system_integration_test_plan`, `customer_test_plan`, `customer_test` | as the section |
| 9 | an artifact with an unknown level (after the known ones), then holes | name |

An `extend` prints right after the declaration it extends. Goals sit with the use cases because they are the user's
statement of intent; the evidence that verifies them is the `verified_by` clause inside the goal.

## 2. Derived order inside a kind (not alphabetical)

Within a kind the order is derived from the model, in this priority; it is total and a fixed point.

1. Containment, depth first, parent before children. For nodes, goals and steps the parent is the dotted prefix of the
   name (`developer` before `developer.land_ticket`). For artifacts the parent is the target of a same-level
   `satisfies` (a same-kind `satisfies` reads as nesting, vmodel-v2.md 2.2). A scenario precedes its steps; a flow
   follows the node it depends on.
2. A subtree sits together, subtrees in the order their first member appears in the source. This is the only use of
   source order: it is unambiguous inside one file, and a second run finds the same order (idempotent).
3. Kinds with no natural depth (`pack`, `namespace`, contracts, claims, boundaries, templates, policies, actors,
   systems, pages, decisions, exceptions, ceilings) are alphabetical, then by the written text.

## 3. Clause order inside an entity

| Rank | Clause |
|---|---|
| 0-2 | `kind`, `clearance`, `owns` |
| 3 | `may`, `forbid`, `provides`, `use` |
| 4-7 | `excuse`, `surface`, `sends`, `returns` |
| 10-17 | quantities, `transport`, `shape`, `versioning`, `what` |
| 19-25 | `assumed`, `tests` / `ref`, `critical`, `ref`, `verified_by`, `version`, `digest` |
| 26-31 | links (`satisfies`, `decides`, `supersedes`), attrs by key, exceptions (`accept`, `waive`), aliases, `renamed_from`, holes |

Planning bodies (system, actor, step, impl, page): `title`; `in node`, `entry`, `from`, `critical`; `on page`; the
realizations, `on_fault`, `non_goal`, `chain` and `sorry` group; `verified_by`; common clauses. Inside a rank, clauses
sort by printed text and exact duplicates without comments are dropped. Arms of a `match` sort by pattern with `_` last
and align their arrows.

## 4. Layout rules

- Two-space indent, one clause per line, each ending in `;`, a blank line between top-level items, `use` lines packed.
- Lines wrap after `|`, `&` or `,` at column 100, continuation indented four more; strings are never split.
- One space around `:`, `->`, `=`; quantities as `N unit`; level and unit aliases replaced by canonical names.
- A doc block (`///`) and the plain comments directly above a declaration or clause attach to it and move with it.
  A comment block followed by a blank line is a floating banner: it keeps its slot among its siblings (code-model.md
  9.3 item 5) and prints above whatever lands there.
- Line endings: the file's dominant terminator (CRLF or LF) is kept. The printer works in LF and re-applies the
  terminator, so a CRLF file and its LF twin format to the same text. `fmt --check` compares bytes after that
  re-application, so a CRLF file is clean when it is consistently CRLF. Mixed endings are normalised to the dominant one
  with a note. (The `FMT001` findings of the external formatter stage, rustfmt and prettier through gob-check, are a
  separate mechanism and are not produced by `grimble fmt`.)

## 5. Guarantees and tests

Idempotent, lossless (parse of the output equals parse of the input modulo order, comments included) and
byte-stable across CRLF and LF; `fmt --check` exits 1 listing the files that differ, 0 when none do. The tests live
in `crates/grimble-model/src/fmt.rs` (unit), `crates/grimble-model/tests/it/` (corpus, round trip) and
`crates/grimble/src/fmt_cmd.rs` (line endings).
