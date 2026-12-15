# Link staleness: required `until=` or fingerprint pin (second opinion)

> **Status:** superseded-by `links.md` | **Owner:** grimble | **Decisions:** links.md, "Decisions recorded 2026-12-15" (3 and 4); evidence-foundations.md decisions 2 and 6 | **Audience:** contributor | **Implementation:** planned

One purpose: an independent answer to [evidence-foundations.md](evidence-foundations.md) 9(f) decision 2 (EF) and [links.md](links.md) open decisions 2 to 4 (LK). **A**: a declared `link` carries a required calendar expiry (`until=`). **B**: it is pinned by a fingerprint of its sites and has no calendar expiry. A review; it changes no other page.

## Outcome (owner decisions of 2026-12-15)

| Part of this page | Outcome | Where it now lives |
|---|---|---|
| the widened, facet-wise fingerprint (4) | **adopted, DECIDED** (widened option B) | LK decision 4, LK 5.2 |
| `until=` optional on a link; `open-key` label; release-time `link-unexercised` (5 rules 1, 3, 6 and the table) | **adopted, DECIDED**; `link-unexercised` at release is an Error for normal obligations | LK decision 4, LK 4.2 and 5.3; EF decision 2 |
| a human ack per link at a TTY (5 rules 2 and 4), "attester" throughout | **superseded** by independent approval: a declared link needs a live approval at its class's tier (`link`: `review`; `link-other`: `dual`), and the author never approves it. Rules 2 and 4 are rewritten below | LK decision 3; [independent-approval.md](independent-approval.md) (IA) 4 and 6 |
| the release table's "Error only if EF decision 6 is settled as B" | **settled**: EF decision 6 is A (a recorded failing or skipped run defeats; absence does not) plus a passing recorded run required at release. The row is rewritten below | EF decision 6 |
| critical across a link (5 rule 5) | interim rule kept: a per-item `accept VMOD022`, class `accept-critical`, tier `dual`. LK decision 5 is still open | LK decision 5, LK 6.1 |

