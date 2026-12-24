# Reserved words with no meaning: keep with a rule, or delete

> **Status:** draft | **Owner:** grimble | **Decisions:** owner ruling of 2026-12-15 (a word is reserved only if it maps to a meaning) applied to LA 9 task 3 | **Audience:** contributor | **Implementation:** planned

One purpose: for each of ten reserved words that the parser accepts and no rule reads, either give it one rule-visible meaning (a rule id or a ticketable slice that reads it) or delete it. The words are leftovers of a system-design vocabulary (deployment, available resources, capacity). Abbreviations as in [LANGUAGE.md](LANGUAGE.md): LA [language-audit.md](language-audit.md), LK [links.md](links.md), DS [distributed-stacks.md](distributed-stacks.md), CC [concurrency.md](concurrency.md), V2 [vmodel-v2.md](vmodel-v2.md). Pre-v1, so removal is free.

The test applied to every word: what does it state that code or another entity cannot already state; which rule's verdict changes when it is present; can that rule decide it statically, or would it be Unresolved forever. Deletion is the default. `when` is out of scope: deleted by owner ruling (LA 10 B).

## Summary

| Word | Verdict | Rule or slice that reads it | Why |
|---|---|---|---|
| `surface` | **keep** | SYS014 (reserved in binding 11.3), slice RW4 | the v1 rule SYS009 existed; a node's public API is a real, checkable fact |
| `transport` | deleted (2026-12 ruling, ticket 01MAJ03CS6HNK6JBC1NFRGBDSB) | none; re-add with the link rule (RW5) if one is built | LK 6.2 already says a flow's `transport` must agree with the link's mechanism |
| `fanout` | deleted (RW1) | none | a receiver count is derived from links (LK 3.1), never hand-written |
| `condition` | deleted (RW1) | none | outcome edges (`=>`, `-!>`, `on_fault`) already state success and failure paths |
| `growth` | deleted (RW1) | none | a rate-of-change claim nothing can measure; code growth is CC's RACE008 |
| `utilization` | deleted (RW2) | none | a `bound` metric that stays Unresolved by design (DS 5 item 4) |
| `refines` | deleted (RW3) | none | same-kind `satisfies` reads as nesting (V2 2.2); the plan-index edge label stays |
| `allocates` | deleted (RW3) | none | no closure meaning (V2 2.2); `owns` and `satisfies` carry allocation |
| `blocked_by` | deleted (RW3) | none | the ticket `blocked-by` link owns blocking (V2 2.2) |
| `when` | deleted (ruling) | none | LA 10 B |

Result: 2 kept, 7 deleted here, `when` already deleted. After RW1 to RW3 the reserved list loses 7 entries.

## 1. `surface` (keep)

