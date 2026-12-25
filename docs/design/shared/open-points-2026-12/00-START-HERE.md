# Start here: what is decided, what to build, what the owner has to say

> **Status:** draft | **Owner:** frob | **Decisions:** none of its own | **Audience:** contributor | **Implementation:** planned

55 decisions of 24 and 25 December 2026 close what the design of the three programs had left open: 16 for crunk, 17 for rules, packs and laws, 22 for tickets, landing and releases.
None of it is built. Two agents argued opposite sides of each hard question, blind readers and writers tested the words, and critics attacked the finished pages. At the end nine readers
used the pages as a builder would and found 140 gaps; each has its answer now. That round did not come back empty, so expect more while building ([06-evidence.md](06-evidence.md)).

| Page | What stands there | Who needs it |
|---|---|---|
| **this page** | the ideas, one feature through all three programs, what exists, the owner's list | everybody, first |
| [05-tickets.md](05-tickets.md) | 124 new tickets in their order, what lands together, what becomes of old tickets and old data | the coordinator |
| [01-crunk.md](01-crunk.md), [02-crunk-rules.md](02-crunk-rules.md) | CK1 to CK16; every rule of crunk, kept, new or gone | who builds crunk |
| [03-language.md](03-language.md), [07-rule-language.md](07-rule-language.md) | D49 to D65; the rule language on one page, with its grammar | who builds rules, packs, laws |
| [09-converted-rules.grl.txt](09-converted-rules.grl.txt) | the 66 shipped rule files that stay, already written in the new form | who builds L22 |
| [04-frob.md](04-frob.md), [08-commands.md](08-commands.md) | FL14 to FL35; every command and every setting, kept, changed or gone | who builds tickets, landing, releases |
| [06-evidence.md](06-evidence.md) | counts, tests, word polls, sources; which decision answers which old question | who doubts a number |

The decisions before these stand in [review-2026-12](../../grimble/review-2026-12/00-START-HERE.md) (D01 to D48) and
[throughput-2026-12](../throughput-2026-12/00-START-HERE.md) (FL1 to FL13).

## The ideas

1. **The model says when and why, the page file says what, the code says how, a test shows it.** No fact stands twice. Where two files must agree, a program compares them.
2. **What a program can compute, nobody types.** Git knows what landed, the client library knows which store it talks to, the tool finds who checks at the door.
3. **What the program cannot tell, it says.** "Cannot tell" is a result of its own, with the place it could not read. A guess is a hint and stops nothing.
4. **Taking a promise back needs somebody else.** A goal, a claim, a rule, a test, an exception, a permission: whoever makes one weaker asks a listed reviewer, who may be an agent.
5. **Old debt has a number and only shrinks. An exception has one place, a reason and an owner.** `accept` also has an end. `exempt` is right as it is, and is reported when it
   covers nothing any more.
6. **Landing is quick, testing comes in batches, a release is strict.** What only a release asks for is listed every day.
7. **One word for one idea,** the same in the model, in a rule, in a page file, in a command and in a finding.

## One feature, from the wish to the release

