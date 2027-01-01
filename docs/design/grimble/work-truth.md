# Work truth: what we say we will do, what we did

> **Status:** draft | **Owner:** grimble | **Decisions:** section 10 (adopted by the owner 2026-12-17, all 14 at the recommended defaults; 7 and 11 amended by the `open` clause) | **Audience:** contributor | **Implementation:** partial (built: W1 WORK010 to WORK013 in crates/frob/src/ticket/doctor_cmd.rs; W2 the register docs/design/pages.toml and WORK020/021 in crates/gob-dev/src/pages.rs; W3 `status --view plan` in crates/grimble/src/plan_view.rs over design/plan/language-v2.grmb; W4 mostly, probes and WORK004 in crates/grimble-model/src/check.rs; W5a WORK001 and WORK002 in crates/grimble-check/src/plan_header.rs; W5b first piece `grimble docs plan NAME` in crates/grimble/src/docs_plan.rs; W10a; not built: the rest of W5b (generated plan blocks in pages, GEN001, derived header), W6 to W9, W11)

One purpose: make the plan, the model, the code and the ledger one record. Today "planned" lives in four unconnected places (a slice table in a prose page, a rule id in an allow-list, a `not-built` refusal in the parser, a ticket in the ledger), and nothing compares any of them with what the code does. This page proposes one item kind for planned work, one derived "built" fact, one set of findings when claim and fact disagree, and a consolidation discipline so a written thing cannot stay outside the corpus. It builds on [vmodel-v2.md](vmodel-v2.md) (items, states, rules), [evidence-strength.md](evidence-strength.md) (levels), [independent-approval.md](independent-approval.md) (who may approve) and [drift-lock-v2.md](../shared/drift-lock-v2.md) (generated tables, `frob ack`). Names of the new clauses and rules below are proposals; keyword spelling is free before v1.

## 1. The measured mess (2026-12-17, dev-next ce921e5636)

| Fact | Count | Where it sits |
|---|---|---|
| design pages | 87 (59 grimble, 17 shared, 6 frob, plus crunk, mirror, dup, audit, README) | `docs/design` |
| lines of design prose | about 36,700 (grimble 17,025; shared 14,534; frob 4,123) | same |
| pages with `Status: draft` | 69 of 86 headed pages; 15 current, 1 historical, 1 superseded, 0 generated | hand-written header |
| pages with a `Decisions` header that is not `none` | 50; 27 pages hold an Owner/Open decisions section | prose, no register |
| pages holding a slice or build-order table | 12, about 250 slice rows (cohesion 58, language-v2 56, verb-cohesion 34, boundaries 29, concurrency 16, tutorial 12, design-guarantees 10, adoption 8, debt-forms 7, drift-lock-v2 7, links 6, crunk 5) | prose tables |
| planned or retired rule ids tracked only by an allow-list | 175 lines in `docs_rule_ids.allow` (129 planned, 19 retired, 18 diagnostic, 4 mapped, 4 reserved) | `crates/frob/tests/siblings/docs_rule_ids.allow` |
| planned syntax refused by `MDL000 not-built` | 221-line `unbuilt.rs`, 9 slice references | `crates/grimble-model/src/parse/unbuilt.rs` |
| planned language facts | 111 rows marked `planned` or `open` in LANGUAGE.md (471 lines) | hand-written, "skeleton until the generated twin exists" |
| decision log | 207 records in `decisions.toml`, generated README; the newer pages keep their own "Decisions recorded" lists instead; becomes a frozen legacy file (5.1) | `docs/decisions` |
| open tickets | 1440 (70 epics); 220 landed but still open; 966 of 1370 leaves with no acceptance criteria; 93 blocker links point at a done ticket | ledger (`frob-tickets`) |
| slice tickets for L4 to L20, V2 to V5, AD1.., DL4 to DL7, T3 to T12 | none exist yet | only the prose tables |

Every number above was true by hand count today and none can be asked of a tool. That is the finding: **the plan is not queryable, so it is not checked, so it drifts.** The lag is not carelessness. A slice lands (594 ticket ids already appear in dev-next commits) and four records need a hand edit (table row, allow-list, ticket, LANGUAGE.md row); one of the four is usually forgotten.

## 2. The model: a planned thing is an `artifact`

### 2.1 One item, existing words

A slice, a planned rule, a planned verb and a planned production are all the same thing to the model: a **deliverable**. vmodel-v2 already has the vocabulary; nothing new is needed for the shape.

