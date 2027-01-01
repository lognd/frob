# Debt forms: four words, and permanent told apart from temporary

> **Status:** draft | **Owner:** grimble | **Decisions:** language-audit.md 10 D (owner ruling: consolidate, and keep permanent and temporary distinct) | **Audience:** contributor | **Implementation:** planned

One purpose: replace the eight debt spellings of `.grmb` with four words, so that a reader can tell from the line alone whether a deviation ends, and what ends it. Design only; nothing here is built.

Short names: LA [language-audit.md](language-audit.md), KR [keyword-renames.md](keyword-renames.md), CAP [capabilities.md](capabilities.md), SE [grmb-selectors-exceptions.md](grmb-selectors-exceptions.md), EF [evidence-foundations.md](evidence-foundations.md), IA [independent-approval.md](independent-approval.md), LK [links.md](links.md), LS link-staleness-opinion.md (removed 2026-12; its decisions are in [links.md](links.md)), SR `docs/design/shared/rules.md`. "Built" means read by code on `experimental`; "dev-next" means the tip of `origin/dev-next` fetched 2026-12-15 (`30e2290c5a`).

## 1. Verdict

| Word | Says | Lifetime | Mark of the lifetime |
|---|---|---|---|
| `sorry` | this is owed and not there | temporary: it blocks a release | the word |
| `accept` | this finding is true and stands for now | temporary: a date, a ticket, or both | `until=` or `ticket=` is required; with neither it is MDL013 |
| `exempt` | this rule or atom does not apply here, by decision | permanent | `until=` and `ticket=` are refused |
| `assumed` | this fact about the world outside the tool's view is taken as true | until its pin changes, or its date | a pin (fingerprint) or `until=`; one of the two must exist |

`defer`, `hotfix`, `attests`, `excuse` and `excuses` are deleted. Three things are added that are not renames: `exempt` gains a rule form (a permanent, reasoned exemption of a decided finding); an `accept` renewed too often is a finding (the tool notices a temporary form used for a permanent state); and breadth has a price (an atom-wide exception needs a higher approval tier than a site one).

## 2. Every debt form today

Required keys are from `crates/grimble-model/src/check.rs` (`exception`, lines 2009-2028; `assumed`, line 1728; `attests_verdict`, line 1322; `excuse`, line 1567). EXC rules are frob's (SR 10.6); several are Milestone 2 and not built.

| Form | Meaning | Required keys (optional) | Expiry | Who approves | Taints | Suppresses | Checks |
|---|---|---|---|---|---|---|---|
| `accept RULE` | a decided finding stands, owned and dated | `owner`, `until`, `because` (`atom`, `at`; `atom` required for CAP001/CAP002; `reason` on dev-next) | `until`, at most `accept_max_days` (90; clamp 3650) | CAP rules: attester ack (CAP 10), to become IA class `accept`, tier `review`; `accept-critical` is `dual` | nothing; counted as `accepted` | findings of RULE on the entity, narrowed by `atom` and `at` | MDL013 structure and horizon; CAP007 expired; CAP009 parked nothing; EXC001, EXC005 (REATTEST); EXC016 on Unresolved; guard rules refused |
| `defer RULE` | a finding parked on a ticket | `ticket`, `because` (`until`); CAP rules add `atom`, `owner`, `until` | ticket terminal (EXC003); `until` if written (EXC014); age budget 90 d (EXC010, unbuilt) | nobody | nothing | as `accept` | MDL013; EXC003, EXC007, EXC015; standalone grimble cannot read the ticket and reports UnresolvedExit |
| `hotfix RULE` | a quick fix that must be revisited | `ticket`, `because`; CAP rules as `defer` | `[exceptions] hotfix_days` (14), applied by frob only (EXC006, unbuilt); `max_hotfixes_open` 5 | nobody | nothing | as `accept` | MDL013; grimble sets no expiry itself |
| `assumed` on a claim | an owner asserts a fact until a date | `because`, `until`, `owner` (`ticket`) | `until`: grmb-entities 4.4 says a past date is REFUTED; LS found no code that compares it with today | nobody | the claim reads as assumed at its rung | CLAIM003 for the claim (it is no longer Unresolved) | MDL008 for keys |
| `assumed` on a `link` or `double` (designed) | an invisible edge, or a fake that stands for a store | `because`, `owner` (`until`) | pin: site fingerprint; `until` when written | IA `link` / `double`: `review`; `link-other`: `dual` | only items whose counting path crosses it: `assumed(NAME)`; `met on assumptions` | nothing | VMOD022 under critical; VMOD023 stale or unapproved; lapsed: derived `sorry` |
| `attests "..." on N` | a claim whose proposition is a sentence the kernel cannot decide | a non-empty statement, and an `assumed` clause | that of its `assumed` | nobody | as `assumed` | nothing | MDL008 without `assumed`; Unresolved without evidence |
| `sorry` | owed, not written (chain element, terminal, whole body; `verified_by sorry` designed) | none (`because`, `until`, `ticket`, `owner`) | none required; Error under a release profile; a past `until` is Error at every gate (EF 3) | IA class `sorry`: `none` | every dependent, transitively; `grimble status --sorry` | written: replaces the obligation's missing-evidence finding with PLAN015. Derived (a skipped or `xfail` test, bound to that test; a lapsed assumption): nothing | PLAN015 (Warn; Error at release) |
| `excuse ATOM for SEL` (template) | the atom does not apply to the selected units | `for`, `because` | none: permanent | nobody; listed in `--json` `template_excuses` | nothing | shapes the capability matrix (cell `excused`); never hides an observed use | MDL008; CAP004 when the atom is observed; SYS012 on overlap with a grant |
| `excuses ATOM` (node) | D5-era spelling of the above | `because` | none | nobody | nothing | still read by CAP004 | MDL018 reserved, not enforced (grmb-grammar-scoping 4.8) |
| `baseline` | findings that existed when a rule was adopted | not written in `.grmb` (a hand-written one is MDL000) | a pool never gains a key | `baseline adopt`: IA class `release`, `human` | nothing | the pooled fingerprints | SR 10.2 |

