# Repairs: pages that contradict each other

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here; the owner said yes to D48, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

In each row two design pages say different things, or a page still shows a form that was already ruled out. Every line was read at commit `d115f8a6a39`. Paths are under `docs/design/grimble/` unless they
start with `shared/`. Ticket keys (`N02`, `N03`) are in [02-tickets.md](02-tickets.md).

**How to use it:** most rows need no decision and are done in N02 and N03. Rows 33 to 48 come from the second look (D32 to D48). A row that names a decision (D...) or another
ticket is done there instead, so that each page is only touched once.

**Done on `dev-next` since then** (`ee2882cc14b`, `a639c8dcfd3`): the 15 rows marked *done*. What is left of the rest without a decision:

- Row 13 is done for permissions. `language-v2.md:247-248` and `independent-approval.md:98-99` still ask for two reviewers on `accept FLOW007`, FLOW013 and FLOW015, on `exempt FLOW013`, on a link of
  another mechanism and on `accept VMOD022`, against `l9-l12.md:27`.
- Row 29 is open. Row 31: the code is repaired (N30), the pages still say `eval`.

## Model language (ticket N02)

| # | Where | It says | Make it say |
|---|---|---|---|
| 1 *done* | `LANGUAGE.md:296` | `forbid ATOM`: "adopted" | Removed. The same page calls it refused (`:141`) and planned (`:204`). Keep only `:141`. |
| 2 *done* | `LANGUAGE.md:204` | `forbid ATOM ...`: "planned" | Delete the row (see 1). |
| 3 *done* | `LANGUAGE.md:81`, `:460` | `realizes` is adopted, and "kept on purpose" | `satisfies` only. `:179` already says `realizes` was removed. |
| 4 *done* | `LANGUAGE.md:29` | flow form `A -> B` | `A calls B`, `A reads B`, `A writes B`. |
| 5 | `LANGUAGE.md:64` | flow clauses `label`, `producer`, `consumer` | `sends`, `returns`, `calls only` / `reads only` / `writes only` (D31). |
| 6 | `LANGUAGE.md:67` | claim forms `noflow`, `reach` | `never A flows to B`, `A depends on B`, and the order claims (D06). |
| 7 | `LANGUAGE.md:80`, `:217`, `:460`, `:487` | four rows about `exclusive`, two of them open | One row: `serialized per KEY` (D02). This closes the open decision in `:487`. |
| 8 *done* | `LANGUAGE.md:293`, `:357` | a grant takes `until=` | It does not (`language-v2.md:18`, MDL013). A dated permission is an `accept`. |
| 9 | `distributed-stacks.md:31`, `:136` | `may flag.read("recs_v2") until=...` | `accept CAP001 on homepage for flag.read("recs_v2") ... until=...` (D28). |
| 10 *done* | `LANGUAGE.md:401` | CLAIM006 is `always-refuted`, open | `language-v2.md:413` uses CLAIM006 for something else that is built. Drop this row with `always`. |
| 11 | `language-v2.md:198` | `offers retention = Q` | `offers retention <= Q`: the ruling is on the same page, `:371`. The parser still wants `=` (N05). |
| 12 *done* | `boundaries.md:50`, `:62`, `:63` | boundaries bind to the flow's `label`, `producer`, `consumer` | To what the flow `sends` and `returns`, and to `via`. Those three words are gone. |
| 13 *partly* | `independent-approval.md:100-101`, `language-v2.md:241-249` | approval tiers `dual` and `human`, a price list | `l9-l12.md:27-28`: every approval is `review`. `dual` are only the grants and accepts of `process.spawn`, `code.eval` and an open host, and any permission of a `trusted` node. There is no human tier. |
| 14 | `grmb-lexical.md:181`, `step-properties.md:114-116`, `distributed-stacks.md:297` | three ways to add up latency. In the example of `distributed-stacks.md` the plain sum is 700 ms and passes a limit of 2 s, while the allowed retries take 2.1 s | One sum (D20). |
| 15 | `step-properties.md:245` | the payout example refunds after a timeout | Ask the bank first (D21). `code-proofs.md:417` already names the hole. |
| 16 | `reach-rules.md:33` | what an acceptance test of a requirement must reach | Point to `evidence-strength.md:45` and delete the second definition (D10). |
| 17 | `code-proofs.md:403` | `enforced_by` is refused because it could be confused with `verified_by` | 24 of 24 blind readers kept them apart (D09). A boundary still uses `via`. |

