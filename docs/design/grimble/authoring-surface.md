# Authoring surface: where audits, surveys, reports and owner questions enter the corpus

> **Status:** draft | **Owner:** grimble | **Decisions:** section 12 and 13.7 (open, for the owner) | **Audience:** contributor | **Implementation:** planned

The owner named it a design blind spot: grimble models the product (needs, requirements, rules, code) and now, by [work-truth.md](work-truth.md), the plan; it does not model the **work products that produce the plan** (audits, surveys, designer prose, agent reports, questions to the owner). They are written, read once, and their recommendations survive only if someone re-reads them. This page asks what we can do structurally, under the lean rule: fewest new heads, reuse `artifact`, `decision`, `page`, `audit`, `finding` from work-truth section 8, and leave prose free where nothing downstream consumes it.

## 1. Inventory: where each product lives and what happens to its advice

Measured 2026-12-17 on dev-next and the working directories of the agents.

| Work product | Lives today | Consumer | Fate of its recommendations |
|---|---|---|---|
| design page | `docs/design/**` (87 pages, about 36,700 lines) | contributors, builders | slice tables and "open decisions" are prose; 69 of 86 headed pages are `draft`; nothing checks that a slice became a ticket |
| audit (correctness, completeness, crunk pilots, code-pattern taxonomy) | `docs/audits/` (37 pages), one in `design/` | whoever triages next | a table of recommendations; no link to tickets; consolidated only if a person remembers |
| survey (backlog survey, root-cause report, accept-review, sql research) | `C:/t/*.md`, outside the repo | the coordinator, one session | read once in chat; the numbers (1440 open, 220 landed-but-open, 93 stale blockers) are true on the day and unqueryable; lost with the scratch dir |
| research note | `C:/t/`, or a design page appendix | a designer | folded into a page by hand or lost |
| postmortem or retro | commit messages, chat | nobody in particular | the "rule that would have prevented it" is a sentence; a few become tickets |
| Lithos friction mail | `claude-mailbox/frob-lithos/to_frob` (about 20 files) and `to_lithos` (114), plus `seen.txt` and `ping_pending.txt` | the coordinator, by a 30 s poll | hacky: a shared directory on one machine, no schema, no ids, no dedupe; each bullet is hand-copied to a ticket (`_unfiled`, 1054 unparented leaves); `seen.txt` is a per-file mark, not per bullet; no status ever flows back. Replaced by section 13 |
| runbook | `docs/contributing/*.md`, `docs/guides/*.md`, skills | agents, humans | prose; drift against the verbs is caught only by DOC rules on names |
| release notes | `changelog` fragments, generated docs | users | already structured; not a gap |
| review or approval | a `[[approval]]` row (frob approve), chat for agent reviews | `frob land` | the row is structured; the reasoning is chat |
| question asked of the owner, and its answer | chat, and "Owner decisions" sections in 27 pages; 207 formal rows in `docs/decisions/decisions.toml` | the owner, then everyone | the ask is prose in a page, the answer is a chat sentence that someone re-types into the page or the toml; "what is waiting on the owner" has no query |
| agent (builder, designer) report | chat final message, plus the commit and ticket | the coordinator | the sha and the key claims reach the ticket by hand; the "what I did not check" part is lost |

The pattern: every product has an author and a first reader, and **no product has a second reader that is a tool**. The blind spot is the missing second reader, not the prose.

## 2. What becomes structure (lean cut)

Rule of thumb: a thing becomes an item only if a tool will later ask "is it resolved?" about it. If nobody ever asks, it stays prose.

| Product | Becomes | New heads | Why |
|---|---|---|---|
| design page | `page` row (work-truth 5.1); slices as `artifact`; open questions as `open` clauses on the item or page | none | already decided in work-truth |
| audit, survey, root-cause report, postmortem | `audit` plus `finding`s (one head family) | none | they are the same shape: claims with recommendations. `kind` on the page says which (`audit`, `survey`, `postmortem`) |
| research note | `page` of kind `research`, no findings required | none (a kind value) | consumed by reading; only its orphan and link state is checked |
| cross-project feedback (was Lithos mail) | a `feedback` record that is a `finding` source (section 13) | none | a record is a finding with `origin feedback`; handled-ness is `resolved_by` per record, status flows back |
| owner question | an `open` clause on the item or page (section 4); the answer is the edit that deletes it | none | the only product with an addressee and a clock |
| agent report | a record attached to the ticket (section 5), digested, not a head | none | it is evidence, and `frob evidence` already exists |
| review or approval | stays `[[approval]]` plus the report record | none | already structured |
| runbook | stays prose, checked as a `page` of kind `guide` | none | its truth is the verbs, already covered by the DOC rules |
| release notes | stays generated fragments | none | solved |
| decision log toml | frozen legacy file; not generated, not imported | none | an answered decision is the spec change itself, so there is no second register |