Three facts the table shows. (a) Nothing today is spelled as permanent except `excuse`, and `MAX_ACCEPT_MAX_DAYS` exists "so no config makes an `accept` effectively permanent": a permanent design decision is written as an `accept` and renewed four times a year. (b) `defer` and `hotfix` differ from `accept` only in which keys are required and in an expiry that frob, not grimble, applies; LA's blind reader could not tell them apart. (c) A weakness the team lives with can be written four ways with four gates (LA 7 row 10).

## 3. The axes that really differ

**Lifetime.**

| Lifetime | Ends when | Forms that have it today |
|---|---|---|
| permanent | never by itself; when its subject changes | `excuse`; an undated `may` grant; in practice every renewed `accept` |
| temporary, by date | the date passes | `accept`; claim `assumed`; dated `defer` |
| temporary, by event | a ticket closes; a release is cut; the tool learns to decide the finding; a skip marker is removed | `defer`, `hotfix` (ticket); `sorry` (release; marker); `accept reason=` (the finding stops being Unresolved) |
| pinned | a fingerprint of the sites differs | `link`, `double`; `accept` through REATTEST |

**What is being excused.** This axis, not the keys, is what separates the words.

| Excused thing | Is the finding true? | Honest form |
|---|---|---|
| a decided rule finding that will be fixed | yes | temporary exception |
| a decided rule finding that is the design | yes, and it is wanted | permanent exemption |
| a rule or atom that does not apply to this code (generated stubs) | no | permanent exemption, refuted by an observed use (CAP004) |
| an unproven claim: evidence or a body not written, a test skipped | unknown, and owed | hole that taints and blocks release |
| a fact outside the tool's view: an edge it cannot see, infrastructure, a fake | unknowable to the tool | premise, named on everything that rests on it |
| an Unresolved finding: the tool could not decide | undecided | first a declaration that decides it (a grant with an open slot, a `link`, a `shared`); failing that, a vouched exception at the site (section 4.4) |
| a known-bad state shipped under time pressure | yes | temporary exception with a ticket and a short date; the pressure is a fact of the land, not of the model |

**Scope.** Site (`at=` resolving to symbols) < entity (one node, flow, claim, scenario) < atom-wide (an atom on a node with no `at=`) < family (a parent atom such as `fs`, or a selector that spans nodes). Today breadth changes nothing except MDL013 for a CAP accept with no `atom=`; EXC009 (over-broad) is unbuilt.

**Approval tier.** IA's lattice `none < review < dual < human`. Today the tier follows the class of the subject (`accept`, `link`, `grant`), never its lifetime or its breadth.

## 4. Proposal

### 4.1 Grammar

```
accept  = "accept" RULE [ "on" ref ] attrs ";" ;
          (* required: owner until because.  optional: ticket atom at reason *)
exempt  = "exempt" RULE [ "on" ref ] attrs ";"
          (* required: owner because.  optional: at.  refused: until ticket atom reason *)
        | "exempt" atom "for" selector "because" "=" string ";" ;   (* template only; today's exempt *)
assumed = "assumed" [ string [ "on" ref ] ] attrs ";" ;
          (* required: owner because.  until: required when nothing is pinned.  optional: ticket *)
sorry   = "sorry" attrs ;        (* unchanged: no required key; four positions (EF 3) *)
```