| Need | Reuse | Meaning for a deliverable |
|---|---|---|
| the item | `artifact` head, `text`, `status`, `tier`, `owner` | one deliverable, one line of `text` |
| level | `design` kind (`component_design` for a rule, verb or production; `system_design` for a multi-part slice) | what it is, by the 2.1 reading of vmodel-v2 |
| why it exists | `satisfies NEED_OR_REQ` | the requirement it meets; a slice with no `satisfies` is VMOD002 (unjustified) |
| how it is proven | `verified_by CASE_OR_TEST [for OBLIGATION]`, `verified_by sorry ... ticket=ID until=DATE` | the acceptance column of the slice table, as obligations |
| state | the six evidence states of vmodel-v2 2.3, plus the authored `status` (`draft`, `accepted`, `retired`) | planned is `status accepted` with evidence `missing`/`planned`; built and verified are derived |
| the choice that shaped it | `because` on the item | a choice is the edit to the item plus its reason; there is no decision head or register for new work |
| a question waiting on the owner | `open "QUESTION"` clause, optional `option` lines, one `recommended` | deleted when answered (authoring-surface.md section 4) |

Three clauses are new and each is one fact, not a convention:

- `delivers KIND NAME` (`delivers rule FLOW006`, `delivers verb "frob stale"`, `delivers production flow_budget`): the thing whose existence in code means "built". KIND is one of `rule`, `verb`, `keyword`, `production`, `config_key`, `pack`. This is the **probe** of section 3.
- `ticket ID`: the one ledger ticket that builds the item (section 6). One item, one ticket; an epic is a parent item with `satisfies` children.
- `after ITEM`: build order between deliverables. It is an ordering edge between items, not a ticket link; the ticket `blocked-by` link stays the owner of blocking ([reserved-words.md](reserved-words.md) RW3), and a tool offers `after` as the suggested link when the tickets are created. Size, lane and wave are `size S`, `lane E` clauses read by `frob next`.

### 2.2 Worked example: language-v2 slice L4

Today this is one table row (language-v2 8): *"L4 | Earned and acyclic. The crossing table; FLOW006, FLOW007 | F2 | E | S | L2 | FV bank rows 3 and 7; a gap edge turns FLOW006 into Unresolved; the cheapest cut is stable under edge reordering"*. As an item in `design/plan/language-v2.grmb`:

```
artifact slice_l4 : component_design {
    text "Earned and acyclic: the crossing table and the two rules that read it";
    satisfies req_flow_earned;              // the requirement in flows-v2 / design-guarantees
    after slice_l2;
    delivers rule FLOW006;                  // a flow's cheapest cut is earned
    delivers rule FLOW007;                  // the flow graph has no cycle
    ticket 01MA...;                         // written when the slice ticket is created
    size S;  lane E;
    verified_by case "fv-bank/row3" for "FLOW006 fires on an unearned crossing";
    verified_by case "fv-bank/row7" for "FLOW007 fires on a cycle";
    verified_by test "flow006_gap_edge_is_unresolved" for "a gap edge makes FLOW006 Unresolved";
    verified_by test "flow_cut_stable_under_edge_reordering" for "the cheapest cut is order-stable";
}
```

What each tool says about it, end to end:

1. Before work: `grimble status --plan` lists `slice_l4: planned (delivers FLOW006: absent, FLOW007: absent; 4 obligations missing; ticket 01MA...: open)`. `frob next` offers it once `slice_l2` is built.
2. While work: the ticket's acceptance criteria are the four `verified_by ... for` obligations (section 6), copied by `frob ticket new --from slice_l4`, never typed.
3. On land: the gate of section 4 reads the item, finds FLOW006 and FLOW007 in the rule registry, the four evidence items resolve and pass, and demands one approval record.
4. After land: the item reads `built, verified`. The generated slice table gets the check mark; the allow-list rows for FLOW006 and FLOW007 are not needed because the id is now a built rule.

### 2.3 Generated tables, authored rationale

The 12 slice tables (about 250 rows) become **generated blocks** inside their pages. A page keeps the heading and a marker `<!-- gen:plan language-v2 -->`; `grimble docs plan` renders the table (slice, item `text`, lane, size, needs, state, ticket, acceptance obligations) from the items, and `cargo dev gen docs` plus GEN001 byte-compare it (drift-lock-v2 row 4). The status column is the derived state, so no author can write "built" by hand. The `Implementation:` and `Status:` headers get the same treatment (section 5.2). LANGUAGE.md's `planned` rows become the same generation over `delivers` items: a fact is `planned` because an item with that `delivers` exists with state below `built`, and `adopted` because the probe found it. This is the generated twin the checklist already asks for.

