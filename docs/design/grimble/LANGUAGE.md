# The grimble language: canonical reference

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor, rule author

One purpose: be the one place where a fact of the `.grmb` language is DEFINED. A fact is a keyword, an item head, a clause or key, a default, a debt or evidence form, a rule id, or a rename. Every entry is one line and links to the design page that holds the reasoning. Design pages keep the argument and link back here; they do not define. The index and the rule are in [README.md](README.md); the places that still break the rule are listed in [SOURCE-OF-TRUTH-CHECKLIST.md](SOURCE-OF-TRUTH-CHECKLIST.md).

This page is a skeleton written on 2026-12-15 from the pages as they stood. Nothing here is new: an entry that no page settles is marked `open` with the page to read.

## 0. How to read an entry

| Mark | Means |
|---|---|
| `adopted` | the parser or a rule reads it today. |
| `planned` | decided (an owner ruling, or a "Decisions recorded" section) and not built |
| `open` | proposed with no ruling, or two pages disagree. The Source column names where the decision waits |
| `removed` | decided to leave the language; "(still parsed)" when the parser still reads it |

Litmus column (the Haiku litmus, defined in [code-proofs 12](code-proofs.md)): `B` blind reading, `R` reverse naming, from the single-sample poll of [language-audit 5](language-audit.md) unless "CP" (the earlier poll of code-proofs 12) is written. `-` means not polled. One sample is a signal, not a measurement.

Sources of record until the generated twin exists (checklist, part 3): the keyword lists are `crates/grimble-model/src/keywords.rs`; the built rule ids are the generated pages under `docs/reference/rules/`.

Short names used below: LA language-audit, KR keyword-renames, DF debt-forms, BD boundaries, ES evidence-strength, EF evidence-foundations, SP step-properties, CP code-proofs, CC concurrency, DS distributed-stacks, LK links, RR reach-rules, IA independent-approval, V2 vmodel-v2, CAP capabilities, SE grmb-selectors-exceptions, UC unknown-callee (the `unbounded-effect` page), SR `docs/design/shared/rules.md`, CT [comptime.md](comptime.md), TQ [types-quartzite.md](types-quartzite.md).

## 1. Items and heads

| Head | Layer | Header form | Status | Source |
|---|---|---|---|---|
| `node` | architecture | `node NAME : TRUST` | adopted | [grmb-items 4.1](grmb-items.md) |
| `flow` | architecture | `flow NAME : A calls B` (or `A reads B`, `A writes B`) | adopted | [grmb-items 4.2](grmb-items.md) |
| `contract` | architecture | `contract NAME { shape ...; }` | adopted | [grmb-items 4.3](grmb-items.md) |
| `claim` | architecture | `claim NAME { PROPOSITION; }` | adopted | [grmb-items 4.4](grmb-items.md) |
| `artifact` | architecture | `artifact NAME : LEVEL;` or `artifact NAME : LEVEL { ref "S"; satisfies N; verified_by SEL; }` | adopted (replaces `vmodel`; the level is required) | [grmb-items 4.5](grmb-items.md), [ES 3](evidence-strength.md) |
| `decision` | architecture | `decision NAME { decides REF; supersedes N because="..."; }` | adopted (replaces `vmodel` with `kind decision`; no level) | [grmb-items 4.5](grmb-items.md), [ES 3](evidence-strength.md) |
| `boundary` | architecture | `boundary NAME (endorse or declassify) FLOW : A -> B` | adopted; changes planned (section 6) | [grmb-items 4.6](grmb-items.md), [BD 1](boundaries.md) |
| `pack` | architecture | `pack NAME { ref; version; digest; }` | adopted | [grmb-items 4.6](grmb-items.md) |
| `template` | architecture | matrix-build template | adopted | [grmb-grammar-scoping 4.7](grmb-grammar-scoping.md) |
| `policy` | architecture | `policy NAME { may ...; use NAME; }` | adopted | [grmb-grammar-scoping 4.10](grmb-grammar-scoping.md) |
| `extend`, `use`, `ceiling` | structure | see the item EBNF | adopted | [grmb-grammar-scoping 4.9 to 4.11](grmb-grammar-scoping.md) |
| top-level exception | structure | `accept RULE on REF ...;` | adopted | [SE 7.1](grmb-selectors-exceptions.md) |
| `system`, `actor`, `goal`, `step`, `scenario`, `impl`, `page` | planning | see the planning EBNF | adopted | [grmb-planning-grammar 11.1](grmb-planning-grammar.md) |
| `link` | code binding | `link NAME : MECH { from; to; key; assumed }` | adopted: parse, format, check (LK K2); VMOD023 `unapproved` and `end-not-product`; the other reasons are planned | [LK 4.1](links.md) |
| `double` | code binding | `double NAME { unit; stands_for; verified_by }` | built (L18: item, `for outage`, FLOW017 `signature`, `shape`, `type-unresolved`, `error-invented`, `error-missing`, VMOD021; `for sends\|returns` and the store-double rules wait; EF decision 9) | [EF 6.2](evidence-foundations.md), [SP decisions](step-properties.md) |
| `dimension` | guarantees | `dimension NAME { order or values or quantity; carried }` | planned (deferred: until a rule reads a guarantee dimension, GUAR001; LA asks whether it is grammar at all) | [DS 3.1](distributed-stacks.md) |
| `taint` | capabilities | `taint NAME { source; sink; }` | planned (deferred: until a CAP rule reads a taint item); designed in CAP 9, not parsed; `sanitize` is never added (BD 8) | [CAP 9](capabilities.md) |
| `declare attr` | load-time types | `declare attr K: T [in RANGE];` at the top level | planned (designed, not built: CT slice CT1; ticket 01MBACM33QG0VES6135RPP9RAB) | [CT 3, D13](comptime.md) |
| `interface` | load-time types | `interface NAME [: SUPER, ...] { [optional] attr K: T [in RANGE]; }`; a node opts in with `implements NAME;` | planned (designed, not built: CT2) | [CT 4, D5](comptime.md) |
| `fn` | load-time types | `fn NAME(p: T) -> T = EXPR;`: pure, non-recursive, total | adopted (parse, format, check, evaluate; CT6a) | [CT 2.4, D1, D11](comptime.md) |
| `fail` | load-time types | `fail "MESSAGE" when EXPR;`: an author-written load-time error (EVAL003) | planned (designed, not built: CT7) | [CT 2.4, D10](comptime.md) |

The full item EBNF is in [grmb-grammar-scoping 4.10](grmb-grammar-scoping.md) and [grmb-planning-grammar 11.1](grmb-planning-grammar.md). It is not repeated here.

## 2. Clauses and keys per item

Only the clause name, what it is for and its status. Types and multiplicity are in the linked field table.

| Item | Clause or key | Meaning | Status | Source |
|---|---|---|---|---|
| every entity | `alias`, `renamed_from`, `attr`, `/// doc` | names, user attributes, the doc facet | adopted | [grmb-items 4](grmb-items.md) |
| every entity | `verified_by` | the one evidence clause (section 5) | adopted | [grmb-items 4](grmb-items.md) |
| every entity | `accept` | exception clauses (section 4) | adopted; `defer` and `hotfix` were removed pre-v1 (write `accept`) | [SE 7.1](grmb-selectors-exceptions.md), [DF 5](debt-forms.md) |
| `node` | `: TRUST` | `foreign` < `authenticated` < `trusted`; required | adopted | [grmb-items 4.1](grmb-items.md) |
| `node` | `kind` | `component store queue cache gateway external test`; default `component` | adopted | [grmb-items 4.1](grmb-items.md) |
| `node` | `clearance` | highest label that may rest here; `Public` < `Internal` < `Pii` < `Secret`; default `Secret` | adopted; required with no default (MDL008; a flow into a node with none is read against `Public`) | [grmb-items 4.1](grmb-items.md), [BD 2](boundaries.md) |
| `node` | `owns`, `may`, `use NAME`, `surface`, `config` | owned code; grant; include a policy; intended public API; the files holding the node's own allow rows (L19) | adopted (`surface` is read by SYS014, reserved-words.md RW4) | [grmb-items 4.1](grmb-items.md) |
| `node` | `shared NAME = SEL : DISCIPLINE` | shared state and the discipline every access is checked against | planned (CC decision 2) | [CC 3.1](concurrency.md) |
| `node`, `flow` | `offers`, `config` | a guarantee offered; the committed files that back it | planned (deferred: until GUAR001 exists; the node `config` that GUAR005 reads is unaffected; `offers ATOM via` in section 3 is adopted) | [DS 3.1](distributed-stacks.md) |
| `flow`, step body, `impl`, `scenario` | `needs` | a guarantee required | planned (deferred: until GUAR001 exists) | [DS 3.1](distributed-stacks.md) |
| `flow` | `label` (required), `rate`, `age`, `size`, `producer`, `consumer`, `contract` | data label, quantities, code ends | adopted | [grmb-items 4.2](grmb-items.md) |
| `flow` | `transport` | flow annotation no rule read | `transport`, `growth`, `fanout`, `condition` deleted pre-v1 (no rule read them; MDL000 names the replacement) | [LA 5.1](language-audit.md) |
| `contract` | `shape` (required), `versioning` | the data shape | adopted | [grmb-items 4.3](grmb-items.md) |
| `claim` | `noflow`, `reach`, `never ... uses`, `bound` | the proposition | adopted; `attests` was removed pre-v1 (write `assumed`) | [grmb-items 4.4](grmb-items.md), [DF 4.2](debt-forms.md) |
| `claim` | `proof Ln` | required rung | removed (ES 8 slice 4a): MDL000 says to delete it | [ES 8](evidence-strength.md) |
| `claim` | `assumed` | owner-asserted fact (section 4) | adopted | [grmb-items 4.4](grmb-items.md) |
| `claim` | `always S uses A` | positive counterpart of `never` | deleted pre-v1 (failed the blind poll; no rule reads it; write `never`) | [DS 3.1](distributed-stacks.md), [LA 5.3](language-audit.md) |
| `artifact`, `decision` | `ref`, `satisfies`, `decides`, `supersedes` | row level (artifact head), identity, edges | adopted; `vmodel`, `kind`, `level`, `runnable`, `manual`, `verifies` removed (MDL000, ES 3, 8); `refines`, `allocates`, `blocked_by` deleted (reserved-words.md RW3; refused with MDL000) | [grmb-items 4.5](grmb-items.md), [V2 2.2](vmodel-v2.md) |
| owner of evidence | `critical;` | the obligation needs two kinds of evidence | adopted (ES slice 4b; scope by need, CP 9, planned) | [ES 5](evidence-strength.md), [CP 9](code-proofs.md) |
| `boundary` | see section 6 | | | [BD](boundaries.md) |
| `template` | `excuse ATOM for SEL because=` | the atom does not apply to the selected units | adopted; spelled `exempt` (`excuse` is refused) | [grmb-grammar-scoping 4.7](grmb-grammar-scoping.md) |
| `system` | `on_fault POLICY`, `non_goal` | fault policy; out of scope | adopted; `ambient` is refused with MDL000 naming `on_fault` | [planning-ambient-faults 15.1](planning-ambient-faults.md) |
| `goal` | variants, `one_of [exclusive]`, `requires` | keyed variant sets | adopted | [grmb-planning-grammar 11.4](grmb-planning-grammar.md) |
| `step` | `: [closed or open] { variants }` | outcome set; default `{ ok }`, default `closed` | adopted | [grmb-planning-grammar 11.5](grmb-planning-grammar.md) |
| `step` | `idempotent` | twice equals once | adopted | [grmb-planning-grammar 11.5](grmb-planning-grammar.md) |
| `step` | `atomic`, `compensate S;`, `within Q` | step keywords | planned | [SP 3](step-properties.md), [CP 8](code-proofs.md) |
| `step` | `exclusive` | the read-to-write span is one critical section | planned (CC decision 1); LA asks to rename it: see section 10 | [CC 3.1](concurrency.md) |
| `scenario` | `satisfies`, `fails with`, chain (`->`, `-!>`, `=>`), `handle`, `retry`, `end ok`, `end err(V)` | the behaviour | adopted | [grmb-planning-grammar 11.6](grmb-planning-grammar.md), [planning-semantics](planning-semantics.md) |
| `impl` | realization clauses, `in node`, `on page`, `chain { waypoints }`; the target is `for SCENARIO` or `for *` today | a step bound to code | adopted; chain rules PLAN030 to PLAN034 planned; `impl S for *` is the current form, its planned replacement (step body as the impl, `in scenario NAME` override) is proposed only on branch `design/lang-explore` (language-v3-exploration.md), not decided | [grmb-planning-grammar 11.7](grmb-planning-grammar.md), [planning-binding-and-chains](planning-binding-and-chains.md) |
| `page` | `entry`, `from` | navigation graph | adopted | [grmb-planning-grammar 11.8](grmb-planning-grammar.md) |
| debt key set (D160) | `because=`, `until=`, `ticket=`, `owner=` | one type each, on every debt form | adopted | [SE 7.1](grmb-selectors-exceptions.md) |
| `accept` | `atom=`, `at=` | breadth of a capability exception | adopted | [SE 7.2](grmb-selectors-exceptions.md), [CAP 10](capabilities.md) |
| `accept` | `reason=CODE` | which kind of unknown is vouched for | adopted; `at=` required with it is planned | [EF decision 10](evidence-foundations.md), [DF 4.4](debt-forms.md) |
| `accept` | `atom="unbounded-effect/<cause>"`, cause one of `bounded-candidates`, `opaque-value`, `unvouched-dependency`, `arbitrary-execution` | an effect the analysis cannot bound to named atoms; `arbitrary-execution` (and any `code.eval` use) is never parked by an `accept` (CAP009) | adopted; `unknown-callee` was renamed pre-v1, no alias (MDL013 naming the new spelling); a bare `unbounded-effect` is MDL013 | [UC 0](unknown-callee.md) |
| bridged keys and clauses | `review=`, `title`, `include "path"`, `evidence tests`, `evidence ref` | major-2 spellings, MDL012; deleted at v1 | adopted (deprecated) | [grmb-planning-grammar 11.1](grmb-planning-grammar.md) |