Sections 2, 3, 6 and 7 are the argument as it was made, when approval meant an attester at a terminal; where they say "attester" or "ack", read the independent approval of IA 4 and 6 (a live approval at the link's tier; the author never approves); the arguments are unchanged. Sections 4 and 5 are edited to match the decisions.

## 1. Verdict

**B, but not the B in LK 5.2.** Drop the required date. In exchange the pin must be wider and facet-wise, the part it cannot see must be named on every surface, and release must check exercise, not age. The calendar stays where the stakes are: the `accept VMOD022` a critical crossing already needs is an `accept`, so it already expires. Pure B as written overstates what "pinned" means; pure A buys a ritual.

## 2. What exists today (checked)

| Fact | Where | Bearing |
|---|---|---|
| `assumed` on a claim requires `owner`, `until`, `because` (MDL008) | `crates/grimble-model/src/check.rs:1727`; grmb-selectors-exceptions 7 table; D160 | EF's "as `assumed` today" is right about syntax |
| the bind model keeps only a flag for it: `ClauseKind::Assumed(_) => ent.assumed = true` | `crates/grimble-bind/src/model.rs:600` | I found no code that compares a claim's `until` with today, though grmb-entities 4.4 says a past date is REFUTED. "Consistent with today" is consistent with a date nothing reads |
| `accept` requires `until` within `accept_max_days` (default 90) | `check.rs:2011`, `check.rs:2100` | a link dated like an accept is re-approved at least four times a year |
| `sorry` requires no key | grmb-selectors-exceptions 7 table | the vocabulary already has a dateless form |
| a `may` grant has an optional `until`; its approval is "unbounded" when empty, and it is pinned by identity and widening | `crates/grimble-bind/src/grant_ack.rs:56`, `caps.rs:4964` | the nearest relative of a link (an approved graph fact, not a parked finding) has no required date |
| required keys already vary inside one form: `defer` gains `owner` and `until` for CAP rules | `check.rs:2016` | "each form requires its own subset" (D160) tolerates a per-host subset |
| `review=` is the deprecated spelling of `until=` (MDL012) | `check.rs:1743` | an optional `review=` key cannot be introduced: the word is taken |

## 3. Both options on each axis

| Axis | A: required `until=` | B: fingerprint only |
|---|---|---|
| Drift behind an unchanged fingerprint (env value changed, another consumer deployed, queue renamed in IaC that is not a declared `config`) | detects nothing. It schedules a human look; whether the look checks production is not observable. A date passing is not evidence that wiring changed | detects nothing either, and says nothing. This is B's real hole: assumption (c) of LK 5.1 and an env-supplied key are outside the repository |
| Churn on a fast codebase | N links times at least 4 acks a year at a TTY, unrelated to any change. LK 5.2 rejects whole-body digests because "a link that expires weekly is renewed without being read"; the same holds at 90 days, only slower. Worst before K4, when links are most numerous and the project moves fastest | zero prompts until a pinned fact changes; every prompt has a diff to read |
| Agent gaming | an agent bumps the date in `.grmb`; that widens the approved `until`, so it still needs a fresh independent approval. The harm is indirect: the approver is trained to approve a prompt with no content | the fingerprint is not in `.grmb`, so there is nothing to bump. An agent can try to hand-edit the ledger row, or restructure code so the pinned facets stay equal (risk 2) |
| One debt vocabulary | matches claim `assumed` and `accept` exactly | needs `until` optional on a link; precedent: `sorry`, grants, the CAP `defer` subset |
| What the owner learns on failure | "it is 1 March" | "the registration of `send` changed from X to Y" |
| Critical claims | date on the link plus date on the `accept VMOD022`: two calendars for one hop | one calendar, on the per-item accept, where the risk is |

Honest summary: A and B are equally blind to out-of-repo drift. A's only extra is forced human attention, and forced attention without a diff degrades into approval. B's extra is silence, which must be fixed by labelling (5) rather than by a date.

## 4. What the fingerprint must cover to be worth trusting

LK 5.2 lists six inputs. Four amendments:

| Facet | Content | Why |
|---|---|---|
| `mech` | mechanism name and the pack row's key-rule version | a changed key rule re-judges the link |
| `from.site` | normalised callee expression, **the binding the callee resolves through** (import or alias target), argument count | `queue.publish` with `queue` re-imported from another client keeps its text and changes its meaning |
| `from.key` | key expression, its CAP 4.1 provenance class, and for `env` or `config` the variable or key path | a key going from `literal` to `unknown` must be re-approved even when the link still "carries" |
| `to.sig` | identity, parameter list | as LK |
| `to.reg` | registration text (decorators, attributes, manifest row) | as LK |
| `to.rivals` | **the sorted set of other in ports of the mechanism whose key equals this key** | a second `@subscribe("payouts")` in the repository is the in-repo form of "a different consumer deployed" |
| `config` | the **extracted key value and its path**, not the file digest | a whole `values.yaml` digest is the whole-body digest LK rejects: it changes weekly for unrelated reasons |
| not covered | either body, any test code, the test harness's broker or container | bodies: the link says nothing about them. Tests: `mocked`, `asserts-before-hop` and liveness are re-judged on every check, so they need no pin |

Store **one digest per facet** in the approval row (IA 6.1), so `stale` names the facet and prints old and new text. A single digest can only say "something changed", which is A's failure mode with a hash instead of a date.

## 5. Recommendation: concrete rules

1. `assumed` on a link requires `because` and `owner`. `until=` is **optional**; when written it is enforced as LK 5.3 (`link-expired`) with no horizon. No `review=` key. The `until within accept_max_days` clause of LK 4.2 is removed.
2. Every declared link needs a **live independent approval** at its class's tier (LK decision 3; IA 4: `link` is `review`, `link-other` is `dual`). The author of the link never approves it, and no person has to be at a terminal. The `[[approval]]` row holds the facet digests of 4 as its fingerprint, and the review packet lists the **open assumptions**: `key at from`, `key at to`, `target` (assumption a), `wiring` (assumption c, always). A link whose key is open at an end is printed as `open-key`.
3. Stale means a facet differs. A stale, unapproved or (when dated) expired link stops carrying evidence and keeps its costs (LK 5.3, invariants 10 to 12 unchanged).
4. Re-approval is per link, by an independent principal, with the facet diff in the packet (IA 5.1). There is no bulk approval without a verdict per link: one reviewer session may cover several links, one verdict each (IA 5.4). The row counts attempts, and a renewal is a new review that sees the renewal count (IA 6.2).
5. Critical: unchanged from LK 6.1 (interim; LK decision 5 is open). The `accept VMOD022 at=ITEM` is an `accept`, so it carries `until` inside `accept_max_days`, and it is of class `accept-critical`, tier `dual`. That is the only calendar, and it is per item. `other` and, I would add, **open-key links with no declared `config` source** show `open-key` in the review packet of that accept.
6. No project-wide `link_review_days` knob now. If a user with real infrastructure drift asks, add it as a release-only Warn computed from the approval time in the ledger, never as a date in the model text.

| When | Checked | Finding |
|---|---|---|
| check (every run) | LK 4.2 checks; facets against the approval row; `until` if written | VMOD023 with reason (`stale`, `unapproved`, `unfounded`, `key-mismatch`, ...); PLAN015 Warn `link-stale` / `link-expired` / `link-unapproved` per crossing item |
| check | open assumptions | none; printed by `explain links` and in the status line: `assumed 3 (3 links, 1 open-key)` |
| release | the same, under the release profile | PLAN015 **Error**; an expired `accept VMOD022` restores VMOD022 |
| release | **exercise**: each declared link that carries a counted item has a crossing item with a recorded passing run at the release commit | Error `link-unexercised`, for critical and normal obligations alike. Settled by EF decision 6 (A, plus a passing recorded run at release): at release every counting item needs a passing recorded run, so a link whose crossing items have none carries nothing. At check and CI the absence of a run is not a finding; a recorded failing or skipped run of a crossing item defeats that item at every gate |
| release | report section | per link: approval age, approver class and assurance, renewal count, open assumptions, last passing crossing run, and "added in the same change as its crossing test" (LK 7) |

```
VMOD023 stale  link payout_queue : queue   approved 2026-12-15 by reviewer:rev-a
  changed  to.reg    @subscribe("payouts") -> @subscribe("payouts", group="batch")    api/payout.py:12
  same     from.site, from.key (unknown: env PAYOUT_TOPIC), to.sig, to.rivals
  effect   1 item stops counting (PLAN015 link-stale); capability, taint and flow costs are unchanged
  next     request an independent review: frob review run     or remove the link   (the author of the change cannot approve it)

PLAN015 link-stale  tests/e2e/test_withdraw.py::test_payout_sent  for scenario withdraw   (Warn; Error at release)

release  links: declared 3 (1 open-key), stale 0, unapproved 0, unexercised 0
  payout_queue  queue  approved 74 d ago by reviewer:rev-a, renewed 0x  open: key at from (env PAYOUT_TOPIC), wiring
                last crossing pass: test_payout_sent at 65c52a2   NOT CHECKED: that production sets PAYOUT_TOPIC=payouts
```

The `NOT CHECKED` line is the replacement for the date: it states the blind spot at the moment someone ships, instead of asking for a signature on a schedule.

## 6. Where this differs from the owner's B

- The fingerprint of LK 5.2 is too narrow in three places (callee binding, key provenance, rival in ports) and too wide in one (config file digest).
- "No expiry" must not read as "verified". An open-key link is a standing unverified claim about deployment; it is counted apart and named at release.
- The date is kept as an optional key and stays mandatory, through `accept`, on critical crossings. Removing `until` from the key set for links would fork D160 for no gain.
- Freshness is taken from a passing run across the link at release, for every tier (EF decision 6, settled after this was written). Without run events (not built) B has no time-or-exercise signal at all before release; for critical obligations the accept covers that gap.

## 7. Three risks of this recommendation

1. **Silent rot of deployed wiring.** An open-key link can stay fresh for years while production routes the topic elsewhere. The mitigation is a label and a release line, which a hurried owner will also stop reading. If this project grows real multi-deployment infrastructure, rule 6's knob will be wanted.
2. **The fingerprint becomes load-bearing.** Too narrow is a false "fresh" (a false accept); too wide is churn; normalisation is per language and per pack row, so bugs are per adapter. It is also only as strong as the ledger: I did not verify that an approval row cannot be hand-edited by an agent, and that must hold before B is safe; IA 3 and 8 now state what holds (evident at `process` assurance, prevented only at `key`, verified on the protected branch).
3. **Two shapes of `assumed`.** A claim's `assumed` requires `until`, a link's does not. Authors will ask for the dateless form on claims and `attests`, where there is no fingerprint at all and the date is the only mechanism. The page that adopts this must say why the subset differs (a link has pinned facts; a claim has none), and the claim-side date should be enforced in code before that argument is made.