The key set stays D160's (`because`, `until`, `ticket`, `owner`), one type each. `RULE` and `atom` are already distinct tokens (`is_rule_token`), so the two `exempt` forms do not collide.

```
node cli : trusted {
  exempt SYS004 owner=lognd because="docs/decisions/2026-10-02-one-way-import.md";
  accept SYS005 ticket="01J9QKX3M8Z4T7N2V5B6C0D1E2" owner=lognd until=2027-01-20 because="producer lands with the parser work";
}
claim shell_vetted {
  assumed "shell arguments are vetted before exec" on shell because="inputs come from argv only" owner=lognd until=2027-03-01;
}
```

### 4.2 One lifetime rule

> An exit is the mark of temporary: `until=` (a date) or `ticket=` (an event). An `accept` always has one of the two. An `exempt` never has one. An `assumed` has one unless a fingerprint can end it. A `sorry` needs none because a release ends it.

**A `sorry` names its ticket (frob).** `sorry ... ticket="~XXXXXXX"` names any open work ticket (task, chore, bug, epic; a story is allowed); many sorries may share one. `grimble graph show` exports each written sorry under `plan.sorries`. PM040 reports a missing ticket as Unresolved and an unknown or closed ticket as an Error; PM037 also flags a sorry-ed scenario with no live story. `frob doctor --sorries` lists the sorries grouped by ticket.

| Word | What ends it | Then |
|---|---|---|
| `accept` | the date (CAP007); its ticket ceasing to be open (CAP007: done, dropped, missing, or the ledger unreadable);  the subject's fingerprint changing (EXC005, the approval goes stale); the finding disappearing (CAP009); with `reason=`, the finding becoming decided | the finding is live again |
| `exempt` | the subject's fingerprint changing (approval stale); the finding disappearing (CAP009); for the atom form, an observed use (CAP004) | the finding is live again. An age review is a release-time Warn computed from the approval row, never a date in the text (EXC019; the same reasoning as LS 5 rule 6) |
| `assumed` | pin differs or approval not live (VMOD023); the date, when written | each item that rested on it is a derived `sorry`; a claim that rested on it is Unresolved |
| `sorry` | written: an edit that supplies the thing. Derived: the marker is removed and the test passes | gone, with no model edit for a derived one |

**Ticket as an event.** An `accept` may end by `ticket=` instead of `until=` (owner ruling 2026-12-16, ticket ~NHG4F3T). The accept needs `ticket=`, `until=` or both; with both, the earlier exit wins. With neither it is a permanent acceptance and MDL013 (`exempt` is the word for permanent). The ticket cannot become a permanent silent bypass because it is a live condition, re-read every run, and every way of not knowing fails closed:

| What the ledger says about `ticket=` | The accept | Finding |
|---|---|---|
| an open ticket (not done, no outcome) | silences | none |
| done or dropped (`fixed`, `done`, `wont-fix`, `duplicate`, `invalid`) | stops silencing; the finding is live again | CAP007: the debt was claimed resolved but is still present |
| no such ticket, or a malformed id | stops silencing | CAP007: the ledger does not hold it (MDL013 for a malformed id) |
| no readable ledger | stops silencing | CAP007: not trusted (fails closed) |

grimble reads the ledger from the `[tickets] dir` directory under the repository root (one `.md` file per ticket with a `+++` front matter holding `id`, `category` and `outcome`). A repository that keeps its ledger only on a ref (an orphan branch) has no readable ledger, so a ticket-only accept there never silences until the ledger is checked out at that directory. The `accept_max_days` horizon bounds `until=` only; a ticket-only accept has no date, so closing or dropping the ticket is its only exit and a reviewer asks whether the ticket is the real exit event. This is all of `defer`. The 90-day defer age budget (EXC010) is then the `accept_max_days` horizon and needs no rule of its own.

**`hotfix` is a land, not a word.** What a hotfix adds over a ticketed accept is a short date, a cap on how many are open, and no extension. All three belong to frob: `frob land --hotfix` writes `accept RULE ticket=T until=TODAY+hotfix_days ...` (filing T itself, as today), its land event records the origin, `max_hotfixes_open` counts those events, and the renewal count of 6.1 refuses an extension. Standalone grimble sees an ordinary dated accept, which it can evaluate; today it sees a `hotfix` whose expiry it cannot.