- **States:** the selector of the symbols a node intends to expose: `surface "api/routes.py::*";` on `node api`. It is a selector, not a name list (binding-identity B5 already ruled this).
- **Rule:** SYS014 `sys-outside-surface` (the old SYS009 SYS-SURFACE; id reserved in binding 11.3; grmb-entities row `surface`). Condition: a symbol the binding relation places in node N, visible outside N by the language's own rule, and the target of a resolved edge from another node, but not selected by N's `surface`. Warn, P-. A node with no `surface` is not checked (opt-in, no migration). Unresolved while the symbol's visibility or the edge is Unknown, as for SYS013.
- **Bank:** `node api : trusted { owns "api/**"; surface "api/routes.py::*"; ... }`. A job in `jobs/` that imports `api/ledger.py::debit` directly, bypassing the routes, is SYS014; the flow `f_jobs_api` is the declared path and `surface` says which symbols that path may land on.
- **Maps to:** the `producer`/`consumer` code ends of a flow (a flow end outside the consumer node's `surface` is the same finding, reported once) and the SYS013 cross-node edge relation.
- **Reads today:** `parse.rs`, `fold.rs` (attr), `check.rs` placement lists; no rule.
- **Status:** implemented as RW4 (`crates/grimble-bind/src/edges.rs` `sys014`, page `SYS014.md`). Visibility is the symbol graph's (`pub` and crate-visible count as visible outside the node; private symbols are not subjects); an edge that is not Must is Unresolved.

## 2. `transport` (deleted 2026-12: no rule read it; the text below is the design to revive if RW5 is built)

- **States:** how a flow's data moves: `transport http;` (atoms `in_process http ipc ffi file`, pack-extensible; `check.rs` `TRANSPORTS`). It is the one place the model says co-located versus over a wire, the deployment fact the architecture layer otherwise lacks.
- **Rule:** a link rule (id allocated with the LK slices; interim name `link-transport`). Condition: a flow with `transport` written, whose ends are joined by a derived or declared link whose mechanism maps (table below) to a different atom. Error when the link is Must; Unresolved when May or Unknown. Absent `transport` is never a finding.
- **Mapping (LK 3.1 mechanism to atom):** `http`, `rpc` to `http`; `queue` to `http` or `ipc` (the pack row says which); `ffi` to `ffi`; `spawn` to `ipc`; `event`, `di`, `plugin`, `reflect` and the channel mechanism to `in_process`; `db` to the pack row's choice.
- **Second use, same slice:** `transport in_process` on a flow whose two nodes have different trust levels is a finding (a trust boundary that is a function call is not a network guarantee), reported as a FLOW-family rule (id owed). Without a rule like this the word only duplicates the link table.
- **Bank:** `flow f_api_paynet : api -> paynet { label Secret; transport http; ... }`; if the code reaches paynet through an SDK the pack maps to `ffi`, the rule names the disagreement.
- **Reads today:** `parse.rs`, `fold.rs`, `check.rs` (value check only).
- **Condition on keeping:** it is the only flow word with a rule already named in a design page (LK 6.2 row "ends in two nodes"). If RW5 slips past v1, delete.

## 3. `fanout` (delete)

- Would state the number of receivers of a flow (`fanout 3;`).
- No honest rule: LK 3.1 says fan-out is **derived** (three subscribers of one topic are three derived edges). A hand-written count checked against a derived count states nothing the edges do not and goes stale. A limit on it would be a `bound` claim over a metric, not a flow clause.
- Reads today: parse, fold, `check.rs` placement list. (`dead.rs` has a local variable of the same name; unrelated.)

## 4. `condition` (delete)

- Would state `on_ok` or `on_err`, the outcome on which a flow fires (v1 `on Ok/Err`).
- The planning layer already types outcomes (variants, exhaustive arms, `-!>`, `on_fault`, `propagate`) and SYS015/SYS016 judge flows against step hops. A flow that fires only on error is a `-!>` hop; restating it on the architecture flow cannot be checked against anything without duplicating SYS015.
- Reads today: parse, fold, `check.rs` (value check). No rule.

## 5. `growth` (delete)

- Would state growth of a flow's rate over time (`growth 15 %/d`), parked as grmb-entities open question 8.
- No static source: nothing in code, config or tests measures a rate of change, and the only quantity rule (`bound`) is Unresolved for every metric today (CLAIM003). The honest growth fact in this system is **code growth** (unbounded spawn, queue, retry): CC's RACE008, derived from code, not written. A capacity forecast belongs to a planner outside the model.
- Reads today: parse, fold, `check.rs` (quantity unit check). No rule.

## 6. `utilization` (delete)

- Would state a ratio limit: `bound utilization of N <= 80 %` (`Dim::Ratio`).
- DS 5 item 4 already says `bound utilization` stays Unresolved, and no evidence kind measures it: a load test is a run, not a static fact. A claim that can never leave Unresolved is a permanent debt row. Remove it from the metric list; `age`, `rate`, `latency`, `size` remain with the `bound` work.
- Reads today: `check.rs` only (metric name and dimension). The MDL009 message text changes.

## 7. `refines` (delete)

- Would state that a vmodel row refines a higher row.
- V2 2.2 reads same-kind `satisfies` as `under` with transitive closure, which is refinement; two spellings for one edge. No code reads `LinkKind::Refines` outside `ast.rs`.
- **Not the plan-index edge.** `plan_index.rs` emits an edge labelled `refines` from a goal variant to its parent goal, derived from block nesting; the planning grammar has no `refines` keyword. That label (planning-binding-and-chains, `frob-ledger/src/design.rs`) is a graph edge name, not a reserved word, and is unaffected. Renaming it is optional.
- Owed edit: V2 2.2 says all seven verbs keep their spelling; this page overrides that for three of them.

## 8. `allocates` (delete)

- Would state that a requirement is allocated to a design element or resource (SysML `allocate`, the system-design origin).
- V2 2.2 already gives it "no closure meaning". Allocation here is `owns` (code a node owns) plus `satisfies` (a design meets a requirement); a third edge the roll-up ignores can only drift. No `.grmb` under `design/` writes it.
- Reads today: the verb name table in `ast.rs` only.

## 9. `blocked_by` (delete)

- Would state that a row cannot proceed until another does.
- The ticket `blocked-by` link in the frob ledger owns blocking and is read by `board`, `forecast` and `done`; V2 2.2 calls the vmodel verb "a plain trace edge". Two blockers in two places will disagree. The `LinkKind::BlockedBy` hits in `crates/frob*` are the ledger enum, not this keyword.
- Reads today: the verb name table in `ast.rs` only.

## Owed slices

| Slice | Content | Test | Depends on |
|---|---|---|---|
| RW1 (done) | Delete flow clauses `fanout`, `condition`, `growth`: `ast.rs`, `parse.rs`, `fold.rs`, `fmt.rs`, `text.rs`, `check.rs` placement and value lists, `keywords.rs`, corpus `entity/flow.grmb`, `lex/quantities*.grmb`, `u/encoding/flow-fields`; grmb-entities flow rows | keyword test (`keywords.rs` agrees with grmb-lexical 2.6); a removed word becomes an ordinary identifier | none |
| RW2 (done) | Delete `utilization` as a `bound` metric; MDL009 text | MDL009 corpus case lists four metrics | none |
| RW3 (done) | Delete vmodel verbs `refines`, `allocates`, `blocked_by`: `LinkKind`, grmb-grammar-scoping `link` production, grmb-entities links row, grmb-lexical 2.6, V2 2.2, keyword-renames | vmodel corpus | owner confirmed the V2 override (done) |
| RW4 (done) | `surface`: SYS014 `sys-outside-surface` | corpus `rules/sys014-surface/`: symbol inside, outside, no `surface` (clean), Unknown visibility (Unresolved) | SYS013 edge relation |
| RW5 (open, not scheduled: see the note below) | `transport`: link rule and the trust-crossing FLOW rule; mechanism-to-atom table as pack rows | corpus: `http` flow over an `ffi` link (Error), absent `transport` (clean), `in_process` across trust levels | LK slice K0 (ports) |
| RW6 (done) | Doc edits: LANGUAGE.md flow, vmodel and reserved rows; LA 5.1 rows; LA 9 task 3 closed | `docstatus` check and the source-of-truth check | RW1 to RW3 |

RW5 note (superseded: `transport` was deleted by the 2026-12 ruling, ticket 01MAJ03CS6HNK6JBC1NFRGBDSB): the link rule needs the LK mechanism table and the ports slice K0, neither of which exists in code, so `transport` stays reserved and value-checked only. Per the keep condition above it is deleted at v1 if RW5 is not scheduled by then; nothing is deleted now by owner direction (ticket 01M9XQJ65K88WZ7AKDAZHVPZ1Y). If RW4 or RW5 is not scheduled by v1, delete the word at that point: a reserved word with a design page and no rule is the state this page ends.
