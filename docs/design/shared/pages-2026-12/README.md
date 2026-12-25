# One home for every fact: how the pages stay few and true

> **Status:** draft | **Owner:** frob | **Decisions:** the owner said yes to all six questions, 24 December 2026 | **Audience:** contributor | **Implementation:** planned

**Agreed, not built yet.** The owner said yes to [all six questions](#what-the-owner-decided) on 24 December 2026, and the tickets were entered in the ledger the same day. Six decisions with a snippet each, 19 tickets, and a list of pages that go. [tickets.json](tickets.json) holds the tickets and lists in full.
The numbers were measured on 24 December 2026. This folder goes when the last ticket of its list is closed.

## The three questions

| Question | Answer |
|---|---|
| How do the pages stay organised? | Nobody sorts them. A page stays while something that is not a page names it: the model, the code, a front page or an open ticket ([PG1](#pg1)). What is not decided sits in a folder named after the ticket that waits for the answer, and goes with it ([PG2](#pg2)). Nobody types whether a page is a draft: its place says it ([PG3](#pg3)) |
| Can the pages be tied to grimble? | Yes, from the model to the page. `documented_by "PAGE#SECTION";` stands on a flow, a contract, a claim, a goal. When the design of that item changes, somebody looks at the section again. Editing the page asks for nothing ([PG5](#pg5)) |
| What about generated pages? | Only what a program or the model already knows, in one copy, written when work lands and never by a builder. The version number leaves their first line: for its sake alone the 13 releases since 5 December rewrote 403 to 773 files each ([PG6](#pg6)) |

If only three things are done: the clean-up (PN04), the two rules that keep it clean (PN08, PN09), and the tie to the model (PN16). PN19 costs two points, and a release no longer rewrites 773 files.

## What is wrong today

| | Measured on `dev-next` |
|---|---|
| Pages nobody needs | 285 written pages with 1.7 million words. 100 of them (485,000 words) are named only by other pages |
| Pages come and never go | since 30 November 100 design pages came and 2 went |
| Lists kept by hand | `docs/design/pages.toml` was complete on 18 December: 94 of 94. Six days later it misses 23 of 130. The hand-written index beside it misses 86 of 129 |
| Rules for retiring a page | five, all different, none of them built |
| Typed state | 80 of the 99 design pages that stay say "draft". 22 of those say in the same line that they are built, or partly built |
| Names of things that do not exist | 195 rule names count as planned; for 112 the ticket noted beside them is closed. 63 commands that do not exist, in 180 places; 28 of those say so |
| Copies typed by hand | 393 table rows about 238 built rules, on 38 of the pages that stay |
| What it leads to | 48 contradictions between pages, found by the review of the language in December |

**Words**

| Word | Means |
|---|---|
| page | a markdown file in this repository. **Written**: by a person or an agent. **Generated**: by a command, from code or from the model |
| item | one block of the model in `design/*.grmb`: a part (node), a flow, a contract, a claim, a goal |
| ledger | the branch `frob-tickets`, where the tickets live |
| front page | a markdown file in the root folder, such as `README.md` |
| land | to reach the branch `dev-next`. The **quick checks** run before that (throughput plan) |
| second look | somebody reads a section again, then edits it or says with `frob ack` why it still holds |
| Unresolved | the checker could not find out. It never means "fine" |

## Where each fact lives

| Fact | Home | Everywhere else |
|---|---|---|
| which parts exist, who may do what, what must hold | the model, `design/*.grmb` | printed from it, or a link |
| what a rule, command, setting or word is | the code that declares it, printed in `docs/reference/` | printed, or a link |
| how a part works and why; what was refused and why | one section of one page in `docs/design/` | a link |
| how to use it | `docs/guides/`, `docs/tutorial/` | a link |
| what is planned, by whom, how far | the ticket | `(planned)` behind the name |
| research, audits, proposals, reviews | `docs/scratch/<ticket>-words/`, until the ticket that waits for the answer lands | nobody names it |
| what changed | `changelog.d/` | |
| what a page said before | git | |

The life of a page:

```
 ticket K7Q2HM4 waits for an answer     decided, in one change                    built
 docs/scratch/K7Q2HM4-lease-expiry/ --> docs/design/shared/leases.md         -->  "(planned)" goes
   research, polls, two sides             "## Expiry (planned)", why, refused      the model: documented_by "...#expiry"
   nobody builds from it                the folder is deleted, git keeps it        fields and rules are printed
```

---

<a id="pg1"></a>

## PG1. A page stays while something needs it

**Question.** Who says which pages are needed?

**For a list kept by hand.** One place shows the owner and the purpose of every page, also of a page that no code knows. That is why `pages.toml` was made.

**For a computed answer.** The list was right for less than six days. A row is as quickly written as a page, so it proves nothing. Today's rule DOC007 follows links from an index that names every page: it can hardly fire.

**Decided: computed.** A page is needed when something that is **not a page** names it. Links between pages do not count, because that is how the 100 survive.

```
docs/design/grimble/grmb-planning-grammar.md: error DOC007: nothing needs this page (4,171 words)
  12 pages name it. Pages do not count: two pages would keep each other alive.
  No model item, no code, no setting, no front page and no open ticket names it.
    it explains something  -> name it there, with its full path
    it does not any more   -> delete it; git keeps it
```

This page is needed. The parser follows it but calls it by the name of the page it was cut from, "grmb-spec 11.1". One line repairs that:

```rust
// crates/grimble-model/src/parse/plan.rs
//! Parsing of the planning items: contextual words are recognised by position.
//! The grammar: docs/design/grimble/grmb-planning-grammar.md#111-grammar-ebnf
```

**Rules**

1. What counts: an item of the model; code, a test, a setting, a workflow, a script, also in a comment; a front page; an open ticket. A page that is compiled into a program counts as named.
2. What does not: another page, an index, a generated file, a changelog entry, a list of pages or names, anything in `docs/scratch/`.
3. "Names it" means the path from the root, or the file name when only one page has it.
4. The ledger cannot be read: a page that only a ticket could save is Unresolved, not an error.
5. The register `pages.toml`, `cargo dev pages`, its rule WORK020 and the two hand-written indexes go. One index stays, `docs/README.md`, and it is generated.

<a id="pg2"></a>

## PG2. What is not decided leaves with its ticket

**Question.** Where do research, audits and proposals live, and how do they leave?

**For the ticket branch.** Text there is dead: a search in the tree does not find it, nobody takes it for the truth, and there is nothing to clean up.

**For a folder in the tree.** The ticket branch is generated. Its files were renamed 1,247 times in four days, there is no command to attach a page, and no link is checked. In the tree a proposal is reviewed like code. Without a place that expires, such pages end up among the decided ones.

**Decided: a folder in the tree**, named after its ticket, with a rule that empties it. All 8 test readers said they would not build from a page in such a folder.

```
docs/scratch/K7Q2HM4-lease-expiry/
  README.md      the proposal and both sides
  audit.md       | 3 | clocks differ between machines | rejected, because the lease stores a length, not a time |

docs/scratch/K7Q2HM4-lease-expiry: error DOC009: ticket K7Q2HM4 lands or is closed, its folder is still here
  move what was decided to its page, then delete the folder
crates/frob-lease/src/lib.rs:41: error DOC009: names a file in docs/scratch, which leaves with its ticket
  name the page that stays: docs/design/shared/leases.md#expiry
```

A year later, "did we ever think about this?":

```sh
git log --diff-filter=D --format=%h -1 -- 'docs/scratch/K7Q2HM4-*'     # prints 9c1e44d0b7a
git show 9c1e44d0b7a^:docs/scratch/K7Q2HM4-lease-expiry/README.md
```

**Rules**

1. The folder carries the handle of the ticket that **waits for the answer**, not of the research ticket: the research lands first, and a ticket is over when it has landed. An epic will do as well, then several tickets write into one folder.
2. When the waiting ticket lands, the folder is gone. The same change writes what was decided, why, and what was refused (heading "Refused") into the page it changes.
3. Nothing outside the folder names a path in it. Tickets may, and the generated index lists the folders under "Not decided".
4. Each recommendation of an audit has a ticket or "rejected, because". Otherwise the folder cannot go.
5. At most eight folders at a time, a setting. It is counted on the tree that lands, so two tickets cannot slip past it side by side.
6. This replaces the five rules for retiring a page: no stub, no archive, no 30 days.

<a id="pg3"></a>

## PG3. Nobody types a state

**Question.** 198 pages carry a line with status, owner, decisions, audience. Keep it?

**For the line.** It can be read everywhere, also without the tool. "Superseded by X" cannot be worked out from anything.

**Against it.** The rule that checks it (DOC003) checks the spelling, not the truth. Kubernetes had the same trouble with its proposals: some that had shipped were not marked so ([source](#sources)).

**Decided: the line goes.** With PG2 only decided pages are left in `docs/design/`, so there is nothing to say. A page that is superseded is deleted. What a decided page promises and the program lacks is marked at the spot, with one word.

```diff
 # docs/design/grimble/grmb-lexical.md, today: "draft" and "implemented" in one line
-> **Status:** draft | **Owner:** grimble | **Decisions:** D6, D58, D65, ... | **Audience:** rule author | **Implementation:** implemented
-One purpose: how a .grmb file is tokenised, ... Normative; implemented in grimble-model (lex, parse, keywords).
+How a .grmb file is cut into words, which words are reserved, and how files include each other.

 # docs/design/shared/packs-and-plugins.md, line 81
-| external | URL plus content digest, fetched by `grimble packs update` | pinned in the lock, optional signature |
+| external (planned) | URL plus content digest, fetched by `grimble packs update` | pinned in the lock, optional signature |
```

**Rules**

1. `(planned)` stands behind a name, in a table row, or at the end of a heading. It covers the name, the row, or the section.
2. It is checked both ways. A name that does not exist and is not marked is an error. A marked name that exists is an error too: take the word away. An open ticket must name what is planned.
3. It means the same as `planned` in the model (decision 41 of the language review): not built yet, and the checker says when that is no longer true. All 8 test readers understood it that way. The page is stricter in one point: the ticket is a must. In the model it may be left out, because a release stops there.
4. The first sentence under the title says what the page is for. The index prints it.

<a id="pg4"></a>

## PG4. Print it or check it, tie nothing by hand

**Question.** The same fact is needed on two pages. What keeps them equal?

**For tying them by hand** (chapter 10 of `documentation.md`: pairs, included text, 17 rules, none built). Two readers may need two wordings, and a check of names cannot see that two sentences disagree.

**Against.** Two readers sorted the 48 contradictions without seeing each other's answers. Printing would have prevented 12, a check of names, examples and states about 14. A pair would have caught 4 to 7, if somebody had tied it before, and only 3 of those could be seen by a writer. For 12 to 14 a new decision was needed. 325 of the 594 rows in `frob.lock` were acknowledged in three moments: nobody reads that way. Nobody has measured that a pair helps.

**Decided.** What a program knows is printed. Names are checked. Everything else has one home and a link.

`docs/design/shared/sibling-contract.md` describes the JSON document that grimble and crunk hand to frob. Its table has 18 rows typed by hand, the type has 20 fields, and the page was edited 7 times since 30 November without anybody noticing. Printed, it cannot happen. What the typed rows say beyond the comments in the code moves into those comments first:

```markdown
### 3.2 Top-level fields

<!-- gen:fields:sibling_document:start -->
| Field | Type | Needed | Meaning |
|---|---|---|---|
| `schema_version` | text | yes | Contract name and major. |
| ... 17 more | | | |
| `not_run` | object | no | Rules a tiered run left undecided; omitted by products without tiers. |
| `weakened_by_config` | list of text | no | Policy weakened from outside the model ... |
<!-- gen:fields:sibling_document:end -->

A product without packs leaves out `packs` and `packs_digest` together, never one of them: ...
```

`sibling_document` is the contract in `design/model.grmb`, and its `shape` leads to the Rust type. The meanings are the comments on its fields. Why the two fields go together is a reason, so a person writes it.

**Rules**

1. A printed block may stand on any written page: rules of a family, fields of a contract, a scenario of the model. The pattern exists for one list on one page (`gen:keywords`).
2. Backticks are a promise. A rule, command, flag, setting or path of this repository that stands in them exists, or is `(planned)`. What was refused or removed stands without them, or below a heading "Refused", which is not checked. README and guides have such a check today, design pages do not.
3. A typed table row about a built rule is an error: print it, or link to the rule's page.
4. An example in `grmb` or `grl` parses, or stands in a planned section.
5. The limit: two sentences can still disagree when every name in them exists. `documentation.md` says "There is no mdbook site" in line 45 and builds one in line 206. One home per fact is the only remedy, and no tool checks it.

<a id="pg5"></a>

## PG5. The model names the page

**Question.** Should the pages be tied to grimble, and from which side?

**For a line in the page** (`describes flow:...`). It moves with the page and vanishes with it, and it works without grimble. Twenty agents do not meet in one model file.

**For a clause in the model.** 45 lines of the model already point at pages, through `ref`. An item can name one place at most, so "one home" holds by itself. A page cannot excuse its own existence.

**Decided: the model.** `documented_by` says it better than `ref`: without help, 4 of 4 testers wrote that word, and all 8 readers expected a tool to check that the page exists. `ref` keeps one meaning, a place in the code.
Refused: `ref` on an `artifact` and `documented_by` on everything else. That would be two words for one thing, and a reader would have to know which item takes which.

```grmb
// design/model.grmb
/// The one document every goblin emits for `frob check` to host.
contract sibling_document {
  shape "crates/gob-check/src/sibling_doc.rs::SiblingDocument";
  versioning(scheme=semver, current="1.1.0", compat=backward);          // was 1.0.0
  documented_by "docs/design/shared/sibling-contract.md#3-the-document";
}

/// Grimble reads models and code, never the network.
claim grimble_has_no_network {
  never grimble uses net;                                               // checked in every run
  documented_by "docs/design/grimble/system-requirements.md#r-herm-1";   // why it matters
}
```

```
design/model.grmb:343: error DRIFT001: contract sibling_document changed, its section was not looked at
  changed: versioning current "1.0.0" -> "1.1.0"
  section: docs/design/shared/sibling-contract.md#3-the-document
  edit the section in this ticket, or: frob ack docs/design/shared/sibling-contract.md#3-the-document --reason "..."
```

**Rules**

1. `documented_by` may stand on every item with a body, once. It names a written page, a heading on it, or the id of a table row, as `ref` does today. Not a generated page, not `docs/scratch/`. An `artifact` must say where it stands: `documented_by` for a page, `ref` for code. The 45 lines that point at pages are rewritten, and so are the examples in the language review (decisions 9 to 12, 47 and 48, the one-page sheet, the worked example).
2. A second look is asked for only when the design of the item changed and the section was not edited in the same ticket. `accept`, `may`, `verified_by`, `monitored_by`, `sorry`, comments and the order of lines are not design here. On the commits since 10 December that makes 40 second looks in 14 commits, out of 1,370.
3. Editing a page never asks for anything.
4. An item without a page is not wrong. `grimble status --view docs` lists them, the goals of people first: those are the guides that are missing. No item is made up to hold a page: the model has 8 nodes, there are about 100 design pages, and the code names most of those ([PG1](#pg1)).
5. A promise that a tool can check belongs in the model as a `claim`. The page then says why.
6. A page moves: `frob doc remap` rewrites the lines in `design/` too.
7. `frob agent brief` names at most three sections to read first: those of the items whose code the ticket touches, then those the touched files cite. That is how an agent finds the right page without reading an index.

<a id="pg6"></a>

## PG6. Generated pages

**Question.** What may be generated, who writes it, and how many copies are there?

**For keeping them in the repository.** They can be read on GitHub, searched, and seen in a diff. The owner decided that (section 3 of `documentation.md`).

**Against.** They are the most frequent merge conflict. 255 commits since 30 November touched `docs/reference/`, 142 the index. The text of a rule is stored three times: beside its declaration, in `docs/reference/`, and again in three crates.

**Decided: they stay in the repository, in one copy, without a version number, and no builder writes them.** The version number costs a commit like `1d28b70364b` at every release. 666 files, all changed like this one and in no other line. Since 5 December that makes 13 commits and 8,245 changed files:

```diff
 # docs/reference/rules/DOC007.md
-<!-- GENERATED by frob v0.533.7: DO NOT EDIT. Regenerate: cargo dev gen rules. Source: rule declarations -->
+<!-- GENERATED by frob v0.533.8: DO NOT EDIT. Regenerate: cargo dev gen rules. Source: rule declarations -->
```

| Generated today | Files | From now on |
|---|---|---|
| `docs/reference/rules/` | 441, 1.3 MB | stay |
| copies of 313 of them in `frob`, `grimble`, `gob-product` | 313, 0.9 MB | go: `explain` prints a rule from its declaration, with the examples beside it (PN14) |
| `docs/reference/`: commands, settings, crates, directives, languages, words, rule language | 11 | stay |
| `docs/schemas/` | 6 | stay: other programs read them |
| `docs/tutorial/MANIFEST.toml` and `packs/*/generated/` | 4 | stay: programs read them |
| `docs/README.md` | 1 | stays, the only index, made from the first sentence of each page |
| `docs/decisions/README.md` | 1 | goes with the register (Z5Q6808) |
| `fidelity.md` and `tool-stages.md` in `docs/reference/` | 2 | written by hand, so they move to `docs/guides/` (PN02). Then the folder says it: everything in it is generated |

**Rules**

1. A generated page holds only what the code or the model declares. The same commit gives the same bytes: no date, no version, no count from the ledger, no network.
2. The quick checks write them when work lands (FL11 of the [throughput plan](../throughput-2026-12/01-design.md#fl11)). A builder leaves them out, with the one exception named there. The same holds for printed blocks: the builder leaves the old block standing.
3. Nobody acknowledges a generated page, and `documented_by` cannot point at one: point at what it is made from.
4. A program prints from its declaration, never from a copy of the page.
5. A page that an AI agent writes from the code is a **written** page. It needs a reason to exist like any other (PG1). In a study at ETH Zurich, files written by a model for agents did not help them and made each task more expensive.

---

## What is not built any more

Chapter 10 of `documentation.md` (450 lines) shrinks to the table and the rules above; its section 3, which page is generated from what, stays. Gone are pairs of sections, included text, `frob:defines`, the crate `gob-docsync` and the 17 rules SYNC001 to SYNC017. No open ticket asks for any of it.
The rule for stated default values (SYNC010) comes back when somebody finds a wrong one: among the 48 there was none.

## Pages that go

The owner agreed to this list on 24 December 2026. The tickets delete the pages; until they land, every page is still there. Which line points at which page is in [tickets.json](tickets.json) under `pages`.

| Of the 100 | Pages | Words | What happens |
|---|---|---|---|
| nothing points at them | 31 | 32,000 | go first (PN04). Eleven of them end with 61 small observations that were never filed. Each gets a ticket or a "rejected", then the page goes |
| other pages still point at them | 43 | 369,000 | first the reason moves to the lines that point at them, then they go (PN05, PN06, PN07; one goes with the decision register, Z5Q6808) |
| the code needs them but does not name them | 12 | 30,000 | stay, with one line in the code (PN03) |
| they belong to work that is not finished | 14 | 54,000 | wait for their tickets; two proposals of this month are among them |

32 more pages are held only by an open ticket. They come up when it closes.
One page needs care: `docs/design/grimble/language-audit.md` is where `LANGUAGE.md` keeps its reasons. 11 rulings there name it as their source, so they move first.

<details><summary>The 74 pages by name</summary>

<!-- gen:pages:start -->
**Nothing points at them (31)**

- `docs/audits/` (27): binding-duplication, completeness-2026-12, correctness-2026-12, crunk-pilot-2026-12, crunk-pilot-2026-12b, crunk-pilot-2026-12i, crunk-pilots-2026-12g, docs-2026-12g, docs-accuracy-2026-12h, docs-completeness-2026-12m, docs-pilot-2026-12, grimble-effectiveness-2026-12g, grimble-pilot-2026-12, grimble-pilot-2026-12b, grimble-pilot-2026-12c, grimble-redteam-2026-12f, grimble-redteam-2026-12g, grimble-redteam-2026-12h, grimble-redteam-2026-12j, perf-correctness-2026-12k, performance-2026-12, refactoring-2026-12, security-2026-12, security-2026-12b, security-2026-12c, security-2026-12g, security-2026-12l
- `docs/design/grimble/` (1): model-caps-review
- `docs/design/grimble/salvage/` (2): boundaries.primary-draft, debt-forms.primary-draft
- `notes/v1/gap/` (1): README

**Reasons move first (43)**

- `docs/audits/` (4): code-pattern-taxonomy-2026-12, frob-pilot-2026-12, reuse-duplication-2026-12e, rules-gate-pass3-2026-12
- `docs/design/crunk/research/` (4): run1-ai-slop-and-designers, run2-process-motion-i18n-trust, run3-gaps-and-structure, tickets
- `docs/design/grimble/` (4): capability-narrowing-audit, language-audit, link-staleness-opinion, pilot-*
- `notes/` (1): README
- `notes/research/` (14): calculi, cicd-survey, crunk-design-2026-10-08, docgen-survey, docs-survey, grmb-r1-synthesis, jira, lint-reuse-research-2026-10-08, neatness, paradigms, reading-list, rule-languages, rust-ecosystem, text-shaping-spike
- `notes/research/grmb-corpus/` (1): README
- `notes/research/grmb-evidence/` (2): cycles, evidence
- `notes/review/` (5): audit-design, design-consistency, mirror-audit, plugin-security-audit, trust-ux-audit
- `notes/v1/` (7): agent-usage, cli-surface, gates-and-rules, graph-lang-dsl, ops-and-integrations, strata, tickets
- `notes/v1/gap/` (1): B-backlog
<!-- gen:pages:end -->

</details>

## Tickets

All of this was entered in the ledger on 24 December 2026. **Do not enter it a second time.** 19 new tickets, 60 points; [tickets.json](tickets.json) has the full id of each, with body, acceptance and files.

Five tickets are left to close. `A8S2DC5` and `77481EF` are built, but the tool closes no task without a measured record (bug `79RCDVV`). The other three wait for PN08 and PN14.

These share no file, so they can run side by side: PN03, PN04, PN05, PN07 and PN19 in step 1; PN09 and PN10 in step 2, then PN08, which changes the same crates as PN09. PN14 touches rule declarations in many crates and runs alone. So does PN15 at the very end, because it changes nearly every page.

<!-- gen:tickets:start -->
| Key | Id | Ticket | Points | Needs |
|---|---|---|---|---|
| | | **1. Clean up** | 20 | |
| PN01 | `GB57GZF` | Put the page plan of December 2026 into the repository | 1 | - |
| PN02 | `7MPZHCB` | One page says where each fact lives: documentation.md gets shorter | 3 | PN01 |
| PN03 | `0NHCK03` | Twelve pages that stay: the code names them | 2 | PN01 |
| PN04 | `PCD35WG` | Delete 31 finished audits and drafts that nothing points at | 3 | PN01 |
| PN05 | `YD5R45T` | Move the reasons out of notes/v1 and notes/review, then delete those pages | 3 | PN01 |
| PN06 | `KK687GA` | Move the reasons out of notes/research, then delete those pages | 3 | PN05 |
| PN07 | `Q0NMM9H` | Move the reasons out of the finished reviews under docs/, then delete those pages | 3 | PN01 |
| PN19 | `RR97YFM` | Generated files stop carrying the version number | 2 | - |
| | | **2. Checks, so that nothing piles up again** | 14 | |
| PN08 | `9JMXJVP` | DOC007: a page that nothing needs is an error | 3 | PN03 |
| PN09 | `VD1HRXM` | docs/scratch: research and proposals leave with their ticket (DOC009) | 3 | PN01 |
| PN10 | `RNBB30B` | The name check reads the design pages too, knows `(planned)`, and parses the examples | 5 | PN01 |
| PN11 | `87NBWGN` | Sort what counts as planned: an open ticket, or off the page | 3 | PN10 |
| | | **3. Print instead of type** | 11 | |
| PN12 | `BVD1ERV` | Printed blocks on any written page: rules, fields, scenarios | 3 | PN01 |
| PN13 | `W9Y6AKV` | The copy check: no typed table row about a built rule | 3 | PN12 |
| PN14 | `HP0P1YH` | `explain` prints a rule from its declaration; the 313 copied pages go | 5 | PN01 |
| | | **4. The model** | 10 | |
| PN16 | `9GDNX2C` | `documented_by`: an item of the model names the section that explains it | 5 | TTZWGSZ |
| PN17 | `FZAY2B0` | Ask for a second look at a page only when the design of its item changed | 3 | PN16, 6P66K5V |
| PN18 | `MZ4RDJK` | `frob agent brief` names at most three sections to read first | 2 | PN16 |
| | | **5. Last** | 5 | |
| PN15 | `CPF91BP` | The typed page header goes, and a page that calls itself a proposal is decided or moved | 5 | PN02, PN04, PN06, PN07, PN08, PN09, PN11, PN13, PN17 |
<!-- gen:tickets:end -->

**Close**

<!-- gen:close:start -->
| Ticket | State | Why |
|---|---|---|
| `01MA4C4TRWFJAX0SK67A8S2DC5` | built, still open | Built in fd7597764a3. PN08 takes it out again: a rule that computes replaces the list. |
| `01MAG7PY3WA8GQ114WQ77481EF` | built, still open | Done in 1fdca4a0b80 and add79f55a19. |
| `01MA2Z2FZ99803KCAQDP725CSA` | closed | An audit is a page in the folder of its ticket below docs/scratch (PN09); that needs no command. WORK031 moves to PN09. This replaces the change R80 of the language review. |
| `01M7EXVMKCA66CSDE6H315STRP` | closed | No typed table of states. The grammar is printed (TTZWGSZ), and what is missing says `(planned)` (PN10). |
| `01MA57MR6CG7JMT33JF374814W` | closed | The claim in the page header goes (PN15). The probes come from the design rows (TDH9PBC). |
| `01M5XEHTWZCVB76SEMR4ZWVCR7` | closed | Replaced by PN10 (paths in backticks exist) and PN08 (every page has somebody who needs it). |
| `01MA2YV2KYV6CKRW6C02CDC8XS` | closed | Replaced by PN10 and PN11. |
| `01M9TYAR6KTMXQQHV9WB8YH8ND` | open until PN08 lands | DOC007 gets a new text; nobody waives it any more. |
| `01MA726D4Z6ZWE1D19JTMEBGBG` | open until PN08 lands | The same. |
| `01MAHBMP1N5CZP04YEMVRXKEBH` | open until PN14 lands | No embedded copy of a rule page is left. |
<!-- gen:close:end -->

**Change**

<!-- gen:change:start -->
| Ticket | Points | What changes |
|---|---|---|
| `01M4H0WWHV461NXWVCCNKAH3YP` | as they are | The plan of this epic is now docs/design/shared/pages-2026-12/README.md. The file it cites (notes/review/docs-consolidation-2026-10-09.md) is not in the tree. No frozen archive of notes: git keeps them. |
| `01M7EXQTRCCBQ63H9ZMY7JQN8N` | 2 | The DOC007 half is part of PN08. What is left: PM037 and the timeout in design.rs. |
| `01M9NPRJ3Y00TK1NKGQGWVT437` | as they are | Take DOC008 and DOC010 off the list: the decision of the audit rejected DOC008 (row M45), and DOC010 is what the name check of PN10 does. For the others: write the rule or take the name off the pages. |
| `01M97379Y0P1RXB55168ZT0R4Z` | 1 | Marking the verbs is PN11. What is left: the page that was never built and the flag names of crunk. |
| `01M625YJ7HSYVD0SBKMZ3H5THZ` | as they are | Wait for PN04 to PN07: up to 74 pages less to move. When the model and the code name the page, its folder matters less: ask the owner then whether this is still wanted. |
| `01M625YJASWFRAKZ88YZ5Q6808` | as they are | The page notes/research/grmb-evidence/evidence.md goes in the same change: 58 records of the register cite it. `pages.with_the_register` of the page plan lists the other lines. |
| `01MA4Z976JVZTWG66JETDH9PBC` | as they are | The probes read `delivers` on the design rows, not the header of a page: the header goes (PN15) and 374814W is closed. |
| `01MA66P51DS0M8GDRG18E4NFRH` | as they are | Falls away when PN14 lands first: then no build needs a generated page. |
| `01MANDE06G845K2P44V9EDE64N` | as they are | The rows of design/plan/language-v2.grmb point at their page with `documented_by` once PN16 has landed; the ticket that lands second follows. Decision 48 no longer calls pages.toml the one list of pages: that file goes (PN08). |
| `01MAN76N6JSYMW380WY29SBPRD` | as they are | Row 44 of 07-repairs.md has a new answer: pages.toml goes. Four more places: documentation.md:45 (no mdbook site) against :206 (`mdbook build`); architecture.md:143 (`grimble packs update`, which does not exist); sibling-contract.md 3.2 (the fields `not_run` and `weakened_by_config` are missing) and :147 ("the only optional keys": there are six, not three). The last two are done in PN12. |
<!-- gen:change:end -->

## What the owner decided

Asked and answered on 24 December 2026.

| | Question | Answer | What follows |
|---|---|---|---|
| 1 | May the 74 pages listed above go? | yes | PN04 to PN07 delete them, after what is only written there has moved; git keeps them, and each ticket names the last commit that had them |
| 2 | May `CHANGELOG-v1.md` go (337,000 words)? | yes | a link to the tag `v0.531.0` takes its place. Apart from its note at the top it is the changelog of that tag |
| 3 | May the line with status, owner, decisions and audience leave the 198 pages? | yes, as the last step (PN15) | the rule DOC003 asks for the opposite of today: it reports a page that still has the line |
| 4 | At most eight folders in `docs/scratch/`? | yes, and look again after a month | a ninth cannot land. It is a setting |
| 5 | May chapter 10 of `documentation.md` go? The owner accepted it on 3 October as decision D84 | yes | of its four ways to keep copies equal two stay: print it, check it |
| 6 | May the list `docs/design/pages.toml` and the two hand-written indexes go? | yes | a rule finds the pages nobody needs. Decision 48 of the language review called that file the one list of pages; the sentence is changed |

## Not proven

- Nobody has measured any remedy for stale pages: not here, not in the studies below. That pages go stale is measured, and that agents follow stale pages as well.
- The 48 contradictions were found by reading. There are others.
- The words were tried on small models: 4 wrote them, 8 others read them.
- "Nothing needs it" is computed. Whether every useful sentence of the 74 pages stands elsewhere was not checked. That is the work of PN04 to PN07. The findings with a ticket were not compared with their tickets either.
- A page can be needed and still be bad.
- No parser has read the snippets. Ticket K7Q2HM4, its files and commit `9c1e44d0b7a` are made up. So are the messages: they show what the checks should say. The points are guesses.

## Sources

Opened and checked on 24 December 2026.

| Who | What it says | Weight |
|---|---|---|
| [PEP 1](https://peps.python.org/pep-0001/), the Python core team | a finished proposal is history; how things are stands in the reference | practice since 2000 |
| [Rust, stabilisation guide](https://rustc-dev-guide.rust-lang.org/stabilization-guide.html) | a feature becomes stable only with its reference page | practice, effect not measured |
| [Kubernetes, issue 4000](https://github.com/kubernetes/community/issues/4000) | of about 133 proposals 13 were marked as implemented, and some that had shipped were not among them | a rough count, 2019 |
| [Google, "Software Engineering at Google", chapter 10](https://abseil.io/resources/swe-book/html/ch10.html) | pages without an owner go stale; when they contradict each other, name one as the source | experience |
| [Google, documentation guide](https://google.github.io/styleguide/docguide/best_practices.html) | few and fresh pages; delete by default | experience |
| [Tan, Wagner, Treude](https://arxiv.org/html/2212.01479) | 28.9% of 918 well-known projects name code in README or wiki that is gone | measured |
| [Aghajani and others, ICSE 2019](https://emadpres.github.io/pdfs/icse2019.pdf) | of the problems with the content of documentation, 39% are out-of-date text | measured, no remedy tested |
| [Xu, Wu](https://arxiv.org/abs/2610.30571) | in 90.1% of the cases agents followed the stale page and not the code | measured on 40 built examples; not reviewed yet |
| [Gloaguen and others, ETH Zurich](https://arxiv.org/abs/2602.11988) | instruction files for agents did not raise success and cost over 20% more | measured; another study found faster runs |
| [OpenAI, "Harness engineering"](https://openai.com/index/harness-engineering/) | a short first page, plans in the repository, links and structure checked in CI | their own report; they sell the tool |

Left out for lack of evidence: review dates on pages, agents that tidy up at night, folders full of decision records.