**`attests` is `assumed` with its sentence.** The statement says what is assumed, `because=` says why it is believed; they stay two fields. A claim with a decidable proposition keeps its separate `assumed` clause (`noflow a -> b; assumed ...;`). A statement-form `assumed` pins nothing, so its `until=` is required. The date now bites: past it the claim is Unresolved and its dependents carry a derived `sorry` (`assumption-expired`), which is the comparison LS found missing.

### 4.3 What may park what

| Finding | `sorry` | `accept` | `exempt` | `assumed` |
|---|---|---|---|---|
| decided, non-CAP rule | no | yes | yes | no |
| CAP001, CAP002 (decided) | no | yes, with `atom=` | **no**: the permanent form of a capability exception is a `may` grant (or removing the unused one); MDL013 says so | no |
| missing evidence (PLAN005, PLAN006, VMOD004, VMOD021) | yes (`verified_by sorry`) | no: MDL013 "write `verified_by sorry`" (EF 3 already refuses `defer` and `hotfix` here) | no | no |
| Unresolved | no | only with `reason=CODE` and `at=` (4.4) | no (EXC016) | the declared forms: `link`, `double` |
| guard rules (SE 7.2) | no | no | no | no |
| anything under a `critical` owner | no | per item, class `accept-critical` | no | VMOD022 |

### 4.4 Unknowns

Unknown fails closed, and the owner's rule stands: an Unresolved capability finding is vetted through `accept ... reason=CODE` (EF decision 10; built on dev-next with six codes). This page adds one requirement: **a vouched unknown names its site.** "The use is expected and reviewed" is a statement about particular calls; without `at=` it covers every present and future unresolved use of the atom in the node, which is wider than the `may` grant that would decide the finding and cheaper to obtain. `reason=` without `at=` is MDL013 naming the two honest forms: a grant with the slot left open (permanent, reviewed as a grant), or `at=` (temporary, reviewed as an accept). Taxonomically a vouched unknown is closer to `assumed` than to `accept` (the finding is not known to be true); decision 3 records that alternative. What a vouch is bound to, what it may never cover and how it taints downstream claims is [unknown-callee.md](unknown-callee.md) (its section 4 lists the bypasses open today).

**Symbol `at=` (ticket 01M9ZKKYV2S83R0S9V8C88H88X).** `at="PATH::SYMBOL"` pins an accept to the uses whose enclosing symbol is SYMBOL in PATH, or nested inside it (a closure or inner function). The symbol is the binding's own qualname: the segments the use sits in within its file (`Type::method`, not a crate-qualified path), matched as the grmb-spec 6.4 selector already does. A bare `at="PATH"` covers the whole file as before. The grain is the enclosing function, the finest site the binding knows, so two calls in one function share one accept. It fails closed: a symbol written with wildcards, and a use with no resolved enclosing symbol (module-level code, a whole-file finding such as `no-detector` or `unseen-remainder`), are never silenced by a symbol `at=`, and an accept that matches nothing is CAP009.

Open question: a per-call-site pin (line or call ordinal) is not offered, because the binding keeps no stable identity below the function; two vouched unknowns in one function cannot be told apart.

### 4.5 Litmus (predicted, not polled)

Predicted first reading of a cold reader shown one line. LA's single-sample polls are cited where one exists; none of the new forms has been polled, and slice D0 polls them before any code changes.

| Line | Predicted blind reading | Risk |
|---|---|---|
| `exempt SYS004 owner=... because="..."` | "this node is permanently excused from rule SYS004" (LA: `exempt` confirmed; the reverse poll for `excuse` already produced `exempt`) | low. Readers may think the atom form hides uses; CAP004's message must say "exempt code used the atom" |
| `accept SYS005 ... until=2027-01-20` | "the finding is tolerated until that date" (LA: B pass; R gave `waiver`) | **medium**: without an exit, "accepted risk" reads as final in security usage. The required `until=` or `ticket=` on the same line is what carries "temporary"; never show an `accept` in docs or messages with the exit elided |
| `accept ... ticket="..."` (no date) | "tolerated until that ticket is done" | low; MDL013's help names both exits, and CAP007 says which one fired |
| `accept ... ticket="..." until=...` | "tolerated until the ticket is done or the date" | low; whichever-first must be in MDL013's help |
| `assumed "..." because= owner=` | "the author asserts this without proof" (LA: pass both ways) | low. A reader may think the tool checks the sentence; `explain` prints `ASSUMED, not checked` |
| `sorry` | "a placeholder for something unfinished" (LA: B roughly; R `pending`, `owed`) | medium: reads as a comment with no consequence. PLAN015's first words stay "owed:" and the release block is named. Kept by D180 |
| an `accept` with no `until=` and no `ticket=` | "permanent acceptance" | that reading is right, and the line is MDL013: "`accept` requires an exit ... if this is the design, write `exempt`" |