Config defaults that change what a form means: `accept_max_days` 90 (clamp 3650), `[exceptions] hotfix_days` 14, `max_hotfixes_open` 5 ([DF 2](debt-forms.md), SR 10.4); `[exceptions] site_max` 5 is planned ([DF 6.2](debt-forms.md)); `[grimble] default_proof` is removed with `proof` ([ES 8](evidence-strength.md)).

### 2.1 Declared types, interfaces and quantity types (planned)

All rows are designed, not built. Slices CT0 to CT10 are in [CT 11](comptime.md) (ticket 01MBACM33QG0VES6135RPP9RAB) and QZ1 to QZ10 in [TQ 10](types-quartzite.md) (ticket 01MBAEB9VSEAHMJ90SD19J3AR0). The range and quantity rows are TQ's and amend CT D13 and D17.

| Item | Clause or form | Meaning | Status | Source |
|---|---|---|---|---|
| node, `extend node` | `implements NAME;` | the node opts in to an interface, and lists every super as well (D8); at most once (DECL018); written only by the model that owns the node (DECL019) | planned (designed, not built: CT2) | [CT 4, D5, D8](comptime.md) |
| `interface` member | `optional attr K: T;` | a member that may be absent; read only under a `has attr K of n` guard (DECL017); interfaces have no defaults | planned (designed, not built: CT2) | [CT 4, D6](comptime.md) |
| `never` claim | `never A: I rel B: J [where EXPR];`, `never A: I uses ATOM [where EXPR];`, `never A: I depends on REF` | a quantified claim whose variables are bound to an interface; the domain is the implementers; the unbound `where` form is DECL015 with a fix line; `node` is the built-in interface every node implements | adopted for the `rel` form with `where EXPR` (CT3, CT4) and for `uses ATOM` and `depends on REF` (CT5; a `uses` family takes no arguments and no `except via`) | [CT 4, D16](comptime.md) |
| expression | `and`, `or`, `not`, `in [..]`, `has attr K of n`, `attr K of n`, `n is I`, `name of n`, `namespace of n`, `kind of n`, `some`, `no`, `count`, `fn` calls | the total expression language of `where`; reads only declared, node-local facts (D2); never in a permission position (D3, DECL020); a deterministic step budget (D12, EVAL001); a condition of the wrong type is DECL006 and an unguarded read of an optional key is DECL017 | adopted for the terms before `some` (CT4); `fn` calls adopted (CT6a); `in range`, `some`, `no`, `count` and arithmetic planned (CT4 deferred) | [CT 2.4, D1 to D3, D12](comptime.md) |
| type | `bool`, `int`, `number`, `str`, `date`, `flag`, `list<T>`, `key<T>` (parameters only), `node`, `contract`, `flow`, `claim`, a closed string set, an interface name | the declared types; values are checked at load; every key is declared (D4); `key<ord>` accepts any ordered type | planned (designed, not built: CT1); `key<T>` as a `fn` parameter adopted (CT6a) | [CT 3.2, D4, D17](comptime.md), [TQ 6](types-quartzite.md) |
| type | `[U]`, `[U]<KIND>` | a quantity type: a unit in brackets fixes dimension and kind, never scale (`[s]` and `[ms]` are one type); at most one kind word; no representation (`[s]<u32>` is UNIT016); `[1]` is dimensionless | planned (designed, not built: QZ5) | [TQ 4.1, Q3 to Q5](types-quartzite.md) |
| literal | `5ms`, `5MiB`, `99.9%`; compound `100[req/s]`, `5[1]` | glued single unit, bracketed compound; `30 s` is UNIT013 and `grimble fmt --fix` glues it; `100req/s` is UNIT005; the written precision is kept and the value is exact | planned (designed, not built: QZ1) | [TQ 4.2, Q2, Q10](types-quartzite.md) |
| range | `lo..=hi` closed, `lo..hi` half-open (integers only), `..=hi`, `lo..` | in `T in RANGE`; each quantity end carries its unit; a half-open range on a quantity is UNIT014; replaces CT's inclusive `0..8` | planned (designed, not built: QZ4) | [TQ 4.1, Q6](types-quartzite.md) |
| expression | `.value_in(u)`, `.of(n)`, `.to(u)` | three postfix forms for exits and entries, not general method syntax | planned (designed, not built: QZ9) | [TQ 4.3, Q11](types-quartzite.md) |
| comparison | `==`, `!=`, `<`, `<=`, `>`, `>=` on quantities | exact after scaling within one dimension and kind (`1000ms == 1s`); across dimensions or kinds an error, never `false`; the same in GRL | planned (designed, not built: QZ3, QZ10) | [TQ 4.3, Q9, Q16](types-quartzite.md) |
| pack | `std.units.si` | opt-in pack: linear SI units, `Hz`, `baud`, affine `degC` and `K`; log units refused by name (UNIT015) | planned (designed, not built: QZ8) | [TQ Q8](types-quartzite.md) |
| unit table | regolith's schema (`pi`, `offset`, `absolute`, `dim`, `kind_op`), `bit` base, `B = 8 bit` | grimble's unit table adopts regolith's schema exactly, so a regolith fragment loads unchanged | planned (designed, not built: QZ2) | [TQ Q7](types-quartzite.md) |

## 3. Keywords

Classes are those of [grmb-lexical 2.6](grmb-lexical.md): reserved (every position), item head (item position), planning word (inside planning items), marker. The word lists themselves are `KEYWORDS`, `PLANNING_ITEM_WORDS` and `PLANNING_BODY_WORDS` in `keywords.rs`.

### 3.1 Reserved words

<!-- gen:keywords:start -->
Reserved words (53 in `KEYWORDS`, generated; edit `keywords.rs`, not this list): `accept`, `age`, `alias`, `artifact`, `as`, `assumed`, `at`, `attr`, `bound`, `boundary`, `claim`, `clearance`, `contract`, `decides`, `decision`, `declassify`, `digest`, `double`, `endorse`, `evidence`, `exempt`, `extend`, `flow`, `for`, `include`, `kind`, `latency`, `link`, `may`, `module`, `never`, `node`, `of`, `offers`, `on`, `owns`, `pack`, `part`, `policy`, `rate`, `ref`, `renamed_from`, `satisfies`, `shape`, `size`, `supersedes`, `surface`, `template`, `tests`, `use`, `version`, `versioning`, `via`.
<!-- gen:keywords:end -->

