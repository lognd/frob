# The .grmb language: rule tables and graph JSON

> **Status:** draft | **Owner:** grimble | **Decisions:** D6, D58, D65, D70-D74, D77, D124-D133, D139-D207 | **Audience:** rule author | **Implementation:** implemented

One purpose: the normative rule tables of the language (no rule is defined elsewhere) and the machine outputs. The generated rule pages are derived from the Rule derive.

Split from [grmb-spec.md](grmb-spec.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "grmb-spec.md N" names the section below. Other sections: see the [index in grmb-spec.md](grmb-spec.md#contents).

## 16. Rules

All rule tables of the language are here and nowhere else in the design set; the generated rule pages (`grimble explain`, docs/reference/rules/) are derived from the `Rule` derive. Prose elsewhere names the id where the semantics is defined.

Implementation status: these ids named in the tables below have no code in any crate (planned, or retired where a row says so; PLAN043 is retired): PLAN017, PLAN019, PLAN021-PLAN026, PLAN030-PLAN034, PLAN040, PLAN050-PLAN056, PLAN058, PLAN059, PLAN099, PM040-PM049, and the DECL001-DECL020 and EVAL001 of 16.6. Every other id has code. The kernel V-model closure implements VMOD001 and VMOD002 only.


### 16.1 MDL: well-formedness (grimble-model)

`grimble check` runs these on the model itself, before and independent of
any code rule. They are the `MDL` family of crate grimble-model
(shared/charter.md owner), each derived once with the `Rule` derive; the
documentation page is generated (notes/research/documentation.md section 3). They are
P+ (presence) over the exact model term; a rule whose subject sits inside
a `hole(kind=parse-error)` or an `opaque` reports one Unresolved for that subject instead (a `sorry` is no such hole, but the Unknown type and trigger it causes make the rules that read them Unresolved, 12.3, 12.6)
of an Error (the model must fail loudly, not quietly pass).

The Severity column of the MDL, SYS and AMB tables below is the original design target. `Warn` and `Advisory` are retired (shared/rules.md 6.1.1): an implemented rule reports Error (or Unresolved) and a project turns it off, baselines it or waives it.

| Id | Alias | Severity | Condition |
|---|---|---|---|
| MDL000 | MDL-SYNTAX | Error | lexical or syntax error, bad encoding, forbidden construct (a hand-written `baseline`, a bare `because "..."`, a slug rule alias) |
| MDL001 | MDL-DUPLICATE-ENTITY | Error | two declarations of one full name (including alias and `renamed_from` collisions) |
| MDL002 | MDL-UNRESOLVED-INCLUDE | Error | a `use`d file or glob matches nothing, escapes the repo, is not readable (the alias keeps its pre-`use` name) |
| MDL003 | MDL-INCLUDE-CYCLE | Error | the `use` graph has a cycle (the offending `use` is skipped) |
| MDL004 | MDL-UNKNOWN-PACK | Error | pack not in `packs/`, not enabled in `grimble.toml`, or version or digest differs from the pin |
| MDL005 | MDL-SELECTOR-NO-FILE | Warn | a selector's PATH matches no file in the walk. Designed as a warning, now an Error that a project baselines or turns off (shared/rules.md 6.1.1): a model may legitimately describe code that does not exist yet. It suppresses SYS001 for the same selector so one root cause is one finding; a selector whose file matches but whose units do not is SYS001 |
| MDL006 | MDL-UNRESOLVED-REF | Error | a reference (flow endpoint, claim operand, link, exception target, `frob:tests` target) resolves to no entity, or to an entity of the wrong kind (except a V-model link target that is neither a vmodel nor a planning entity, which is MDL014) |
| MDL007 | MDL-VERSION | Error | missing header, unsupported major, or files of one model with different majors |
| MDL008 | MDL-FIELD | Error | a required field is missing (`trust`, flow `label`, contract `shape`, claim `what`, vmodel `kind` and `level`, a template's `exempt` clause, an exemption's `for` or non-empty `because`), a scalar clause appears twice, two waypoints of one chain share a name, or an `extend` sets a scalar; also a `may` grant with neither `because=` nor `ticket=` (Warn); `may net.connect` with no argument (name the host, or write the undated open host `"*"`, priced grant-high, tier `dual`) |
| MDL009 | MDL-TYPE | Error | an ill-typed value: a path with `..` or empty, a boundary pair on the wrong lattice, a malformed date |
| UNIT001 | UNIT-UNKNOWN | Error | a unit not in the closed table; the message names the three nearest symbols (units-from-lithos.md rank 3) |
| UNIT002 | UNIT-DIMENSION-MISMATCH | Error | a quantity whose dimension is not the one its clause or bound metric requires; both exponent vectors and a rewrite are given |
| UNIT003 | UNIT-BARE-NUMBER | Error | a bare number where a quantity with a unit is required; the message writes the number with the clause's base unit |
| UNIT004 | UNIT-INEXACT-OR-OVERFLOW | Error | a quantity whose number, or whose product with the unit scale, does not fit exact `i128` rational arithmetic; the value is Unknown and the claim stays unresolved, never a wrong verdict (units-from-lithos.md rank 2) |
| UNIT005 | UNIT-COMPOUND-BARE | Error | a compound unit written bare with a `*`, a `^`, a group or a second `/` (`3 KiB/req/s`); a bare unit has at most one `/` (`5 req/s`), anything else is the bracket form `3 [KiB/(req*s)]`; inside brackets `*` and `/` read left to right and parentheses group; `grimble fmt` prints brackets with no inner spaces (units-from-lithos.md rank 6) |
| UNIT006 | UNIT-INSTANT-IN-DURATION-POSITION | Error | a date where a duration is expected (`attr period = 2026-12-31;`) or a duration where a date is expected (`until=30 d`); kinds live in the unit table (`[[kind]]` rows, a `kind` per unit row, the date literal is `instant`, the time units are `duration`) and kind arithmetic is the `[[kind_op]]` table (`instant - instant` is `duration`, `instant + instant` is refused), a pack adds rows, never rules (units-from-lithos.md rank 4) |
| UNIT007 | UNIT-METRIC-UNREGISTERED | Error | a `bound METRIC` whose metric has no `[[metric]]` row in the unit table (today `age`, `latency`, `size`, `rate`, `fan_out`, `fan_in`, `writers`, `units_used`); the message lists the registered metrics and says to add a data row for a new one; the limit's dimension comes from the row, a dimensionless metric accepts a bare number, and a wrong-dimension `attr period` is UNIT002 (units-from-lithos.md rank 5) |
| UNIT008 | UNIT-ALIAS-COLLISION | Error | a model-file `unit NAME = [NUMBER] UNIT;` alias whose name is a table symbol or a prefixed one (`s`, `ms`, `KiB`), is declared twice, is part of an alias cycle, or scales by zero; a right side the table cannot read is UNIT001 and an overflowing scale UNIT004; a guard rule, so an `accept` for it is refused (units-from-lithos.md rank 7) |
| MDL010 | MDL-SELECTOR-EMPTY-BY-CONSTRUCTION | Warn | a selector that cannot match anything whatever the repository holds (`lang(rust) & lang(python)`, `a & !a`) |
| MDL011 | MDL-MODULE | Error | `part of` name differs from the root `module`, or two roots declare the same module name, or an included file declares `module` |
| MDL012 | MDL-DEPRECATED-NAME | Warn | a deprecated major-2 spelling that has a replacement (`include "path"`, `evidence tests`, `evidence ref`, a test vmodel, `review=`, and the rest of the closed bridge list of 11.1; the message names the replacement, D168); a reference by a `renamed_from` name, or a `renamed_from` clause that nothing needs any more (this second half needs lock data and is deferred to G12; grimble-model reports only the reference half) |
| MDL013 | MDL-EXCEPTION | Error | malformed exception clause: wrong attribute set for the kind, `on` inside a body, missing `on` at top level, unknown rule id, an `accept` with neither `until=` nor `ticket=`, a malformed `ticket` or `until`, a `grimble:accept` style directive in a .grmb comment; `dated-grant`: a `may ... until=` (a temporary widening is an `accept`; the message prints the accept line, l9-l12.md D8) |
| MDL014 | MDL-VMODEL | Error | V-model construction error (wrong endpoint kinds, including a link target that resolves to an entity that is neither a vmodel nor a planning entity; an unresolved link target is MDL006, missing `ref`, a test with neither or both of `runnable` and `manual`, an empty `manual` reason, a malformed `ref` anchor (4.5.1), duplicate link, `supersedes` without `because`) |
| MDL015 | MDL-SHADOW | Advisory | the resolved entity shadows a different entity of the same name at an outer level |
| MDL016 | MDL-UNKNOWN-ATOM | Error | a capability atom in no registry and no enabled pack |
| MDL017 | MDL-DUPLICATE-CLAUSE | Advisory | a list clause repeated with identical content; two evidence clauses that resolve to the same unit (4.5.2) |
| MDL018 | MDL-NODE-EXCUSE | Error | an `excuses` clause on a `node` or in an `extend node` (removed by D75). Remedy: move the reasoning into a matrix-build template (4.7) or grant the atom with `may`; ungranted already means denied |
| MDL019 | MDL-ORPHAN-FILE | Warn | a `.grmb` file of the walk that no declared root reaches through `use` and that is not excluded (3.1). Remedy: `use` it from a root, list it under `[grimble] models`, or exclude it in `[check] exclude` |
| MDL020 | MDL-INCLUDE-OUTSIDE | Error | a `use` (or glob) names a file above the using file's directory without the `outside` marker (3.2); the `use` is skipped |
| MDL021 | MDL-NO-ROOT | Unresolved (required) | no model root is declared (`[grimble] models` empty) while `.grmb` files exist, or a declared root is not a `.grmb` file of the walk (3.1) |
| MDL022 | MDL-NONEXHAUSTIVE | Error | a `=>` block or a `handle` does not match some variant of its domain (names the missing variants) |
| MDL023 | MDL-UNHANDLED | Error | a collected pair neither handled nor propagated; a pair collected inside a handle arm that is not in `fails with`; `end err(v)` with v outside a declared `fails with` |
| MDL024 | MDL-FALLIBLE-SEQUENCE | Error | `->` after an element whose outcome is not `{ ok }`; `-!>` on an outcome without `ok` |
| MDL025 | MDL-UNREACHABLE-ARM | Error | an arm that is redundant, names a variant foreign to its domain, or ties in specificity with another arm on one pair (three diagnostics, C7, each printing the outcome-set diff) |
| MDL026 | MDL-UNTERMINATED | Error | a scenario with no main chain (a whole-body `sorry` does not fire this, 15.3), a chain without a terminal (recovery), or a cycle in the scenario include graph |
| MDL027 | MDL-RETRY | Error | `retry` without `max`, `max 0`, outside an arm, a written target not on the path, an omitted target where the default is not one element (12.5), or no `else` under a `_` or `unknown` arm |
| MDL028 | MDL-WILDCARD-ARM | Warn | an arm with pattern `_` |
| MDL029 | MDL-SCENARIO-START | Error | the main chain starts with a `system` step or an include of a scenario that does (never on a whole-body `sorry`, 15.3) |
| MDL030 | MDL-REQUIRES-CYCLE | Error | a cycle in goal `requires` |
| MDL031 | MDL-PLANNING | Error | a planning item outside a system, or at the top level of a file that declares two or more systems, or a second `system REF;` marker in one file, or a marker in a mounted file that names a system not equal to or enclosing the mount prefix (11.2, D167); a planning word used as a name; an unknown actor kind or realization kind, or a pack kind equal to a planning word (2.6); two `dimension` values on one goal path; `requires` across systems; an impl for a step its scenario never uses; more than one main chain |
| MDL032 | MDL-UNKNOWN-ARM | Error | an `unknown` arm that is the only arm, or where a known variant has no arm (15.4) |
| MDL033 | MDL-OPEN-MATCH | Error | a match over an `open` outcome set with neither `unknown` nor `_` |
| MDL034 | MDL-EXCLUSIVE | Error | `one_of ... exclusive` whose alternatives overlap |

Unresolved references (unknown actor, undeclared step, missing page,
unknown contract payload, goal path of the wrong kind) are MDL006, as for
every other reference. The rules are P+ over the exact model term; a
subject inside a `hole` reports one Unresolved (above).

Adding a variant to a step therefore produces MDL022 in every scenario
that matches that step and MDL023 in every scenario that collects it
without a covering arm, and through `fails with` in every includer: the
change propagates like a compile error, and `frob ticket plan --from-design
--findings` can turn each one into a ticket (17.6).

Cyclic flows are allowed and are not an MDL rule: a cycle is a legal
model and the kernel's age and demand computations handle it by SCC
condensation. What the kernel does with a rate-fed cycle (+infinity with a
witness, docs/design/grimble/grmb-spec.md section 20.1) is a kernel verdict. Include cycles
(MDL003) and V-model trace cycles (a kernel closure rule) are refused;
flow cycles are not.

Ids are `FAMILYNNN`, new family MDL registered in shared/rules.md by the
implementation ticket (G08); the aliases above are the slug aliases.

### 16.2 PLAN: obligations, coverage and waypoints (grimble-bind)

Family `PLAN`, ids PLAN001-PLAN099, owner grimble, crate grimble-bind
(status needs B). Registered in shared/rules.md 3 by P2. The Severity column is the original design target (new PLAN rules were
to ship Advisory and graduate by ratchet, C35). Advisory is retired
(shared/rules.md 6.1.1): see the implementation status below for what is reported.

| Id | Alias | Severity | Condition | Obligation kind |
|---|---|---|---|---|
| PLAN001 | PLAN-UNREALIZED-GOAL | Advisory | a goal leaf covered by no scenario, except an unrealized alternative of a satisfied `one_of` (12.2) | `unrealized_goal` |
| PLAN002 | PLAN-COARSE-REALIZATION | Warn | a scenario realizes a goal that has refinements (12.2) | - |
| PLAN003 | PLAN-UNIMPLEMENTED-STEP | Advisory | a step use `(st, s)` with no impl, specific or `for *` | `unimplemented_step` |
| PLAN004 | PLAN-UNBOUND-IMPL | Advisory | an impl or page with no realization clause and no waypoint (an empty selector is SYS004, listed as the same obligation, not reported twice) | `unbound_impl` |
| PLAN005 | PLAN-UNVERIFIED | Advisory | a goal leaf, scenario, impl or page with no OWN EVIDENCE (12.8: no Evidence row of either spelling, or only `planned` clauses); not on the unrealized alternatives of a satisfied `one_of` (12.2) | `unverified` |
| PLAN006 | PLAN-ARM-UNCOVERED | Advisory | a pair (step, variant) with no covering `verified_by ... for` on its scenario or any waypoint of its step's impls; one obligation naming the pair, the arms and outcome-map entries (13.2, D184) | `uncovered_arm` |
| PLAN007 | PLAN-AFFORDANCE | Warn | the impl's realization kinds do not satisfy the affordance rule for the step owner's kind (core: `human` needs one of `ui`, `cli`, `api`; `external` needs `handler` or `api`; a `system` step needs `handler`, or also `isr` or `driver` when every scenario using it is triggered by a `timer` or `device` actor; `device` needs `isr` or `driver`; `timer` needs `handler` or `isr`; D181; Unknown triggers follow 12.6) | - |
| PLAN008 | PLAN-PAGE-UNREACHABLE | Warn | a page not reachable from an entry, or an `on page` target outside `Reach` (12.7) | - |
| PLAN009 | PLAN-NODE-MISMATCH | Warn | `in node N` differs from the Must owner of a bound identity, or from the node of the first waypoint (13.4) | - |
| PLAN010 | PLAN-UNJUSTIFIED-SCENARIO | Warn | a scenario that satisfies nothing and that no scenario includes | - |
| PLAN011 | PLAN-UNMODELED-FAILURE | Advisory | a boundary failure of a step bound to code that no outcome variant models; when the step's set is `open` and the match has an `unknown` arm, the detail names that arm as the one that would receive it (PLAN017 retired into this rule, D193) | - |
| PLAN012 | PLAN-SWALLOWED-OUTCOME | Advisory | a non-ok variant whose arm ends `end ok` with no effect | - |
| PLAN013 | PLAN-UNUSED-IMPL | Advisory | an impl `for *` whose step no scenario uses (11.7; for a named target it is MDL031) | - |
| PLAN014 | PLAN-DEAD-OR-EMPTY | Advisory | a step used nowhere, a REFINEMENT set with one variant counting the variants inside its groups (a `goal` block whose PATH is a goal, or a `one_of` group); an actor's own set may have one variant (11.4, D187) | - |
| PLAN015 | PLAN-SORRY-POLICY | Error (Warn retired, shared/rules.md 6.1.1) | every `sorry` (one finding per `sorry`, naming its tainted dependents; D190) | - |
| PLAN016 | PLAN-RETRY-HAZARD | Warn | a `retry`, in an arm or in an `on_fault` policy, whose repeated path contains a step that is not `idempotent` (one finding per retry, naming the steps; D169) | - |
| PLAN018 | PLAN-ONE-OF-UNREALIZED | Advisory | no alternative of a `one_of` is realized | - |
| PLAN020 | PLAN-VARIANT-AS-ARM | Advisory | an input-chosen alternative modeled as an outcome arm | - |
| PLAN021 | PLAN-COMPLETENESS-REGRESSION | Advisory | a completeness ratio (12.8 rollup) below its ratchet value | - |
| PLAN022 | PLAN-STALE-DESIGN | Advisory | an entity whose semantic digest changed while its bound code did not (or the reverse), against the lock | - |
| PLAN027 | PLAN-NON-GOAL-REALIZED | Warn | a scenario realizes a `non_goal` | - |
| PLAN030 | PLAN-MISSING-WAYPOINT | Error | a required waypoint (R1-R7, 14.7) absent from the chain; the fix is suggest-only | - |
| PLAN031 | PLAN-CHAIN-BREAK | Error; Unresolved on opaque | adjacent waypoints not connected by reach (14.2) | - |
| PLAN032 | PLAN-UNATTRIBUTED-ERROR | Error; Unresolved on opaque | a producible error with no waypoint and no map entry owning it | - |
| PLAN033 | PLAN-OFF-PATH-WAYPOINT | Error | a waypoint outside the step's derived cone | - |
| PLAN034 | PLAN-REDUNDANT-WAYPOINT | Advisory | a waypoint required by no R-item and not pinned for evidence | - |
| PLAN040 | PLAN-IMPL-IN-DESIGN-FILE | Advisory, off by default | an impl in a design file when a sibling `.impl.grmb` exists (14.6) | - |
| PLAN041 | PLAN-UNMAPPED-ERROR | Error; Unresolved (required) on opaque | a producible error of a waypoint's unit that no outcome-map source covers; Unresolved when the waypoint's error set is Unknown and no outcome map claims it (14.4; was ERR002; D185) | - |
| PLAN042 | PLAN-UNPRODUCIBLE-MAPPING | Warn | a mapped source the unit cannot produce, or a variant with no source (14.4; was ERR003) | - |
| PLAN044 | PLAN-OPEN-MAP-NO-REST | Error | an outcome map over an `open` set with no `_` source (14.4; was ERR005) | - |
| PLAN046 | PLAN-UNREACHED | Error | a unit a `handler` realization binds that no product unit calls (only tests do); Unresolved for a decorated unit or a call spelled like it; a guard rule, no `accept` (D32 of the review of 2026-12; pages and `api`/`cli`/`ui` starts wait on the framework tables of N31) | `unreached` |
| PLAN071 | PLAN-NEVER-USES-VIOLATED | Error | a scenario an actor triggers contains a step the actor `never uses`; also written `never ACTOR uses STEP;` at the top level; Unresolved when a chain of it ends in `sorry` or includes a scenario that resolves to nothing (language-v3-exploration.md 4) | `never_uses_violated` |
| PLAN072 | PLAN-LEAF-UNVERIFIED | Error | a terminal of a scenario that writes terminal evidence has no evidence of its own where it owes one: `critical`, or `[grimble] composition = false` (the first `end ok` is PLAN005's) | `leaf_unverified` |
| PLAN073 | PLAN-UNRESOLVED-REF | Error | a `never uses` or `survives` reference that names no step, actor or node | `unresolved_ref` |
| PLAN074 | PLAN-CHANNEL-OUTSIDE | Error | an impl of a step owned by an actor with a `channel` clause has a realization kind outside it (V3-C01, language-v3-exploration.md 4); the class-to-channels table is `data/channels.toml` | `channel_outside` |
| PLAN050, PLAN051, PLAN056-PLAN058 | verification rules | Advisory | PLAN050 LEVEL-MISMATCH (13.3), PLAN051 FLOW-UNVERIFIED (a cross-node flow with both ends bound and no OWN EVIDENCE on it or its contract), PLAN056-PLAN058 as specified in notes/research/grmb-r2-verification.md (its PLAN-G07..G09) | - |
| PLAN052 | PLAN-SUSPECT-EVIDENCE | Advisory | an entity whose semantic digest differs from the lock value recorded when an evidence item's test last changed or was acked (R2 PLAN-G03; reads the lock like PLAN022, so it ships in P3) | - |

Implementation status (audit round 25). Registered rules with a generated
page in docs/reference/rules: PLAN001-PLAN010, PLAN012-PLAN016, PLAN018,
PLAN020, PLAN027, PLAN041, PLAN042 and PLAN044. Specified but not yet
implemented, so with no rule file, no finding and no page: PLAN011 (grimble-bind
`outcome` only names the id in `UNMODELED_FAILURE_RULE`; a known boundary
failure with no variant is not yet reported), PLAN021, PLAN022, PLAN030-PLAN034
(waypoint chains), PLAN040, PLAN050, PLAN051, PLAN052 and PLAN056-PLAN058. Their
rows state the intended condition; a page appears with the rule file. The
Severity column above is the pre-6.1.1 graduated target: since `Warn` and
`Advisory` are retired (shared/rules.md 6.1.1) every implemented rule reports
as Error (or Unresolved) and a project turns one off with `[rules.<id>]`.

Retired or reserved ids: PLAN019, PLAN023, PLAN026 reserved;
PLAN024 and PLAN025 retired by D158 (a budget is a `bound` claim; its
unproven state is CLAIM003); PLAN043 retired into PLAN006 by D184; PLAN017 retired into PLAN011 by D193; PLAN053, PLAN054, PLAN055, PLAN059 retired into PM046-PM049 by D204 (frob-side, 16.5). The outcome-map rules were ERR001-ERR006
before cycle 1; ERR001-ERR003 are grimble-lints code rules (shared/rules.md), so
the planning ones were renumbered (D165), and ERR001 and ERR006 of the old
range were never defined. One finding per root cause, keyed on (step,
waypoint) for PLAN030-PLAN034 (C11).

An obligation is the design backlog, but it is not exempt from the gate: every
implemented PLAN rule reports Error (PLAN003, PLAN005 and PLAN012 included,
`severity = Error` in their rule files), so an incomplete design fails the default
check. A project that wants the backlog tolerated turns the rule off or lowers it
with `[rules.<id>]` (shared/rules.md 7); there is no severity that reports without failing.

### 16.3 SYS015 and SYS016 (grimble-bind, extend binding.md 6)

| Id | Alias | Polarity | Severity | Condition |
|---|---|---|---|---|
| SYS015 | SYS-BEHAVIOR-FLOW | P+ | Error | consecutive step uses, or adjacent waypoints, located in different nodes with no flow in that direction (13.5, 14.2); a `via FLOW` naming a flow that does not carry the hop's data is ignored; Unresolved when a node is Unknown |
| SYS016 | SYS-FLOW-ABSENT | P- | Warn | a declared flow that no step use or waypoint hop exercises (C19); a hop exercises the flow it names with `via FLOW`, else the only flow carrying its data (several and none named is SYS017); Unresolved while a step use or hop that could exercise it has an Unknown node (P- over Unknown, shared/universal-model.md 4.2; D179) |
| SYS017 | HOP-FLOW-AMBIGUOUS | P+ | Error | a hop between steps in two nodes that more than one flow carries, with no `via FLOW` naming one (language-v2 L7); a hop with exactly one candidate exercises it and is not reported |
| CLAIM006 | CLAIM-CARVE-UNUSED | P- | Error | the `except via SEL` of `never N uses A except via SEL;` when no use of `A` by the node is written inside `SEL` (language-v2 X4, L6); Unresolved while a May use, an argument that does not fold or a file no adapter reads could be the use inside the carve-out |

### 16.4 AMB: ambient faults (grimble-bind)

| Id | Alias | Severity | Condition |
|---|---|---|---|
| AMB001 | AMB-POLICY-MISSING | Error | a system with no `on_fault` policy (quick-fix inserts `terminate`) |
| AMB003 | AMB-UNBOUNDED | Error | a `retry` or `restart` policy with no `max` or no `else` tail (parsed so the message is specific, as MDL027 for arm retries; D190) |
| AMB004 | AMB-RETRY-AMPLIFY | Warn | an arm `retry` whose step lies on the repeated path of the on_fault `retry` that applies to it (15.1); ONE finding per (arm retry, applying policy), naming the policy and the product of the two `max` counts; an arm retry reached from triggered scenarios with different policies gets one finding per distinct policy (D188, D192, D196) |
| AMB005 | AMB-OVERCATCH | Error | an ambient type or root catch-all in an outcome map |
| AMB007 | AMB-DOMAIN-PANIC | Warn | a mapped domain error converted to a panic |
| AMB008 | AMB-POLICY-UNVERIFIED | Advisory | a system policy with no `verified_by` in its body (15.1) |
| AMB009 | AMB-RESTART-STATEFUL | Advisory | `restart` of a stateful node |

AMB002 (the ambient half of PLAN016, D169) and AMB006 (escalation to a
supervising node no construct can name, D177) are retired and reserved.

### 16.5 PM: the frob join (frob-pm; ids after PM036; PM042, PM044, PM045 unused R1 proposals)

Implementation status (audit round 26): PM037, PM038 and PM039 are registered
rules with a generated page. PM038 is both the close guard `design_bound`
(`frob-ledger` `design.rs`, which reports the code `PM038` in its guard
failure) and a registry rule that audits tickets already closed `done` over an
entity still `declared`. PM040, PM041,
PM043 and PM046-PM049 are specified but not yet implemented (no rule, no guard,
no page). Severities in the table are the pre-6.1.1 targets: `Warn` and
`Advisory` are retired (shared/rules.md 6.1.1), so an implemented rule is an
Error and a project turns it off with `[rules.<id>]`.

| Id | Alias | Severity | Condition |
|---|---|---|---|
| PM037 | PM-UNPLANNED-OBLIGATION | Advisory | an obligation of the graph JSON whose entity has no live ticket (not outcome wont-fix, invalid or duplicate) with `implements` to the entity or to one of its design ancestors (impl, scenario, goal chain) |
| PM038 | PM-IMPLEMENTS-DECLARED | Error | a ticket reaching `done` (close or land) while an entity it `implements` has `status_hi = declared`; Unresolved when `status` and `status_hi` differ or grimble is absent. Evaluated as the close guard `design_bound` (17.5) |
| PM039 | PM-DONE-UNTOUCHED | Warn | a ticket closed `done` whose landed diff touches none of the identities bound to the entities it implements |
| PM040 | PM-MOVING-TARGET | Advisory | an implemented entity whose digest changed after the ticket started (C22) |
| PM041 | PM-STALE-LINK | Advisory | an `implements` link to an entity whose digest changed since the link was made (C22) |
| PM043 | PM-APPROVAL-GATE | Error when enabled | approval of the entity required before `design_bound` passes; opt-in top tier only, DEFAULT OFF (D146) |
| PM046 | PM-VERIFICATION-UNPLANNED | Advisory | a ticket that `implements` a scenario or goal leaf enters in-progress while the entity has no OWN EVIDENCE (12.8) (R2 PLAN-G04; was PLAN053) |
| PM047 | PM-DESIGN-VERIFIED | Error when enabled; DEFAULT OFF | opt-in close guard `design_verified`: a ticket reaches `done` only if every planning entity it implements is `verified` (12.8); Unresolved as 17.5 when the statuses differ or grimble is absent; until ~AMNDCCT lands an entity with a `manual` clause cannot pass (R2 PLAN-G05; was PLAN054) |
| PM048 | PM-NONTEST-UNRECORDED | Advisory | a `manual` OWN EVIDENCE row that is `not-run`, or whose passing attestation's stored `body_digest` differs from the current one (12.8) (R2 PLAN-G06; was PLAN055) |
| PM049 | PM-FLAKY-EVIDENCE | Advisory | a test OWN EVIDENCE row whose WINDOW records (12.8) are not all one verdict; its verdict is then `inconclusive`, so the entity is not `verified` (R2 PLAN-G10; was PLAN059; D205, D206) |

### 16.6 DECL and EVAL: declared types, interfaces and load-time evaluation (planned, grimble-model)

Planned, not built: these ids have no rule (comptime.md, ticket 01MBACM33QG0VES6135RPP9RAB, slices CT0 to CT10; CT0 allocated the codes in `load_time/codes.rs` and built the renderer). They are all errors, and none can be waived with `accept` (comptime.md 7.5). The generated rule pages are owed by `gen` when the rules land. The unit errors UNIT010 to UNIT016 of types-quartzite.md (ticket 01MBAEB9VSEAHMJ90SD19J3AR0) are planned the same way.

| Id | Alias | Severity | Condition |
|---|---|---|---|
| DECL001 | NAME-UNKNOWN | Error | a call or name that resolves to nothing declared (every builtin that does not exist included) |
| DECL002 | ATTR-UNDECLARED | Error | an attr key with no declaration; the message names the nearest declared key |
| DECL003 | ATTR-TYPE | Error | a value that is not of its key's declared type |
| DECL004 | ATTR-CONSTRAINT | Error | a value outside its declared range or string set |
| DECL005 | FN-ARITY | Error | a call with the wrong number of arguments |
| DECL006 | EXPR-TYPE | Error | an expression of the wrong type where a type is required: a `where` that is not a bool, `<` on an unordered type, a claim with no proposition |
| DECL007 | CYCLE | Error | `fn`s that call each other, or interfaces that extend each other |
| DECL008 | NOT-HERMETIC | Error | a word that would read the clock, files, the network, the environment or randomness |
| DECL009 | BOUND-UNSATISFIED | Error | an argument that does not meet its parameter's declared type or `key<T>` bound |
| DECL010 | MEMBER-MISSING | Error | a node that implements an interface and lacks some of its members (all are listed) |
| DECL011 | NAME-AMBIGUOUS | Error | a short name that resolves to two entities |
| DECL012 | NAME-SHADOWS | Error | a parameter or variable with the name of a node |
| DECL013 | ATTR-OUTSIDE-INTERFACE | Error | a node that sets a key an interface declares without implementing that interface |
| DECL014 | ATTR-DECLARED-TWICE | Error | a second declaration of a key |
| DECL015 | VARIABLE-UNBOUND | Error | a quantified claim variable not bound to an interface |
| DECL016 | SUPER-UNLISTED | Error | a node that implements an interface but not one of its supers |
| DECL017 | OPTIONAL-UNGUARDED | Error | a read of an optional or top-level key with no `has` guard |
| DECL018 | IMPLEMENTS-TWICE | Error | a second `implements I;` on one node |
| DECL019 | IMPLEMENTS-FOREIGN | Error | `implements` written outside the model that owns the node (for example by a pack) |
| DECL020 | COMPUTED-PERMISSION | Error | an expression in a permission position (comptime.md D3) |
| EVAL001 | BUDGET | Error | evaluation needed more than `[grimble] eval_steps` steps (comptime.md D12) |

## 17. Graph JSON, the frob join and renderings

### 17.1 Graph JSON additions (grimble.graph/1, check --json)

All additions are optional keys, so the majors stay `grimble.graph/1` and
`gob.sibling/1` (shared/sibling-contract.md 4); sibling.json gains the `$defs`
and its strict producer schema is updated by P2.

Entity records (shared/sibling-contract.md 3.7) gain, for planning kinds:

| Key | Type | Meaning |
|---|---|---|
| `status` | `declared` `bound` `covered` | from `lo` (12.8). shared/sibling-contract.md 3.8.1, D151 |
| `status_hi` | same | from `hi`; equal to `status` unless a selector is May or Unknown |
| `level` | V-model level or null | 13.3 |
| `system` | anchor | the owning system |
| `plan` | object per kind | actor `{kind, node}`; goal `{dimension, parent, leaf, requires[]}`; step `{owner, outcome: [{variant, payload}]}`; scenario `{realizes[], fails_with, error_set[], collected: [{step, variant, handled_by}]}`; impl `{step, scenario (null for *), node, pages[]}`; page `{entry, from[]}` |
| `rollup` | object | goals, scenarios, systems: `{declared, bound, covered}` counts of the leaf impls below |

Top-level `obligations`: an array of `{rule, kind, anchor, detail}`,
one per PLAN obligation of 16.2 (kinds `unrealized_goal`,
`unimplemented_step`, `unbound_impl`, `unverified`, `uncovered_arm`),
sorted by anchor. It is listed whether or not the rule is enabled, so
frob's PM037 and `plan --from-design` see the full backlog.

`edges` kinds gain `realizes` (scenario to goal), `requires` (goal to
goal), `refines` (goal to parent goal), `succ` (step to step, with
`scenario`), `invokes` (scenario to scenario), `impl_of` (impl to step),
`impl_for` (impl to scenario), `on_page` (impl to page), `navigates`
(page to page), `in_node` (actor or impl to node), `waypoint_next`
(waypoint to waypoint). `bindings` roles gain `realization` (with
`realization_kind`, and for a waypoint its anchor `wp[NAME]` or `wp[K]` of 9.4 as `waypoint`) and
`verified_by`.

grimble never reads tickets (D28). Status is layered: grimble computes
design status and obligations (12.8, 17.1); frob overlays the ledger.

### 17.2 The canonical link

Moved to frob/pm-and-releases.md 10.1.

### 17.3 Overlay and rollup

Moved to frob/pm-and-releases.md 10.2.

### 17.4 Rules

Moved to frob/pm-and-releases.md 10.3.

### 17.5 Close guard `design_bound`

Moved to frob/pm-and-releases.md 10.4.

### 17.6 `frob ticket plan --from-design`

Moved to frob/pm-and-releases.md 10.5.

### 17.7 Renderings

`grimble graph show --mermaid` emits per scenario a sequence diagram (the
actors and `system` as lifelines; `Succ` pairs as messages, a `-!>` hop
dashed; one `alt` per `=>` match and per `handle` block, one branch per
arm; `retry` a `loop` carrying its `max`/`within` bound, an `else` chain
an `opt`) and an activity diagram (steps as nodes, arms as labelled
edges, terminals `end ok`/`end err(v)`/`sorry` as end nodes), and per
system a use-case diagram (actors outside the boundary, goals and the
`realizes` scenarios inside, `requires` as dotted edges); no
communication diagram (C17). The node lifelines of `node(st, s)` wait for
P6, and the structure view for a later phase. The payload is
`{"mermaid": "..."}` instead of the graph document. `grimble show
--prose` renders a scenario as prose (C18); `grimble trace` (14.5, 13.3)
shows the V; crunk's binding of `ui` realizations is designed elsewhere.