### 4.6 Teeth

Each word is a permission in the sense of code-proofs.md (`mut`, not `noexcept`): removing it changes a verdict, and it costs something that spreads or is counted.

| Word | Enables | Forbids | Taints or costs |
|---|---|---|---|
| `sorry` | the model checks around a hole | a release (PLAN015 Error); anything beneath `critical`; a past `until` at any gate | every dependent, transitively; counter `sorry` |
| `assumed` | an item or claim to count as `met on assumptions` | a critical obligation (VMOD022); existing with neither a pin nor a date (MDL008) | `assumed(NAME)` on exactly the items that cross it; counter `assumed`; suppresses nothing |
| `accept` | one true finding to stand until a date | no date, or a date past the horizon; Unresolved without `reason=` and `at=`; missing-evidence and guard rules; a third renewal (EXC020) | nothing downstream; counter `accepted (N atom-wide, N renewed)`; the tier rises with breadth (6.2) |
| `exempt` | a finding never raised at this site, with no renewals | `until=`, `ticket=`; CAP001, CAP002; Unresolved; missing-evidence and guard rules; `critical` owners | nothing downstream; counter `exempt`; a tier above `accept` (6.1); every one listed in `--json` |

### 4.7 No ceremony

| Dropped | Why it had no consequence of its own |
|---|---|
| `defer` | an `accept` with a ticket; its only distinct rule (age budget) is the horizon |
| `hotfix` | grimble applied no expiry; the consequences are frob's land path |
| `attests` | required an `assumed` and was never decided: one clause said twice |
| `excuses` | already removed in design (MDL018); the parser still reads it |
| `until=` optional on `defer` | an exit nothing enforced when absent |
| `assumed` on a claim with a date nothing reads | kept, with the comparison built (4.2) |

Kept keys and what each does: `because` (EXC001 reason quality; the review packet); `owner` (who carries it: IA 6.3 authorship, status grouping, `[exceptions] owners`); `until` (the lifetime mark); `ticket` (the event exit; frob checks it exists and is open, on every form that carries one); `atom`, `at` (breadth); `reason` (which kind of unknown).

## 5. Conversion

Pre-v1: no alias, no shim. Each old word is MDL000 and the message names the new spelling (KR 1).

| Old | New |
|---|---|
| `accept RULE owner= until= because=` for a fix that is coming | unchanged |
| the same, renewed because it is the design | `exempt RULE owner= because=` (not for CAP001/CAP002: write the grant) |
| `defer RULE ticket= because= [until=]` | `accept RULE ticket= owner= until= because=` (`owner` and `until` become required) |
| `hotfix RULE ticket= because=` | `accept RULE ticket= owner= until= because=`, the date at most `hotfix_days` out when written by `frob land --hotfix` |
| `attests "S" on N;` + `assumed because= until= owner=;` | `assumed "S" on N because= owner= until=;` |
| `assumed ...;` beside `noflow` / `reach` / `never` / `bound` | unchanged |
| `assumed` inside `link` / `double` | unchanged (LK 4.2: `until` optional, the pin ends it) |
| `excuse ATOM for SEL because=` | `exempt ATOM at SEL because=` (KR 2) |
| `excuses ATOM because=` (node) | deleted: a template `exempt`, or a `may` grant |
| `accept CAP001 for A reason=CODE` with no `at=` | `may A ... because=` with the slot open, or add `at=` |
| `sorry` | unchanged |
| `review=DATE` (major-2 spelling of `until=`) | deleted at v1 with the other bridges |
| AST `ExcKind::{Accept, Defer, Hotfix}`; U `attr(name=accept\|defer\|hotfix)` | `ExcKind::{Accept, Exempt}`; `attr(name=accept\|exempt)` |
| `--json` `template_excuses` | `exemptions`, both forms, each with `form: atom\|rule` |

Rule ids. Existing ids and slugs are kept (KR 1; ids freeze at 0.533). EXC018 is taken (exception growth needs a second party, `docs/audits/rules-gate-decision-2026-12.md`), so the new ones start at EXC019.

