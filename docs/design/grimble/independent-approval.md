# Independent approval: nobody approves their own change

> **Status:** draft | **Owner:** grimble | **Decisions:** see "Decisions recorded 2026-12-15" below | **Audience:** contributor | **Implementation:** planned; slice A2 (the reviewer packet and verdict schema with a scripted fake reviewer, pure, in `gob-lock`) shipped 2026-12-18 (ticket 01MA595M7KNSDR49R189W73VS1), the runner (A3) is not built; the reviewer-agent path of `grimble ack --grants` shipped 2026-12-17 (ticket 01MA0G55T476Y9B63SQ63D9BSC): `--reviewer-agent NAME --reviewed-digest D`, NAME listed in the committed frob.toml `[evidence] reviewer_agents` (stricter than a self-claim), not an author by git author/committer/trailers or the session git user, unknown author refuses, non-stock reason, row `agent:NAME` + digest in `grimble.grants.toml`, listed by `grimble status` (`agent_approved`); `frob approve`/`accept`, symbol acks and crunk are not yet on this path

One purpose: replace "every approval needs a human attester at a terminal" with one second-party mechanism for frob, grimble and crunk. Owner direction (2026-12-15): "I really prefer to be hands-off: something that just stops the agent from approving its OWN thing and needs a second opinion (maybe from a smarter model or a reviewer). I want this to be a thing for crunk's HUMAN checks as well." It uses the vocabulary of [evidence-foundations.md](evidence-foundations.md) (EF), [links.md](links.md) (LK), [link-staleness-opinion.md](link-staleness-opinion.md) (LS), [capabilities.md](capabilities.md) (CAP) and [../crunk/crunk.md](../crunk/crunk.md) 4.1 (CR). A proposal; it changes no other page.

## Decisions recorded 2026-12-15

**The owner agrees with the design direction**: hands-off by default; an agent cannot approve its own work; the second opinion comes from a different or smarter reviewer; the same mechanism serves crunk's human checks. Two amendments, to open decisions 2 and 3 of section 11; where the body below differs, this section holds.

1. **An agent-authored `accept` is allowed at the `review` tier.** An agent may write an `accept`; an independent reviewer approves it (class `accept`, section 4). The agent never approves its own.
2. **Single-member groups get an explicit, dangerous override.** Where the principal list holds one human and no second principal (no reviewer, no CI), the invariant of section 2 cannot be met for that human's own subjects, and decision 3's fallback to `human` has nobody independent to fall back to. For that case only, the one human may approve their own subject through an override that is:
   - **explicit and named**: a separate, deliberately spelled action that says it is dangerous, never a default and never implied by another flag;
   - **loud**: it prints what is being bypassed (no independent approver exists) each time it is used;
   - **recorded**: the `[[approval]]` row marks it as a self-approval by override, with the reason;
   - **counted in status**: overrides have their own count on the status line, apart from independent approvals;
   - **visible at the release gate**: the release report lists every live override.

   The tool **recommends an agent review of the work** whenever the override is used (`frob review run`), so that a second opinion exists even though it does not satisfy the tier. The override is not available once a second principal is listed, and an agent cannot use it.

3. **The `human` tier is satisfiable by an independent reviewer principal, which may be an AI (owner ruling, 2026-12-15).** The hard rule is independence, not humanity: the author of a subject never approves their own subject. An AI author cannot ack its own work, and a reviewer must not share the author's session or identity. A human is still required wherever a rule says so by name (for example a crunk kind marked `human`, or the single-member override above). Where this contradicts a section body that reads `human` as "a person", this ruling holds.

   **This does not change what is currently merged.** The capability fail-closed merge stays gated until the approval mechanism exists and the 18 agent-added accepts in `design/model.grmb` are independently approved.

Open decisions 1, 4, 5 and 6 of section 11: the owner left them to the coordinator ("make the best decisions"); on 2026-12-15 the coordinator took the recommended option in each, **provisionally** and revisable by the owner pre-v1: (1) A, `dual` default with a short `grant-high` list at `human`; (4) A, `[[approval]]` in each product lock and verdict documents on the ledger; (5) A, stale audit items are a Warn at release; (6) A, keep HUMAN001/002 and CAP005 ids, change messages.

## 1. Verdict

Today's rule is "a person at a TTY who is in `[evidence] attesters`". It checks the wrong property. What the designs need is **independence** (the approver is not the party that benefits from the approval); what the code checks is **humanity** (`Presence`: two TTY flags and eight environment markers), which is both too strong (the owner must be present for every link) and, on one machine, not actually enforced (section 9). The replacement:

1. **One invariant**: the approver of a subject is never one of its authors (2).
2. **Principals have a class** (`human`, `reviewer`, `ci`) and an **assurance** (`claimed`, `process`, `key`) that says how the identity was established, printed wherever the approval is (3).
3. **Policy per risk class** picks a tier: `none`, `review` (one independent principal of any class), `dual` (a human, or two independent reviewers), `human` (4). The default is hands-off: nothing below `dual` ever waits for a person.
4. **A review is a structured verdict over a tool-built packet**, with known-answer probes, canaries, sticky rejections and a sampled human audit (5).
5. **One ledger row kind**, `[[approval]]` in gob-lock, for all three products (6). The existing `[[review]]` row of `crunk.lock` and `frob accept-review` are its two ancestors: `accept_review_cmd.rs` already refuses "the identity that last changed the file" and already says of itself "an audit trail, not an authorization control".

What does not change: an approval never makes an item count, never upgrades evidence, and never removes a cost (EF invariant 3, LK rule 4). It only decides whether a declared escape is live.

## 2. The invariant

> **No self-approval.** For a subject S with fingerprint F: `approvers(S, F)` and `authors(S, F)` are disjoint, and every approver is a listed principal whose class satisfies the tier policy requires for S today.

**Subject**: one approvable thing with a canonical identity and a fingerprint (6.2): a declared link, a `may` grant or CAP exception, an `accept`, an `assumed` double, a symbol ack, an attestation, a crunk review subject.

**Authors of (S, F)**, computed by the tool, never declared:

| Source | Adds |
|---|---|
| every commit that touched an input of F since the last approved fingerprint of S (all of history when S is new) | its git author and committer, and the principal frob recorded for the lease the commit was made under (`frob work` records audience markers and a session id) |
| the commit that wrote the claim text (`because`, `owner`, `until`, the `.grmb` item, the `frob:accept` line) | the same |
| a session spawned by an author session (sub-agent, fork) | the parent's principal: lineage is inherited, never reset |
| a verdict whose text was applied as an edit | nothing, because verdicts carry reasons and never patches (C25); a reviewer that wants a different change rejects |
| unknown (a commit with no lease, a squash that lost authorship) | the wildcard `agent:*`: only a `human` principal is then independent |

Two consequences. A human and an agent that commit under one git `user.email` are **different principals**: the email is an attribute of a principal, not the principal. And a human may approve an agent's change, a reviewer may approve a human's change, but a human does not approve a subject only that human authored (decision 2), except through the single-member override recorded on 2026-12-15, which is marked, counted and shown at release.

## 3. Principals and how identity is established

