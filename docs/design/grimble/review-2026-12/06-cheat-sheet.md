# grimble on one page

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here, none accepted yet | **Audience:** contributor | **Implementation:** planned

Proposed content for the page that `frob explain grimble` should print, generated from the word list (D13).
It describes the language **after** the decisions in this review. No tool has parsed it yet.

**Four rules hold everywhere**

1. A bare word is a name declared in the model. A `"quoted"` text is something outside it: a place in code, a file, a sentence.
2. Where one name can stand, a list can stand: `a, b, c`. It reads as if the line were written once for each name. Only a list of what is *allowed* is
   different (`only clerk, admin`, `calls only "f", "g"`, `via a, b`): there the list is the whole set.
3. Every promise can be **stopped** (`enforced_by`), **shown** (`verified_by`), **watched** (`monitored_by`) or **owed** (`sorry`, with a date).
4. What the tool cannot decide is reported. It is never passed over.

```grmb
grimble = "4-draft";
module shop;

// ---- WHY -------------------------------------------------------------------------------------------------
// Levels: need, requirement, system_spec, system_design, component_design. A requirement `satisfies` a need, a design row a requirement.
// Every row may also point at a user's goal.
artifact need_x : need          { ref "docs/needs.md#x"; }
artifact r_once : requirement   { ref "docs/req.md#once";  satisfies need_x, customer.buys;  evidence 2 kinds; }
artifact d_door : system_design { ref "docs/decisions/door.md";  satisfies r_once;  enforced_by SHOP001; }     // SHOP001: a rule we wrote

// ---- WHO WANTS WHAT ----------------------------------------------------------------------------------------
actor customer : human { channel ui; }                  // kinds: human, external, device, timer
actor clerk    : human { channel ui; }
actor night    : timer { attr period = 1 d; }           // the clock is an actor too: it starts the nightly work
actor crook    : human { adversary; }                   // wants to do harm: its goals are harms
// A time limit covers the longest path of the goal's scenario: every step's `within`, retries and restarts. What the user does not wait for
// gets a goal and a scenario of its own.
goal customer  { buys { bound latency <= 10 s monitored_by "ops/alerts.yml::buying_is_slow"; }  closes_account; }
goal clerk     { gives_refund; }
goal night     { settles_doubt; }
goal crook     { buys_on_anothers_account;  gets_two_for_one; }                    // every harm needs a scenario that `blocks` it
system shop { non_goal gift_cards;                      // deliberately not built
  on_fault restart max 1 within 60 s else propagate { verified_by "tests/test_crash.py::nothing_is_lost"; } }

// ---- WHAT EXISTS -------------------------------------------------------------------------------------------
node web  : authenticated { owns "web/**";  clearance Pii; }               // trust: foreign < authenticated < trusted
node api  : trusted { owns "shop/**";  clearance Pii;  may net.connect("mail.example") because="receipts"; }
node db   : trusted { kind store;  clearance Pii;  owns "migrations/**"; } // kinds: store, queue, cache, external
node bank : foreign { kind external;  clearance Pii; }                     // labels: Public < Internal < Pii < Secret

// `versioning`: where sender and receiver are not shipped together. (receipt, order_row, account_row, charge, answer, mail: declared the same way, left out.)
contract order_v2 { shape "shop/shapes.py::Order";    versioning(scheme=semver, current="2.0.0", compat=backward); }
contract order_v1 { shape "shop/shapes.py::OrderV1";  deprecated until=2027-06-30 replaced_by=order_v2 because="no currency"; }

flow f_buy  : web calls api  { sends Pii contract order_v2;  returns Internal contract receipt;  rate 5 req/min per customer; }
flow f_old  : web calls api  { sends Pii contract order_v1;  returns Internal contract receipt; }           // who still uses the old one
flow f_keep : api writes db  { sends Pii contract order_row, account_row; }        // calls: sends and returns; writes: sends; reads: returns
flow f_pay  : api calls bank { sends Pii contract charge;  returns Internal contract answer;  calls only "shop/bank.py::charge", "shop/bank.py::ask";
  may net.connect(host="api.bank.example", port=443) because="its only address"; }   // a permission that reaches another node stands on the flow
boundary b_buy endorse f_buy, f_old for sends : authenticated -> trusted {         // what comes from outside is checked here
  via "shop/parse.py::order";  verified_by "tests/test_parse.py::a_bad_order_is_refused"; }

entity account { in node db;  holds contract account_row;  code_name "accounts";  key account_id;
  owner customer key customer_id;                       // whose it is, and the field that says so
  only api writes; }
entity order {                                          // a stored thing with a life
  in node db;  holds contract order_row;  code_name "orders";  key order_id;  only api writes;
  // Every legal move is one line, `by` an outcome of our steps (or a migration file). A step that can move the thing needs a line for
  // each of its outcomes (not the step that creates it, and not for the refusal of `only`). Every state needs a way to a final one. Lists work on both sides: `placed, doubt -> lost by ...;`
  states "shop/state.py::State" {
    initial placed   by system.places_order.ok;
    placed  -> paid  by system.charges_card.ok;
    placed  -> lost  by system.charges_card.declined;
    placed  -> doubt by system.charges_card.timeout;    // `timeout`: no answer came, so we do not know
    doubt   -> paid  by system.asks_bank.charged;
    doubt   -> lost  by system.asks_bank.not_charged;
    doubt   -> doubt by system.asks_bank.timeout, system.finds_doubt.found;        // stays as it is: this answer comes in this state and changes nothing
    final paid, lost;                                   // never changes again
  }
  invariant charged_once "an order is charged at most once"
    satisfies r_once  enforced_by "migrations/001.sql::one_charge"  verified_by "tests/prop.py::one_charge", "tests/test_pay.py::twice";
}

// ---- HOW ---------------------------------------------------------------------------------------------------
page basket { entry;  ui "web/Basket.tsx::Basket"; }
page office { entry;  ui "web/Office.tsx::Office";  only clerk enforced_by "web/guard.ts::guard" verified_by "web/guard.test.ts::others_out"; }
step customer { presses_buy    { on page basket;  ui "web/Basket.tsx::buy"; }     // somebody else's step: only where it happens
                asks_to_leave  { on page basket;  ui "web/Leave.tsx::leave"; } }
step clerk    { presses_refund { on page office;  ui "web/Office.tsx::refund"; } }
step night    { strikes        { handler "shop/night.py::run"; } }
// Our steps: every outcome, and a test for each. The code tells which node runs a step (who owns the file) and which flows it uses.
// Two steps that move the same thing out of the same state need one lock: both `serialized per` it, or both per an entity whose key it
// carries (an order names its account). A goal and a step need different names.
// For a single step there is a short form: `step system.places_order : { ... } ... { ... }`.
step system {
  places_order : { ok, already, forbidden } idempotent per order serialized per account within 200 ms {
    api "shop/order.py::post";                          // or handler, cli, topic, job
    only account.owner else forbidden enforced_by "shop/auth.py::owns_account";    // everybody else gets `forbidden`
    ok, already verified_by "tests/test_order.py::places_one";
    forbidden   verified_by "tests/test_order.py::another_account_is_refused";
  }
  charges_card : { ok, declined, timeout } idempotent per order serialized per order within 1 s {
    handler "shop/pay.py::charge";
    ok, declined verified_by "tests/test_pay.py::charges", "tests/test_pay.py::says_no";
    timeout      verified_by sorry because="no sandbox yet" ticket="01MB0000000000000000000002" until=2027-02-01;
  }
  asks_bank : { charged, not_charged, timeout } idempotent per order serialized per order within 1 s { handler "shop/pay.py::ask";
    charged, not_charged, timeout verified_by "tests/test_pay.py::asks_again"; }
  finds_doubt : { found, none_left } within 200 ms { handler "shop/night.py::next";  found, none_left verified_by "tests/test_night.py::walks_all"; }
  refunds : { ok, forbidden } within 200 ms { api "shop/refund.py::post";
    only clerk else forbidden enforced_by "shop/auth.py::is_clerk";
    ok, forbidden verified_by "tests/test_refund.py::clerk_only"; }
  writes_audit within 200 ms { handler "shop/audit.py::write";  ok verified_by "tests/test_audit.py::one_line"; }    // no list: its one outcome is `ok`
  forgets : { ok, forbidden } serialized per account within 200 ms { api "shop/leave.py::post";
    only account.owner else forbidden enforced_by "shop/auth.py::owns_account";
    ok, forbidden verified_by "tests/test_leave.py::only_your_own"; }
}

// ---- WHAT HAPPENS ------------------------------------------------------------------------------------------
scenario buy satisfies customer.buys fails only with { declined, unclear, forbidden } {
  customer.presses_buy -> system.places_order => {      // `->` then.  `=> { }` one line per outcome, none left out
    forbidden => end err(forbidden);
    already   => end ok verified_by "e2e/buy.spec.ts::a_double_click_buys_once";
    ok        => system.charges_card => {
      ok       => end ok verified_by "e2e/buy.spec.ts::buys";
      declined => end err(declined);
      timeout  => system.asks_bank => {                 // silence: ask first, then decide
        charged     => end ok verified_by "e2e/buy.spec.ts::a_late_yes_counts";
        not_charged => end err(declined);
        timeout     => retry max 2 within 5 s else end err(unclear);               // retry: it failed, the same step for the same order again
      }
    }
  }
}
scenario settle satisfies night.settles_doubt fails only with { unfinished } {
  night.strikes -> system.finds_doubt => {
    none_left => end ok verified_by "tests/e2e_night.py::ends";
    found     => system.asks_bank => {                  // repeat: there is more to do, the next one
      charged, not_charged, timeout => repeat system.finds_doubt max 500 within 1 h else end err(unfinished);
    }
  }
}
scenario refund satisfies clerk.gives_refund fails only with { forbidden } {
  clerk.presses_refund -> system.refunds => {
    ok        => system.writes_audit -> end ok verified_by "e2e/refund.spec.ts::refunds";
    forbidden => end err(forbidden);
  }
}
scenario other_account blocks crook.buys_on_anothers_account {                     // here the crook does every actor's step
  customer.presses_buy -> system.places_order => {
    forbidden   => end ok verified_by "tests/abuse.py::another_account";           // `end ok`: the defence held
    ok, already => end err(bought);                                                // `end err`: the harm, if it does not hold
  }
}
scenario same_again blocks crook.gets_two_for_one {     // "the same request again" is simply the step twice
  customer.presses_buy -> system.places_order => {
    already, forbidden => end ok verified_by "tests/abuse.py::again";
    ok => customer.presses_buy -> system.places_order => {
      already, forbidden => end ok verified_by "tests/abuse.py::again";
      ok                 => end err(two_orders);
    }
  }
}
scenario leave satisfies customer.closes_account fails only with { forbidden } {
  erases Pii everywhere within 30 d;
  customer.asks_to_leave -> system.forgets => { ok => end ok verified_by "e2e/leave.spec.ts::gone";  forbidden => end err(forbidden); }
}

// ---- WHAT MUST ALWAYS HOLD ---------------------------------------------------------------------------------
claim c1 { never web depends on db; }                   // these eight sentences are all there are
claim c2 { never web flows to bank; }
claim c3 { web depends on db only via api; }
claim c4 { never foreign, authenticated node uses process.spawn; }                 // a node, or every node of a trust level
claim c5 { system.charges_card only after system.places_order.ok; }                // on every path of every scenario
claim c6 { system.refunds.ok leads to system.writes_audit.ok; }                    // on every path the one is followed by the other
claim c7 { bound latency customer.buys <= 10 s; }       // the same as writing it on the goal
claim c8 { clerk.gives_refund survives bank; }          // still works while the bank is down

// ---- SHIPPING IT -------------------------------------------------------------------------------------------
actor ci : external { channel job; }
step ci { tests { job ".github/workflows/release.yml::jobs.test"; }  ships { job ".github/workflows/release.yml::jobs.deploy"; } }
claim c9 { ci.ships only after ci.tests; }              // for `job` steps the order is read from the workflow file, no scenario needed

// ---- LESS COMMON, SAME RULES --------------------------------------------------------------------------------
policy quiet { never uses process.spawn, code.eval;  may net.listen because="the health check"; }        // a named bundle, taken over with `use`
node worker : trusted { owns "jobs/**" | "cron/**";  clearance Pii;  use quiet;                           // `|` joins two places in code
  ships with api;  config "deploy/worker.yaml";                              // goes out together with api. Packs compare that file with the model
  shared rates = "jobs/rates.py::_RATES" : lock("jobs/rates.py::_LOCK"); }   // lives in memory, so a lock guards it (an entity survives a restart)
node mails : trusted { kind queue;  clearance Internal;  offers retention <= 7 d;  offers ordering per order; }       // others may rely on this
flow f_put  : api writes mails   { sends Internal contract mail;  taken within 30 s; }                    // the longest a message may wait
flow f_take : worker reads mails { returns Internal contract mail; }
flow f_see  : worker reads db    { returns Pii contract order_row;  reads only order;  age 5 min; }       // only this entity; the answer may be 5 min old
double fake_bank { unit "tests/fakes.py::Bank";  stands_for f_pay;           // stands in for the bank in our tests
  verified_by "tests/test_fake.py::answers_like_the_bank";  verified_by "tests/test_fake.py::goes_silent" for outage; }
extend node api { offers process.spawn via "shop/run.py::run"; }             // a door: what this function does. A caller says `may process.spawn via` it
link mail_job : queue { from "shop/order.py::post";  to "jobs/mail.py::send";  code_name "mails";               // a connection the tool cannot see
  assumed because="the name of the queue is set at start" owner=mira until=2027-03-01; }
// On a step: `atomic` (all or nothing), and in its body `compensate system.refunds;` (what undoes it). In a goal: `survives bank;` says the same as c8.

// ---- WHAT IS OWED: every line says why, and who (`owner=` or a ticket). All but `exempt` say until when --------
//   sorry    not done yet                     (see charges_card.timeout)
assumed bank_answers "the bank remembers a charge for 24 h" because="contract, section 7" owner=mira until=2027-06-30;    // we rely on it
exempt FLOW013 on bank owner=mira because="the bank keeps its own records by law";                                        // never applies here
accept CAP001 on api for flag.read("fast_buy") at "shop/pay.py::fast" owner=mira until=2027-03-01 because="rolling it out";
//   accept   this finding may stand until then. That line IS a feature flag: reading a flag needs a permission (CAP001), and this one ends.
```

**What may stand where**

| Clause | On |
|---|---|
| `satisfies` | artifact, invariant, claim, scenario. A scenario satisfies an actor's goal, or `blocks` a harm |
| `verified_by "test"` | each outcome of our steps, a promise of a step (`idempotent verified_by "test"`, also `atomic`, `within`, `compensate`), `end ok`, invariant, boundary, `on_fault`, a page's `only`, a `double`, a row. For a `bound` it is a measurement |
| `enforced_by RULE` or `"place"` | artifact, invariant, `only` |
| `monitored_by "alert"` | `bound`, invariant |
| `per K` | after `idempotent` and `serialized` on our steps, after `rate 5 req/min` on a flow, after `ordering` on a queue. K is an entity, an actor (each person), a `contract.field`, or a pair of these |
| `only WHO else OUTCOME` | our steps. WHO is an actor or `ENTITY.owner`. On a page: no `else` |
| `may ATOM because=` | node, policy, and a flow when it reaches another node |
| `within Q` | our steps, `retry`, `repeat`, `erases`: no later than Q. On a flow into a queue `taken within Q`: the longest a message may wait. On `restart`: the window in which restarts are counted |
