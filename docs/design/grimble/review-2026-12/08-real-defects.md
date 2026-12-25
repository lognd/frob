# Would the language have caught it?

> **Status:** draft | **Owner:** grimble | **Decisions:** none here, it tests D01 to D48 | **Audience:** contributor | **Implementation:** planned

A check from the other side: take defects that really happened, and ask what the language would have done with them. The defects come from the twelve audit
tickets a consumer of frob wrote (section 5). Two agents read them separately and listed 99 and 106 defects; the two lists overlap a lot. Two fresh graders then
judged each defect against the decisions. They saw neither my opinion nor each other's grades.

They graded a *faithful, ordinary* model: somebody described the system honestly, but did not think of this defect.

## 1. The result

| What happens to the defect | List 1, D01 to D31 | List 1, all | List 2, D01 to D31 | List 2, all |
|---|---|---|---|---|
| reported, nobody had to think of it | 2 | **11** | 0 | **10** |
| reported only if somebody wrote the matching line | 8 | 22 | 7 | 19 |
| a lint finds it, no model needed | 35 | 30 | 35 | 31 |
| a pack finds it by comparing a config file with the model | 1 | 4 | 2 | 3 |
| nothing finds it | 53 | 32 | 62 | 43 |
| **together** | 99 | 99 | 106 | 106 |

**How to read it.** The first review would have caught next to nothing by itself. The second one (D32 to D48) was made from this list, and it helps. But even now the language
reports only one defect in ten without help, and a third if the model is written with care. A model is not a bug finder. It keeps promises: it finds what is missing,
unreachable, unprotected or not allowed. Wrong arithmetic, wrong pixels and wrong prose are found by tests, lints and people.

These grades are opinions of two models about a design. Nothing was run.

## 2. What it now catches by itself

| Defect (both lists unless marked) | Caught by |
|---|---|
| a whole login subsystem that nothing runs; a purge job that is never scheduled; pages without a route | PLAN046, a place in the model that nothing running reaches (D32) |
| the browser stores data although the model says it stores nothing (two places) | CAP001 with the new name `storage.write` (D46) |
| text put into the page as HTML at four places | CAP001 `code.eval` (D46) |
| an embedded frame gets seven rights (list 2; list 1 wants a claim for it) | CAP001 `frame.allow` (D46) |
| an e-mail address inside a cache key | FLOW025, a labelled value in a place with a lower label (D36) |
| a mail that failed is treated as sent, so the alerts count as delivered | PLAN047, an outcome of a flow that no line handles (D34) |
| a public route writes without any limit | FLOW003 and VMOD024 (D40) |
| read, then write, without a lock, so caps and quotas are exceeded (list 1) | PLAN066, then PLAN063. Both were planned before this review |
| a whole test suite that skips itself (list 1) | a skipped test proves nothing, so the item counts as `sorry`. Planned before |

**PLAN046 is the best of the new rules.** It is one rule, it needs no new word, and three of the defects it catches were whole features that did not work. Build N32 first.

## 3. What it catches only if somebody writes the line

| Defect | The line |
|---|---|
| audit records can be changed or deleted | `only api adds;` in the entity (D37) |
| an undo path skips the check that three other write paths make | `invariant ... enforced_by "place";` in the entity (D09) |
| a lockout described in prose does not exist | `limit 5 / 15 min per caller.address enforced_by "place" verified_by "test";` (D40) |
| steps "in one transaction" are not | `atomic` on the step |
| the model says three errors are handled, the tests only know the good case | `evidence 2 kinds` on the goal (D12), or the failures as outcomes |
| types written by hand drift away from the API; two constants that must be equal are not | two places in one `shape` (D35) |
| production runs on the in-memory store | a `double` item, and VMOD025 (D32) |
| the health page says ok while a part of the system is down | an outcome `degraded` (D34) |
| a key stays pressed, the screen loop stops | an `entity ... in memory` (D39) |
| the only honest caller is refused by the limit | `rate` on its flow (D40) |
| a command that does not start | a step `cli "..."`, whose test must start the installed command (D33) |

The one-page sheet shows each of these lines. A reviewer of a model can use this table as a checklist.

## 4. What belongs elsewhere

| Kind of defect | Better place |
|---|---|
| panels that overlap, dead touch buttons, a height that two parts set, timing on the screen | an end-to-end test in a real browser |
| a docstring or comment that is false (the largest group nobody catches: 6 to 8 in each list) | say less in prose; turn the sentence into a claim or a test, or delete it |
| a build that depends on the host, the date or live data from outside | build twice with the clock moved, and without network |
| a double that pages or rounds differently from the real store | run one test suite against both |
| wrong units, strides, clock epochs | types for units; a property test |
| shell scripts (`rm -rf` under `DRY_RUN`, variables in the wrong scope) | shellcheck, and a test with a fake `rm` |
| a secret on a command line, `asyncio.run` in a loop, `assert` in production, a fetch without a status check, containers with too many rights, unpinned actions, a setting nobody reads | lints. About thirty in each list, all cheap, none needs a model |

The lints are the cheapest gain of all: they would find three times as many of these defects as the language does by itself. The twelve tickets ask for most of them already.

## 5. What the graders objected to, and what I changed

They were told to be strict, and they found places where a decision promised more than its rule delivers.

| Objection | Answer |
|---|---|
| D33 names the lockout that no route ever fed. But the function *was* called, by another kind of route, so a check of the function stays silent | right. The test of a `limit` must now get to the refusal by asking too often; setting the counter itself does not count (N42, VMOD018) |
| D40: a limiter's test was optional, `per` could not check where the address comes from | right. `verified_by` is required, and `per caller.address` names a checked field (VMOD024) |
| D36: the password hash in the audit log is a column in a store the model allows | half right. FLOW025 now also looks at a value copied into a field with a lower label. If the audit record itself is declared `Secret`, nothing is wrong by the rules |
| D36: "keys count as Internal unless a flow leads there" contradicts its own example | right. Keys, file names, command lines and addresses always count as `Internal` |
| D34: the line `mail fails => ok` answers the finding and keeps the defect | true, and it stays true. The page says so now. The line is at least visible to a reviewer |
| D09, D47: "every way in" was not defined for a rule about stored data | right. D09 now says for each kind of rule which code has to pass the guard |
| D39: a thrown subscriber changes no state, so ENT004 sees nothing | right. D39 now claims the pressed key only, and half of the stopped loop |
| D46: one permission line silences the finding for good | true for every permission. The rule reports *that* it happens; a person decides whether it is right |
| D47: flows carry no paths, so a proxy cannot be compared with them | right. The paths now come from the `api` places of the steps |
| D35, FLOW024: work only for pairs and rates that somebody wrote down | true. That is why they stand in section 3 |

By my own judgement, not graded again: after these changes the hash in the audit log and the lockout nobody feeds move to the first row, when the audit record has a lower
label and the limit is written.

**Sources.** The tickets, by the end of their ids: `PRGDJ7B`, `X0QQ0NM`, `JDNWN5E`, `ZEZ45SB`, `EHS7ENJ`, `KQSJFAK`, `BSGQXJJ`, `4QW70Y2`, `0TP6YWM`, `F18KDVY`, `VWSJX8H`, `EJK6SE6`.
All twelve are still open.
