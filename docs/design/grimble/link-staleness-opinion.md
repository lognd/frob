# Link staleness: required `until=` or fingerprint pin (second opinion)

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** planned

One purpose: an independent answer to [evidence-foundations.md](evidence-foundations.md) 9(f) decision 2 (EF) and [links.md](links.md) open decisions 2 to 4 (LK). **A**: a declared `link` carries a required calendar expiry (`until=`). **B**: it is pinned by a fingerprint of its sites and has no calendar expiry. A review; it changes no other page.

## 1. Verdict

**B, but not the B in LK 5.2.** Drop the required date. In exchange the pin must be wider and facet-wise, the part it cannot see must be named on every surface, and release must check exercise, not age. The calendar stays where the stakes are: the `accept VMOD022` a critical crossing already needs is an `accept`, so it already expires. Pure B as written overstates what "pinned" means; pure A buys a ritual.

## 2. What exists today (checked)

| Fact | Where | Bearing |
|---|---|---|
| `assumed` on a claim requires `owner`, `until`, `because` (MDL008) | `crates/grimble-model/src/check.rs:1727`; grmb-selectors-exceptions 7 table; D160 | EF's "as `assumed` today" is right about syntax |
| the bind model keeps only a flag for it: `ClauseKind::Assumed(_) => ent.assumed = true` | `crates/grimble-bind/src/model.rs:600` | I found no code that compares a claim's `until` with today, though grmb-entities 4.4 says a past date is REFUTED. "Consistent with today" is consistent with a date nothing reads |
| `accept` requires `until` within `accept_max_days` (default 90) | `check.rs:2011`, `check.rs:2100` | a link dated like an accept is re-acked at least four times a year |
| `sorry` requires no key | grmb-selectors-exceptions 7 table | the vocabulary already has a dateless form |
| a `may` grant has an optional `until`; its approval is "unbounded" when empty, and it is pinned by identity and widening | `crates/grimble-bind/src/grant_ack.rs:56`, `caps.rs:4964` | the nearest relative of a link (an acked graph fact, not a parked finding) has no required date |
| required keys already vary inside one form: `defer` gains `owner` and `until` for CAP rules | `check.rs:2016` | "each form requires its own subset" (D160) tolerates a per-host subset |
| `review=` is the deprecated spelling of `until=` (MDL012) | `check.rs:1743` | an optional `review=` key cannot be introduced: the word is taken |

## 3. Both options on each axis

| Axis | A: required `until=` | B: fingerprint only |
|---|---|---|
| Drift behind an unchanged fingerprint (env value changed, another consumer deployed, queue renamed in IaC that is not a declared `config`) | detects nothing. It schedules a human look; whether the look checks production is not observable. A date passing is not evidence that wiring changed | detects nothing either, and says nothing. This is B's real hole: assumption (c) of LK 5.1 and an env-supplied key are outside the repository |
| Churn on a fast codebase | N links times at least 4 acks a year at a TTY, unrelated to any change. LK 5.2 rejects whole-body digests because "a link that expires weekly is renewed without being read"; the same holds at 90 days, only slower. Worst before K4, when links are most numerous and the project moves fastest | zero prompts until a pinned fact changes; every prompt has a diff to read |
| Agent gaming | an agent bumps the date in `.grmb`; that widens the acked `until`, so it still needs the attester. The harm is indirect: the attester is trained to approve a prompt with no content | the fingerprint is not in `.grmb`, so there is nothing to bump. An agent can try to hand-edit the ledger row, or restructure code so the pinned facets stay equal (risk 2) |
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
| `from.key` | key expression, its CAP 4.1 provenance class, and for `env` or `config` the variable or key path | a key going from `literal` to `unknown` must re-ack even when the link still "carries" |
| `to.sig` | identity, parameter list | as LK |
| `to.reg` | registration text (decorators, attributes, manifest row) | as LK |
| `to.rivals` | **the sorted set of other in ports of the mechanism whose key equals this key** | a second `@subscribe("payouts")` in the repository is the in-repo form of "a different consumer deployed" |
| `config` | the **extracted key value and its path**, not the file digest | a whole `values.yaml` digest is the whole-body digest LK rejects: it changes weekly for unrelated reasons |
| not covered | either body, any test code, the test harness's broker or container | bodies: the link says nothing about them. Tests: `mocked`, `asserts-before-hop` and liveness are re-judged on every check, so they need no pin |

Store **one digest per facet** in the ack row, so `stale` names the facet and prints old and new text. A single digest can only say "something changed", which is A's failure mode with a hash instead of a date.

## 5. Recommendation: concrete rules