**No new head is added by this page.** The only additions are enum values (`page kind`: `survey`, `postmortem`, `research`, `guide`; finding `origin`: `audit`, `mail`, `report`, `chat`) and one clause, `open`, on any item or page (section 4).

Free prose stays free: rationale, tutorials, the reasoning in a report, the argument inside an audit. The structured part is the **claim list and its dispositions**, because that is what is consumed.

## 3. Intake: how a report enters the corpus

Two equivalent paths; the second is the target, the first is the bridge.

**Path A, `frob intake REPORT` (bridge, for prose already written).** Reads a markdown file with no structure requirement except one convention: recommendations are `- REC:` or a table row under a heading `Recommendations`. It scaffolds `docs/audits/NAME.md` (header generated) and `design/audits/NAME.grmb` with an `audit` item and one `finding` per recommendation, each `recommends` guessed from keywords (`ticket`, `rule`, `doc`, `none`) and marked `guess`. A person or the triage agent fixes the guesses. Nothing is silently dropped: a recommendation that does not parse is listed in the output and in WORK031.

**Path B, authored as `.grmb` with prose strings (target).** The author writes the report as the model, and the page is generated from it:

```
audit survey_backlog_2026_12_17 {
    page "docs/audits/backlog-survey-2026-12.md";  kind survey;
    tree "ce921e5636";  date 2026-12-17;  scope "ledger C:/t/tk, dev-next";
    summary "1440 open; 220 landed but still open; 93 blockers point at done tickets.";
}
finding bs_landed_open in survey_backlog_2026_12_17 {
    text "220 tickets are landed per git log but still open";
    severity high;  origin audit;  recommends ticket;
    evidence "git log ticket ids vs ledger, reproducible";
}
```

Prose longer than a paragraph goes in a `body` string (markdown) on the audit or finding; the generated page interleaves body and the generated findings table. Templates (`frob audit new --kind survey|audit|postmortem|friction`) emit the skeleton with the required clauses empty, so the author fills fields, not an essay: `scope`, `tree`, `date`, `summary`, then findings with `text`, `severity`, `recommends`. An audit with a `summary` but zero findings is flagged (an essay with no claims is `research`, say so).

Cross-project friction does not use this path; it has its own transport and records, section 13.

## 4. Owner questions: the `open` clause

A decision that changes the spec **is** the spec change: the edited item or page plus its `because`, with git history as the log. A separate register of answered decisions would only duplicate that, so there is none and no `decision` head for new work. What the model needs is only the waiting state. Any item or page may carry an `open` clause; it is the only thing `frob owner` lists.

```
artifact item_land_gate {
    text "land requires an approval";
    open "May a separate agent alone satisfy E-LAND-NOT-APPROVED?";
    option a "yes for slice items, human for needs and permission changes" recommended;
    option b "yes for everything";  option c "human always";
}
// the answer is an edit: choose the shape, delete the open clause, put the reason in because
artifact item_land_gate {
    text "land requires an approval; a separate agent may approve slice items";
    because "owner: human review stays for needs and permission changes";
}
```

Clauses: `open "QUESTION"`, optional `option KEY "TEXT"` lines, at most one marked `recommended`. Nothing else: no `chose`, `by`, `decides`, `applied` and no dates. The question's age is the git age of the `open` clause; answering is the commit that edits the item to the chosen shape, deletes `open`, and puts the reason in `because` (or the page's rationale paragraph). Provenance is a commit message trailer, `Decided-by: owner` for an explicit answer or `Decided-by: default` for an adopted recommendation.

Consequences:

- **One query.** `frob owner` (a read-only view; `frob next --owner`) lists every `open` clause, oldest first, each with its options and the recommended one. "Adopt all recommended" is a batch of edits that apply each recommended option and carry `Decided-by: default`. A page lists its own open questions by query and nothing else; there is no generated Owner-decisions block.
- **Answered once.** The answer is the edit, so nothing is re-typed into a page or a toml. `decisions.toml` and its 207 rows stay as a frozen legacy file: no longer generated, not imported into items.
- **Whoever records it, the trailer says what it was.** An agent may make the edit for an answer the owner gave in chat. No quote and no wording check: the record is trusted like any other commit, and `Decided-by: default` keeps adopted recommendations visibly apart from explicit answers.

## 5. Agent reports as ticket-attached records

A builder or designer report today is the final chat message. Structure it like evidence, since `frob evidence` already attaches a record to a ticket.

`frob report TICKET --file report.toml` (also written by the dispatch skill's closing step) stores, under the ticket, a record with required fields:

| Field | Meaning |
|---|---|
| `commit` | sha, branch, whether pushed |
| `claims` | up to 7 short sentences, each with `evidence` (test, command output digest, or `none`) |
| `not_checked` | what the agent did not verify; empty is allowed but must be written |
| `findings` | new `finding`s it discovered, `origin report`, each `recommends ticket|rule|doc|none` |
| `asks` | questions for the owner, each becoming an `open` clause on the item or page it concerns |
| `files` | paths touched, for the ticket's scope check |

The record is digested (as approvals are), so a later reader can tell it was not edited. The chat message becomes a rendering of it; the coordinator's "report" is `frob report show TICKET`. `findings` and `asks` are the bridge to the rest of this page: a report cannot leave a recommendation in chat, because `frob land` (W7 in section 9) warns when a report names `findings` or `asks` not present as items. Reports are not new items; they are evidence with a schema.

## 6. The consolidation loop, end to end: backlog survey and root-cause report

Inputs (`C:/t/backlog-survey-2026-12-17.md`, the root-cause report beside it). Both are surveys; neither is in the repo.

| Stage | What exists | Page header (generated) | What is stale or flagged |
|---|---|---|---|
| 0. today | two files in `C:/t`, prose | none | everything: not in any corpus |
| 1. intake | `frob intake` makes `audit survey_backlog` and `audit rootcause`, pages under `docs/audits/`; findings guessed: about 25 from the backlog (220 landed-open, 93 stale blockers, 966 leaves with no acceptance, slice tickets L4-L20 missing, 11 friction tickets, E7 reuse epic) and about 10 from the root-cause report | `Status: draft  Findings: 0/35 consolidated  Owner: coordinator` | WORK031 if a recommendation row did not parse; WORK030 after 14 days on each |
| 2. triage | `frob triage` proposes per finding: "220 landed-open" becomes one ticket plus a generated checklist (`frob ticket close --landed`) because W1 already computes it; "93 stale blockers" becomes a `chore` ticket with the id list attached by reference; "no acceptance criteria" becomes a model item with `delivers rule WORK013` (ratchet), not 966 tickets; "slice tickets missing" becomes `frob ticket new --from-item` over the plan items of work-truth W3; the root-cause recommendations that name a rule become `artifact` items with `delivers rule`; questions (e.g. delete or archive scratch dirs) become `open` clauses | `Findings: 31/35 consolidated, 4 asked` | the 4 open questions appear in `frob owner` |
| 3. owner | owner answers once, `chose` per row; rejected findings carry `because` | `Findings: 35/35 consolidated` (derived: every `resolved_by` exists) | WORK032 if a created ticket is later closed without a commit |
| 4. built | tickets land; the `delivers` probes of work-truth 3 flip to built; the numbers regenerate | `Findings: 35/35, 28 built, 7 verified` | WORK033 on a finding whose probe now says the problem is gone, or a survey number (via `gen:` block of the ledger query) that no longer matches |
| 5. retire | 30 days after consolidated | `consolidated 35/35, retirable` | `frob docs retire` moves the page to `docs/audits/archive/`, keeps the generated findings table; never while a finding is `deferred` |

What finds stale: the survey's counts are written as **`gen:` blocks over ledger queries** (open count, landed-open count, stale-blocker count), so the page reprints the true figure and the "1440" stops being a claim that goes wrong silently. That is the one structural answer to "numbers true only on the day".

## 7. How the checks surface unconsolidated work

| Surface | What it shows | Severity |
|---|---|---|
| `grimble check` | WORK031 (recommendation outside an item), WORK032 (dangling resolution), the page rules of section 8 | Warn, Error at release for WORK032 |
| `frob next` | one list: open questions (owner), unconsolidated findings oldest first, landed-but-open tickets, ready slices | ordering only |
| `frob doctor` | counts and ages: "3 open questions waiting on the owner (oldest 9 days)", "12 findings unconsolidated (oldest 33 days)", "2 reports with unrecorded findings" | Warn over `[work]` limits |
| `frob land` | a ticket whose report names findings or asks that are not items; a page edited in the diff whose header is stale | Warn, Error after the section 9 ratchet |
| release gate | any `open` question older than `owner_days` on a page or item in the release scope, any finding `accepted` with no `resolved_by` | Error at release |

All read-only first, per work-truth: report, then Warn, then Error.

## 8. Prose quality rules a machine can check

Few and mechanical; each has a baseline so adoption is not noisy. All are Warn except where marked.

| Rule | Check | Noise control |
|---|---|---|
| page has status and owner | header present and matches the register (already planned as WORK020) | generated, so authors rarely write it |
| no duplicate claims | two findings or two open questions whose normalized `text` is identical (token-set Jaccard over 0.9), or two pages with the same `home_of` | exact and near-exact only; never semantic |
| link rot | a relative link or `PATH#anchor` that does not resolve; a `resolved_by` target that vanished | existing DOC rules; extend to anchors |
| orphan page | a page no README index row, no `page` register entry, and no inbound link | baseline; Advisory |
| essay with no claims | an `audit` or `survey` page of over 80 lines with zero findings | Advisory; clears by adding one finding or changing kind to `research` |
| stale count | a number in a `gen:` block that differs from its query | already GEN001 |

Not checked: style, length, tone, or "is this recommendation good". That is review, not lint.

## 9. Non-goals

- No prose understanding: `frob intake` guesses are labelled `guess`, never trusted, never auto-accepted.
- No head for "report", "survey", "retro", "runbook", "question". They are a kind, an evidence record, or an `open` clause.
- No workflow engine or status board; `frob next` and `frob owner` are queries over items.
- No migration of every old audit: the 37 audit pages are imported when someone triages them, oldest last; unimported pages are `legacy` and not flagged.
- No auto-answering of owner questions by agents, and no deadline enforcement beyond a release gate.
- No second register: `pages.toml` and the finding list are views of items; there is no register of answered decisions (the edit and its `because` are the record) and `decisions.toml` is a frozen legacy file.
- No chat capture: a chat answer counts when someone makes the edit that answers the `open` clause, with trailer `Decided-by: owner`.

## 10. Other blind spots noticed

- **Scratch directories** (`C:/t/*`): reports, clones and worktrees outside the repo are the real working set and are invisible to every check. Intake (section 3) is the exit; a `frob scratch` listing of unintaken reports would make them a query.
- **Coordinator state**: the milestone goals, the two tracks (release and speculative dev), the builder fleet, and the memory notes live in agent memory, not the corpus. A `plan` view over `artifact` items with `owner` and a lane covers the goals; the rest is operational and stays out.
- **Standing owner rulings** (delete approval, agent-approval permanence, pre-v1 rename freedom, fail-closed unknowns): they live in memory files as sentences. They are policy, not spec changes, so they do not belong in a decision register. They belong in a committed policy surface: one short `docs/contributing/policy.md` next to `agents.md` (the page the dispatch and release skills already cite), each ruling one sentence with its reason, plus a `frob.toml` key wherever a verb already reads the setting. Nothing new is built; a check cites the page by anchor (owner decision 16).
- **Mailbox as an interface**: the Lithos channel is an inbound API with no schema, no ids and no acknowledgement per item; section 13 replaces it.
- **Time**: nothing models "this was accepted for the 0.538 milestone". Milestone is a ledger field and an item clause (`target`), never a page paragraph.
- **Agent skill files** (dispatch, release, land): runbooks in `.claude/skills`, unchecked against the verbs they cite; treat as `guide` pages for DOC link rules.

## 11. Slices

Read-only and cheap first. Points follow the ledger scale. Depends on work-truth W1 to W4 for the model parts.

| Slice | Content | Points | Needs |
|---|---|---|---|
| A1 | `frob owner` and `frob next --owner`: parse "Owner decisions" tables from pages (read-only, no model), list the open rows with age; once A2 lands it reads `open` clauses instead | 2 | none |
| A2 | `open` clause with `option` and `recommended` on any item or page; `frob owner` over the clauses (age from git) | 3 | W9 |
| A3 | `frob audit new --kind` templates and the `page kind` values | 2 | W11 |
| A4 | `frob intake REPORT` (path A): recommendation extraction, `guess` flags, WORK031 | 5 | W11 |
| A5 | superseded by F1 to F7 (section 13.6) | 0 | none |
| A6 | `frob report TICKET` record, digest, `frob report show`, land warning on unrecorded findings and asks | 5 | W7 |
| A7 | `gen:` blocks over ledger queries (open, landed-open, stale blocker counts); survey pages reprint | 3 | W5 |
| A8 | section 8 rules with baselines; `frob doctor` summary lines | 3 | A2, A4 |
| A9 | the worked example of section 6 run for real on the backlog survey and root-cause report (pilot) | 3 | A4, A7 |

Total 29 points. The cut A1, A3, A9 manually (7 points) already gives the owner a single "waiting on you" list and one pilot.

## 12. Owner decisions, with recommended defaults

| # | Question | Recommended |
|---|---|---|
| 1 | Do audits, surveys and postmortems share the `audit`/`finding` heads, distinguished by `page kind`? | yes; no new head |
| 2 | Is a question to the owner an `open` clause on the item or page (no `decision` head, no answered-decision register) rather than a new `question` head? | yes; the answer is the edit plus `because`, git is the log |
| 3 | Must an agent-recorded answer carry a verbatim quote? | no; the commit trailer `Decided-by: owner\|default` is the only provenance (owner 2026-12-17) |
| 4 | Is the author path `.grmb` with prose strings (B) the target, with `frob intake` (A) only a bridge? | yes; remove A when the 37 pages are triaged |
| 5 | Is a builder or designer report a digested evidence record on the ticket, not an item? | yes |
| 6 | Does `frob land` warn (then error) when a report's findings or asks are not items? | warn first; error one release later |
| 7 | Do survey counts become `gen:` blocks over ledger queries? | yes |
| 8 | Keep the 207 `decisions.toml` rows as a frozen legacy file (no generation, no import into items)? | yes |
| 16 | Do the standing owner rulings (section 10) live in `docs/contributing/policy.md` plus `frob.toml` keys, not in a decision register? | yes |

## 13. Cross-project feedback: replacing the mailbox

The owner called the Lithos mailbox "super hacky", and it is: a directory shared by two sessions on one machine, files named by time, handled-ness in `seen.txt`, liveness in `ping_pending.txt`, no ids, no dedupe, no status back. A consumer project (Lithos today, any frob user tomorrow) needs to file friction and learn the outcome without sharing a filesystem with the maintainer.

### 13.1 The record

A feedback record is a `finding` whose `origin` is `feedback` (work-truth 8.1), with the extra clauses of a report from outside. It is a file, so it works offline.

```
feedback fb_7K2QX9 {
    source "lithos";  frob_version "0.533.14";  platform "windows-arm64";
    kind friction;            // friction | bug | request | question | ping
    severity medium;  text "land of a docs-only ticket fails DUP004 examined zero subjects";
    repro "frob land T --json   (repo with no crates)";   // shown, never run
    dedupe "E-LAND-CHECK-RED:DUP004";                      // rule or error id plus subject
    status filed;  filed 2026-12-12;
    ticket none;  fixed_in none;
}
```

`id` is `fb_` plus 6 base32 characters of a hash of source, text and date, so two consumers cannot collide and a re-send is idempotent. `dedupe` is filled by `frob feedback new` from the last command's error code and rule id when it is run as `frob feedback new --last` (the common case: the thing just failed).

States, authored by the system, never by hand: `filed` (consumer wrote it) -> `sent` (reached the channel) -> `received` (frob pulled it) -> `triaged` (linked to a ticket or marked `duplicate_of`/`wontfix because`) -> `fixed fixed_in=0.533.N` (derived: the linked ticket landed in a release; changelog fragments carry a `feedback:` field) -> `confirmed` (consumer ran `frob feedback status` on a version at or above and did not reopen), or `reopened`.

### 13.2 Pluggable sinks: one record, per-project transport

The record (13.1) is the same bytes for every sink. `frob feedback new` only writes `.frob/feedback/outbox/ID.toml` (offline, git-ignored); `frob feedback send` hands the outbox to the project's sink, chosen in config and never assumed to be the frob ledger:

```
[feedback]
sink = "github-issues"     # default | "file" | "mailbox"
repo = "lognd/frob"        # github-issues only
```

| Sink | Who it is for | Send | Ingest by frob (`frob triage --feedback`) | Status flowback |
|---|---|---|---|---|
| `github-issues` (default) | ordinary users | `gh`/API opens an issue on the upstream repo, label `feedback`, record as a fenced block; issue number stored as `channel_ref` | lists labelled issues, validates each block as data | issue state and labels (`triaged`, `fixed in 0.533.N` comment on close) read by `frob feedback status`; the release asset of 13.3 as the offline cache |
| `file` | offline, air-gapped, tests, anyone handing a bundle over by any means | write `ID.feedback.toml` into `[feedback] dir` | `frob triage --feedback --from DIR_OR_FILE` | the maintainer returns a `status.toml` by the same means; `status --from FILE` reads it |
| `mailbox` | the pilot user (Lithos) with a direct line | the `file` sink with `dir` set to the shared directory we control; one record file per record, named by id, plus a `status/` subdirectory the maintainer writes | same as `file`, polled | record state files in `status/`, per id; there is no `seen.txt` or ping file |

All sinks are adapters of a three-function interface (`send(record)`, `list_new()`, `read_status(id)`); the ingest side calls only `list_new` and then writes a `received` record into the ledger's `feedback/` area on the orphan branch (maintainer only; consumers never write the ledger). Triage, dedupe, tickets and states (13.3) do not know which sink a record came from beyond the `channel` field, so a user can change sink without losing history. `mailbox` is thin: it is `file` plus a fixed directory layout, around 40 lines of adapter. What stays pilot-only: the direct shared directory, the 30 s poll cadence, replies addressed to a known session, and the live ping latency; none of those are in the record format or in the default path. Other users need nothing but `gh` and the default.

### 13.3 Automatic triage, and status flowing back

`frob triage --feedback` (the feedback case of `frob triage`, section 6; it ingests from every configured sink): for each `received` record it (a) matches `dedupe` and then a text similarity above 0.9 against open tickets, other records and the changelog; a hit sets `duplicate_of` and adds the consumer as a watcher; (b) otherwise creates a ticket with `frob ticket new --from-item`, acceptance copied by reference to the record's `repro`, and sets `ticket`; (c) leaves anything with `kind question` or `severity high` for a person. Judgement (wontfix) is an edit to the finding (`status rejected` with `because`); the author of the report is never the triager.

Status back is per sink (13.2). With no connection assumed, the maintainer's release also publishes `feedback-status.json` as a release asset (id to state, ticket, `fixed_in`) for any sink that is not a live shared directory. The consumer:

- `frob feedback status` shows `fb_7K2QX9  triaged  T-D0M6GG  fixed in 0.533.17`, read from the cached asset or the issue.
- `frob update` prints, after the version it installs, "fixes 2 of your reports: fb_7K2QX9, fb_9ABC12", read from that same asset. This is the round trip the owner asked for.

### 13.4 Ping replaces `seen.txt` and `ping_pending.txt`

- `seen.txt` disappears: handled-ness is the record state, per record.
- `frob feedback ping` creates a `kind ping` record with a nonce and sends it. `pull` marks it `received` and sets `acked`. `frob feedback status` reports the channel as healthy when the last ping is acked within `[feedback] ping_days` (default 7; the channel is asynchronous, so minutes would be wrong). The ping goes through the configured sink, so it tests the real channel (an issue, a file hand-over, or the pilot directory). Unanswered past that is finding **FB001 ping-unanswered** (Warn, in `doctor`). A ping is never triaged and expires after 30 days.

### 13.5 Security and privacy

| Concern | Rule |
|---|---|
| personal data | `new` scrubs home paths, user names, emails, hostnames and tokens to placeholders before writing, and shows the final text for confirmation; no environment dump, no file attachments, text only |
| size | record 16 KB, `repro` 4 KB, 20 records per source per day; larger is rejected on send and on pull |
| who may write | whoever may open an issue (or hand over a bundle); a record asserts no identity beyond `source`, which is a claim, not a credential |
| untrusted input | on pull, records are parsed as data against the schema, strings are never evaluated, `repro` is displayed and never run, URLs are not fetched, markdown is rendered as text in `frob next`; unparsable input is quarantined as `rejected` with the reason |
| triage authority | a record cannot change a ticket's priority, approvals, or any item; it only creates or links tickets and findings |
| prompt-injection | record text reaching an agent triager is wrapped as quoted data, and an agent triage that proposes anything beyond link/create ticket is held for a person |

### 13.6 Migration of the existing mail

One-time `frob feedback import-mail DIR` (the only code that ever reads the mailbox): each `to_frob` file is split by bullet; each bullet becomes a record with `source` from the file's header, `filed` from the timestamp, `origin mail`, `legacy true`. Bullets in files named in `seen.txt` import as `triaged` with `ticket unknown`; a short manual pass links the ones that already have tickets (the import proposes by dedupe). The 114 `to_lithos` replies import as notes on the record they cite, or are archived in one file `docs/audits/lithos-mailbox-archive.md` when they cite none. After the import the directory is read-only, `seen.txt` and `ping_pending.txt` are deleted, and Lithos then runs `sink = "mailbox"` (record files in the same directory), and the first `frob feedback ping` proves it; moving Lithos to `github-issues` later is a one-line config change.

Fit with work-truth: a feedback record is the `finding` of section 8.1 with the extra clauses, so WORK030 (unconsolidated finding) already covers an untriaged record, WORK032 its dangling ticket, `frob next` lists it, and the consolidation loop of section 6 is unchanged. No head is added; `feedback` is the `finding` head with a record form for out-of-repo authors, if the owner prefers a distinct spelling it is a rename.

### 13.7 Slices and owner decisions

| Slice | Content | Points | Needs |
|---|---|---|---|
| F1 | record schema, `frob feedback new [--last]` with scrubber and size limits, outbox, sink interface, `file` sink, local `status` | 3 | none |
| F2 | `github-issues` sink: `send`, label-based ingest, validation and quarantine, status read from the issue | 5 | F1 |
| F3 | `frob triage --feedback`: ingest from all sinks, dedupe, ticket create/link, watchers | 5 | F1, work-truth W8 |
| F4 | `feedback-status.json` release asset, changelog `feedback:` field, `status` and `frob update` fixed-in lines | 3 | F3 |
| F5 | `ping` through the sink, acked state, FB001 | 2 | F2 |
| F6 | `mailbox` adapter (about 40 lines over `file`), `import-mail`, Lithos cutover; delete `seen.txt` and `ping_pending.txt` | 3 | F1, F3 |
| F7 | `frob next` and `doctor` lines; confirmed/reopened | 2 | F4 |

Total 23 points; F1 and F3 (8 points) with the `file` sink already replace the hand-copy; the pilot needs F6 only. Slices A1 to A9 above are 29 more.

| # | Question | Recommended |
|---|---|---|
| 9 | Transport model | pluggable sinks per project, one record format: `github-issues` default, `file`, `mailbox` as a thin pilot-only adapter; consumers never write the ledger |
| 10 | Is `feedback` the `finding` head with `origin feedback`, not a new head? | yes |
| 11 | Ping staleness window | 7 days, FB001 Warn |
| 12 | Scrub-by-default with confirmation, text only, 16 KB | yes |
| 13 | Status back through a release asset plus the issue, shown by `frob update` | yes |
| 14 | Import the old mail as `legacy` records and move Lithos to the `mailbox` sink | yes, then delete `seen.txt` and `ping_pending.txt` |
| 15 | Keep the `mailbox` sink in the product or as a pilot-only plugin outside it? | in the repo behind a config value, documented as pilot-only; drop it when Lithos moves to `github-issues` |
