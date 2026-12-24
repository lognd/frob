# Repairs: pages that contradict each other

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here, none accepted yet | **Audience:** contributor | **Implementation:** planned

In each row two design pages say different things, or a page still shows a form that was already ruled out. Every line was read at commit `d115f8a6a39`. Paths are under `docs/design/grimble/` unless they
start with `shared/`. Ticket keys (`N02`, `N03`) are in [02-tickets.md](02-tickets.md).

**How to use it:** most rows need no decision and are done in N02 and N03. A row that names a decision (D...) or another
ticket is done there instead, so that each page is only touched once.

## Model language (ticket N02)

| # | Where | It says | Make it say |
|---|---|---|---|
| 1 | `LANGUAGE.md:296` | `forbid ATOM`: "adopted" | Removed. The same page calls it refused (`:141`) and planned (`:204`). Keep only `:141`. |
| 2 | `LANGUAGE.md:204` | `forbid ATOM ...`: "planned" | Delete the row (see 1). |
| 3 | `LANGUAGE.md:81`, `:460` | `realizes` is adopted, and "kept on purpose" | `satisfies` only. `:179` already says `realizes` was removed. |
| 4 | `LANGUAGE.md:29` | flow form `A -> B` | `A calls B`, `A reads B`, `A writes B`. |
| 5 | `LANGUAGE.md:64` | flow clauses `label`, `producer`, `consumer` | `sends`, `returns`, `calls only` / `reads only` / `writes only` (D31). |
| 6 | `LANGUAGE.md:67` | claim forms `noflow`, `reach` | `never A flows to B`, `A depends on B`, and the order claims (D06). |
| 7 | `LANGUAGE.md:80`, `:217`, `:460`, `:487` | four rows about `exclusive`, two of them open | One row: `serialized per KEY` (D02). This closes the open decision in `:487`. |
| 8 | `LANGUAGE.md:293`, `:357` | a grant takes `until=` | It does not (`language-v2.md:18`, MDL013). A dated permission is an `accept`. |
| 9 | `distributed-stacks.md:31`, `:136` | `may flag.read("recs_v2") until=...` | `accept CAP001 on homepage for flag.read("recs_v2") ... until=...` (D28). |
| 10 | `LANGUAGE.md:401` | CLAIM006 is `always-refuted`, open | `language-v2.md:413` uses CLAIM006 for something else that is built. Drop this row with `always`. |
| 11 | `language-v2.md:198` | `offers retention = Q` | `offers retention <= Q`: the ruling is on the same page, `:371`. The parser still wants `=` (N05). |
| 12 | `boundaries.md:50`, `:62`, `:63` | boundaries bind to the flow's `label`, `producer`, `consumer` | To what the flow `sends` and `returns`, and to `via`. Those three words are gone. |
| 13 | `independent-approval.md:100-101`, `language-v2.md:241-249` | approval tiers `dual` and `human`, a price list | `l9-l12.md:27-28`: every approval is `review`. `dual` are only the grants and accepts of `process.spawn`, `code.eval` and an open host, and any permission of a `trusted` node. There is no human tier. |
| 14 | `grmb-lexical.md:181`, `step-properties.md:114-116`, `distributed-stacks.md:297` | three ways to add up latency. In the example of `distributed-stacks.md` the plain sum is 700 ms and passes a limit of 2 s, while the allowed retries take 2.1 s | One sum (D20). |
| 15 | `step-properties.md:245` | the payout example refunds after a timeout | Ask the bank first (D21). `code-proofs.md:417` already names the hole. |
| 16 | `reach-rules.md:33` | what an acceptance test of a requirement must reach | Point to `evidence-strength.md:45` and delete the second definition (D10). |
| 17 | `code-proofs.md:403` | `enforced_by` is refused because it could be confused with `verified_by` | 24 of 24 blind readers kept them apart (D09). A boundary still uses `via`. |