## Rule language (ticket N03)

| # | Where | It says | Make it say |
|---|---|---|---|
| 18 | `shared/grl-v2/04-surface-syntax.md:426` | `for s: Source, k: Sink` | One subject, as the grammar at `:589` says: `for k: Sink forbid exists s: Source where ...` (D15). |
| 19 *done* | `shared/grl-v2/04-surface-syntax.md:429` | `d.declassifies` on a node | A declassify boundary sits on a flow, not on a node. Use the edge, or a field the catalog has. |
| 20 | `shared/grl-v2/04-surface-syntax.md:584-588` | the reserved words leave out `unresolved when`, which `:197` needs | Add `cannot_tell when` in its place (D17, [D65](../../shared/open-points-2026-12/03-language.md#d65)). |
| 21 *done* | `shared/grl-v2/08-migration.md:138-139` | `reads` and `def` keep their meaning | `04-surface-syntax.md:586` removes both: `let` replaces `def`, typed tables replace `reads`. |
| 22 *done* | `shared/grl-v2/03-core.md:378-379` and `shared/grl-spec.md:310` | fixes are `safe` / `review` / `unsafe`, or `machine` / `maybe-incorrect` / `has-placeholders` | One list. Take the first: it is shorter, and `review` is already the word for approval. |
| 23 | `shared/grl-spec.md:578` | an uncertain finding is "capped at Advisory" | There is no Advisory. Results are Error and Unresolved (D17). |
| 24 | `shared/grl-spec.md:1552-1554` and `grmb-selectors-exceptions.md:146-159` | two answers to "which node owns this code?" | One function `owner()`, defined in the second page, used by both languages (D13). |
| 25 *done* | `shared/grl-v2/01-foundations.md:76` | "Fitting's three-valued fixpoint (1991 [unverified])" | Fitting 1985, *A Kripke-Kleene semantics for logic programs*, Journal of Logic Programming 2(4). |
| 26 *done* | `shared/grl-v2/01-foundations.md:133-134` | Coccinelle, doi `10.1145/1352592.1352603 [unverified]` | doi `10.1145/1352592.1352618`. |
| 27 *done* | `shared/grl-v2/02-prior-art.md:85` | Opengrep "from January 2025 [unverified]" | The repository dates from 2024-12-14. |

## The same thing, defined more than once (rows 28 to 32, ticket N02)

| # | What | Where it is defined | Keep |
|---|---|---|---|
| 28 *done* | both sides of a flow disagree about a message | SYS006, FLOW015, FLOW021. The code retired SYS006 (`crates/grimble-bind/src/drift.rs:10`), but `binding-corpus-and-open.md:36`, `:118`, `:174` still build on it | FLOW015 for members, FLOW021 for ends. |
| 29 | "tier" | five meanings: approval, trust, fix, evidence, cost | Keep it for approval. Elsewhere: trust *level*, fix *kind*, evidence *kind*, cost *class*. |
| 30 | a grammar in EBNF | `grmb-grammar-scoping.md`, `grmb-planning-grammar.md`, `language-v3-exploration.md` | One generated page (N05), the others link to it. Stale forms that must not be copied: `ceiling L forbids`, `accept atom=`, `=` in a realization, `waive`, `defer`, `noflow`. |
| 31 | the permission to run text as code | `eval` in `capabilities.md:122`, `LANGUAGE.md:304`, the approval pages (`l9-l12.md:27`, `independent-approval.md:101`, `debt-forms.md:245`), the rule pages CAP001 and MDL013 and `crates/grimble-model/src/check.rs:218`; `code.eval` in `packs/core-effects/atoms.toml:232` and all over the code | `code.eval`, the only one a model can write. Because of the two names the approval rule never fired: N30 fixes that. In `check.rs:218` the old name does no harm, because no `accept` ever covers `code.eval`. |
| 32 *done* | the name of the system | the four files in `design/usecases/` say `system X;` (line 5) and again `system X { ... }` (line 7) | One of them is enough (`grmb-planning-grammar.md:143-149`): the one with the body. |

## From the second look (rows 33 to 48)

| # | Where | It says | Make it say |
|---|---|---|---|
| 33 | `LANGUAGE.md:480-500` (section 10, "Open"), the column "open" in `README.md`, and the lists of open decisions at the end of about 25 pages | a decision is pending | The owner gave every open item to the coordinator, who takes the recommended defaults (`language-v2.md:373`). `evidence-foundations.md:421` and `work-truth.md:281` say so already for their own lists. [09-open-questions.md](09-open-questions.md) has one line for each question (N02). |
| 34 | `LANGUAGE.md:63`, `:223`, `:491`, `distributed-stacks.md` 3.1 | `needs` a guarantee | `expects ordering per KEY` on the step that relies on it (D02, R75). |
| 35 | `grmb-entities.md:92`, `:104`, `:109` | `label Internal;` and `contract NAME;` on a flow | `sends NAME;`, and the label stands on the contract. A flow without a contract says `sends Internal;` (D36, N36). |
| 36 | `LANGUAGE.md:44`, `:302`, `capabilities.md:371-395`, `boundaries.md:206-207`, `grmb-entities.md:156` | the planned `taint` item, and CLAIM005, which looks for names like `KEY` | FLOW025 and FLOW026 on labelled fields (D36, N37). |
| 37 | `LANGUAGE.md:54`, `:76`, `:81-82`, `:181`, `:186`, `:196`, `:198`, `:460`, `:486` | `alias`, `one_of`, `handle`, `chain`, `-!>` and `closed` are adopted, or "kept on purpose" | They go (D45, N45). |
| 38 | `boundaries.md:101`, `:167`, `:333`, `:345` | `port-unmodelled`: a way in that no flow's `consumer` names | PLAN057: a way in that no step names (D32, N32). `consumer` is gone. |
| 39 | `grmb-rules.md:13`, `:114-159` | 24 planned `PLAN` ids and 10 `PM` ids without code | Build, retire or hand over, as R70 to R73 and R84 say. |
| 40 | `binding-corpus-and-open.md:353-360` | exceptions about the model may stand in `exceptions.toml` | Only in the model file (D44). |
| 41 | `callback-bounds.md:26` against `unknown-callee.md:225-227` | what a function value does is charged to the caller; or to the node that wrote it | To the node that wrote it (D43, R48). |
| 42 | `reach-rules.md:11`, `:13` | `[grimble] reach = "off"` is the default | No switch. Each row counts for everybody as soon as its reader is ready (D33, R54). |
| 43 | the rule page of CAP009 | "per `accept` clause"; the code looks at CAP001 and CAP002 only (`crates/grimble-bind/src/caps.rs:5801`) | Every rule, in the code too (D44, N44). |
| 44 | `work-truth.md:141` against `authoring-surface.md:165` | `pages.toml` is the source; or it is a view of items | Neither: the file goes, and a rule finds the pages that nothing needs ([page plan](../../shared/pages-2026-12/README.md#pg1)). Take both sentences out. |
| 45 | `work-truth.md:194-196`, `authoring-surface.md:32-41` and section 4 | new items `page`, `audit`, `finding`, and a clause `open` | None of them. A `page` is a screen, an audit is a file, an open question is a `sorry` (D48, R78). |
| 46 | `grmb-selectors-exceptions.md:384` | a test file that does not exist is silently "planned" | An Error like every other missing place. What is owed is `verified_by sorry` (D41, R40). |
| 47 | `LANGUAGE.md:343` | the notation `unit(kind=function)`: "language or tree notation is a follow-up" | It is how the pages draw the tree of the code model, not a form of the language. That settles FXVK2SD. |
| 48 | `grmb-rules.md:13`, `:197`, `:208` and `docs/design/frob/pm-and-releases.md` section 8 | PM040 and PM047 have no code; PM040 is "an implemented entity whose digest changed" | Both are built (`crates/frob-pm/src/rules/`). PM040 is `sorry-ticket`: a `sorry` whose ticket is missing or closed. The other meaning goes (R84). |