**Where authored prose still lives:** the problem, the options considered, the argument, the worked example, the litmus results. A page that is only a table and a list of choices is not a page; it is the model (section 5.3).

## 3. Planned versus actual: the built fact

### 3.1 The registry and its probes

Built-ness is read from code, never written. One **work registry** is assembled at check time from sources that already exist:

| Probe kind | Source of truth for "exists" | Today |
|---|---|---|
| `rule` | the rule declarations (the registry that generates `docs/reference/rules`, 391 files) | exists |
| `verb` | the CLI verb table (`cli-contract.md`, the clap tree; the generated cli reference) | exists |
| `keyword` | `crates/grimble-model/src/keywords.rs` | exists |
| `production` | the parser: a clause kind that is not `ClauseKind::Unbuilt` | `unbuilt.rs` lists the refused ones by hand |
| `config_key` | the config schema derives (`docs/reference/config`) | exists |
| test (`verified_by test NAME`) | the test is found by name and its last recorded result for the current digest (vmodel-v2 2.3 `verified`) | exists |

A deliverable is **built** when every `delivers` probe resolves, **verified** when additionally every obligation reaches `verified`. `not-built` is the same fact seen from the parser: `unbuilt.rs` becomes the table of productions whose probe is absent, generated from `delivers production` items; "which slice will read it" in the MDL000 message is the item's `ticket` or slice name, so the 9 hand-kept slice references cannot go stale. The check for a production remains the parser's own test (a production is built when its fixture parses as non-Unbuilt); there is no second list to keep.

### 3.2 Replacing `docs_rule_ids.allow` and `unbuilt.rs`

`docs_rule_ids.allow` exists because a document may name a rule that has no page. Its 129 `planned` rows are exactly deliverables with a missing probe; its 19 `retired` rows are items with `status retired`; its 18 `diagnostic`, 4 `mapped` and 4 `reserved` rows are not plans. The replacement: planned and retired rows move into items (a retired id carries `retired because "..."` and a `supersedes` where one exists), the other 26 stay as a small `[docs] not_a_rule` list in config. The sibling test then asks "is every id named in a document either a built rule, or the `delivers` of a live item, or retired, or in `not_a_rule`", and a built id stops needing a row, so the file is shrink-only by construction. `unbuilt.rs` shrinks the same way: each slice that builds a production deletes one refusal (already the rule in language-v2 L3) and the item flips by itself.

Do this only after section 3.3 reports run read-only for two weeks (section 9); until then the allow-list stays and the new report only compares with it.

### 3.3 Findings when the claim and the fact disagree

New family `WORK` in grimble (model and plan checks) and `frob` (ledger checks). All start Advisory in `check`, Error only where stated.

| Id | Name | Fires when | Gate |
|---|---|---|---|
| WORK001 | claimed-built-not-found | an item is `built` by hand (a generated table or a header says so) and a `delivers` probe does not resolve | Error at Land |
| WORK002 | built-still-planned | every `delivers` probe resolves and the item still reads planned (no `ticket` closed, no row flipped) | Warn; Error at release |
| WORK003 | delivers-nothing | an `artifact` of the plan tier has no `delivers` and no `verified_by`: a plan nobody can check | Warn |
| WORK004 | two-claims | two items `delivers` the same name, or two pages hold a generated-block marker for the same plan | Error |
| WORK010 | closed-without-commit | a ticket is `done` and no commit on the base names it (`~ID` or `frob:ticket`) and no `LandExempt` event | Error at close (extends `E-DONE-UNMERGED`) |
| WORK011 | landed-but-open | a commit on the base names a ticket that is still open and every `delivers` of its item resolves | Warn; today 220 tickets |
| WORK012 | open-but-built | an open ticket's item is `verified` | Warn (same finding from the other side; one message) |
| WORK013 | orphan-ticket | a non-epic ticket `implements` no item and has no acceptance criteria (the 966) | Advisory, ratcheted |
| WORK020 | page-unregistered | a design page is not in the page register (section 5) | Error in `gen --check` |
| WORK021 | open-stale | an `open` question is older than `[work] owner_days` (21; age from git of the clause) | Warn |
| WORK022 | duplicate-claim | two pages define the same keyword, rule id or clause (LANGUAGE.md checklist part 2, mechanised) | Warn; Error once the checklist is clean |