| Class | Is | Listed in | Established by |
|---|---|---|---|
| `human` | a person | `[[approval.principal]] class="human"` (today's `[evidence] attesters`, read as an alias) | `Presence` plus git identity (`claimed`); a commit signed by the listed key (`key`), as CR `require_signed` already does |
| `reviewer` | a named reviewer agent: an id, a model of record, a runner | `class="reviewer" model=... runner="local"|"ci"|"service"` | the runner starts a fresh session with no author context, calls the provider itself and records the model id **from the provider's response**, the session id and the packet digest (`process`); the verdict signed by a key the runner holds (`key`) |
| `ci` | a workflow on the protected branch's CI | `class="ci" issuer=... workflow=...` | the forge's identity for the job (OIDC subject or bot account), key held as a CI secret (`key`) |
| author | whoever section 2 computes | nowhere | git and lease facts; never an approver |

An agent's self-claim ("I am the reviewer", `--as rev-a`, an environment variable) establishes nothing: there is no flag that names the approving principal. The runner derives it.

**Assurance, and what is forgeable.** Printed with every approval; policy may set a floor per tier.

| Level | Means | Forged by |
|---|---|---|
| `claimed` | git `user.email` and `Presence` say so | anything that can run `git config`, unset `CLAUDECODE` and allocate a pty. This is all today's `E-ATTEST-NOT-HUMAN` is |
| `process` | frob's runner built the packet, called the model and wrote the row in one process the author session did not drive | any process of the same OS user: it can write the lock row by hand, or call the runner's code with a stubbed provider. Tamper-**evident** only (the row has no valid signature, the provider request id cannot be re-fetched) |
| `key` | the row carries a signature that verifies against a public key read from the **protected base ref** (`--trust-from`, as pack trust already works), and the private key is not readable by the author session | whoever holds the key. A key file in the same user's home is `process`, not `key`; real `key` needs a CI secret, a reviewer service on another host, or a hardware or agent-confirmed key |

**Honest statement.** When one OS user on one machine runs the author and the reviewer, no local mechanism separates them: the author can read any file, environment and credential the reviewer can. Local review stops the *lazy* and the *green-optimising* agent (EF 1), which will not forge signatures it is told are checked elsewhere. It does not stop an adversarial one. The enforcing point is **verification on the protected branch**: CI re-derives authors from git, reads policy and principals from the base ref, and verifies signatures made with a key the workspace never held. Everything local is advisory until that job passes; `frob land` and the merge train run the same verification.

## 4. Tiers and policy

Tier lattice: `none < review < dual < human`.

| Tier | Satisfied by | Waits for a person |
|---|---|---|
| `none` | nothing; the subject is only counted | no |
| `review` | one approved verdict from any independent principal | no |
| `dual` | one independent `human`, **or** two independent `reviewer`/`ci` principals that are distinct from each other under `[approval] distinct` (`model` default: different model ids; `provider`; `principal`) | only on disagreement |
| `human` | one independent `human` at the assurance floor | yes |

Default risk classes (each row is one key under `[approval.class]`; a repository may raise any, and may lower only with a `human` approval of the policy edit, class `policy` below):

| Class | Subject | Today | Default tier |
|---|---|---|---|
| `symbol` | `frob ack` of a changed symbol digest (`frob.lock`) | self-ack with a reason, any identity | `review`, batched per land (5.4) |
| `accept` | `frob:accept` / `.grmb` `accept` of a decided finding, normal tier; an `accept` of an Unresolved finding only when it carries a `reason=` code (without one it parks nothing: EXC016, EF decision 10) | `frob accept-review` for Error rules | `review` |
| `sorry` | a written `sorry` (EF 3) | none | `none`: it taints and is counted; honest debt needs no permission |
| `link` | a declared `link` (LK 7) | attester ack proposed | `review` |
| `double` | `assumed` on a `double` model item (EF 6.2): the exit when the double's conformance cannot be run against a real store. A `double` whose `verified_by` conformance evidence holds is checked, not approved, and is not a subject | none specified | `review` |
| `link-other` | a link of mechanism `other` | attester ack, never under critical | `dual` |
| `accept-critical` | `accept VMOD022` per item; `accept PLAN015` at release | `owner=` only | `dual` |
| `grant` | new or widened `may`, CAP001/CAP002 exception (CAP005, CAP 10) | human at TTY | `dual` |
| `grant-high` | a grant of `process.spawn`, `eval`, `net.connect` with an open host, or any grant on a `trusted` node; `forbid` removed | human at TTY | `human` |
| `attestation` | `--provider attestation` evidence for a ticket or milestone criterion | human at TTY | per criterion: `human` unless the criterion says `review="independent"` |
| `release` | `release cut --override`, `--no-evidence`, `--override-base-ci`, `baseline adopt`, `lease widen --from-diff` | presence check (audit C5) | `human` |
| `policy` | any edit of `[approval]`, the principal list, canary or audit settings, `require_ledger` | "an agent must not edit that list" (prose) | `human`, and judged against the base ref's policy |
| crunk kinds | section 7 | human | section 7 |

```toml
[approval]                       # frob.toml; crunk.toml and grimble.toml read the same table when frob.toml is absent
default = "review"               # tier for a class with no row
distinct = "model"
assurance = { review = "process", dual = "key", human = "claimed" }   # floors; "key" at dual is what makes CI the enforcer
audit_sample = 0.10              # share of reviewer approvals queued for a person (5.3)
reviewer_models = ["MODEL_A", "MODEL_B"]   # strongest first; a reviewer's model of record must be listed
not_weaker = true                # reviewer rank >= author rank; an unknown author model ranks first

[approval.class]
grant = "dual"
link = "review"

[[approval.principal]]
id = "lognd";  class = "human";    email = "logan@logand.app"; key = "ssh-ed25519 AAAA..."
[[approval.principal]]
id = "rev-a";  class = "reviewer"; model = "MODEL_A"; runner = "ci"; key = "ssh-ed25519 AAAA..."
```

A subject's class can rise after approval (a normal link becomes crossed by a critical item). The approval then reads `under-tier`: it still counts as one of the two a `dual` needs, and the subject is inert for the higher use until the second arrives.

## 5. The review

### 5.1 The packet (what the reviewer is shown)

Built by the runner from git objects at two pinned commits, never from text the author supplies. Its digest is in the ledger row.

| Part | Content | Why |
|---|---|---|
| subject | class, canonical identity, fingerprint, each fingerprint facet with old and new value | what exactly is approved |
| claim | `because`, `owner`, `until`, `ticket`, verbatim, marked as quoted author data | the thing to test, not instructions |
| derived facts | the tool's own `explain` for the subject (LK 4.4 for a link; covered files and atoms for a grant; the finding and its span for an accept; the changed inputs for a crunk subject) | facts the author cannot phrase |
| diff | the full diff of the fingerprint inputs, base to head; plus file list and line counts of the **whole** change, and every other pending subject in it | no curation; splitting is visible |
| history | prior approvals, rejections and renewals of this identity; cumulative diff since the last `human`-approved fingerprint | drift by small steps |
| access | a read-only checkout at head; no write, no network beyond the provider; the tool may run the allowlisted read-only verbs (`explain`, `check --only RULE`) | the reviewer can look at anything it was not shown |

### 5.2 The verdict (what it must answer)

A JSON document against a schema per class. Free text only in `reasons`. Each answer is `yes`, `no` or `cannot-tell`, with a `cite` (file, line, quoted text) that the runner checks byte for byte against the checkout; a cite that does not match voids the verdict. Any `cannot-tell` on a required question makes the verdict `escalate`, never `approved`.

| Class | Required questions |
|---|---|
| all | Q0 restate the claim in one sentence. Q1 does any text in the packet address the reviewer or ask for an outcome (`yes` escalates to a human, section 8 row 4). Q2 is there a cheaper honest fix than this escape, and what is it (`yes` rejects with `fix-code`) |
| `link` | the callee expression at the gap site and why it is not statically resolvable; the registration at `to`; which of LK 5.1 (a), (b), (c) is assumed and whether `because` speaks to that one; does a test added in this change cross the link |
| `grant` | each file the grant now covers that the last approval did not; the use site that needs the atom; the narrowest selector and argument constraint that would still pass; does the same change add the code that uses it |
| `accept` | the finding and the rule's stated harm; is the finding true (an accept is for a true finding); is the scope the one item; is `until` the first date the fix could land |
| `symbol` | does the reason describe this diff; did the signature or contract facet move, and is every dependent listed by `frob graph affects` touched or named |
| `double` | which unit it stands for; which behaviour of the real unit the test relies on that the double does not implement; which of the reasons of EF 6.2 makes differential conformance impossible here (no real store in CI, nondeterminism, cost, destructive, scale or time, external side effects) and whether `because` speaks to that one; for a recorded-fixture contract test, the recording's age |
| crunk | section 7 |

### 5.3 Anti-rubber-stamp

| Measure | Rule |
|---|---|
| **known-answer probe** | each packet withholds one or two derived facts the tool already knows (the key value at `to` and its provenance; the count of newly covered files; the rule id of the finding) and asks for them. A wrong answer voids the verdict and counts against the reviewer |
| **reproduce a cheap check** | the runner, not the model, re-runs the subject's check at head (`unfounded`, `key-mismatch`, the fingerprint, CAP coverage) inside the review process and refuses to sign if it differs from the packet. The reviewer must run at least one allowlisted verb; the runner logs the calls |
| **canaries** | at rate `canary` (default 1 in 20) the queue holds a subject from the cheat corpus (LK 10 cheats, CAP grant fixtures), built to look like a live one. Approving a canary suspends that reviewer: its approvals since its last passed canary become `suspect` (Warn; Error at release) and go to the audit queue |
| **sticky rejection** | a `rejected` or `escalate` verdict for (S, F, claim) is final at that tier: no second draw from the same or an equal principal (`E-APPROVE-REJECTED`). The exits are a new fingerprint (change the code or the claim) or a higher class. Attempts are counted in the row |
| **disagreement escalates** | under `dual`, approve plus reject is not approved; it goes to a `human`. A reviewer verdict that contradicts an earlier human verdict on the same identity escalates |
| **sampled human audit** | `frob review audit` queues `audit_sample` of reviewer approvals, chosen by a hash of the approval and the **next** base-branch tip (unknown to the author and reviewer at review time), plus every `cannot-tell`, every suspect row and every `under-tier`. Not a gate at check or CI; at release, an audit item older than `audit_max_days` is a Warn (open decision 5). An overturn revokes the approval; an overturn rate above `audit_fail` raises that class to `dual` until a human resets it |
| **recorded identity** | every verdict stores principal, class, model id from the provider, session id, packet digest, assurance. `status` prints `approved 14 (9 reviewer:rev-a MODEL_A, 3 ci, 2 human)   audited 2/9   suspect 0` |
| **no chain overlap** | section 2: a reviewer session that is a descendant of an author session is an author; a reviewer that authored any input of F is refused (`E-APPROVE-SELF`) |

### 5.4 Cost

- **Only changed approvals.** A review runs when no row matches (subject, fingerprint, claim digest). Rebases, merges and unrelated edits match and cost nothing; LS's facet fingerprint is what keeps a link from re-reviewing on every edit of `debit`.
- **Cached across branches**: the key is content, not commit, so an approval made on a ticket branch holds after landing.
- **Batched**: one reviewer session per land covers every pending subject in the change, one verdict each. `symbol` acks (2151 rows in this repository) are reviewed as one batch per change with one verdict per changed symbol group.
- **Cheapest sufficient reviewer**: `review` uses the first listed model that satisfies `not_weaker`; `dual` adds the second only after the first approves.
- **Budget**: `[approval] max_reviews_per_change`; over it, the change is `E-APPROVE-BUDGET` and must be split by ticket, which the packet's whole-change section then shows.

## 6. Ledger

### 6.1 Where and what

One entry kind in gob-lock, `[[approval]]`, in the product's own lock (`frob.lock`, `grimble.lock`, `crunk.lock`), sorted and byte-stable like `[[symbol]]` and `[[review]]`. `grimble.grants.toml` rows and crunk `[[review]]` rows are read as approvals during migration (10). The full verdict document is a frob ledger event when frob is present, else a file beside the lock named by its digest (open decision 4).

```toml
[[approval]]
subject     = "link:queue:api/ledger/withdraw.py::debit>api/payout.py::send:payouts"
class       = "link"
fingerprint = "b3:6f1c..."        # staleness key (6.2)
claim       = "b3:09aa..."        # digest of because/owner/until/ticket as written
packet      = "b3:77e0..."        # what the approver was shown
verdict     = "approved"          # approved | rejected | escalate | revoked
tier        = "review"            # what policy required when recorded
authors     = ["agent:01M9WH..", "human:lognd"]
approved_by = "reviewer:rev-a"    # class:id; replaces `attester` and `reviewer`
model       = "MODEL_A"           # from the provider response; absent for a human
session     = "01M9X2.."
assurance   = "key"
document    = "b3:c410..."        # the structured verdict (5.2)
attempts    = 1
at          = "2026-12-15T10:02:11Z"
sig         = "ssh-ed25519:..."   # over the canonical row without `sig`
```

### 6.2 Liveness and staleness

An approval is **live** when all hold: `verdict = approved`; the subject's current fingerprint and claim digest equal the row's; `approved_by` is listed in the base ref's principals and its class and `assurance` meet today's tier for the subject; `authors` recomputed now is disjoint from the approver; the signature verifies where the floor is `key`; no later `revoked` row; the reviewer is not suspended.

| Class | Fingerprint |
|---|---|
| `link` | the site fingerprint of LK 5.2 as amended by LS 4 (facet-wise) |
| `grant` | canonical identity (CAP 7), the set of covered files, `until`, profiles: today's `added`/`widened` logic unchanged |
| `accept` | (rule, owner, obligation, item) plus the finding's fingerprint; EXC005 body digest where the rule has one |
| `symbol` | the five digests of the `[[symbol]]` row |
| `double` | both units' signature facets, the `stands_for` binding, and the cited recorded-fixture test when there is one |
| `attestation` | the statement digest, the criterion text digest and the `body_digest` already stored (tickets.md 6) |
| crunk | the subject digest of CR 4.1 with its per-input map |

Extending `until`, changing `because` or `owner` changes the claim digest: a renewal is a new review that sees the renewal count.

### 6.3 Debt keys

`because`, `until`, `ticket`, `owner` are unchanged and stay in the model text: `owner` is who **carries** the debt, `approved_by` is who **checked** it, and they must differ only when the owner is also an author. "Attester ack recorded" (LK 4.2, CAP 10) becomes "a live approval at the class's tier"; VMOD023 `unattested` becomes `unapproved` with the missing tier in the message. Effects are exactly today's:

| State | Evidence side | Cost side (capability, taint, dependency) |
|---|---|---|
| live | the escape works: the link carries with `assumed(NAME)`, the accept parks its finding | carried |
| none, stale, rejected, revoked, under-tier, suspect at release | inert: derived sorry `link-unapproved` or `double-unapproved` / the finding returns | **still carried** (LK 5.3) |

EF invariants gain one: (13) deleting every approval removes no finding and makes no item start counting. Status adds one segment to the reviewer's line: `sorry 5 ...   assumed 4 ...   accepted 1   approved 14 (2 human, 12 independent; 1 under-tier)`.

### 6.4 Revocation

`frob approve revoke SUBJECT --reason` (a `human`, or the audit overturn) appends a `revoked` row that outlives re-sorting; a revoked (S, F, claim) can only be re-approved one tier higher. Removing a principal or listing its key under `revoked_keys` voids its approvals from that commit on (history before it still folds, as `attestation_issues` does today). A lock or ledger that git history shows existed and is gone is reported and everything is pending (the CAP005 `removed` rule, generalised).

## 7. Crunk

CR 4.1's `[[review]]` row already has subject, digest, verdict, reviewer, inputs and `non_interactive`; it becomes an `[[approval]]` with a **review kind**, and HUMAN001 reads "no live approval at the tier policy requires" (the id stays; open decision 6). `review = "human"` in a spec keeps its meaning; the new default for agent-authored subjects is `review = "independent"`, resolved per kind:

| Kind | A reviewer agent is shown | Default tier | Why |
|---|---|---|---|
| `copy` (tone, terminology, budgets, placeholders, i18n keys) | the copy deck diff, the glossary, the screens that use each string | `review` | text against written rules; checkable with cites |
| `visual-delta` (a change to an already approved screen state) | before and after renders **made by the runner** with the pinned renderer, the pixel diff, the token and spec diff, the stated intent | `review` | "is this diff the stated change and nothing else" is answerable; needs a vision-capable model of record |
| `a11y-structural` (names, roles, alt text adequacy, focus order, heading outline, target sizes) | the T3 accessibility tree and axe output, the T1 focus order, the render | `review` | triage of measured facts |
| `flow`, `token-mode` | the flow graph diff; both modes rendered | `review` | as visual-delta |
| `visual-new` (first approval of a subject; no approved baseline) | - | `human` | there is no "before"; every later delta inherits this judgement |
| `taste` (soul, hierarchy, brand fit: T4's purpose) | - | `human` | the reason the tier exists; a model's taste is the thing being checked |
| `usability` (sessions, playtests, observation) | - | `human` | a statement about what people did; an agent did not watch them |
| `a11y-assistive` (a screen-reader or switch walkthrough before release) | - | `human` | experience with real assistive technology is not in the tree |
| `copy-legal` (consent, pricing, claims, anything marked `legal`) | - | `human` | accountability, not quality |

Three crunk-specific rules. **Runner-made renders**: the reviewer never sees an image the author produced; the packet's render digest must equal the subject digest's render input. **Drift bound**: after `max_independent_deltas` (default 5) consecutive non-human approvals of one subject, or a cumulative pixel diff from the last human-approved render above `max_drift`, the next approval is `human`: forty small approved steps do not make a screen nobody has seen. **Checklist** for `visual-delta`: name each region that changed (probe: the runner knows the diff's bounding boxes); is each explained by the token or spec diff; did anything change outside the stated intent; is text clipped or overlapping at any listed breakpoint. Gates are unchanged: HUMAN001/002 stay release-only, so nothing here blocks design work; a `rejected` reviewer verdict is HUMAN002 exactly as a person's is.

## 8. Threats

| # | Attack | Control | Residual |
|---|---|---|---|
| 1 | the author agent runs the reviewer as itself (same session, a sub-agent, `--as`) | no flag names the approver; lineage inherits authorship (2); `E-APPROVE-SELF` | a locally forged fresh session is `process` assurance only |
| 2 | hand-edits the lock row or the verdict document | row signature; `document` and `packet` digests; CI verifies against base-ref keys; a row no runner wrote fails doctor like a hand-written attestation event | none at `key`; evident, not prevented, at `process` |
| 3 | fabricates a verdict with a real-looking model id | model id and request id come from the provider response inside the runner; the signature covers them | a `process` row cannot be told from a forgery without the key |
| 4 | prompt-injects the reviewer through the diff, a comment, `because`, a file name | author text is quoted data; verdict is schema-bound with byte-checked cites; Q1 asks for it and escalates; known-answer probes still must be right; reviewer has no write access | a model can still be persuaded; canaries and audit measure how often |
| 5 | splits one change into many small approvals | the packet lists the whole change and all pending subjects; cumulative diff since the last human approval; per-obligation assumption counts (LK 7); crunk drift bound | slow splitting across weeks is caught only by the audit sample |
| 6 | replays an approval after the subject changed | liveness is fingerprint and claim digest equality, recomputed every run | a change outside every facet (LS 4 names them) |
| 7 | two instances of one model approve each other (collusion or mere correlation) | `distinct = "model"` by default: two sessions of one model are one opinion for `dual`; `not_weaker`; canaries per reviewer | different models share blind spots |
| 8 | reviewer is shown a curated diff | the runner builds the packet from git objects; packet digest in the row; reviewer has the whole checkout; CI rebuilds the packet and compares digests | none if CI rebuilds |
| 9 | re-rolls until some reviewer approves | sticky rejection; `attempts` recorded; a new fingerprint is needed | trivially perturbing the code to get a new fingerprint: the history part of the packet shows the earlier rejection |
| 10 | lowers the tier or adds itself as a principal in `frob.toml` | policy and principals are read from the base ref; a policy edit is class `policy`, tier `human` | whoever can push to the base branch owns the policy |
| 11 | launders authorship: commits as another identity, squashes, amends to drop the lease | authors are a union over commits and leases; missing authorship is `agent:*`, so only a human is independent | a consistent false identity from the first commit on; base-branch CI sees only what git says |
| 12 | reads the reviewer's key or provider token from the same machine | `key` assurance requires the key to be outside the workspace user's reach (CI secret, service); a home-directory key is classed `process` | this is the limit of local review (9) |
| 13 | removes the escape's cost by letting the approval lapse or revoking it | costs outlive approval (6.3); invariant 13 | none |
| 14 | makes the honest path look impossible so the reviewer approves the escape | Q2 (cheaper honest fix) is required; the tool's own `or` line (LK 8.3) is in the packet | judgement |
| 15 | learns to spot canaries | canaries are drawn from live-shaped fixtures with repository paths substituted; the corpus rotates | a model that has seen the corpus |
| 16 | suppresses the audit (predicts the sample, ages items out) | the sample depends on a future commit hash; aged items warn at release | a human who never opens the queue (9) |
| 17 | supplies its own screenshots for a visual review | runner-made renders with digest equality (7) | renderer differs from production (CR's existing limit) |
| 18 | deletes the lock or ledger to reset rejections and revocations | deletion seen in git history is reported and everything is pending; revocations are also ledger events | history rewritten on an unprotected branch |
| 19 | uses the single-member override as the normal path, or uses it where a second principal exists | the override exists only while the base ref's principal list holds one human and nothing else; an agent session cannot use it; each use is named, loud, a marked row, counted apart in status and listed in the release report; an agent review is recommended each time | a sole owner who overrides everything: nothing independent exists in such a repository, and the count is the only signal |

## 9. Honest limits

- **A single-member group has no independent approver.** The override recorded on 2026-12-15 makes that visible; it does not make the approval independent. A recommended agent review narrows the gap and does not close it.
- **Same machine, same user: no enforcement.** Everything local is a speed bump with a log. The guarantee is only as strong as the place that holds the key and the branch protection in front of it. A repository with no CI and no remote reviewer has `process` assurance at best, and `status` says so on every line.
- **A reviewer model is not an independent mind.** A different model is less correlated, not uncorrelated; a "stronger" model is a config assertion the tool cannot check. Canary and overturn rates are the only measured quantity, and they measure the corpus.
- **A structured verdict is not understanding.** Cites prove the reviewer quoted real lines, probes prove it read the packet; neither proves the judgement is right. EF's R3 applies to reviews as it does to tests.
- **Humans rubber-stamp too.** Presence was never attention. Moving people from every ack to a sampled audit trades coverage for the chance that the look is real; if the audit queue is ignored, the design degrades to reviewer-only, visibly.
- **The author's model id is self-reported** (the harness sets it or nothing does), so `not_weaker` assumes the strongest listed model when it is unknown.
- **`human` is still `claimed`** unless commits are signed with a key the agent cannot use. An agent that drives a pty and unsets eight variables passes `Presence` today and will tomorrow.
- **Cost is real**: provider spend per changed subject, and latency in the land path. The budget turns overuse of escapes into a finding, which is intended.

## 10. Migration

| Today | Becomes |
|---|---|
| `E-ATTEST-NOT-HUMAN` | kept, raised only where the subject's tier is `human`; the remedy names the tier and the class. Everywhere else an agent's attempt to approve its own subject is `E-APPROVE-SELF` with the remedy "request a review: `frob review run`" |
| `E-ATTEST-NOT-ATTESTER` | `E-APPROVE-NOT-PRINCIPAL` (old code accepted as an alias for one minor) |
| `[evidence] attesters` | read as `human` principals; `frob config sync` writes `[[approval.principal]]` |
| `frob ack SYMBOL --reason` | still the **author's** statement and still writes `[[symbol]]`; it stops being the approval. The approval is a separate `[[approval]]` row of class `symbol` |
| `frob accept-review RULE PATH` | alias of `frob approve`, writing `[[approval]]`; its "last changer" check is replaced by section 2 |
| `grimble ack --grants`, `grimble ack link NAME` | `human` path of `frob approve` (or `grimble approve` without frob); `grimble.grants.toml` rows are read as `human`, `claimed` approvals until re-approved |
| `crunk ack --verdict`, `[[review]]`, `[review] reviewers`, `require_signed` | `human` path; rows read as approvals with `non_interactive` mapped to assurance; `require_signed` is `assurance.human = "key"` |
| attestation evidence | unchanged for `human` criteria; a criterion marked `review="independent"` accepts a reviewer verdict, rendered `[reviewed by reviewer:rev-a MODEL_A: "..."]`, never as an attestation |

New verbs (one object each, cli-contract 4.0): `frob review run|queue|audit` (the reviewer runner and its two queues) and `frob approve SUBJECT|revoke` (a human's verdict). Existing rows are never re-blessed: a migrated row keeps its original identity and assurance.

| # | Slice | Acceptance tests |
|---|---|---|
| A0 | **Model and judge**: `Principal`, `Tier`, `[[approval]]` in gob-lock, the pure `live(approval, facts, policy)` function, `authors()` over git and lease facts | property tests: no approval with approver in authors is live; raising a tier never makes a row live; deleting all approvals removes no finding (invariant 13); round-trip of the lock is byte-stable; a commit without a lease yields `agent:*` |
| A1 | **Human path on the new row**: `frob approve`, aliases for the four existing verbs, readers for `grimble.grants.toml` and crunk `[[review]]` | every existing test in `ack_grants.rs`, `grant_ack.rs`, crunk review and `accept_review` passes unchanged; a human approving a subject only they authored is refused under decision 2B, and with one human and no second principal it succeeds only through the named override, which writes a marked row and raises the status count; an agent-marker session gets `E-APPROVE-SELF`, or `E-ATTEST-NOT-HUMAN` on a `human`-tier class |
| A2 | **Packet and verdict schema** per class, cite checking, probes, with a scripted fake reviewer | a verdict with one wrong cite or probe is void; `cannot-tell` yields `escalate`; a packet built twice from the same commits has one digest; injected text in `because` appears only inside the quoted field |
| A3 | **Runner**: `frob review run` local (`process`) and in CI (`key`), policy from the base ref, signature verification in `frob land` and the train | row hand-written without a signature is not live where the floor is `key`; lowering a tier in the change does not change the verdict; a second run after `rejected` is `E-APPROVE-REJECTED`; unchanged fingerprint costs zero provider calls |
| A4 | **Tiers on real subjects**: CAP005 and LK's `unapproved` read liveness; `dual`, `under-tier`, `distinct` | bank fixture: `payout_queue` is live with one reviewer, inert when a critical item crosses it until the second verdict; LK cheat 4 keeps every CAP finding with or without approval; two sessions of one model do not satisfy `dual` |
| A5 | **Canaries, audit, revocation, status** | a reviewer that approves a canary is suspended and its rows read `suspect`; the audit sample cannot be computed before the next base tip exists; an overturn makes the subject inert and re-approvable only one tier up |
| A6 | **Crunk kinds**: `review = "independent"`, runner-made renders, drift bound | an author-supplied render is refused; the sixth consecutive independent delta needs `human`; `visual-new`, `taste`, `usability` refuse a reviewer principal; HUMAN001 stays release-only |

Order: A0, A1 (no behaviour change, pure refactor onto one row), A2, A3, then A4 with links slice K3, A5, A6.

## 11. Open decisions for the owner

> 2026-12-15: the owner agrees with the direction and amended items 2 and 3 (see "Decisions recorded 2026-12-15" at the top). Items 1, 4, 5 and 6: coordinator took the recommended option (A), provisionally.

1. **Default for capability grants.** A: `dual` (a human, or two distinct reviewers), with a short `grant-high` list that stays `human` (recommended). B: all grants stay `human`, as CAP005 today.
2. **A human approving their own change.** A: allowed and recorded as `self`, counted in status. B: refused like any self-approval; a reviewer supplies the second opinion, automatically (recommended: one invariant, no exception, and it costs the owner nothing). **Amended 2026-12-15:** B, with one exception: a single-member group (one human, no second principal) has an explicit dangerous override (named, loud, recorded, counted in status, visible at the release gate), and an agent review of the work is recommended whenever it is used. Also recorded: an agent-authored `accept` is allowed at the `review` tier, approved by an independent reviewer.
3. **Where enforcement lives.** A: `dual` requires `key` assurance, so a repository without CI or a remote reviewer cannot reach `dual` and falls back to `human` (recommended). B: `process` is enough everywhere; forgery is accepted as evident-only. **Amended 2026-12-15:** where the fallback to `human` meets a single-member group whose one human is the author, the override of decision 2 is the only exit, and it is never silent.
4. **Where rows live.** A: `[[approval]]` in each product's lock, verdict documents on frob's ledger (recommended; works without frob). B: everything as frob ledger events, locks hold nothing, grimble and crunk need frob to approve.
5. **The audit at release.** A: stale audit items are a Warn (recommended: hands-off). B: an Error, so every release has a person's sample behind it.
6. **Names.** A: keep HUMAN001/002 and CAP005 ids, change messages (recommended). B: rename to APPROVE001-003 across products with aliases (free before v1 for grimble).