| Word | Meaning | Status | Litmus | Rationale |
|---|---|---|---|---|
| `node` | a component and its trust | adopted | B pass | [grmb-items 4.1](grmb-items.md) |
| `kind` | node kind | adopted | - | [grmb-items 4.1](grmb-items.md) |
| `owns` | code the node owns | adopted | R pass | [grmb-items 4.1](grmb-items.md) |
| `clearance` | highest label that may rest on the node | adopted | B pass; R `ceiling` | [BD 2](boundaries.md) |
| `may` | capability grant | adopted | B pass; R `allow` | [CAP 2](capabilities.md) |
| `at` | where the granted call is written | adopted | pass | [CAP 5.1](capabilities.md) |
| `via` | the provider a use must go through; on a boundary (planned), the enforcer | adopted on grants; boundary position planned | B fail on a grant (read as a location); CP: B pass, R weak | [CAP 5.3](capabilities.md), [BD 4](boundaries.md) |
| `offers` | names the sanctioned wrapper for an effect (and, in a distributed stack, a dimension value) | adopted; was `provides` | B weak; R `wrapper` | [CAP 5.3](capabilities.md) |
| `policy`, `use` | a named bundle of grants; include it (also the file include) | adopted | B pass | [grmb-lexical 3.2](grmb-lexical.md) |
| `surface` | intended public API; the allowed surface of every inbound flow that writes no `only` | adopted; read by SYS014 `sys-outside-surface` and FLOW009 | B pass; R `api` | [LA 5.1](language-audit.md) |
| `flow` | a data path between nodes; the data it carries is named by `sends`/`returns` | adopted | B pass | [grmb-items 4.2](grmb-items.md) |
| `label` | the old flow confidentiality word | not a keyword: removed pre-v1; refused with MDL000 naming `sends`/`returns` (`renamed_message`) | - | [language-v2 3.7](language-v2.md) |
| `rate`, `age`, `size`, `latency` | flow quantities and `bound` metrics | adopted | - | [grmb-items 4.2](grmb-items.md) |
| `transport` | flow annotation no rule read | not a keyword: deleted pre-v1 with `growth`, `fanout`, `condition`, `utilization` (reserved-words.md RW1, RW2; ticket 01MAJ03CS6HNK6JBC1NFRGBDSB); refused with MDL000 | B unverifiable | [LA 5.1](language-audit.md) |
| `producer` | the old code end of a flow | not a keyword: removed pre-v1; the ends of a flow are derived from the code (`renamed_message`) | - | [language-v2 3.7](language-v2.md) |
| `consumer` | the old code end of a flow | not a keyword: removed pre-v1; the ends of a flow are derived from the code (`renamed_message`) | - | [language-v2 3.7](language-v2.md) |
| `contract`, `shape`, `versioning` | a data shape | adopted | - | [grmb-items 4.3](grmb-items.md) |
| `claim` | wrapper for one proposition | adopted | - | [grmb-items 4.4](grmb-items.md) |
| `noflow` | the old no-path claim | not a keyword: removed pre-v1; refused with MDL000 naming `never A flows to B` (`renamed_message`) | - | [language-v2 3.7](language-v2.md) |
| `reach` | the old some-path claim | not a keyword: removed pre-v1; refused with MDL000 naming `A flows to B` (`renamed_message`) | - | [language-v2 3.7](language-v2.md) |
| `never` | `never N uses A`: a negative guarantee over code | adopted | pass | [CAP 8.2](capabilities.md) |
| `bound` | a quantity limit; on a claim `bound METRIC TARGET <= Q;`, on a goal leaf `bound METRIC <= Q;` (language v3 row 10: the same claim on every scenario that realizes the goal; UNIT001 to UNIT004 and UNIT007 for the metric and unit, CLAIM001 when the declared path sum exceeds the limit, CLAIM003 when it cannot be decided, including a goal no scenario realizes) | adopted | B pass | [grmb-items 4.4](grmb-items.md) |
| `attests` | an owner's sentence with no proposition | not a keyword: removed pre-v1; refused with MDL000 naming `assumed` (`renamed_word`) | B pass | [DF 4.2](debt-forms.md) |
| `assumed` | a fact outside the tool's view, taken as true | adopted | pass both | [DF 1](debt-forms.md) |
| `proof` | required rung `L1..L5` | removed (MDL000) | B weak | [ES 8](evidence-strength.md) |
| `evidence`, `tests`, `ref` | major-2 evidence spellings | adopted; `evidence` and `tests` removal planned (`ref` stays as identity); `runnable`, `manual`, `level`, `vmodel` removed (MDL000) | - | [ES 3 and 8](evidence-strength.md) |
| `satisfies`, `decides` | a lower row meets a higher one; a decision governs | adopted | pass | [grmb-items 4.5](grmb-items.md) |
| `artifact`, `decision` | V-model item heads (`artifact NAME : LEVEL`, `decision NAME`) | adopted (replace `vmodel`; reserved words, so a name equal to one is MDL000) | pass | [ES 3](evidence-strength.md) |
| `supersedes` | decision edge | adopted; `verifies` removed (MDL000, ES 3) | - | [V2 2.2](vmodel-v2.md) |
| `boundary`, `endorse`, `declassify` | the only legal trust or label change, on one flow | adopted | B pass; R `gate`, `promote` | [BD 1](boundaries.md) |
| `when` | boundary predicate text | not a keyword: removed pre-v1 (N07, ticket 01MB96J9FHX1171H98636V9TEN); refused with MDL000 naming the `///` line above the boundary, and the word is free as a name | B wrong, R fail | [BD 1](boundaries.md) |
| `accept` | a true finding stands until a date | adopted | B pass; R `waiver` | [DF 1](debt-forms.md) |
| `defer` | a finding parked on a ticket | not a keyword: removed pre-v1; refused with MDL000 naming `accept` (`accept ticket=`) | B could not tell it from `hotfix` | [DF 4.2](debt-forms.md) |
| `namespace` | a prefix group for items | not a keyword: removed pre-v1 (N07, ticket 01MAN76VDAR02EM75NCR67PVHD); refused with MDL000, and the word is free as a name. Name the item in full, or nest it in a `system NAME { ... }` | - | [grmb-grammar-scoping 4.9](grmb-grammar-scoping.md) |
| `hotfix` | a quick fix to revisit | not a keyword: removed pre-v1; refused with MDL000 naming `accept` | as `defer` | [DF 4.2](debt-forms.md) |
| `excuse` | template: the atom does not apply | not a keyword: renamed to `exempt` pre-v1, no alias; refused with MDL000 naming `exempt` | R gave `exempt` | [KR 2](keyword-renames.md) |
| `exempt` | this rule or atom does not apply here, permanently | atom form adopted; rule form open (DF 8 item 1) | pass (CP); new forms not polled | [DF 4.1](debt-forms.md) |
| `excuses` | node-level form removed by D75 | not a keyword: removed by D75; refused with MDL000 naming `exempt` | - | [grmb-grammar-scoping 4.8](grmb-grammar-scoping.md) |
| `forbid` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `never uses` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `forbids` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `never uses` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `growth` | flow clause: a rate-of-change claim nothing could measure | not a keyword: deleted pre-v1 (a word survives only if a rule reads it); refused with MDL000 | - | [reserved-words.md](reserved-words.md) |
| `fanout` | flow clause: a receiver count, derived from links | not a keyword: deleted pre-v1 (a word survives only if a rule reads it); refused with MDL000 | - | [reserved-words.md](reserved-words.md) |
| `condition` | flow clause: when the flow runs; outcome edges say it | not a keyword: deleted pre-v1 (a word survives only if a rule reads it); refused with MDL000 | - | [reserved-words.md](reserved-words.md) |
| `utilization` | a `bound` metric that stayed Unresolved by design | not a keyword: deleted pre-v1 (a word survives only if a rule reads it); refused with MDL000 | - | [reserved-words.md](reserved-words.md) |
| `refines` | vmodel verb; same-kind `satisfies` reads as nesting | not a keyword: deleted pre-v1 (a word survives only if a rule reads it); refused with MDL000 | - | [reserved-words.md](reserved-words.md) |
| `allocates` | vmodel verb; `owns` and `satisfies` carry allocation | not a keyword: deleted pre-v1 (a word survives only if a rule reads it); refused with MDL000 | - | [reserved-words.md](reserved-words.md) |
| `blocked_by` | vmodel verb; the ticket `blocked-by` link owns blocking | not a keyword: deleted pre-v1 (a word survives only if a rule reads it); refused with MDL000 | - | [reserved-words.md](reserved-words.md) |
| `exports` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(no word: reachability is derived)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `exposes` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(no word)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `public` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(no word)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `works` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(removed)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `tolerates` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(removed)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `degrades` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(removed)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `deletes` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `erases` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `forgets` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `erases` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `purges` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `erases` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `retention` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(removed)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `deploys` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(removed)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `deployed` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(removed)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `colocated` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(removed)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `same` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(removed)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `waive` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `accept` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `must` | pre-v2 spelling | not a keyword: respelled pre-v1; refused with MDL000 naming `(removed)` (language-v2.md 3.7) | - | [language-v2 3.7](language-v2.md) |
| `template`, `extend` | reusable node shape; add list clauses | adopted | B pass | [grmb-grammar-scoping 4.7, 4.9](grmb-grammar-scoping.md) |
| `pack`, `version`, `digest` | pinned vocabulary pack | adopted | - | [grmb-items 4.6](grmb-items.md) |
| `double` | test fake of a flow | built (L18: `double NAME { unit; stands_for; verified_by ... for outage }`, FLOW017; `for sends\|returns` still refused) | B pass | [EF 6.2](evidence-foundations.md), [language-v2 L18](language-v2.md) |
| `link` | a connection the call graph cannot see | adopted: parse, format, check; VMOD023 `unapproved` and `end-not-product` built; the code-reading reasons, the approve CLI and the inertness of an unapproved link for evidence are not built | B pass | [LK 4](links.md) |
| `module`, `part`, `of`, `as`, `alias`, `renamed_from`, `attr`, `for`, `on` | structure and identity | adopted | - | [grmb-lexical 3](grmb-lexical.md), [grmb-grammar-scoping 5](grmb-grammar-scoping.md) |
| `include` | deprecated file include (MDL012); also a chain element | adopted; the file form is deleted at v1 | - | [grmb-lexical 3.2](grmb-lexical.md) |

### 3.2 Item heads and planning words