## Rule language (ticket N03)

| # | Where | It says | Make it say |
|---|---|---|---|
| 18 | `shared/grl-v2/04-surface-syntax.md:426` | `for s: Source, k: Sink` | One subject, as the grammar at `:589` says: `for k: Sink forbid exists s: Source where ...` (D15). |
| 19 | `shared/grl-v2/04-surface-syntax.md:429` | `d.declassifies` on a node | A declassify boundary sits on a flow, not on a node. Use the edge, or a field the catalog has. |
| 20 | `shared/grl-v2/04-surface-syntax.md:584-588` | the reserved words leave out `unresolved when`, which `:197` needs | Add it (D17). |
| 21 | `shared/grl-v2/08-migration.md:138-139` | `reads` and `def` keep their meaning | `04-surface-syntax.md:586` removes both: `let` replaces `def`, typed tables replace `reads`. |
| 22 | `shared/grl-v2/03-core.md:378-379` and `shared/grl-spec.md:310` | fixes are `safe` / `review` / `unsafe`, or `machine` / `maybe-incorrect` / `has-placeholders` | One list. Take the first: it is shorter, and `review` is already the word for approval. |
| 23 | `shared/grl-spec.md:578` | an uncertain finding is "capped at Advisory" | There is no Advisory. Results are Error and Unresolved (D17). |
| 24 | `shared/grl-spec.md:1552-1554` and `grmb-selectors-exceptions.md:146-159` | two answers to "which node owns this code?" | One function `owner()`, defined in the second page, used by both languages (D13). |
| 25 | `shared/grl-v2/01-foundations.md:76` | "Fitting's three-valued fixpoint (1991 [unverified])" | Fitting 1985, *A Kripke-Kleene semantics for logic programs*, Journal of Logic Programming 2(4). |
| 26 | `shared/grl-v2/01-foundations.md:133-134` | Coccinelle, doi `10.1145/1352592.1352603 [unverified]` | doi `10.1145/1352592.1352618`. |
| 27 | `shared/grl-v2/02-prior-art.md:85` | Opengrep "from January 2025 [unverified]" | The repository dates from 2024-12-14. |

## The same thing, defined more than once (rows 28 to 32, ticket N02)

| # | What | Where it is defined | Keep |
|---|---|---|---|
| 28 | both sides of a flow disagree about a message | SYS006, FLOW015, FLOW021. The code retired SYS006 (`crates/grimble-bind/src/drift.rs:10`), but `binding-corpus-and-open.md:36`, `:118`, `:174` still build on it | FLOW015 for members, FLOW021 for ends. |
| 29 | "tier" | five meanings: approval, trust, fix, evidence, cost | Keep it for approval. Elsewhere: trust *level*, fix *kind*, evidence *kind*, cost *class*. |
| 30 | a grammar in EBNF | `grmb-grammar-scoping.md`, `grmb-planning-grammar.md`, `language-v3-exploration.md` | One generated page (N05), the others link to it. Stale forms that must not be copied: `ceiling L forbids`, `accept atom=`, `=` in a realization, `waive`, `defer`, `noflow`. |
| 31 | the permission to run text as code | `eval` in `capabilities.md:122`, `LANGUAGE.md:304`, the approval pages (`l9-l12.md:27`, `independent-approval.md:101`, `debt-forms.md:245`), the rule pages CAP001 and MDL013 and `crates/grimble-model/src/check.rs:218`; `code.eval` in `packs/core-effects/atoms.toml:232` and all over the code | `code.eval`, the only one a model can write. Because of the two names the approval rule never fired: N30 fixes that. In `check.rs:218` the old name does no harm, because no `accept` ever covers `code.eval`. |
| 32 | the name of the system | the four files in `design/usecases/` say `system X;` (line 5) and again `system X { ... }` (line 7) | One of them is enough (`grmb-planning-grammar.md:143-149`): the one with the body. |