A tea shop. A card is refused, the order is `lost` and the basket is empty. A customer writes an issue: "Let me pay with another card."
Names, commits and times are made up. The outputs are shortened: the full form of a line stands in [FL24](04-frob.md#fl24).
The shop is the one on the [cheat sheet](../../grimble/review-2026-12/06-cheat-sheet.md).

**1. The model.** A ticket takes the issue over, and somebody changes the scenario: she can press "buy" again after a refusal, and an order that exists already is charged.

```diff
 // design/shop.grmb
-step customer { presses_buy { on page basket.filled;                   ui "web/Basket.tsx::buy"; } }
+step customer { presses_buy { on page basket.filled, basket.declined;  ui "web/Basket.tsx::buy"; } }
 scenario buy satisfies customer.buys fails only with { declined, unclear, forbidden } {
   customer.presses_buy -> system.places_order => {
-    already     => end ok shows page thanks                             verified_by "e2e/buy.spec.ts::a_double_click_buys_once";
-    ok          => system.charges_card shows page basket.paying => {
-      ok        => end ok             shows page thanks                 verified_by "e2e/buy.spec.ts::buys";
-      declined  => end err(declined)  shows page basket.empty;
+    ok, already => system.charges_card shows page basket.paying => {
+      ok        => end ok             shows page thanks                 verified_by "e2e/buy.spec.ts::buys", "e2e/buy.spec.ts::a_double_click_buys_once";
+      declined  => end err(declined)  shows page basket.declined        verified_by sorry;
       timeout   => system.asks_bank => {                                // silence: ask first, then decide
-        not_charged => end err(declined)  shows page basket.empty;
+        not_charged => end err(declined)  shows page basket.declined    verified_by sorry;
```
```text
$ frob ticket new --type story --parent W3C8KPD --implements design:scenario/buy --alias '#212' --title "Pay with another card after a refusal"
H2J9TQE  todo                                                       # an issue from outside is enough (FL18); its criteria are read from the scenario (FL26)
$ frob work H2J9TQE && frob check --ticket H2J9TQE
design/shop.grmb:88    MDL006    no view basket.declined. design/pages/basket.toml has filled, paying, unclear, empty, broken
design/shop.grmb:97    ENT007    after `already` the order can be paid, lost or doubt, and charges_card has no line for these states
design/shop.grmb:141   ORD001    c5, `system.charges_card only after system.places_order.ok`: scenario buy also gets there after `already`
```

Nobody had thought of the third press: while the bank has not answered yet, a second charge would take the money twice. So the states of the order change.
And "once per order" is wrong now: a second card would only get the first answer again. The page sends an `attempt` along: a new one for another card, the same one for a double click.

```diff
 step system {
-  charges_card : { ok, declined, timeout }          idempotent per order                    serialized per order within 1 s {
-    ok, declined verified_by "tests/test_pay.py::charges", "tests/test_pay.py::says_no";
+  charges_card : { ok, declined, timeout }          idempotent per (order, charge.attempt)  serialized per order within 1 s {
+    ok, declined verified_by sorry;                                        // whoever changes what a built step does takes its proof away: so the plan sees the work
-  asks_bank    : { charged, not_charged, timeout }  idempotent per order                    serialized per order within 1 s {
+  asks_bank    : { charged, not_charged, timeout }  idempotent per (order, charge.attempt)  serialized per order within 1 s {      // the order keeps the attempt in doubt
+    charged, not_charged verified_by sorry;
 entity order {
   states "shop/state.py::State" {
     initial placed by system.places_order.ok;
-    placed -> paid  by system.charges_card.ok;
-    placed -> lost  by system.charges_card.declined;
-    placed -> doubt by system.charges_card.timeout;
+    placed, refused        -> paid    by system.charges_card.ok;
+    placed, refused        -> refused by system.charges_card.declined;
+    placed, refused, doubt -> doubt   by system.charges_card.timeout;      // she presses again while we do not know: ask the bank, charge nothing
     doubt  -> paid  by system.asks_bank.charged;
-    doubt  -> lost  by system.asks_bank.not_charged;
+    doubt  -> refused by system.asks_bank.not_charged;                     // the bank's final no to this attempt. "Never heard of it" is `timeout`
     doubt  -> doubt by system.asks_bank.timeout, system.finds_doubt.found;
-    final paid, lost;
+    paid    -> paid    by system.charges_card.ok, system.asks_bank.charged;      // a double click, or the night job was quicker: the same answer again
+    refused -> refused by system.asks_bank.not_charged;
+    lost    -> refused by planned "migrations/014_refused.sql";            // the last release wrote `lost` into real rows (ENT008)
+    final paid;
-claim c5 { system.charges_card only after system.places_order.ok; }
+claim c5 { system.charges_card only after system.places_order.ok, already; }     // one of the two, and never after `forbidden`
 # shop/state.py, in the same change, with the two lines of shop/pay.py that write it: the enum and the table must have the same states (ENT003)
-    LOST = "lost"
+    REFUSED = "refused"
```

All of this is allowed, but four lines promise less than before or something else. That needs a yes from somebody who did not write it ([D61](03-language.md#d61)):

```text
$ frob approve claim:c5 entity:order step:system.charges_card step:system.asks_bank --review
rev-a   approved   claim:c5                   "both answers mean that the order exists; a charge after `forbidden` is still an error"
rev-a   approved   entity:order               "`lost` is no end any more, that is the wish. No line charges an order that is paid or in doubt"
rev-a   approved   step:system.charges_card   "one charge for each card; a double click sends the same attempt"
rev-a   approved   step:system.asks_bank      "it asks about the attempt that is in doubt, not about the first one"
```

**2. The look.** The page file says what must always be true, the drawing shows it, and the tokens hold every colour ([CK1](01-crunk.md#ck1) to [CK5](01-crunk.md#ck5)).

```toml
# design/pages/basket.toml
because = "A refused card must never cost the customer the basket."
[declined]
must = ["message above lines", "focus on message", "buy in view", "message says basket.declined"]
```
```text
$ crunk show basket.declined
basket.declined   drawing, 6 pictures: phone and desktop; light, dark, light with more contrast
  message  alert    Your bank said no to this card. You have not paid. You...  6.8 desktop light    60 px
  buy      button   Pay with another card                                      1.7 desktop dark     48 px
  error  CONTRAST002  buy: contrast 1.7 to 1 in dark, 4.5 are needed (WCAG 1.4.3). `color.on-action` has no value for dark
```

Once the colour has its value, model, page file and drawing land together as H2J9TQE. The ticket stays open until every end has its test.

**3. The work.** The model knows what is still owed, so the tickets come out of it ([FL26](04-frob.md#fl26)), and two agents start at once ([FL16](04-frob.md#fl16)).

```text
$ frob ticket plan
epic   customer.buys                                              W3C8KPD, there already
  story  buy                      end ok, err(declined)           H2J9TQE, there already; waits for charges_card, asks_bank and basket.declined
    task   order           1 pt   migrations/014_refused.sql      can start
    task   charges_card    3 pt   ok, declined, timeout           waits for order
    task   asks_bank       2 pt   charged, not_charged            waits for order
    task   basket.declined 1 pt   the drawn view is built         can start
next: frob ticket plan --apply-plan 5c20f7e1
$ frob ticket plan --apply-plan 5c20f7e1
created   R8V3KDM order   T4R7XNB charges_card   Q5N0XWE asks_bank   M8K2WQD basket.declined
```

"Must never cost the customer the basket" is a promise about code, too. The project writes its own rule ([D49](03-language.md#d49), [D52](03-language.md#d52)):

```grl
catalog 1
rule SHOP003 "only-a-paid-order-empties-the-basket" {
  for u: Effect where u.op = "delete" and u.table = "basket_lines"
  require u.unit.name = "after_paid"
  report u "a refused card must not cost the customer the basket: empty it in after_paid()"
  example fire python """
import psycopg
def refused(db: psycopg.Connection, basket: int):
    db.execute("DELETE FROM basket_lines WHERE basket = %s", (basket,))        #~ error
"""
  example clean python """
import psycopg
def after_paid(db: psycopg.Connection, basket: int):
    db.execute("DELETE FROM basket_lines WHERE basket = %s", (basket,))
"""
  example clean python """
import psycopg
def ping(db: psycopg.Connection):
    db.execute("SELECT 1")                                                     # a statement without a table is asked for too (GRL011)
"""
}
```
```text
$ frob check --ticket T4R7XNB                                      # one check, findings of all three programs
shop/pay.py:58           SHOP003      a refused card must not cost the customer the basket: empty it in after_paid()
$ frob check --ticket M8K2WQD
web/Basket.tsx:31        SEC105       an error text from outside reaches the screen: err.message
locales/en.json:12       CONTENT006   "try again later" stands on the list [never] of design/brief.toml
web/Basket.tsx:44        unknown-dep  Unresolved  card-mask: 2 calls. No row says what it does
```

The first three are repaired in minutes. The last one is a question that somebody answers once: `exempt unknown-dep at "package.json::card-mask"`, with a yes ([D62](03-language.md#d62)).
Whoever builds a thing writes the name of its test in place of `sorry` and takes `planned` out, in the same change.

**4. Landing and testing** ([FL15](04-frob.md#fl15), [FL28](04-frob.md#fl28), [FL29](04-frob.md#fl29)). Quick checks before, all tests after, in one run for the whole batch.

```text
18:09  try/R8V3KDM, try/T4R7XNB, try/Q5N0XWE and try/M8K2WQD: quick checks green
18:53  landed as 9c41d07, in one batch with two other tickets. Whoever builds on them can start
19:24  all tests green on 5e7a0d3, Linux and Windows. The test "card_refused" also took the pictures of basket.declined
       LOOK002  basket.declined   height  buy  48 -> 40 px        the drawing says 48. Repair ticket Z6D3HYA, for whoever landed it
19:25  $ frob sync
       closed  R8V3KDM order             the migration is there
       closed  T4R7XNB charges_card      ok, declined, timeout: the tests that the model names passed on 5e7a0d3
       closed  Q5N0XWE asks_bank         charged, not_charged: the same
       closed  M8K2WQD basket.declined   the view is built and has its pictures
       closed  H2J9TQE buy               every end has its test. Its last commit says `Closes: #212`
```

**5. The release** ([FL14](04-frob.md#fl14), [CK10](01-crunk.md#ck10)). It asks for more than a landing, and says so every day.

```text
$ frob release status 0.3.0
epics    3 of 3 closed           repairs  1 open: Z6D3HYA (basket.declined, buy is 40 px high)
owed     page:basket.declined    nobody has looked at it:  frob approve page:basket.declined --review
$ frob release cut 0.3.0                                           # two hours later: the repair landed, rev-b said yes
release/0.3 made from 7d10b2e. 18 files are being built, started and tested. When that is green: the same command again
$ frob release cut 0.3.0                                           # 50 minutes later
18 files built, started and tested on release/0.3. Now the tag; publishing copies these files
```

**6. Afterwards.** The goal has a limit with an alarm (`bound latency <= 10 s monitored_by "ops/alerts.yml::buying_is_slow"`).
A customer who still gets stuck becomes `frob ticket new --type bug --caused-by 4b1e90c`, and `status --view quality` counts how often that happens.
Five people try the page, and their session is one small file that counts as evidence ([CK11](01-crunk.md#ck11)).

## What exists, what is new

| Part | Today | Changes | Begins with |
|---|---|---|---|
| Rule language | parser and runner in `crates/gob-plan`, 70 shipped rule files, about 90 words | one form, 46 words, 66 files; the runner stays | L02, L22 |
| What a rule sees | `gob-symbols`, `gob-languages`, `gob-frameworks`: calls, imports, routes of some frameworks | one word list with suppliers; `Entry`, `Effect`, `Key` | L04, L07, L08 |
| Packs | manifest and loader in `gob-packs`, `grimble-check/src/packs.rs` | one loader, one switch, one pin; a hole gets closed | L01, L14 |
| Model | `grimble-model`, `grimble-bind`, `grimble-check`: the language as it was before D01 to D48. Of those 48 decisions only the second reviewer for `code.eval` and a first part of the mock guard (`3R8B4VP`) are in the code | a yes for a promise that goes, unknown packages, files | `EXZKF1W`, `48V59XB` |
| What a rule cannot judge | in the newest full run 454 of 456 such places passed unseen | each rule says it: the place stops, is owed, or is counted in the last line | L25 |
| Laws | nothing | rows, one table `[market]`, one report | L18 |
| crunk | 12 crates, 162 rules, a scene format of its own, a solver | plain HTML drawings, page files, pictures from the project's own tests | C01 |
| Taking and landing tickets | `frob-worktree`, `frob-lease`, `frob-land` | claims as commits; batches; `frob land` remembers nothing and takes one step per call | F09, F04, F48, `TTT7E5Z` |
| The ledger | `frob-ledger`, no number for its form | the form has a number, and each change brings its conversion | F12 |
| Approvals, looks, exceptions | `frob-ack`, `gob-review`, `gob-lock` | one file per yes; only what has not landed is stored | F08, F17, F18, F19 |
| Proof that a ticket is done | `frob-evidence`, `frob-tests` | read from git and the uploaded results | F29, F39 |
| Releases | `frob-release`, `release.yml` | built and tested before the tag | F01 |
| Commands | 196 | 61 join another or get a new name, 29 go | F20 |
| Settings | 225 in `frob.toml` | 74 stay, 42 move, 109 go; each says which way is looser | F46, F15 |

## Building it

- **Nothing is built before the owner says so.** The tickets are in the ledger as `todo`. The order, the sizes and what must land together stand in [05-tickets.md](05-tickets.md).
- **Can start at once, side by side,** as soon as these pages are in the repository (O01): L01 and F38 (two small holes), F12 (the number for the form of the ledger), then C01, L02, F19,
  F31 and F46. Longest chain: seven tickets, all crunk.
- **Which release gets what** is the owner's plan. Recommended: waves 0 and 1 in one release, because they change words and forms, and nobody uses the programs yet.
  After that every wave can be released by itself; no ticket leaves the programs half changed. Laws and crunk's last wave can wait longest.
- **If a page and a ticket differ,** the ticket counts for what to build, the page for why. Whoever finds a mistake in a decision writes a comment on the ticket and asks;
  a decision is changed on its page, by a ticket.
- **Rule numbers** in the texts are taken from the free ones on 25 December. Once L05 has landed, `grimble rule new` picks the number;
  until then a number that is taken moves to the next free one.
- **What a message says** stands on the page of the decision. Whoever builds it may make it shorter, never vaguer: it names the place, the reason and the line to write.
- **A test for the whole rule language** exists on paper: every rule text on pages 03 and 07 must be read with exactly one meaning (L02). Each one must load, and each wrong one
  must give its message, as soon as L03, L04 and L07 to L09 have brought its words.
- **Frameworks, in this order:** FastAPI, Flask, Django, Next.js, React Router, then Express. Clients:
  PostgreSQL, SQLite, Redis, S3, then MongoDB, DynamoDB, Elasticsearch, Neo4j, ClickHouse.
  Rows for them are data in a pack; whoever needs another one adds rows, not code.
- **Nobody has to move old files.** There are no users yet, so the change that brings a form converts the files of this repository with it, and no program reads two forms.

<a id="owner"></a>

## For the owner

| | Question | What happens until you answer |
|---|---|---|
| 1 | **`frob-live`,** the live screen you asked for on 6 October (`ATZRGJB`, `PNPTY6C`). Recommended: drop it; `frob status --view work` in a loop shows the same | nothing is built, nothing waits for it |
| 2 | **The list of old tickets that merge or close** (526 of 1,656). Each has a reason, and each can be opened again | they stay open |
| 3 | **When building starts,** and which release gets which wave | nothing is built |
| 4 | **Must a person click on GitHub before crates.io and PyPI get a release?** A setting there; the design works with both | stays as it is today |

**Where these decisions touch something you have said before**

- *Approval by an independent, capable reviewer, who may be an agent* (17 December): kept everywhere, for pictures and laws too. Nothing needs a person by name.
- *One person alone may approve with a reason* (15 December): kept, as `frob approve --override-self` (FL21).
- *Every setting that decides something stands written out in the file* (2 October): kept (FL31).
- *No code of a repository runs for the Tailwind check* (17 December): kept, and nothing starts node for it any more (CK5).
- *Review findings of crunk only at a release, also without frob* (8 October): kept. The flag is now `crunk check --release`.
- *Products never depend on each other, with the build feature `bundle` as the one exception* (2 October): the exception goes, because nothing builds with it (`5ZZ33Y0`).
- *No large files in the repository* (2 October): pictures never go into git.
- *Packs may run code with any effect the project grants* (4 October): kept.
- *Whoever takes an epic takes what lies below it, and a claim never blocks your own machine* (17 December): kept, and written down in FL16.
- *COH001 stays for product code* (25 December): kept; D54 names the rules that become hints, and it is not among them.

## What only use can show

Each of these has a default that is built. The number says when to look at it again.

| Decision | Watch | Then |
|---|---|---|
| CK2, comparing build and drawing | fewer than 20 of the first 100 differences end in changed code | drop LOOK002, keep the `must` lines |
| CK10, reviewers of pictures | no "change" in 50 packets | plant a fault and see who finds it |
| D49 to D56, own rules | how many own rules the first ten projects have, how many failed loads each took | make the form easier |
| D54, guessing rules | 40 places by lot, at most 2 wrong | only then may a rule report instead of hint (L21) |
| D61, a yes for a weaker promise | nearly every question gets a yes without a remark, or one comes every week | only deletions go on asking |
| D62, harmless packages | more than 2 of 40 do something | the tool reads the package's source |
| D65, what a rule cannot judge | more than 1 place in 10 of one rule | a repair ticket for that rule; a new one waits |
| D65, stopping there | more than 10 of the first 100 Unresolved in other projects end in an `accept` without a change to the code | that rule only counts them |
| FL4, FL16, no locks on files | more than 1 batch in 10 loses a ticket to a conflict, in two weeks | `frob work` asks for a reason when files overlap |
| FL16, claims | more than one try in twenty was made with `--without-claim` | claims stand still too long: shorten the time after which one may take over |
| FL29, tests that came with a ticket | in 50 tickets they fit the sentence less often than typed ones | the person who lands names the test |
| FL29, chores without a test | more than 5 of 50 changed what the program does | a chore needs a test or a reason as well |
| FL28, quality | bugs with a known cause per 100 landed tickets | see [FL28](04-frob.md#fl28); no target before 100 tickets are counted |