1. `assumed` on a link requires `because` and `owner`. `until=` is **optional**; when written it is enforced as LK 5.3 (`link-expired`) with no horizon. No `review=` key. The `until within accept_max_days` clause of LK 4.2 is removed.
2. Every declared link is acked (LK decision 3 A). The ack row holds the facet digests of 4 and the list of **open assumptions**: `key at from`, `key at to`, `target` (assumption a), `wiring` (assumption c, always). A link whose key is open at an end is printed as `open-key`.
3. Stale means a facet differs. A stale, unattested or (when dated) expired link stops carrying evidence and keeps its costs (LK 5.3, invariants 10 to 12 unchanged).
4. Re-ack is per link, at a TTY, after the facet diff is printed. No `--all` for links. The ledger counts re-acks.
5. Critical: unchanged from LK 6.1. The `accept VMOD022 at=ITEM` is an `accept`, so it carries `until` inside `accept_max_days`. That is the only calendar, and it is per item. `other` and, I would add, **open-key links with no declared `config` source** show `open-key` in the accept prompt.
6. No project-wide `link_review_days` knob now. If a user with real infrastructure drift asks, add it as a release-only Warn computed from the ack time in the ledger, never as a date in the model text.

| When | Checked | Finding |
|---|---|---|
| check (every run) | LK 4.2 checks; facets against the ack row; `until` if written | VMOD023 with reason (`stale`, `unattested`, `unfounded`, `key-mismatch`, ...); PLAN015 Warn `link-stale` / `link-expired` per crossing item |
| check | open assumptions | none; printed by `explain links` and in the status line: `assumed 3 (3 links, 1 open-key)` |
| release | the same, under the release profile | PLAN015 **Error**; an expired `accept VMOD022` restores VMOD022 |
| release | **exercise**: each declared link that carries a counted item has a crossing item with a recorded passing run at the release commit | critical: Error `link-unexercised`. Normal: listed, and Error only if EF decision 6 is settled as B |
| release | report section | per link: ack age, re-ack count, open assumptions, last passing crossing run, and "added in the same change as its crossing test" (LK 7) |

```
VMOD023 stale  link payout_queue : queue   acked 2026-12-15 by lognd
  changed  to.reg    @subscribe("payouts") -> @subscribe("payouts", group="batch")    api/payout.py:12
  same     from.site, from.key (unknown: env PAYOUT_TOPIC), to.sig, to.rivals
  effect   1 item stops counting (PLAN015 link-stale); capability, taint and flow costs are unchanged
  next     read the change, then: grimble ack link payout_queue     or remove the link

PLAN015 link-stale  tests/e2e/test_withdraw.py::test_payout_sent  for scenario withdraw   (Warn; Error at release)

release  links: declared 3 (1 open-key), stale 0, unattested 0, unexercised 0
  payout_queue  queue  acked 74 d ago, re-acked 0x  open: key at from (env PAYOUT_TOPIC), wiring
                last crossing pass: test_payout_sent at 65c52a2   NOT CHECKED: that production sets PAYOUT_TOPIC=payouts
```

The `NOT CHECKED` line is the replacement for the date: it states the blind spot at the moment someone ships, instead of asking for a signature on a schedule.

## 6. Where this differs from the owner's B

- The fingerprint of LK 5.2 is too narrow in three places (callee binding, key provenance, rival in ports) and too wide in one (config file digest).
- "No expiry" must not read as "verified". An open-key link is a standing unverified claim about deployment; it is counted apart and named at release.
- The date is kept as an optional key and stays mandatory, through `accept`, on critical crossings. Removing `until` from the key set for links would fork D160 for no gain.
- Freshness is taken from a passing run across the link at release. Without run events (not built) B has no time-or-exercise signal at all; that is acceptable for normal obligations and is not acceptable for critical ones, which the accept covers.

## 7. Three risks of this recommendation

1. **Silent rot of deployed wiring.** An open-key link can stay fresh for years while production routes the topic elsewhere. The mitigation is a label and a release line, which a hurried owner will also stop reading. If this project grows real multi-deployment infrastructure, rule 6's knob will be wanted.
2. **The fingerprint becomes load-bearing.** Too narrow is a false "fresh" (a false accept); too wide is churn; normalisation is per language and per pack row, so bugs are per adapter. It is also only as strong as the ledger: I did not verify that an ack row cannot be hand-edited by an agent without the attester, and that must hold before B is safe.
3. **Two shapes of `assumed`.** A claim's `assumed` requires `until`, a link's does not. Authors will ask for the dateless form on claims and `attests`, where there is no fingerprint at all and the date is the only mechanism. The page that adopts this must say why the subset differs (a link has pinned facts; a claim has none), and the claim-side date should be enforced in code before that argument is made.