| Id | Today | After |
|---|---|---|
| MDL000 | unknown word | also `defer`, `hotfix`, `attests`, `excuse`, `excuses`, each naming its replacement |
| MDL008 | `assumed` keys; `attests` without `assumed`; `excuse` fields | `assumed` without `because` or `owner`, or with neither a pin nor `until`; `exempt` (atom form) fields |
| MDL013 | malformed exception | same id. New cases: `until=` or `ticket=` on `exempt`; an `accept` with neither `until=` nor `ticket=` (names `exempt`); `exempt` of CAP001/CAP002 (names `may`); `reason=` without `at=`; `accept` or `exempt` of a missing-evidence rule (names `sorry`) |
| MDL018 | node `excuses` (reserved, never raised) | retired; the word is MDL000 |
| CAP004 | template excuse contradicted by an observed use | unchanged; the message says "exempt" |
| CAP007 | expired grant or exception | unchanged; the one expiry finding for every `.grmb` accept |
| CAP009 | an accept that parked nothing | also a rule-form `exempt` that matched nothing |
| EXC003, EXC007, EXC015 | `defer`'s ticket terminal, missing, wrong type | the same checks on any `ticket=` of an `accept` |
| EXC006 | `hotfix` expired (unbuilt) | retired: CAP007 in `.grmb`, EXC014 in code directives |
| EXC010 | defer older than the age budget (unbuilt) | retired: the horizon does it |
| EXC014 | `defer` expired by date | any dated exception expired, code side |
| EXC016 | `accept` on an Unresolved finding | an `accept` there without `reason=`; any `exempt` there |
| EXC009 | over-broad scope (unbuilt) | built as the breadth rule of 6.2 |
| EXC012 | accept on an Error rule without an anchor or review (unbuilt) | retired: IA's live approval is that review |
| **EXC019** (new) | - | `exempt-review-due`: the approval of an `exempt` is older than `[exceptions] exempt_review_days` (365). Warn, release only |
| **EXC020** (new) | - | `accept-renewed`: the same accept (IA 6.2 identity) has had its `until` moved more than `[exceptions] max_accept_renewals` (2) times. Warn at the limit, Error past it: "this is not temporary: fix it, grant it, or write `exempt`" |

Config: `[exceptions] max_defers_per_component` becomes `max_accepts_per_component`; `max_defer_age_days` is removed; `hotfix_days` and `max_hotfixes_open` stay and are read by `frob land --hotfix` only.

## 6. Approval, breadth, and a worked bad example

### 6.1 Permanent costs more than temporary

A temporary exception is bounded by its date, so one independent reviewer is enough. A permanent one is bounded by nothing but attention, so it starts one tier higher, and its re-review is driven by the tool rather than by a date the author picks.

| IA class | Subject | Tier | Note |
|---|---|---|---|
| `sorry` | a written `sorry` | `none` | unchanged: honest debt needs no permission |
| `accept` | a site or entity `accept` | `review` | unchanged; an agent may write it, never approve it (IA decision 1) |
| `accept-critical` | `accept VMOD022` per item; `accept PLAN015` at release | `dual` | unchanged |
| `exempt` (new) | a rule-form `exempt`; a template `exempt` in a model file (pack-shipped ones are reviewed as the pack) | `dual` | the fingerprint is the finding's plus the entity Body digest, so an edit to the subject returns the finding until re-approved |
| `link`, `double`, `link-other` | `assumed` inside them | `review`, `review`, `dual` | unchanged (LK decision 3) |
| `assumption` (new) | a statement-form `assumed` on a claim | `review` | dated by rule 4.2; today it is approved by nobody |

Moving a date is a new claim digest (IA 6.2), so every renewal is a new review that sees the renewal count; EXC020 reads that count. Changing an `accept` into an `exempt` is a new subject of class `exempt`: an agent cannot make debt permanent at the `review` tier. A rejection is sticky (IA 5.3), so a refused `exempt` cannot be retried as a fresh `accept` of the same finding at the same tier.

### 6.2 Breadth is loud

| Breadth | Spelled | `accept` | `exempt` |
|---|---|---|---|
| site | `at=` resolving to named symbols | `review` | `dual` |
| entity | a non-CAP rule on one entity, no `at=` | `review` | `dual` |
| atom-wide | a CAP rule with `atom=` and no `at=`: every use of the atom in the node | `dual`; refused (MDL013) with `reason=`, and for atoms of IA class `grant-high` (`process.spawn`, `eval`, `net.connect` open host, any atom on a `trusted` node), where the tier may not be below the grant's | not expressible |
| family | a parent atom (`fs`), or a template selector spanning more than one node | `human` | `human` |

One principle behind the table: **an exception is never cheaper than the declaration it stands in for.** An atom-wide accept on a node is a grant with a date on it, so it is reviewed as a grant.

Loud means three things. The status line splits the counter: `accepted 18 (18 atom-wide, 0 renewed)   exempt 2`. A check with any atom-wide or family exception prints one header line naming them, in the manner of `weakened_by_config` (SE 7.3), whether the gate passes or not. And EXC009 raises a site exception whose `at=` resolves to more than `[exceptions] site_max` (5) symbols to atom-wide.