WORK010 to WORK013 need no model at all: they are the commit-versus-ledger comparison the survey did by hand (594 ids in commits, 220 open). They can ship first (section 9, slice W1) and cost nothing to adopt.

## 4. The landing gate for a slice

When the slice ticket lands (`frob land`), the gate adds one check, `plan-item`, run by the same machinery as VMOD gates ([vmodel-v2.md](vmodel-v2.md) 3.2):

| Check | Source | On failure |
|---|---|---|
| every `delivers` probe resolves in the **landed** tree (not the author's tree) | registry, run on the merge result | WORK001-style Error naming the probe |
| every obligation of the item is `verified` or a written `verified_by sorry ... ticket=THIS` that is baselined away | the evidence states of vmodel-v2 2.3 | the landing-ticket rule of vmodel-v2 3.2: an open sorry on the landing ticket is an Error |
| the item's `satisfies` parents still close (VMOD001/002 do not regress) | existing | existing |
| a new built id has its rule page and no allow-list row | GEN001, docs-ids test | existing |
| an **approval record** for the item exists at its current digest | `[[approval]]` row in the one lock | `E-LAND-NOT-APPROVED`, with the command to record it |

**Who approves.** The item's obligations are the checklist; approval is the judgement that the evidence exercises what it claims (VMOD018, which is undecidable in general). By [independent-approval.md](independent-approval.md) and the owner's standing ruling (agent approval is permanent), a **separate, capable agent that did not write the change** may record the approval through `frob approve`, with its identity, the item digest and a one-line verdict in the row; the author's own agent may not. A human is required only for items whose `level` is `need`, whose `satisfies` set changed, or that widen a permission (the price list of language-v2 5). The approval is keyed by the item digest, so a later edit to the item or its delivered rule's body stales it and `frob stale` lists it (DL2/DL3, landed).

## 5. Consolidation discipline

### 5.1 Page register and open questions

- **Page register:** one file `docs/design/pages.toml` (id, path, kind: `reference | design | audit | pilot`, owner, `supersedes`, `home_of` the facts it defines). `cargo dev gen docs-index` already generates the design map from something; make this the source so README tables stop being hand-written (the two README files cost 62 + 180 lines of hand-kept rows). A page not in the register is WORK020.
- **No decisions register.** A decision that changes the spec is the spec change: the edited item or page plus its `because`, with git history as the log. `decisions.toml` (207 records) stays as a frozen legacy file: not generated from anything, not imported into items. The newer pages' "Decisions recorded" lists stay as prose rationale.
- **Open questions** are `open "QUESTION"` clauses (optional `option` lines, one `recommended`) on any item or page, defined in [authoring-surface.md](authoring-surface.md) section 4. `frob next` and `frob owner` list them oldest first with the page and the question; answering is the edit that deletes the clause (reason in `because`, trailer `Decided-by: owner|default`). WORK021 warns on the old ones.

### 5.2 Generated headers

The `Status:` and `Decisions:` and `Implementation:` fields of a page header are generated from the register and the items it owns: Status from `pages.toml`, Decisions from the `open` questions on the page (a query, nothing else), Implementation from the derived state of the items on the page (`planned` when none built, `partial`, `implemented`). The hand-written header is replaced by a marker block; today 69 pages say `draft` with no check on when they stopped being drafts.

### 5.3 The rule for a new page, and for retiring one

1. **Every written thing is consolidated in the commit that writes it.** A new design page is added to `pages.toml`, its open questions as `open` clauses, its slices to a plan item file, its language facts to LANGUAGE.md or the items that generate it. CI (WORK020 plus the existing docs-ids test) fails otherwise. No exceptions for "draft".
2. A page is **retired** when its register entry says `adopted` and every slice item is `verified`: its rationale folds into the owning reference page (one paragraph per decision), the page becomes a stub of one line plus a redirect, and the stub is deleted one release later. `superseded-by` is already a valid status; make the register enforce that the successor exists and cites it.
3. A page that is only an **audit or opinion** has a shelf life: when its findings are tickets or items, the page goes to `docs/audits/` or is deleted. Pilots and audits do not stay in `design/`.
4. A page may not define a fact it does not `home_of` (WORK022); the checklist's part 2 becomes this check.

### 5.4 What to merge or delete now

Judged from status headers, size and overlap; each needs a skim before the delete, but none is a design anyone is still arguing.

| Page | Lines | Action |
|---|---|---|
| link-staleness-opinion.md | 109 | delete: header says `superseded-by links.md`; the decisions are in links.md |
| language-expansion.md and language-expansion-grammars.md | 276 + 278 | fold into language-v2.md (it supersedes both: the slice table of language-v2 is the authority); keep only rejected-alternative paragraphs, as decisions |
| language-audit.md | 382 | the review "that started the cleanup"; its findings are in language-v2 and LANGUAGE.md; move to `docs/audits/` |
| evidence-judge-notes.md | 31 | fold into evidence-strength.md (the code it points at, `judge.rs`, is the source) |
| keyword-renames.md and reserved-words.md | 42 + 99 | merge into LANGUAGE.md's rename section; the renames are `removed` rows with a replacement |
| pilot-code-illion.md | 622 | move to `docs/audits/` (a design pilot; section 8 asks, nothing else) or extract its asks to items and delete |
| capability-narrowing-audit.md, lint-classification.md | 230 + 196 | audits: to `docs/audits/` with a one-line link, or delete after their tickets exist |
| output-atoms.md and output-atoms-languages.md | 425 + 300 | not now: check overlap in the duplicate-claim report first |
| the ten slice-table pages' tables | about 250 rows | replaced by generated blocks (section 2.3), not deleted |

That is about 1,800 lines (5 percent of the corpus) removed or moved with no loss, and it is a list a human can veto; the larger saving is the 250 slice rows and the three README tables that stop being hand-written.

## 6. Tickets and the model

- **Link.** An item names its ticket (`ticket ID`); a ticket names its items (`implements: [design:slice_l4]`, already the ticket field, vmodel-v2 1). One direction is authored (the item's `ticket`), the other is derived and VMOD012-style disagreement is a finding, so the two cannot diverge. The commit side stays `// frob:ticket ID` and the `~ID` trailer.
- **Creation.** `frob ticket new --from-item slice_l4` writes the ticket: title from `text`, size to points (S 2, M 5, L 8), lane to a label, `after` items to `blocked-by` links, parent epic from the `satisfies` ancestor with a ticket. This creates the L4 to L20, V2 to V5, AD, DL, T3 to T12 tickets in one pass (about 80), instead of by hand.
- **Acceptance criteria are derived.** Each `verified_by ... for "OBLIGATION"` becomes one Given/When/Then-shaped criterion bound to that evidence (the `E-DONE-CRITERIA-UNBOUND` guard already checks binding). The ticket stores a reference, not a copy: `frob ticket show` renders the criteria from the item, so an edit to the item is not a stale ticket. For the 966 existing leaves: items are written for the ones that map to a design (E3, E3b, E8, E9 of the survey, about 600), and the rest get a one-time `frob ticket criteria --suggest` listing, not an auto-filled lie; leaves that cannot be mapped keep WORK013 as a ratcheted advisory.
- **Close.** `frob ticket done` runs `PM047` (nodes the ticket implements at `bound` or better, vmodel-v2 3.2) plus WORK010. After a land, `frob next` shows WORK011 tickets for a one-command close.
- **Hygiene that is not the model.** The 93 done-blocker links, the duplicates of the survey (c) and the STORE/SYSDESIGN id collisions are ledger cleanup (survey epic E0); WORK011 and a `doctor` check for done blockers keep it clean afterwards.

## 7. Where the vmodel itself is checked against the code

"Check implementation against vmodel v2" in the owner's words, measured: vmodel-v2 lists 15 rules; LANGUAGE.md lists VMOD021 `adopted (slice 4b ...)`, VMOD022 and VMOD023 `planned`, VMOD020 `open: no design row found`. The work registry makes that list a query: every VMOD id in section 2.4 is a `delivers rule` of an item, so `grimble status --plan --family VMOD` prints each id as built or not and which slice owns it. Two gaps this already shows by reading: ids with a design row and no item (VMOD020 has no row at all), and pages whose `Implementation: planned` header contradicts rule pages that exist (vmodel-v2 itself, whose header says `planned` while `docs/reference/rules` holds VMOD018). The derived header (5.2) removes both.

## 8. Audits, pages and recommendations are items too

Owner lean: yes. An audit is where most of the corpus's unconsolidated advice comes from: `docs/audits` holds 37 pages (5,077 lines) and `library-reuse-audit.md` (219 lines, `historical`) sits in `design/` although it is an audit. Their recommendations are sentences; nothing asks whether they became a ticket, a rule or text.

### 8.1 Heads and lifecycle (add three; no `decision` head)

| Head | One fact | Key clauses |
|---|---|---|
| `page` | a row of the page register of 5.1 (no second register) | `path`, `kind` (`reference`, `design`, `audit`, `pilot`), `home_of` facts, `supersedes` |
| `audit` | one audit run: what was read, when, of what tree | `source` (page), `tree` (commit), `date`, `scope` |
| `finding` | one claim of an audit or a design page, with what it recommends | `text`, `severity`, `recommends ACTION`, `resolved_by TARGET` |

`recommends` is one of `ticket`, `item`, `rule`, `doc`, `none` (an observation). `resolved_by` names what now holds it: `ticket ID`, an item, `rule ID`, or `doc PATH#anchor`. A finding that `recommends none` is prose with a name; it is never counted.

Lifecycle of a finding, and of a recommendation inside a design page (same machine):

`proposed` -> `accepted` | `rejected` (needs `because`) | `deferred until=DATE` -> **consolidated** -> `built` -> `verified`.

Only `proposed`, `accepted`, `rejected`, `deferred` are authored (an edit to the finding sets them, with `because`; a rejected alternative is `rejected "ALT" because` on the finding). **Consolidated, built and verified are derived**: consolidated means every `resolved_by` target exists (ticket in the ledger, item in the plan, rule id in the registry or an item that `delivers` it, anchor in the doc); built and verified are the states of 3 and vmodel-v2 2.3 read through that target. So nobody can write "consolidated" and be wrong, the same way nobody can write "built".

### 8.2 Who turns a recommendation into work

Mechanical and judgement parts are separate, so an agent does the first and a reviewer the second.

1. **Capture (at write time).** `frob audit new NAME` scaffolds the page and its `audit` item; the author writes each recommendation as a `finding` (the page's table of recommendations is then generated, as in 2.3). A page of recommendations with no findings is WORK020 plus WORK031 (below). Prose stays rationale.
2. **Triage (within 14 days).** `frob triage PAGE` lists the unresolved findings and, per finding, prints the proposed edit it can generate with no judgement: a ticket (`frob ticket new --from-item`, 6) when `recommends ticket`; an item with `delivers` when `recommends rule` (the audit's "rule that would have prevented it" column is exactly a `delivers rule`); an `open` clause when the finding asks the owner a question; a doc anchor stub when it is text. The triager (a person, or a separate agent per independent-approval) sets accept, reject-with-because or defer. The tool writes the targets and the `resolved_by` lines; nothing else needs hand-editing.
3. **Fold the text.** For `recommends doc`, the paragraph is moved to the owning reference page's anchor in the same commit and the audit keeps one line. This is the only step that is authored prose, and `home_of` says which page owns it.

### 8.3 What marks a page consolidated, and retirable

| Page kind | Consolidated when | Retirable when | Then |
|---|---|---|---|
| audit | every finding that recommends something is terminal: rejected with `because`, deferred with a date, or `resolved_by` an existing target | consolidated, plus 30 days (a re-read window) | move to `docs/audits/` if in `design/`; the page shrinks to its generated findings table; never deleted while a finding is `deferred` |
| design page | every open question is an `open` clause, every slice is an item with a ticket or built, every language fact is in LANGUAGE.md or generated from items | consolidated and every item `verified` | rationale folds into the owner page (5.3), page becomes a one-line stub, deleted one release later |
| pilot | its asks are findings, consolidated as an audit | same as an audit | same |

The page's `Status:` header reads `consolidated 7/10` (derived). `frob docs retire PAGE` does the move or stub only when the derived state allows it.

### 8.4 What flags the gap

| Id | Name | Fires when | Surfaces in |
|---|---|---|---|
| WORK030 | unconsolidated-finding | a `proposed` finding (or an `open` question on a design page, see WORK021) is older than `[work] triage_days` (14) | `frob next`, `doctor`, Warn; Error at release |
| WORK031 | recommendation-outside-an-item | a page of kind `audit` or `pilot` has none or fewer `finding`s than its recommendation table has rows (counted from generated-block markers, not prose) | Warn |
| WORK032 | dangling-resolution | a `resolved_by` target no longer exists, or the ticket is closed with no commit (WORK010) | Error |
| WORK033 | stale-finding | the finding's probe (a `delivers` or a rule it names) says the problem is gone or the tree moved more than `[work] audit_tree_days` (60) with the finding still `accepted`: re-verify or close | Advisory |

`frob next` order: unconsolidated findings oldest first, then landed-but-open tickets (WORK011), then the ready slices of 2.2. One list, from the one model.

### 8.5 Worked example: `library-reuse-audit.md`

The page has a top-10 table (section 7; D2 glob semantics, L1 import resolution x5, D1 lexical joins x13, D5 test detection, ...), each row with a merge target and a "rule that would have prevented it". The survey's E7 epic (36 + 19 tickets, first D0M6GG for D1) already covers part of it; I did not verify which of the 10 rows are linked, which is the point: no tool can say.

```
audit audit_library_reuse {
    source "docs/design/library-reuse-audit.md";  tree "e8bc633304";  date 2026-12-15;
}
finding lr_d1 in audit_library_reuse {
    text "D1: 13 lexical path joins; merge into gob_path::lexical";
    severity medium;  recommends ticket;
    resolved_by ticket 01M...D0M6GG;              // exists, open: state consolidated
}
finding lr_d2 in audit_library_reuse {
    text "D2: scope globs mean different things in lease overlap and coverage";
    recommends ticket;                            // nothing yet: WORK030 after 14 days
}
finding lr_rule_owner_clone in audit_library_reuse {
    text "a rule that fails a second copy of an owner's logic";
    recommends rule;  resolved_by item rule_owner_clone;   // delivers rule ARCH0xx
}
finding lr_d8 in audit_library_reuse { status rejected; because "hashing waits for the gob-text split"; }
```

Triage of this page: `frob triage` lists the unlinked rows (the audit is 2026-12-15, so past 14 days: WORK030 on each), generates tickets for them (their acceptance is the page's own "merge target" sentence, copied by reference), creates the `rule_owner_clone` item whose `delivers rule` stays unbuilt, and records the rejected ones. When all ten are terminal and 30 days pass, the page is retirable: it moves to `docs/audits/`, which is where it belongs by kind (it is the only audit in `design/`), its table becomes generated, and `Status: historical` becomes `consolidated 10/10`. The Lithos friction audit works the same way: its 11 tickets (survey E6, PGBHET first) are the `resolved_by` targets, and a friction row with no ticket is the WORK030 finding.

## 9. Slices

Cheapest useful cut first: read-only reports, no new grammar. Points are 1 to 13 as in the ledger; the cut W1 to W3 (7 points) gives the owner the whole picture before anything is enforced.

| Slice | Content | Points | Needs |
|---|---|---|---|
| W1 | `frob doctor` / `frob next` report WORK010 to WORK013 from the ledger and `git log` (no model); fixture: a ticket landed but open, closed with no commit | 2 | none |
| W2 | `pages.toml` and the report WORK020/021 (read-only); the page header Status check against the register; nothing blocks | 2 | none |
| W3 | `grimble status --view plan` (built; the view spelling matches `--view vmodel`) over a first plan file `design/plan/language-v2.grmb` with L0 to L20 as items (`artifact`, `satisfies`, `verified_by`, `after`; `delivers`/`ticket`/`size`/`lane` parsed and `Unbuilt` until W4); compares to the registry; table renders to stdout only | 3 | W2 |
| W4 | `delivers` probes: rules, verbs, keywords, productions, config keys; WORK001 to WORK004; the registry replaces nothing yet. Built: the probes (`grimble` verbs by the command tree, productions by their parser fixture, config keys by the linked tables; a `frob` verb or an unlinked table stays `unprobed`, `pack` has no probe), WORK004 as a rule, WORK003 as an advisory line of `status --view plan` (the check rules have no advisory severity). Open: WORK001 needs a built claim and WORK002 needs the item ticket's ledger state (W5a below reads the page header instead) | 5 | W3 |
| W5 | generated plan blocks in the 12 pages (`<!-- gen:plan -->`), GEN001, derived `Implementation:` header. First piece built (W5a, ticket 01MA57MR6CG7JMT33JF374814W): WORK001 and WORK002 as check rules over the hand-written `Implementation:` header of `docs/design/**/X.md` against the probes of `design/plan/X.grmb` (`implemented` or `built` with an absent probe is WORK001; `planned` with every probe found is WORK002, Error because the check rules have no Warn). Probes in the check are rules, keywords and productions; verbs and config keys stay quiet. Built (W5b first piece, ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP): `grimble docs plan NAME` prints the slice table of `design/plan/NAME.grmb` as markdown, state derived from the probes. Not built: the ticket-closed half of WORK002 (ledger state), the generated blocks in pages, GEN001 and the derived header | 3 | W4 |
| W6 | replace `docs_rule_ids.allow` planned/retired rows and the `unbuilt.rs` slice names by items; keep `not_a_rule` | 3 | W4, two weeks of W3 reports clean |
| W7 | the `plan-item` landing gate and `E-LAND-NOT-APPROVED`; agent approval through `frob approve` with item digest | 5 | W4; DL4 (reviewer identity) |
| W8 | `frob ticket new --from-item`, derived acceptance criteria, `frob ticket criteria --suggest`; WORK013 ratchet | 5 | W4, W7 |
| W9 | `open` clause on items and pages (authoring-surface A2), generated page `Decisions:` header, WORK021 as Warn; `decisions.toml` frozen | 2 | W2 |
| W10 | the section 5.4 merges and moves (docs only; one commit per page) First piece built (W10a, ticket 01MB7EQG692MN2KB7231ESTW5Q): link-staleness-opinion.md deleted (its decisions are in links.md); its `pages.toml` row and both index rows removed; links from other pages now name it as removed text. Decision: the other 5.4 rows stay open, each needs its own skim and link rewrite | 3 | W2 |
| W11 | `page`, `audit`, `finding` heads; `frob audit new`, `frob triage`; WORK030 to WORK033 read-only first; move `library-reuse-audit.md` as the pilot | 5 | W2, W4, W8 |

## 10. Owner decisions, with recommended defaults

**Adopted 2026-12-17: the owner accepted all 14 rows at the recommended default.** The table below is now the record; the next work is the slices of section 9, and the surface for intake and owner questions is in [authoring-surface.md](authoring-surface.md).

| # | Question | Recommended |
|---|---|---|
| 1 | Is a planned deliverable an `artifact` with `delivers`, `ticket`, `after`, or a new head `plan`/`slice`? | `artifact`; no new head. The three clauses are additive and parsed as `Unbuilt` until W4 |
| 2 | Are the plan items one file per prose page (`design/plan/language-v2.grmb`) or in the page itself? | one `.grmb` per plan under `design/plan/`; the page holds a generated block, so the model stays checkable by `grimble check` |
| 3 | Where is built-ness decided for a production: a fixture parse or an AST flag? | a fixture that parses as non-`Unbuilt`; no second flag |
| 4 | May `frob land` fail when an item's probe is absent (W7), or only report? | report through W6; fail at W7, with the first release after as Warn |
| 5 | Is `E-LAND-NOT-APPROVED` satisfied by a separate agent alone? | yes for slice items; a human for needs, `satisfies` changes and widened permissions (matches the standing agent-approval ruling) |
| 6 | Acceptance criteria derived from obligations: copy into the ticket or render by reference? | by reference; copying recreates the drift |
| 7 | Open-question age limit (WORK021) | 21 days (`[work] owner_days`); Warn; `frob next` lists oldest first |
| 8 | Delete or move the pages in 5.4 now? | yes, in W10, after a skim; keep the `superseded` stub for one release |
| 9 | Keep `docs_rule_ids.allow` after W6? | no; keep only `not_a_rule` (26 rows) in config |
| 10 | Allocate WORK as a new family, or fold into DOC/PM/VMOD? | new `WORK` family (ledger-versus-code checks have no home today); ids per the allocation rule in LANGUAGE.md |
| 11 | Retire the page header hand-written fields (Status, Decisions, Implementation)? | yes, generate all three (W5, W9) |
| 12 | Are `audit`, `finding`, `page` first-class heads (no `decision` head)? | yes, three new heads, additive and `Unbuilt` until W11; no head for "recommendation" (it is a finding clause) |
| 13 | Triage window and who may triage | 14 days; any person or a separate agent; the author's own agent may not mark its own findings accepted |
| 14 | Do audits stay in `design/` or only `docs/audits/`? | only `docs/audits/`; WORK020 flags an audit page in `design/` (library-reuse-audit.md moves first) |