| Word | Meaning | Status | Litmus | Rationale |
|---|---|---|---|---|
| `system`, `actor`, `goal`, `step`, `scenario`, `impl`, `page` | planning item heads | adopted | - | [grmb-planning-grammar 11](grmb-planning-grammar.md) |
| `realizes` | a scenario implements a goal | not a keyword: removed pre-v1; refused with MDL000 naming `satisfies` (language-v2.md 3.7) | B pass; R `implements` | [KR 3](keyword-renames.md) |
| `requires` | goal precedence | adopted | B pass | [grmb-planning-grammar 11.4](grmb-planning-grammar.md) |
| `one_of`, `exclusive` (group) | alternatives; at most one | adopted | B pass | [planning-ambient-faults 15.5](planning-ambient-faults.md) |
| `non_goal` | out of scope | adopted | pass | [grmb-planning-grammar 11.2](grmb-planning-grammar.md) |
| `closed`, `open`, `unknown`, `_` | the outcome set is fixed or may grow; the arm for the rest | adopted | B pass | [planning-ambient-faults 15.4](planning-ambient-faults.md) |
| `end`, `ok`, `err` | terminals and the success variant | adopted | - | [grmb-planning-grammar 11.6](grmb-planning-grammar.md) |
| `fails`, `with` | `fails with { ... }`: the scenario's declared error set | adopted | B pass | [planning-semantics](planning-semantics.md) |
| `handle` | arms for collected errors | adopted | B pass | [planning-semantics](planning-semantics.md) |
| `retry`, `max`, `within`, `else` | repeat policy | adopted | B pass | [grmb-planning-grammar 11.1](grmb-planning-grammar.md) |
| `ambient` | default fault policy | not a keyword: renamed to `on_fault` pre-v1, no alias; refused with MDL000 naming `on_fault` | B guessed; R `supervise` | [KR 2](keyword-renames.md) |
| `on_fault` | the fault policy of a system or scenario | adopted | B pass | [KR 2](keyword-renames.md) |
| `escalate` | hand the fault to the enclosing policy | not a keyword: renamed to `propagate` pre-v1, no alias; refused with MDL000 naming `propagate` | B pass, R first choice | [KR 2](keyword-renames.md), [LA 5.2](language-audit.md) |
| `propagate` | hand the fault to the enclosing policy | adopted; kept after a 5-sample re-poll, 4 of 5 (LA 10 F) | CP pass; LA 4 of 5 | [KR 2](keyword-renames.md) |
| `terminate`, `restart` | fault policies | adopted | B: scope unclear | [planning-ambient-faults 15.1](planning-ambient-faults.md) |
| `idempotent` | twice equals once | adopted | pass both | [SP 3.1](step-properties.md) |
| `sorry` | owed, not written | adopted | B roughly; R `pending`, `owed` (kept by D180) | [planning-ambient-faults 15.3](planning-ambient-faults.md), [DF 1](debt-forms.md) |
| `verified_by` | cites evidence | adopted | R `verifies` | [ES 3](evidence-strength.md) |
| `chain`, `entry`, `from`, `in`, `page`, `system` (body) | impl realization and the page graph | adopted | - | [grmb-planning-grammar 11.7, 11.8](grmb-planning-grammar.md) |

Symbols: `->`, `=>` and `-!>` are kept as they are ([KR 1 and 3](keyword-renames.md)). `-!>` failed the blind poll (read as a forbidden transition); LA 10 F asks for a re-poll: open.

### 3.3 Words used by the grammar that are not in the keyword table

| Word | Where | Status | Source |
|---|---|---|---|
| `ceiling`, `forbids` | `ceiling L forbids ATOM, ...;` | adopted (contextual); adding them to the table is open (LA 9 task 8) | [grmb-grammar-scoping 4.11](grmb-grammar-scoping.md) |
| `declare` | `declare attr KEY: TYPE [in RANGE];` declares one attr key with its type (`bool`, `int`, `number`, `str`, `date`, `flag`, a quantity `[unit]`, `list<T>`, `node`, `contract`, `flow`, `claim`, or a set of strings `"a" \| "b"`) and an optional range or set; every `attr KEY` must name a declared key (DECL002), match its type (DECL003) and satisfy its constraint (DECL004); a key is declared once (DECL014). Built in the CT1 slice; interface members, `optional` and `implements` are CT2 | adopted (contextual; top level and inside a system) | [comptime 3 and 11](comptime.md) |
| `interface` | `interface NAME [: SUPER, ...] { [optional] attr KEY: TYPE [in RANGE]; }` declares a set of attr keys a node can implement; a member has no default; a key is declared once (DECL014); supers must exist (MDL006) and not cycle (DECL007). Built in the CT2 slice | adopted (contextual; top level and inside a system) | [comptime 4 and 11](comptime.md) |
| `implements` | `implements I;` in a node or an `extend node`, says the node fulfils interface I: every non-optional member must be set (DECL010), every super listed (DECL016), none twice (DECL018), and only the owning model may say it (DECL019); an interface key on a node that does not implement it is DECL013 | adopted (contextual; top level and inside a system) | [comptime 4 and 11](comptime.md) |
| `optional` | `optional attr KEY: TYPE;` inside an `interface`, a member a node may leave out | adopted (contextual; top level and inside a system) | [comptime 4 and 11](comptime.md) |
| `uses` | `never N uses A` | adopted (contextual); as above | [grmb-items 4.4](grmb-items.md) |
| `outside`, `lang` | contextual markers, not reserved and not in `KEYWORDS`: `outside` is eaten after a `use` path (and `as` mount), `lang` heads the selector predicate `lang(ident)`; both stay valid identifiers elsewhere | adopted (contextual) | [grmb-lexical 2.6](grmb-lexical.md), [grmb-selectors-exceptions](grmb-selectors-exceptions.md) |
| `where` | `never A depends on B where attr K of A <= attr K of B;` (or `flows to`): one claim over every ordered pair of nodes that carry `attr K`, lowered to one `never X depends on Y` member per pair named `C[X, Y]`; `<`, `<=`, `=`, `!=`, `>` and `>=` (`>` and `>=` were refused until comptime.md 11.8; they are the expression form); since CT4 the condition may be any expression (`and`, `or`, `not`, `in`, several keys, `has`, reflection; see the expression row), and one comparison of one key keeps the original shape; MDL009 `where-shape`, `where-not-number`, `where-vacuous`, `where-test-node`; the older spellings `layered by`, `layers`, `tiers`, `A.layer`, `layer(A)` are refused with MDL000 naming this form. Built: parse, format, lowering, the equivalence with hand-written twins, per-member bind and evidence (E1, the `static` item, `verified_by` per member) and the `parent` and `root` finding fields (S1 to S3) and the text fold of a claim's refuted members (one block per root edge) and undecided members (one block per reason), with `--json` listing every member (S4); `accept RULE on C[X, Y] ...` parses, formats and checks (MDL009 `accept-names-member` on the parent, MDL006 for a pair that is no member) and a member removal needs a class `flow` approval with the base members kept in the bind model (S5); **not yet built**: the accept does not silence its member (the exception cover matches by span and a member shares its claim's span, so it stays inert rather than widen to every member), the removed members' CLAIM001 is not re-judged with the base set, and `explain claim` (claim-compaction.md 9, S5 remainder and S6) | adopted (contextual; parse, format, lowering, bind, evidence and the S5 syntax and approval) | [claim-compaction 4](claim-compaction.md) |
| `except` | `forbid ... except` | planned (deferred with `forbid`; the live `never N uses A except via S` is unaffected) | [CAP 2](capabilities.md) |

### 3.4 Words the draft pages add