### 6.3 Worked bad example: the 18 accepts in `design/model.grmb`

Commit `30e2290c5a` on dev-next made capability unknowns fail closed and, in the same commit, added 18 `accept CAP001` clauses to five nodes of the repository's own model (per the brief, agent-written). Sixteen read, word for word:

```
accept CAP001 for ffi owner=lognd until=2027-03-10
  because="the callee receiver type is not statically resolved yet (Rust receiver typing); the use is expected and reviewed" reason="unresolved-edge";
```

| # | What is wrong | What catches it here |
|---|---|---|
| 1 | No `at=`: each covers every unresolved use of the atom in a `trusted` node, including `process.spawn`, `net.connect` and `ffi`, at the `accept` tier. The same authority as a `may` grant would be class `grant-high` | 4.4: `reason=` without `at=` is MDL013; 6.2: atom-wide on a `trusted` node is refused |
| 2 | One reason sixteen times. It describes the tool's limit, not why any call is safe, and "reviewed" names no review | EXC001 (boilerplate) and `max_duplicate_reasons`; the IA packet asks "is the finding true, is the scope the one item" (IA 5.2), and nothing here can answer it |
| 3 | `until=2027-03-10` on all 18: 85 days from the commit, under the 90-day cap. The date was chosen by the horizon, not by when a fix lands | nothing structural; the reviewer question "is `until` the first date the fix could land"; EXC020 at the third bump |
| 4 | The exit is an event (Rust receiver typing lands) and no ticket names it, so 16 clauses lapse one by one instead of ending together | 4.2: `ticket=` is the event exit; one ticket on all of them |
| 5 | Two (`clock`, `stdio.write` on `gob`, `reason="may-only-owner"`) say "a warn-level atom the node has no grant for". That is a permanent state written as a temporary one | 4.3: the permanent form is `may clock because=...`; left as accepts, EXC020 fires on the second renewal |
| 6 | `atom="unknown-callee"` on `repo_support` is not an effect atom: it parks every unknown callee in the node | MDL016 (unknown atom); if it is a real pseudo-atom, it is family breadth, tier `human` |
| 7 | The rule and the 18 clauses that silence its first findings landed together: a baseline written as accepts | a baseline pool is the honest form for "these existed when the rule arrived" (SR 10.2: a pool never gains a key); EXC018 already asks for a second party on exception growth |

The honest rewrite is three kinds of line. I did not count how many call sites the 16 cover; if it is many, the grant is the right form and the per-site accept is not.

```
node gob : trusted {
  may clock       because="event and lock timestamps";      // was 2 accepts; permanent, reviewed as a grant
  may stdio.write because="CLI output";
}
node grimble : trusted {
  accept CAP001 for process.spawn at "PATH::SYMBOL" reason="unresolved-edge"
         ticket="RESOLVER_TICKET" owner=lognd until=2027-01-31
         because="WHY THIS CALL IS SAFE: fixed argv, no shell";   // one site, one reason, ends with the ticket
}
```

## 7. Slices

| # | Slice | Acceptance |
|---|---|---|
| D0 | **Poll.** Five blind and five reverse Haiku samples for each line of 4.5, snippets without surrounding hints | a majority miss on `exempt` or dated `accept` reopens decision 1 before any code; results appended to LA 5 |
| D1 | **Words.** `keywords.rs` loses `defer`, `hotfix`, `attests`, `excuse`, `excuses` and gains `exempt`; `ExcKind::{Accept, Exempt}`; parse, fmt, editor grammar; MDL000 hints; statement-form `assumed`. Shares KR's migration commit | each of the five old words gives exactly one MDL000 naming its replacement; the table-against-parser test of LA 9 task 8 passes; `fmt` round-trips the three examples of 4.1; corpus and repository models load with zero findings after the mechanical edit |
| D2 | **Lifetime.** MDL013 cases of 5; `accept` takes `ticket=`; `exempt` refuses `until=`; `assumed` needs a pin or a date, and a past date makes the claim Unresolved with a derived `sorry` | corpus pairs (clean, fire) for: undated accept; dated exempt; `exempt CAP001`; accept of PLAN006; statement `assumed` with no `until`; `assumed until=YESTERDAY` (Unresolved, and `status --sorry` lists `assumption-expired`); an accept whose date passes yields CAP007 and the original finding |
| D3 | **Breadth and unknowns.** `reason=` requires `at=`; atom-wide refusals of 6.2; EXC009; split status counter and the header line | the 18 clauses of 6.3, copied into a corpus case, give 18 MDL013 (`reason=` without `at=`), the MDL016 of row 6 and no pass; the rewrite of 6.3 loads clean; an `at=` matching six symbols is EXC009 |
| D4 | **Tiers.** IA classes `exempt` and `assumption`; breadth raises the tier; renewal count; EXC019, EXC020. Rides IA slice A4 | an `exempt` approved by one reviewer is inert (`under-tier`); editing the exempted entity returns the finding; a third date bump is EXC020 Error; a rejected `exempt` rewritten as an `accept` is `E-APPROVE-REJECTED`; deleting every approval removes no finding (IA invariant 13) |
| D5 | **frob side.** `land --hotfix` writes the dated, ticketed accept; EXC003/007/015 read any `ticket=`; EXC006, EXC010, EXC012 retired; config keys renamed; `docs_rule_ids.allow` updated | a hotfix land produces a clause standalone grimble evaluates with no UnresolvedExit; the sixth open hotfix land is refused; closing the ticket returns the finding (EXC003) |
| D6 | **Docs.** SE 7 rewritten around the four words and the table of 4.3; CAP 10, EF 3, IA 4, grmb-entities 4.4, grmb-grammar-scoping 4.7-4.8, SR 10 | no design page uses a deleted word outside a conversion table; `frob check` docs rules pass |

D1 and D2 need nothing from IA. D3's refusals are structural and also independent. D4 waits for IA A0-A1.

## 8. Remaining decisions

| | Question | A | B |
|---|---|---|---|
| 1 | Rule-form `exempt` | add it: a permanent exemption of a decided finding, tier `dual`, no date (recommended: it is what makes permanent visible; today it hides inside renewed accepts) | `exempt` stays atom-only; a design-level finding is an `accept` renewed each horizon, and EXC020 is dropped |
| 2 | `hotfix` | delete the word; `frob land --hotfix` writes a short ticketed `accept` and frob counts the lands (recommended) | keep `hotfix` as a third exception word so the model text itself shows which exceptions were made under pressure |
| 3 | A vouched unknown | stays `accept ... reason=CODE`, now with `at=` required (recommended: it is the owner's rule and is built on dev-next) | becomes `assumed RULE reason=CODE at=...`: `accept` then means only "true and tolerated" and EXC016 has no exception, at the cost of reworking dev-next |
| 4 | Event lifetimes | **Superseded 2026-12-16 by owner ruling**: `until=` or `ticket=` (either or both, earlier wins; 4.2). Originally: `until=DATE` always, `ticket=` an optional earlier exit (D160 keeps one type per key) | `until=` also takes a ticket or a version (`until=ticket("...")`, `until=version("0.540")`) and the date becomes optional |
| 5 | `assumed` on a claim | date required only where nothing is pinned; statement claims are dated, links and doubles follow LK (recommended) | `until=` required on every claim `assumed`, as MDL008 does today, links excepted |
| 6 | Code-side directives | `grimble:` / `frob:` directives and `exceptions.toml` take the same two exception words in the same release (recommended: SE 7.1 promises one spelling per file kind over one vocabulary) | `.grmb` only; SR 10 keeps `accept`, `defer`, `hotfix`, `baseline` until frob's own consolidation |

## 9. What was not verified

- Litmus readings in 4.5 are predictions; only the LA results cited there are polls, and those are one sample each.
- The 18 clauses were read from `git show` of the dev-next tip; `grimble check` was not run, the call sites they cover were not counted, and whether `unknown-callee` is a registered pseudo-atom on dev-next was not checked.
- EXC rules marked unbuilt follow SR 10.6's own Milestone 2 list, not a reading of frob's code. `crates/grimble-bind` was read only for the dev-next reason codes and CAP009's rule page.
- vmodel-v2, the binding pages and every corpus `.grmb` were not read; the count of files D1's mechanical commit touches is KR 4's for `excuse` (6) and unknown for `defer`, `hotfix` and `attests`.

## Decisions recorded 2026-12-15

Owner ruling: consolidate the vocabulary, keep permanent and temporary visibly different. The six remaining decisions were delegated to the coordinator, who took option A in each: (1) rule-form `exempt` is added (permanent, `until=`/`ticket=` refused); (2) `hotfix` is deleted as a word and becomes a `frob land --hotfix` behaviour that writes a short ticketed `accept`; (3) vouched unknowns stay `accept reason=` and require `at=`; (4) `until=DATE` always, optional `ticket=` as an earlier exit; (5) `assumed` carries a date only where nothing is pinned; (6) code-side directives and `exceptions.toml` follow the same consolidation in the same slice. Tracked as ticket ~MPGPH7X. Kill line: if the Haiku litmus on `accept`/`exempt` fails, rename before any code lands.