| Word | Meaning | Status | Litmus | Rationale |
|---|---|---|---|---|
| `atomic` | the step writes all or nothing | planned | pass both | [SP 3.2](step-properties.md) |
| `compensate` | `compensate S;`: S undoes this step | planned | pass both | [SP 3.3](step-properties.md) |
| `within` (step) | a time budget for the step | planned | B pass; R `bounded`, `deadline` | [SP 3.4](step-properties.md) |
| `exclusive` (step) | no overlapping execution of the step | planned (CC decision 1: reuse the word) | LA: B wrong; CP: roughly right | [CC 3](concurrency.md) |
| `shared` | declared shared state with a discipline | planned | pass both (CP: R weak) | [CC 3.1](concurrency.md) |
| `critical` | needs two kinds of evidence | adopted (ES slice 4b) | LA: B wrong ("priority"); CP: pass | [CP 9](code-proofs.md) |
| `artifact`, `decision` | V-model item heads | adopted | B pass (`decides`) | [ES 3](evidence-strength.md) |
| `link`, `from`, `to`, `key` | a connection the tool cannot see | adopted (parse, format, check); VMOD023 unapproved built | weak both (owner's word) | [LK 4](links.md) |
| `double`, `unit`, `stands_for` | a test fake admitted through conformance | built (L18) | B pass; R `fake` | [EF 6.2](evidence-foundations.md) |
| `offers`, `needs`, `config` | guarantees offered and required | open | B pass; R misread | [DS 3](distributed-stacks.md) |
| `dimension`, `order`, `values`, `quantity`, `carried` | a guarantee lattice | open | `carried` B weak | [DS 3.1](distributed-stacks.md) |
| `always` | `always S uses A` | not a keyword: deleted pre-v1; refused with MDL000 naming `never` | B wrong | [DS 3.1](distributed-stacks.md) |
| `declare` | `declare attr K: T;`, a top-level attr declaration | planned (designed, not built: CT1) | forward: 15 of 15 right; head-to-head best 4 of 5 (CT D13) | [CT 9, D13](comptime.md) |
| `interface`, `implements` | required attrs, and opting in | planned (designed, not built: CT2) | head-to-head best (18), 0 misreads (CT D14) | [CT 4, D14](comptime.md) |
| `optional` | an interface member that may be absent | planned (designed, not built: CT2) | - | [CT 4, D6](comptime.md) |
| `fn` | a load-time function | adopted (CT6a) | backward first choice 5 of 5; head-to-head best (CT D11) | [CT D11](comptime.md) |
| `fail`, `when` | `fail "m" when C;` | planned (designed, not built: CT7) | head-to-head best (17 against 10 for `assert`) (CT D10) | [CT D10](comptime.md) |
| `key` | `key<T>`: a parameter that takes an attr name | adopted (CT6a) | head-to-head best (18); `k: attr` misread 5 of 5 (CT 0) | [CT 0, D17](comptime.md) |
| `has` | `has attr K of n`: the guard for an optional or top-level key | planned (designed, not built: CT4) | - | [CT 3.1](comptime.md) |
| `some`, `no`, `count` | quantifiers over the implementers of an interface | planned (designed, not built: CT4) | - | [CT 2.4](comptime.md) |
| `node` (as a type) | the built-in interface every node implements, with no members | planned (designed, not built: CT3) | - | [CT D16](comptime.md) |
| `value_in`, `of`, `to` | postfix quantity forms | planned (designed, not built: QZ9) | `d.value_in(ms)` first 3 of 3 (TQ Q11) | [TQ Q11](types-quartzite.md) |

Near misses for the planned load-time words (each is MDL000 with a fix line; [CT 10.3](comptime.md) and [TQ 7.1](types-quartzite.md)):

| Written | Fix line |
|---|---|
| `comptime`, `comptime fn`, `const fn`, `def` | a load-time function is `fn NAME(p: T) -> T = EXPR;` |
| `assert C else "m"`, `static_assert`, `require`, `ensure` | `fail "m" when not C;` |
| `trait`, `impl`, `class`, `protocol`, `role` | `interface NAME { attr K: T; }`, and `implements NAME;` in the node |
| top-level `attr layer: int;` | `declare attr layer: int;` |
| `k: attr`, `comptime k: key`, `static k: key` | `k: key<int>` |
| `template fence(...)`, `claim fence(k: key) { ... }`, `claim x = fence(layer);` | parametric claims are not in the language (CT D7): write the claim, and share the condition as a `fn` |
| `list[str]` | `list<str>` |
| `attr ships: str = "0.1";` in an interface | interfaces have no defaults (CT D6): `optional attr ships: str;` and a `has` guard where it is read |
| `type hint`, `: Optional[str]`, `str \| None` | `optional attr K: str;` |
| `declare attr delay: s;`, `quantity<s>`, `duration` | `[s]` |
| `value_in(d, ms)` | `d.value_in(ms)` |
| `int<0..=7>` | `int in 0..=7` |

## 4. Debt forms

The decided vocabulary is four words ([DF 1](debt-forms.md); owner ruling D of [LA 10](language-audit.md)). `until=` is the mark of temporary.

| Word | Says | Lifetime | Required keys | Status |
|---|---|---|---|---|
| `sorry` | this is owed and not there | temporary: a release ends it | none (`because`, `until`, `ticket`, `owner` optional) | adopted. The fourth position `verified_by sorry` is planned (EF decision 3) |
| `accept` | this finding is true and stands for now | temporary: a date, a ticket, or both (earlier wins) | `owner`, `because` and one of `until`, `ticket`; `atom=` for CAP001 and CAP002 | adopted. `ticket=` is an exit: live only while the ticket is open, else CAP007 (DF 4.2) |
| `exempt` | this rule or atom does not apply here, by decision | permanent: `until=` and `ticket=` are refused | atom form: `for`, `because`. Rule form: `owner`, `because` | atom form adopted (`excuse` refused). Rule form planned (deferred: until EXC019, EXC020 and the dual gate exist) |
| `assumed` | a fact outside the tool's view is taken as true | until its pin changes, or its date | `owner`, `because`; `until` unless something is pinned | adopted on a claim (`because`, `until`, `owner` required today). Statement form and pin rule planned (DF 4.2; DF 8 item 5 open) |

| Other form | Status | Source |
|---|---|---|
| `defer RULE ticket=` | removed pre-v1 (refused, MDL000): write `accept RULE ticket= owner= until= because=` | [DF 5](debt-forms.md) |
| `hotfix RULE ticket=` | removed pre-v1 (refused, MDL000); `frob land --hotfix` does not use the keyword and still writes a dated accept | [DF 4.2](debt-forms.md) |
| `attests "S" on N` + `assumed` | `attests` removed pre-v1 (refused, MDL000): `assumed "S" on N ...` | [DF 4.2](debt-forms.md) |
| `excuses ATOM` (node) | removed by D75 (refused, MDL000 naming `exempt`) | [grmb-grammar-scoping 4.8](grmb-grammar-scoping.md) |
| `baseline` | never written in `.grmb` (a hand-written one is MDL000); pools live in the ratchet lock | SR 10.2, [SE 7.1](grmb-selectors-exceptions.md) |
| derived `sorry`: a cited test that is skipped or `xfail`, or a lapsed assumption. Suppresses nothing, taints | planned (EF decisions 3, 4) | [EF 7](evidence-foundations.md) |
| vouched unknown: `accept RULE reason=CODE`, an Unresolved finding parked with a live approval | adopted; `at=` required is planned; the alternative `assumed RULE reason=` is open (DF 8 item 3) | [DF 4.4](debt-forms.md) |

What may park what is the table of [DF 4.3](debt-forms.md). Exits for an undecided verdict have one wording, [EF decision 10](evidence-foundations.md). Approval tiers per debt class are in [IA 4](independent-approval.md) and [DF 6](debt-forms.md).

## 5. Evidence forms

| Form | Meaning | Status | Source |
|---|---|---|---|
| `verified_by SEL;` | cites a test for the owner | adopted | [SE 8.3](grmb-selectors-exceptions.md) |
| `verified_by SEL for STEP.VARIANT;` | covers one arm | adopted | [planning-binding-and-chains](planning-binding-and-chains.md) |
| `verified_by SEL for idempotent;` | a repeated-call test for an idempotent step's impl (PLAN006) | adopted | [ES 3](evidence-strength.md) |
| `... for atomic`, `for compensate`, `for within` | obligation targets | planned (deferred: added per target when a rule reads it): ES 3 lists them; EF decision 7 dropped the bespoke evidence shapes; SP keeps them as the fault cases a `double` cites | [ES 3](evidence-strength.md), [EF decisions](evidence-foundations.md) |
| `... for exclusive` | the concurrency obligation | planned | [CC 3.1](concurrency.md) |
| `verified_by manual because=` | manual evidence | removed (ES 8 slice 4a): MDL000, nothing replaces it | [grmb-items 4.5.2](grmb-items.md) |
| `verified_by sorry [for O] ...;` | the test is not written yet | planned (EF decision 3; replaces V2's `planned:` marker) | [EF 3](evidence-foundations.md) |
| `verified_by` in a `boundary` block | the `enforced` obligation | planned (MDL000 today) | [BD 6](boundaries.md) |
| `evidence tests`, `evidence ref` | bridged major-2 spellings, MDL012 | adopted (deprecated) | [grmb-planning-grammar 11.1](grmb-planning-grammar.md) |
| `frob:tests`, `frob:verifies` directives | the code-side reverse link | adopted (`frob:tests`); `frob:verifies ... for=` planned | [V2 4.1](vmodel-v2.md), [ES 3](evidence-strength.md) |
| evidence states | defined once in V2 2.3 (`planned` is the state a written sorry gives) | planned | [V2 2.3](vmodel-v2.md) |
| what makes an item count | reach, level, kind; transit never counts | planned (EF decision 1) | [ES 4](evidence-strength.md), [RR 2](reach-rules.md) |
| reach levels | `unit`, `component`, `subsystem`, `system`, `acceptance` | open: four or five levels (RR 8 item 6; LA 7 row 7) | [RR 2](reach-rules.md) |
| tiers | normal and critical | adopted (ES slice 4b; `verified` for critical is slice 8) | [ES 5 and 6](evidence-strength.md) |
| proof certificate | a complete code-level proof discharges a claim alone, only with a certificate | planned (EF decision 5) | [CP 3](code-proofs.md) |
| runs | a recorded failing or skipped run defeats; passing runs are required only for release | planned (EF decision 6) | [EF](evidence-foundations.md) |
| `link`, `double` | assumptions that evidence may cross, each counted | planned | [LK 6.1](links.md), [EF 6.2](evidence-foundations.md) |

## 6. Boundaries

Per [boundaries.md](boundaries.md), after owner rulings A, B, C and E. Built today is the form of [grmb-items 4.6](grmb-items.md).

| Fact | Status | Source |
|---|---|---|
| Head `boundary NAME (endorse or declassify) FLOW : A -> B` is kept; flow, direction and levels are always written | adopted (ruling A) | [BD 1](boundaries.md) |
| The `///` sentence is required (MDL008 without it) and is a facet of the fingerprint | planned (ruling B) | [BD 6.3](boundaries.md) |
| `when "..."` is removed (MDL000 naming `///`); no `ensures` | built (ruling B, ticket 01MB96J9FHX1171H98636V9TEN) | [BD 1](boundaries.md) |
| The enforcer is checked by entry port, enforcer shapes G1 to G3 | planned (ruling C) | [BD 3](boundaries.md) |
| `via SEL {, SEL}` is written only with zero or several candidates | planned; a written list of several is open (BD 14 item 2) | [BD 4](boundaries.md) |
| Obligations `sealed` (renamed from `routed`, then interim `guarded`, LA 10.1) and `enforced` (litmus pass); `verified_by` is always written; one negative item is owed | planned | [BD 6](boundaries.md) |
| `clearance` is required, no default | built (MDL008, ruling E) | [BD 2](boundaries.md) |
| One sanitizer spelling: the enforcer of a `declassify` boundary. `provides secret.declassify via` is removed; `taint ... sanitize` is never added | planned; the node-local form is deleted (nothing reads it; ticket 01MAJ03CS6HNK6JBC1NFRGBDSB) | [BD 8](boundaries.md) |
| Rules FLOW004 `boundary-bypassed`, FLOW005 `boundary-enforcer-unclear` | planned | [BD 7](boundaries.md) |
| Approval class `boundary` | open (BD 14 item 1) | [BD 10.3](boundaries.md) |

## 7. Capability words

| Word or form | Meaning | Status | Source |
|---|---|---|---|
| `may ATOM[(args)] [at SEL] [via SEL] [profile=] [because= ticket= owner=]`; args are positional strings or named slots `NAME="value"` (7.1) | grant | adopted | [CAP 2](capabilities.md) |
| `at` | the calling symbol the grant is limited to | adopted | [CAP 5.1](capabilities.md) |
| `via`, `provides ATOM via SEL` | sanctioned provider; the use must pass through it | adopted | [CAP 5.3](capabilities.md) |
| `never N uses A` | negative guarantee (CLAIM004) | adopted | [CAP 8.2](capabilities.md) |
| `ceiling L forbids ATOM` | nodes at or below L may not be granted the atom | adopted | [grmb-grammar-scoping 4.11](grmb-grammar-scoping.md) |
| `policy NAME`, `use NAME` | a named bundle of grants | adopted | [CAP 7](capabilities.md) |
| `exempt ATOM at SEL` (formerly `excuse`) | the atom does not apply to the selected units | adopted | [grmb-grammar-scoping 4.7](grmb-grammar-scoping.md) |
| `accept CAP001 atom= [at=]` | capability exception | adopted | [CAP 10](capabilities.md) |
| `taint { source; sink; }`, secret classification | taint | open (partial detectors; item not parsed) | [CAP 9](capabilities.md) |
| profiles (`profile=`, the `test` node kind) | environment profiles | adopted (partial) | [CAP 11](capabilities.md) |
| atoms: `net`, `fs`, `process`, `env`, `clock`, `rng`, `thread`, `unsafe`, `ffi`, `eval`, `deserialize`, `reflect`, `db`, `ipc`, `log`, `secret`, `stdio` | the core vocabulary; slots per atom | adopted (pack data; slot coverage partial) | [CAP 3](capabilities.md), [output-atoms](output-atoms.md) |
| `db.query`, `db.exec`, `db.ddl`, `db.admin` | the `db` sub-atoms, one per operation of a literal SQL statement; `may db` covers all four, `may db.query` does not cover `db.admin`; unreadable SQL is `unbounded-effect/opaque-value` | adopted (Python DB-API, Go, TypeScript/JavaScript and Java JDBC detectors; `table` and `engine` slots, ticket 01MA1314Z8KXX4PBHG5NJSE7JV) | [CAP 3.5.1, 3.5.2](capabilities.md) |
| `store.read`, `store.write` and a store vocabulary | read and write atoms the step keywords need | planned | [SP 2](step-properties.md) |
| capability matrix cells | the view over the binding | adopted | [binding-capability-matrix](binding-capability-matrix.md) |
| unknown fails closed | an undecided capability use gates (CAP008 `cap-undecided`) | planned in the design set; no rule emits CAP008 yet (DF 6.3) | [SP 4](step-properties.md) |

### 7.1 One spelling for a name and its value

Ticket 01M9ZXK665XDC0PHKZ00X4CCPM. Owner decision 2026-12-16: **a name is bound to its value with `=`, everywhere, and the value is quoted.** One rule, no second spelling and no alias:

- **`KEY="value"` on a clause** (after the head, outside parentheses) is a metadata key: `because=`, `ticket=`, `owner=`, `until=`, `reason=`, `profile=`, and the keys of an accept (`accept CAP001 for net.connect at "src/x.rs" reason="..."`).
- **`NAME="value"` inside an atom's parentheses** is an argument slot: `may net.connect(host="api.example.com", port=443)`, `may process.spawn(program="git")`, `may env.read(name="HOME")`, `forbid fs.write except fs.write(tmp="**")`, `never billing uses clock(kind="wall")`. A value is a quoted string, a port number, or the quoted wildcard `"*"`.
- **Inside a selector predicate `=` compares**: `attr(vis = "pub")`.
- A positional string stays valid for an atom's first slot (`may net.connect("api.example.com")` is `host="api.example.com"`). One argument list is all positional or all named, never mixed.
- The separator is defined once, in `crates/grimble-model/src/lex.rs` (`SLOT_SEP`, `slot_text`). The parser, the formatter, every diagnostic and the narrowest-grant suggestion take it from there, so the spelling is one place, not many.
- Every printer prints a net grant as `host="h"` with `port=N` or `port="*"` when it is not 443, never as a bare `"h:N"` and never with a colon.

The slot names, one per slot:

| Atom kind | Slot names |
|---|---|
| `net.connect`, `net.listen` | `host`, `port` |
| `process.spawn` | `program` |
| `env.read`, `env.write` | `name` |
| `fs.read`, `fs.write` | `path` |
| `db.query`, `db.exec`, `db.ddl`, `db.admin` | `table`, `engine` (ticket 01MA1314Z8KXX4PBHG5NJSE7JV; [CAP 3.5.2](capabilities.md)) |

Survey of every place the language names a value (before this change, and now):

| Place | Spelling | Rule |
|---|---|---|
| grant argument slots (`may`, `provides`, `never ... uses`) | design pages used `bin:`, `op:`, `kind:`; the implementation took only positional strings | `NAME="value"` (this change) |
| `forbid ... except ATOM(tmp="**")` | was `tmp:"**"` | `NAME="value"` (changed; the colon is removed) |
| `because=`, `ticket=`, `owner=`, `until=`, `profile=` | `KEY="value"` | key, unchanged |
| `accept RULE atom= at= reason= owner= until= ticket=` | `KEY=VALUE` | key, unchanged |
| `may ... at SEL`, `forbid ... at SEL`, `exempt ... at SEL` | `at SEL` is a keyword, while `accept ... at=` is a key | inconsistent, follow-up 01M9ZY0Y7WWNGPVM6HQFPERYX5 |
| `versioning scheme= current= compat=`, `attr k = v` | `KEY=VALUE` on a clause | key, unchanged |
| selector predicates `attr(vis = "pub")`, `kind(function)` | `=` compares, a bare word names a kind | selector, unchanged |
| TOML config, CLI flags (`--atom X`) | the host syntax (TOML, POSIX) | outside the language |
| U-model notation `unit(kind=function)`, `lit(kind=quantity)` | `=` inside parentheses | already agrees with the slot rule; whether it is language or tree notation is follow-up 01M9ZY102VNEX2474DVFXVK2SD |

Header colons (`node n : trusted`, `flow f : a -> b`) and the path separator `::` are not name-value bindings and are unchanged.

#### Net grants

| Written | Matches |
|---|---|
| `may net.connect("api.example.com")` or `host="api.example.com"` | exactly that host, port 443 only; not `a.api.example.com`, not `example.com` |
| `host="api.example.com", port=8080` | that host, that port |
| `host="api.example.com", port="*"` | that host on every port, and a host seen with no port |
| `host="*.example.com"` | any subdomain at any depth; **not** the bare apex `example.com` |
| `host="example.com", host="*.example.com"` | the apex and every subdomain: repeat the slot (alternatives) |
| `host="example.com", port=80, port=443` | each listed port; a repeated slot is "any of these", different slots multiply |
| `host="*"` | every host and port; explicit, takes no port, and a dated open host is an `accept` (a grant takes no `until=`) |
| `host="127.0.0.1", port="*"` | loopback on a runtime port: `bind("127.0.0.1:0")`, `connect(("127.0.0.1", port))` |

An omitted `port` is 443 (not every port); there is no bare `*`, the open host is written `host="*"`. Matching reads only a statically determined literal. A computed, parameter or otherwise non-literal host or URL stays Unresolved (CAP001) under a narrowed grant: it fails closed, and only an open slot or an `accept` passes it. The observed host is lowercased, one trailing dot is dropped, the host after the last `@` is the host (`https://api.example.com@evil.com/` is `evil.com`), and a host with a backslash, percent escape, `*`, empty label, whitespace or any non-ASCII character is Unresolved, never a match (write an internationalised host as its `xn--` form). A grant host is lowercase ASCII with no scheme, user, path, port, brackets (IPv6 is written bare, `host="::1"`) or trailing dot; the port is only ever the `port` slot (or the positional `host:port` string). `*.` needs two literal labels.

## 8. Rule-id index

The definition of a built rule is its generated page under `docs/reference/rules/` (from the rule declaration). "Owning page" is the one hand-written page that holds the design row. Ids in other families (NEAT, COH, CI, DK, LOG) are grimble code rules and are indexed by [rule-families.md](rule-families.md) and [output-atoms.md](output-atoms.md).

| Ids | Owning page | Status |
|---|---|---|
| MDL000 to MDL034 | [grmb-rules 16.1](grmb-rules.md) | adopted (MDL018 has no generated page: reserved, never raised; retirement planned, DF 5) |
| MDL035 `mdl-planned-landed` | none: a generated page exists and no design row | adopted; owning page open |
| MDL020, MDL021, MDL022 as proposed in CAP 13 | superseded: the ids carry the meanings of grmb-rules 16.1 | - |
| PLAN001 to PLAN010, PLAN012 to PLAN016, PLAN018, PLAN020, PLAN027, PLAN041, PLAN042, PLAN044 | [grmb-rules 16.2](grmb-rules.md) | adopted |
| PLAN011, PLAN021, PLAN022, PLAN030 to PLAN034, PLAN040, PLAN052, PLAN056 to PLAN058 | [grmb-rules 16.2](grmb-rules.md) | planned |
| PLAN050, PLAN051 | [grmb-rules 16.2](grmb-rules.md) | removed before being built ([ES 8](evidence-strength.md)) |
| PLAN017, PLAN024, PLAN025, PLAN043, PLAN053 to PLAN055, PLAN059 retired; PLAN019, PLAN023, PLAN026 reserved | [grmb-rules 16.2](grmb-rules.md) | retired or reserved |
| PLAN060 `plan-partial-effect`, PLAN061 `plan-compensate-shape`, PLAN062 `plan-deadline` | [SP 6](step-properties.md) (widened in CP 8.4, CC 4.2, DS 3.2) | planned |
| PLAN063 | [SP 6](step-properties.md) | planned; slug open (`plan-fact-refuted` or `plan-keyword-refuted`) |
| PLAN064 `plan-repeat-in-code`, PLAN065 `plan-keyword-unneeded`, PLAN069 `plan-duplicate-arm-writes` | [CP 8.4](code-proofs.md) | planned |
| PLAN066 `plan-check-then-act`, PLAN067 `plan-exclusive-shape`, PLAN068 `plan-overlapping-repeat` | [CC 4.2](concurrency.md) | planned |
| PLAN070 `plan-check-unit-unclear` | [CP 8.4](code-proofs.md) | not created: it is FLOW005 ([BD 13](boundaries.md)) |
| SYS001 to SYS013 | [binding-rules](binding-rules.md) | adopted |
| GUAR005 | [design-guarantees](design-guarantees.md) 9 | partial (`infra-graph-mismatch` over SQL `GRANT` rows in the files a node's `config` names: `permits-undeclared`, `verb-wider`, `wildcard`, `denies-declared`; `config-opaque` is a required Unresolved; `shared-identity` and other formats not built; language-v2 L19) |
| FLOW021 | [flows-v2](flows-v2.md) 5.5 | partial (`flow-seam-drift` over signature digests in `[[seam_pin]]`, pinned by `grimble ack flow/NAME`; Contract-facet digests, per-end owner acks and languages other than Rust and Python not built; language-v2 L20, ticket 01MAD3ZRHRYJNSXF54DKB870B6) |
| SYS014 | [flows-v2](flows-v2.md) 5.1 | implemented (`sys-outside-surface`: a crossing edge outside the allowed surface, route line first; language-v2 L5) |
| FLOW008 | [flows-v2](flows-v2.md) 5.1 | implemented for the `surface`, `budget`, `outage` and `ships` kinds (an unused `only` operand; a budget above the measure; a stale `all but` entry; a `ships with` no flow joins, Unresolved when the joining flow is not decided wire; Error until the warning level exists) |
| FLOW012 `flow-critical-unclaimed` | [design-guarantees](design-guarantees.md) 6, [language-v2](language-v2.md) L12 | implemented; the `survives` claims it asks for read Rust error facts from the code (a closed `E` decides the variant set, anything else is undecided and CLAIM003), and weakening a claim (a wider `all but` list, a shorter `survives` list, a deleted claim) is class `flow` review approval, subject `claim:NAME`, through `grimble approve flows`; Python and TypeScript facts open |
| FLOW013 `flow-rest-unanswered` | [design-guarantees](design-guarantees.md) 7, [language-v2](language-v2.md) L15 | implemented for `no-erasure` (once per model: `Pii` rests at a `store`, `queue`, `cache` or `external` node and no scenario writes `erases Pii everywhere within Q;`), `no-delete` and `external-unacknowledged` (per resting node of an erased label); a `declassify` boundary on the flow removes the node from the closure; an owed label to an unresolved end is a required Unresolved; `grimble explain rest LABEL` prints the closure. The `erased` answer is read from SQL: a Must `DELETE` or `TRUNCATE` of the table named like the node, in a unit that a Must-bound impl of a step the erasing scenario uses reaches over Must calls (L16, ticket 01MACRJ7C10GMSW16V2DVHQGQF); a delete in an unbound unit does not answer, and an open summary (unresolved or May call, May delete) is a required Unresolved. The `held` answer is `exempt FLOW013 owner= because=` in the node or `on` it (ticket 01MA7EE2T7SXFP40FYB4CKTWQG); `offers retention = Q;` and `offers retention(backup) = Q;` are compared with the erasing window: within it is a required Unresolved until config backs the offer (GUAR003, DS D5), past it is `queue-replays` (a `queue`), `backup-outlives` (the backup) or `no-delete`; a node with an `fs.write` or `log` grant keeps and is `unmodelled-sink`. Otherwise the exit is an approved `accept`: non-SQL deletes and the `store` slot wait for later slices, an external `assumed` acknowledgement is not built, PLAN065 and PLAN016 for `erases` are not built |
| FLOW014 | [design-guarantees](design-guarantees.md) 8 | implemented for flows whose object is a `store`, `queue`, `cache` or `external` node (`no-contract`, `no-compat`, `persisted-needs-backward`); a flow between two nodes that own code waits for the data-class link fact and is not judged (language-v2 L13) |
| FLOW016 | [design-guarantees](design-guarantees.md) 8 | implemented as a required Unresolved per `ships with` pair; the config reader (DS D5) and `accept FLOW016 reason=config-opaque` are not built (language-v2 L13) |
| FLOW009 | [flows-v2](flows-v2.md) 5.1 | implemented (`flow-surface-missing`) |
| `only SEL {, SEL}` (flow clause) | [flows-v2](flows-v2.md) 3.1 | implemented, selector form and slot form `only (slot=V)`; the slot form names the part of a codeless object a flow's grants may reach, and a flow grant outside it is MDL008. SYS014/CAP001 do not yet enforce slot operands against code uses |
| `may ATOM(...)` inside a flow | [flows-v2](flows-v2.md) 3.1, [cohesion](cohesion.md) R2 | implemented (L10); the grant is the subject node's grant, tagged with the flow, and a flow judged absent by L9 grants nothing. `may ... via` stays refused as not built (L10); `only (slot=value)` and the node `key "..."` clause are built (FLOW019 matches a slot value against a node's `key`) |
| FLOW011 `flow-data-against-verb` | [language-v2](language-v2.md) L10/L14 | implemented (L10 and L14): reasons `op-against-verb` (a `reads` flow with a state-changing grant, a `writes` flow with only read grants; an atom no registry names is Unresolved), `returns-data` and `contract-wrong-side` (from the signatures of the crossing callees, Rust and Python; an unresolved signature is Unresolved). Reason (c) `async-returns-nothing` is built from the callee's own `async` keyword (Rust, Python, TypeScript) for `reads` flows; a `calls` flow waits for link facts |
| FLOW010 `flow-mediator-leak` | [flows-v2](flows-v2.md) 5.2, [language-v2](language-v2.md) L14 | implemented for Rust and Python signatures: a public unit of the `surface` of a mediator of `A depends on B only via C` takes or returns a type `B` owns, or returns a `C` type with a public field of one; a type that cannot be placed is a required Unresolved. TypeScript and other languages are not read (their surface is Unresolved) |
| FLOW019 `grant-off-flow` | [language-v2](language-v2.md) X2 | implemented: a node-level `may` whose `program`, `host` or `table` slot names a declared node; a wildcard that could name one is Unresolved. Fires on this repository's own `may process.spawn` until moved onto flows |
| FLOW020 `offer-outside-surface` | [language-v2](language-v2.md) X3 | implemented: `offers ATOM via U` with `U` outside the node's `surface`; a pattern `U` that may reach outside is Unresolved |
| SYS015, SYS016 | [grmb-rules 16.3](grmb-rules.md) | adopted |
| AMB001, AMB003, AMB004, AMB005, AMB007, AMB008, AMB009 (AMB002, AMB006 retired) | [grmb-rules 16.4](grmb-rules.md) | adopted |
| FLOW001 `flow-label-closure`, FLOW002 `flow-unendorsed`, FLOW003 `flow-no-rate` | none: generated pages only; described in [LA 1](language-audit.md) | adopted; owning page open |
| FLOW004, FLOW005 | [BD 7](boundaries.md) | planned |
| CLAIM001 `claim-refuted`, CLAIM003 `claim-unresolved`, CLAIM004 `claim-never-refuted`, CLAIM005 `taint-secret-env` | [grmb-items 4.4](grmb-items.md) (prose, no table) | adopted |
| CAP001, CAP002, CAP005, CAP007 | [CAP 13](capabilities.md) | adopted |
| CAP004 `cap-excuse-masks-use` | [grmb-grammar-scoping 4.7](grmb-grammar-scoping.md) | adopted |
| CAP006 | built as `cap-grant-exceeds-ceiling`; CAP 13 gives it another meaning | adopted; the design row is wrong (checklist) |
| CAP009 `cap-accept-unused` | none: generated page only | adopted; owning page open |
| CAP008 `cap-undecided` | [SP 6](step-properties.md) | planned |
| CAP003 | [CAP 13](capabilities.md) | retired |
| VMOD001, VMOD002 | [V2 2.4](vmodel-v2.md) | adopted |
| VMOD014 `evidence-not-evidence` | [ES 7](evidence-strength.md) | adopted |
| VMOD004 to VMOD013 | [V2 2.4](vmodel-v2.md) | planned |
| VMOD018 `evidence-does-not-reach` | [RR 2](reach-rules.md) | adopted (slice 6a: component reach only, behind `[grimble] reach = "component"`; slice 6 patch forms built: a mocked unit is decided no with reason `mocked`, a computed or unresolved patch target is Unresolved with reason `patch-opaque`) |
| VMOD019 `waiver-expired` | [V2 2.4](vmodel-v2.md) | retired before being built ([ES 8](evidence-strength.md)) |
| VMOD021 `insufficient-evidence` | [ES 7](evidence-strength.md) | adopted (slice 4b: planning owners and boundaries; claims, artifacts, flows and contracts not read yet) |
| VMOD022, VMOD023 | [LK 4.2](links.md), [EF 4](evidence-foundations.md) | VMOD023 partial (unapproved, end-not-product; the other reasons, the approve CLI and evidence inertness are not built); VMOD022 planned |
| VMOD003, VMOD015 to VMOD017 not allocated; VMOD020 "taken" per ES 7 | [V2 2.4](vmodel-v2.md) | open: no design row found for VMOD020 |
| RACE001 to RACE008 | [CC 4.2](concurrency.md) | planned |
| GUAR001 to GUAR004 | [DS 3.2](distributed-stacks.md) | open (DS 7) |
| EXC001 to EXC017 | SR 10.6 (frob owns the family) | EXC001, 003, 005, 007, 014, 016, 017 adopted; the rest planned |
| EXC018 | `docs/audits/rules-gate-decision-2026-12.md`, per DF 5 | open: not checked here |
| EXC019, EXC020; retirement of EXC006, EXC010, EXC012 | [DF 5 and 6](debt-forms.md) | planned (tied to DF 8 item 1) |
| PM037 to PM039 | [grmb-rules 16.5](grmb-rules.md) | adopted |
| PM040, PM041, PM043, PM046, PM047, PM049 | [grmb-rules 16.5](grmb-rules.md) | planned |
| PM048 | [grmb-rules 16.5](grmb-rules.md) | removed before being built ([ES 8](evidence-strength.md)) |
| PM051 `critical-not-verified` | [ES 7](evidence-strength.md) | planned |
| DECL001 to DECL020 (`name-unknown`, `attr-undeclared`, `attr-type`, `attr-constraint`, `fn-arity`, `expr-type`, `cycle`, `not-hermetic`, `bound-unsatisfied`, `member-missing`, `name-ambiguous`, `name-shadows`, `attr-outside-interface`, `attr-declared-twice`, `variable-unbound`, `super-unlisted`, `optional-unguarded`, `implements-twice`, `implements-foreign`, `computed-permission`) | [CT 6.1](comptime.md) | planned (designed, not built; codes allocated and the renderer built by CT0; D9: found before evaluation, against declarations) |
| EVAL001 `budget`, EVAL002 `arithmetic`, EVAL003 `fail` | [CT 6.1](comptime.md) | planned (designed, not built; D9: found during evaluation) |
| UNIT001 to UNIT008 | [TQ 7.1](types-quartzite.md) | adopted; UNIT002 message revised, UNIT005 widened to every bare compound, UNIT006 renamed `unit-absolute-in-delta-position` and extended to arithmetic (planned: QZ1, QZ7); UNIT009 `unit-interval-as-number` reserved ([UL](units-from-lithos.md)) |
| UNIT010 `unit-conversion-missing`, UNIT011 `unit-kind-mismatch`, UNIT012 `unit-prefix-case-confusable`, UNIT013 `unit-detached`, UNIT014 `unit-interval-half-open`, UNIT015 `unit-log-not-built`, UNIT016 `unit-representation` | [TQ 7.1](types-quartzite.md) | planned (designed, not built; QZ6, QZ7, QZ4, QZ1, QZ8, QZ5; errors, none waivable by `accept`; each rule page carries a `lithos: <code> <slug>` line, Q15) |

Severity: every implemented rule reports Error or Unresolved (SR 6.1.1); the Severity columns of grmb-rules are the earlier targets.

## 9. Renames

Pre-v1 there are no aliases: the old word is MDL000 and the message names the new one ([KR 1](keyword-renames.md)). Rule ids and slugs do not change with a word.

| Old | New | Status | Source |
|---|---|---|---|
| `ambient POLICY` | `on_fault POLICY` | adopted | [KR 2](keyword-renames.md) |
| `escalate` | `propagate` | adopted; re-poll done, 4 of 5 for `propagate` (LA 10 F) | [KR 2](keyword-renames.md) |
| `excuse ATOM for SEL` | `exempt ATOM at SEL` | adopted | [KR 2](keyword-renames.md) |
| `excuses ATOM` (node) | deleted: a template `exempt`, or a `may` grant | planned | [DF 5](debt-forms.md) |
| `defer RULE ticket=` | `accept RULE ticket= owner= until= because=` | done (removed pre-v1, MDL000 names `accept`) | [DF 5](debt-forms.md) |
| `hotfix RULE ticket=` | the same `accept`, written by `frob land --hotfix` | deleted (the keyword; the flag stays) | [DF 5](debt-forms.md) |
| `attests "S" on N;` + `assumed ...;` | `assumed "S" on N because= owner= until=;` | planned | [DF 5](debt-forms.md) |
| `when "TEXT"` on a boundary | the `///` sentence above the boundary | built (ruling B, ticket 01MB96J9FHX1171H98636V9TEN) | [BD 1](boundaries.md) |
| `provides secret.declassify via SEL` | a `declassify` boundary with `via SEL` | planned | [BD 8](boundaries.md) |
| `vmodel NAME { kind K; level L; }` | `artifact NAME : LEVEL`, `decision NAME` | adopted (MDL000 names the new form) | [ES 3](evidence-strength.md) |
| `proof L1..L5`, `[grimble] default_proof` | the two tiers, normal and critical | removed (4a); the tiers are planned | [ES 8](evidence-strength.md) |
| `verified_by manual because=` | nothing | removed (4a) | [ES 8](evidence-strength.md) |
| `planned:` marker (V2) | `verified_by sorry` | planned (EF decision 3) | [V2 3.4](vmodel-v2.md) |
| `waive` (V2 3.4; v1) | `accept` | planned for V2; done for v1 | [ES 8](evidence-strength.md), [SE 7](grmb-selectors-exceptions.md) |
| `reach explicit` (RR 4.2) | the `link` item | adopted (parse, format, check; VMOD023 `unapproved`, `end-not-product`) | [LK](links.md) |
| `[evidence.store_double.NAME]`, `[evidence] store_doubles` | the `double` item | adopted (L18); the store-double rules are planned (EF decision 9) | [EF 6.2](evidence-foundations.md) |
| reason `store-double` | `double-undeclared`, `double-unverified` | planned | [SP decisions](step-properties.md) |
| "attester", "ack" for approval | independent approval at a tier | planned | [IA](independent-approval.md) |
| PLAN065 `plan-fact-unneeded` | `plan-keyword-unneeded` | planned | [CP 12](code-proofs.md) |
| PLAN063 `plan-fact-refuted` | `plan-keyword-refuted` | open (proposed to SP) | [CP 12](code-proofs.md) |
| PLAN070; PLAN063 reason `boundary-bypassed` | FLOW005; FLOW004 | planned | [BD 13](boundaries.md) |
| `--json` `template_excuses` | `exemptions` | planned | [DF 5](debt-forms.md) |
| `review=` | `until=` | adopted (bridged, MDL012; deleted at v1) | [grmb-planning-grammar 11.1](grmb-planning-grammar.md) |
| `include "path"`; `title "t";`; `evidence tests`, `evidence ref`; `step S -> { }`; arm `p -> c`; `requires page P;`; actor `node N;`; `goal P as K { }` | `use`; a `///` line; `verified_by`; `step S : { }`; `p => c`; `on page P;`; `in node N;`; `attr dimension = K` | adopted (the closed bridge list, MDL012) | [grmb-planning-grammar 11.1](grmb-planning-grammar.md) |
| planning ERR002, ERR003, ERR005 | PLAN041, PLAN042, PLAN044 | adopted (D165) | [grmb-rules 16.2](grmb-rules.md) |

Kept on purpose: `-!>`, `satisfies` (`realizes` was removed), `idempotent`, `requires`, `verified_by`, `closed`, `open`, `never`, `sorry`, `terminate` ([KR 3](keyword-renames.md)); `exclusive` for the step keyword (CC decision 1); `critical`, `via`, `link`, `shared`, `within` ([CP 12](code-proofs.md)).

## 10. Decided and open

### Decided

| Topic | Decision | Where recorded |
|---|---|---|
| Boundary head, predicate, enforcer check, clearance | rulings A, B, C, E | [BD](boundaries.md) header table |
| Debt forms | ruling D: consolidate, and keep permanent and temporary distinct | [DF](debt-forms.md) header, DF 1 |
| Transit, links, planned evidence, derived sorry, proofs, runs, bespoke shapes, formalisation, doubles, undecided exits | EF decisions 1 to 10 | [EF decisions](evidence-foundations.md) |
| Link placement, cost, approval, pin, `other` | LK decisions 1 to 4, 6, 7 | [LK decisions](links.md) |
| Concurrency | all seven, by the coordinator under owner delegation | [CC decisions](concurrency.md) |
| Store doubles; exits for an undecided verdict | as EF | [SP decisions](step-properties.md) |
| Approval direction; agent-written `accept`; single-member override | IA amendments to items 2 and 3 | [IA decisions](independent-approval.md) |
| Class B downgrades, unknown external callee, `restart` joins the repeated set, critical by need, check unit | CP 13, "Answered by the owner" | [CP 13](code-proofs.md) |
| `proof` deleted, derived-critical list, static levels, `artifact` and `decision` replace `vmodel` | ES 11 "decided and folded in" | [ES 11](evidence-strength.md) |
| The three keyword renames | adopted | [KR 2](keyword-renames.md) |
| V2 questions 1 to 13 | taken by the decider; the owner may overturn | [V2 12](vmodel-v2.md) |
| Load-time evaluation, declared attr types and interfaces | D1 to D18 (table below) | [CT 0, 9](comptime.md) |
| Quartzite alignment of the type system | Q1 to Q16 (table below) | [TQ 9](types-quartzite.md) |

Decisions of [comptime.md](comptime.md) (D1 to D18), all planned and not built; D13 and D17 are amended by [types-quartzite.md](types-quartzite.md) (ranges are `..=`; quantity literals and one kind word):

| # | Decision |
|---|---|
| D1 | a small total expression language, not Zig's whole comptime |
| D2 | load-time code reads only declared, node-local facts (names, kinds, attrs, interface membership), never flows or code facts |
| D3 | computed results appear only where they can add obligations, never in a permission position (`may`, `owns`, `surface`, flow heads, trust, `clearance`, debt forms, `boundary`, `link`, `only`) |
| D4 | every attr key is declared, and an undeclared key is an error |
| D5 | interfaces are nominal: a node writes `implements I;`; a key an interface declares may be set only by its implementers |
| D6 | interfaces have no defaults; a member that may be absent is `optional attr ...` and is read only under a `has` guard |
| D7 | no parametric claims in v1: a `fn` returns a value, and claims stay literal |
| D8 | a node lists every interface it implements, supers included |
| D9 | two new rule families: DECL (found before evaluation, against declarations) and EVAL (found during evaluation) |
| D10 | the author's error is `fail "message" when CONDITION;` |
| D11 | the function keyword is `fn` |
| D12 | a deterministic step budget (1,000,000 steps per load by default, `[grimble] eval_steps`); running out is EVAL001 |
| D13 | a top-level declaration is `declare attr K: T;`; an interface member is `attr K: T;` |
| D14 | the words are `interface` and `implements` (not `trait` and `impl`) |
| D15 | errors and docs say "declared type", never "type hint" |
| D16 | a quantified claim's variables are bound to an interface (`A: crate_node`); the unbound `where` form of CC is refused with a fix line |
| D17 | type syntax follows GRL: `list<T>`, `key<T>`; a quantity type is written by a unit in brackets (`[s]`) |
| D18 | a DECL or EVAL error blocks only the items that depend on the broken one, and each blocked item is reported once as "not checked"; there are no cascades and no silent passes |

Decisions of [types-quartzite.md](types-quartzite.md) (Q1 to Q16), all planned and not built:

| # | Decision |
|---|---|
| Q1 | both, at different levels: `[U]` is a primitive type former; unit names are table rows, and the lexer reads `NUMBER UNIT` with no table, so a new unit never touches the grammar |
| Q2 | glued literals, and every compound bracketed (`30s`, `100[req/s]`); a spaced `30 s` is UNIT013 |
| Q3 | `[s]` always |
| Q4 | no representation; `[s]<u32>` is UNIT016 |
| Q5 | at most one kind word, `[K]<delta>`, as quartzite writes `K<delta>` |
| Q6 | quartzite's range operators inside grimble's `in` clause; a half-open range on a quantity is an error (UNIT014) |
| Q7 | regolith's schema exactly; `bit` becomes a base and `B` is `8 bit`, with prefixes `si,binary` |
| Q8 | an opt-in `std.units.si` pack; log units are refused by name (UNIT015), and `pi` rows are refused at load |
| Q9 | exact after scaling within one dimension and kind; an error across dimensions or kinds |
| Q10 | keep the lexeme, and let the value be exact |
| Q11 | `.value_in(u)`, `.of(n)` and `.to(u)` as three postfix forms, not general method syntax |
| Q12 | no user type parameters in v1; `key<ord>` covers the one known need without a dimension variable |
| Q13 | dimensionless values as in TQ section 5 |
| Q14 | kind from position: adopt |
| Q15 | keep UNITnnn, and add `lithos: <code> <slug>` to every rule page |
| Q16 | exact, typed, in both languages (where-claims and GRL) |

### Open

| Topic | Question | Where it waits |
|---|---|---|
| Rule-form `exempt`; `hotfix`; vouched unknown as `accept` or `assumed`; event lifetimes; `assumed` date; code-side directives | DF 8 items 1 to 6 | [DF 8](debt-forms.md) |
| Boundary approval, several enforcers, node-local sanitizer, undecided port, several candidates, shared-library enforcer | BD 14 items 1 to 6 | [BD 14](boundaries.md) |
| `routed` renamed to `sealed` (owner, 2026-12-15, castle imagery; `guarded` was interim because "guard" overlapped port/enforcer and concurrency.md `guarded_by`; earlier candidates `mediated`, `covered`); `propagate` and `-!>` settled, kept | LA 10 F, 10.1 | [LA 10](language-audit.md) |
| The step word `exclusive` | CC decided "reuse"; LA 5.3 and LA 9 task 7 say rename (`serial`, `isolated`) | [CC decisions](concurrency.md), [LA 5.3](language-audit.md) |
| Critical across a declared link | LK decision 5 (B, with A as a guarded escape hatch; decided 2026-12-16) | [LK decisions](links.md) |
| Derived compensation, `timeout` for every network step, timeout on a non-atomic write, the pivot, critical through `include`, `verifier` rows | CP 13 remaining 1 to 6 | [CP 13](code-proofs.md) |
| The words `artifact` and `decision` | ES 11 item 1 | [ES 11](evidence-strength.md) |
| `dimension`, `offers`, `needs`, `always`; critical offers; GUAR004 placement; `rf` | DS 7 items 1 to 9 | [DS 7](distributed-stacks.md) |
| Grant tier default, where approval rows live, the release audit, rule names | IA 11 items 1, 4, 5, 6 | [IA 11](independent-approval.md) |
| Acceptance setup calls, `explain reach` form, `unit` as a named level | RR 8 items 3, 5, 6 | [RR 8](reach-rules.md) |
| Run record, release scope, authored `implemented`, baseline file | V2 12 items 14 to 17 | [V2 12](vmodel-v2.md) |
| SP's own open decisions (other than doubles) | SP 10 | [SP 10](step-properties.md) |
| Unread words (`surface` is read by SYS014; `transport` deleted 01MAJ03CS6HNK6JBC1NFRGBDSB); `forbid` and the contextual words missing from the table | LA 9 tasks 3 and 8; per-word verdicts in [reserved-words.md](reserved-words.md) | [LA 9](language-audit.md) |
| PLAN063 slug; owning page for FLOW001 to FLOW003, CAP009, MDL035; VMOD020 | section 8 | [SOURCE-OF-TRUTH-CHECKLIST.md](SOURCE-OF-TRUTH-CHECKLIST.md) |
| Comptime open questions 1 to 8: positive quantified claims; type-syntax polls (`list<T>`, `[s]`); `fn` in GRL; `key<ord>`; interface defaults; the `attr k` prefix parameter; interfaces on flows and contracts; range inclusivity in GRL | CT 13 (questions 2 and 8 are answered by TQ; question 4 is unchanged) | [CT 13](comptime.md) |
| Quartzite 1.0 reference; dimension generics; the word "unit" in GRL and grimble; log units (UNIT015); the spaced-literal lithos code | TQ 11 items 1 to 5 | [TQ 11](types-quartzite.md) |
