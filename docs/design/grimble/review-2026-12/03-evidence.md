# Evidence

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here; the owner said yes to D48, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

What the decisions rest on: tests of the words (sections 1 to 4) and published work (sections 5 and 6). Section 7 says what nobody has shown.

## 1. How the words were tested

Readers and writers were small language models (Claude Haiku, a few Sonnet) that had never seen the language. Each got one short snippet and one open
question, such as "what happens if the bank does not answer?". Each reader saw one spelling only. Writers got the meaning in plain words and had to
find the word themselves, or fill a gap. The right answer was written down before the test, and one separate grader compared.
The rounds on the wait in a queue, and all those for D32 to D48, I graded myself.

**How far to trust it.** Agents will write most of this language, so they are the right people to ask. But eight copies of one model are closer to one careful
reader than to eight people:

- Their answers vary far less than those of people, and the same question gives other answers months later ([Bisbee et al., Political Analysis 2024](https://doi.org/10.1017/pan.2024.5), Vanderbilt University).
- Models make the same mistakes as each other: when two are wrong, they agree in about 60% of cases ([Kim et al., ICML 2025](https://proceedings.mlr.press/v267/kim25e.html), Cornell University).
- Small models react strongly to the wording and like the last option ([Rupprecht et al., preprint 2025](https://arxiv.org/abs/2507.07188), University of Mannheim).

My polls were also small, 2 to 14 readers per spelling: enough to find a bad word, too few to rank two good ones. So I read the numbers one way only. **A misreading that comes back is a reason to change a word. A perfect score is only the absence of an alarm.** Where two spellings
scored the same, the other forms of the language decided, not the poll.

**For the next polls:** ask open questions instead of offering a choice; give each reader one spelling; test writing as well as reading, because writing fails where
reading does not; take five different situations rather than five more copies; and check that the prompt does not give the answer away.

## 2. Words that failed, and what replaced them

Numbers are **right / partly right / wrong**.

| Idea | Old | New | What readers thought the old one meant | |
|---|---|---|---|---|
| two kinds of proof needed | `critical;` 0/1/7 | `evidence 2 kinds;` 7/1/0 | "important, high priority" | D12 |
| top level of the V-model | `requirements` over `requirement_spec` 0/0/8 | `need` over `requirement` 8/0/0 | could not say which of the two is above the other | D10 |
| one at a time per account | `exclusive` 3/2/3 | `serialized per account` 4/0/0; 8 of 10 writers put `serialized` into the gap | "only this step may touch the account" | D02 |
| these failures and no others | `fails with { ... }` 4/0/4, and 6/0/0 when asked directly | `fails only with { ... }` 14/0/0 in two rounds | "failures it has to handle" | D31 |
| a flow limited to these calls | `only "f";` 2/4/2 | `calls only "f";` 8/0/0 | "only this code uses the flow" | D31 |
| a flow limited to a table | `only (table="orders")` 1/2/1 | `reads only ...` 8/1/0 in two rounds | "the table that holds only orders" | D31 |
| the longest wait in a queue | `delay 30 s` 0/0/6, `waits 30 s` 0/0/6 | `taken within 30 s` 10/0/0 in two rounds | "waits exactly 30 s first" | D30 |
| what a node is called in the code | node `key "..."`, clashes with the key of an entity | `code_name "..."` 4/0/0; `known_as` 0/4/0 | | D31 |

## 3. New ideas, and which spelling won

| Idea | Compared | Taken | |
|---|---|---|---|
| a stored thing | writers, first choice: `entity` 9 of 10 | `entity` | D01 |
| what tells two of them apart | writers: `key` 7 of 10 | `key` | D01 |
| legal moves | a table in the entity 4/0/0; moves written on each step 4/0/0 | the table: one block answers "what can happen to it?" | D01 |
| how a thing begins | `initial X by` 6/0/0; `created X by` 3/3/0; `initial -> X by` 4/2/0; `new -> X` 1/1/6 | `initial X by ...` | D01 |
| how it ends | `final` 8/0/0; `terminal` 8/0/0; `ends as` 2/3/3; writers: `terminal` 9 of 10 as a name, `final` 6 of 10 inside a line | `final`: just as clear, and the plainer word | D01 |
| a move that changes nothing | `x -> x by` 4/0/0; `stays by` 3/1/0; `x -> x when` 3/1/0 | `x -> x by ...`, no new word | D01 |
| once per thing | `per K` 8/0/0; `by field` and `(field)` also right; writers: `keyed by` first 7 of 10, `per` first 3, but among the first two 9 of 10 | `per K`, the shorter one | D02 |
| more to do, not a failure | `retry` against `repeat`: 12 of 12 kept them apart | `repeat` | D04 |
| this must come first | `A only after B.ok` 6/0/0; `precedes` 4/0/1; without the outcome 1/7/0: a scan that timed out was let through | `only after B.ok` | D06 |
| this must follow | `A leads to B`, `after A comes B`, `A must be followed by B`: 3/0/0 each. First try `never A without B.ok`: 0/12/0, all read "B first" | `leads to` | D06 |
| wants to do harm | writers: `adversary` 10 of 10 | `adversary` | D07 |
| a defence | `blocks` 5/3/0; `prevents` 5/3/0; `defeats` 5/2/1; writers: `blocks` 9 of 10 as a name, but 2 of 10 inside a line (`refuses` 4); the endings `end ok` and `end err(x)` read right 12 of 12, written right 4 of 5 | `blocks` | D07 |
| who may | `only support` 6/0/0; `allowed` 6/0/0; `only by` 4/2/0; writers: `only` 5 of 5 | `only ACTOR` | D08 |
| whose thing | `only account.owner`, `only customer of account`, `only own account`: 3/0/0 each | `only account.owner`: it points at a declared line | D08 |
| what stops it | readers kept `enforced_by` and `verified_by` apart 24 of 24; writers: `gate` 8 of 10 inside a line, but frob uses that word for something else | `enforced_by` | D09 |
| no answer came | `timeout`, `no_answer`, `unclear`: 3/0/0 each | `timeout`, it exists already | D21 |
| what tells us in production | `watched_by`, `monitored_by`, `alerted_by`: 6/0/0 each; writers: `monitored_by` 5 of 5 | `monitored_by` | D25 |
| on its way out | `deprecated` 4/1/1; `retired` 3/2/1; `frozen` 6/0/0, but says nothing of the end; writers: `deprecated until ... replaced_by` 9 of 10 | `deprecated until=` | D22 |
| a pipeline job | `job` 3/0/0; `runs` 4/1/0; `pipeline` 2/2/0 | `job` | D27 |
| old rows moved by a migration | `by "file"` 3/0/0; `by migration "file"` 5/0/0; `removed ...` 3/0/1 | `by "file"`: quotes already mean "a file" | D26 |
| a feature flag | `accept` with a date 4/0/0; an item `flag` 0/0/4; `may ... until=` 0/4/0 | `accept ... until=` | D28 |

**Tested and kept:** `surface`, `endorse`, `declassify`, `clearance`, `accept`, `assumed`, `double`, `survives`, `only via`, `depends on`, `ships with` (8/0/0), `-!>` (7/1/0),
`sorry` (4/4/0, then 8/0/0), bare `rate 50 req/s; age 5 min;` (3/0/0), `at` (6/2/0), `exempt` (4/4/0), `within` in a restart (8/0/0), `non_goal` (0/8/0: everybody had the main idea, some
took it for "low priority"), and in rules `forbid` and `require` (8 of 8 each; `always` 7 of 8). `compat=backward` was read right by 3 of 3, but `full` (0/5/0) and
`forward` (1/2/1) were not. These are the words of the trade, so they stay, and every message says it in full: "old code must be able to read new rows".

**The queue, in more detail**, because three good-looking spellings failed. A bare `within 30 s`, `waits <= 30 s` and `delay <= 30 s` were read as a maximum by 12 of 12, but none
could tell from the line when the clock stops: the 3 who saw `within` timed the write, most of the others said that the text does not say. With the reading flow shown beside it, a bare `within` got 3 of 4, and 0 of 4 when it stood on the reading flow. `age 30 s` and `age <= 30 s` were read by 12
of 12 as "older messages are not handed out". `read within` and `queued <=` got 4 of 4 each, `taken within` 4 of 4 and then 6 of 6. Writers without a hint typed `ttl`, `expire` or `max_wait`.

### Words of the second look

Two to eight readers or writers each.

| Idea | Compared | Taken | |
|---|---|---|---|
| one field is more secret than its record | writers: `password_hash : Secret;` 8 of 8 | the same | D36 |
| who may add, change, delete | writers: `append` 4 of 8, "update never, delete never" 5 of 8; readers: `only api adds; only night_job deletes;` 6 of 6 | `adds`, `changes`, `deletes` beside `writes` | D37 |
| time moves it | writers: `after 15 min` 7 of 8; readers: `closed -> erasable after 3653 d enforced_by "..."` 4 of 4 | `after Q enforced_by` | D38 |
| the most we accept | writers: `limit` 5, `rate_limit` 2, `rate` 1; readers: `limit ... enforced_by` 2/0/0, `max ... at` 3/0/0, `max ... enforced_by` 1/1/0 | `limit`; `rate` stays the load we expect | D40 |
| not written yet | writers: `pending` 3, `planned` 2, `promised by` 2, `todo` 1; readers: `planned "place"` 3/0/0, `missing` 1/1/0, `sorry "place"` 0/5/0 | `planned` | D41 |
| done by a person | writers: `manual` 4, `by_hand` 2, `editor` 2 | `by_hand`: a manual is also a book | D42 |
| two places that must agree | writers: two `shape` lines 2 to 3, `equals` 2; readers: a list 3/0/0, two lines 3/0/0, `or` 2/1/1 | a list, as everywhere else | D35 |
| every other error | writers: "any other error" 4, `*` 3, `else` 1; readers: `else => other` 2/0/0 | `else`: the language has it already | D34 |
| this failure does not matter | writers: nearly `f_mail fails => ok` 6 of 8; readers: with `because=` 2/0/0, without `fails` 1/1/0 | `f_mail fails => ok because=` | D34 |
| it calls what it is given | readers: a plain `never` is broken by it, 5 of 5; the weaker promise with `itself` right 3 of 4 | `never ... itself` | D43 |
| what code does in a browser | writers: `storage.write`, `storage.read` 4 of 4, `input.listen` 3, `keyboard.listen` 1; readers: `page.listen`, `frame.allow` 2 of 2, `browser.allow` 0 of 2 | `storage.*`, `page.listen`, `frame.allow` | D46 |
| nobody has decided yet | readers found `open` and `question` clearest (2 of 4 each), but all 4 understood `sorry`; writers: 3 of 4 wrote a `sorry` line | `sorry`, no new word | D48 |

### What people type first

Words that are read right are not always the ones somebody would type. That is acceptable, because the two mistakes are not alike. **A word that is misread fails in silence. A word that is guessed
wrong fails loudly, and the parser can answer it.** So a word that is read right stays, and the usual guesses go into the word list (R13): never accepted, always answered with the right word.

| Typed first | Answer | Typed first | Answer |
|---|---|---|---|
| `mutex`, `exclusive` | `serialized per KEY` | `timeout`, `deadline` on a step | `within Q` (`timeout` is an outcome) |
| `keyed by` | `per KEY` | `ttl`, `expire`, `max_wait` on a queue | `taken within Q`; to throw old messages away, `offers retention <= Q` |
| `todo`, `pending` | `sorry` | `iterate`, `repeat until`, `while` | `repeat ... max N` |
| `waive`, `accept_risk` | `accept` | `sunset`, `successor` | `deprecated until= replaced_by=` |
| `assumption`, `axiom` | `assumed` | `allow`, `visible_to` | `only ACTOR` |
| `gate`, `guards`, `enforces` | `enforced_by` | `degrades`, `fallback` | `GOAL survives NODE` |
| `proven_by` | `verified_by` | `implicit_coupling` | `link` |
| `needs_both`, `cross_check` | `evidence 2 kinds` | `mock`, `stub` | `double` |
| `requires`, `after` | `A only after B.o` | `interface` | `surface` |
| `implies`, `triggers` | `A.x leads to B.o` | `validate`, `verify` at the edge | `boundary ... endorse` |
| `threat_actor` | `adversary` | `redact`, `sanitize` | `boundary ... declassify` |
| `threat`, `abuse_case`, `refuses` | `scenario S blocks HARM` | `role`, `permission_set` | `policy` |
| `record`, `state_machine` | `entity` | `out_of_scope` | `non_goal` |
| `identity`, `primary_key` | `key` | `story`, `user_story` | `need`, or a goal of an actor |
| `terminal` | `final` | `unless`, in a rule | `require` |
| `owner NODE`, `single_writer` | `only NODE writes` (`owner` names a person) |  |  |

## 4. Can somebody write it after one page?

Fresh models got the [one-page sheet](06-cheat-sheet.md), a small system to model, and nothing else: a clinic in rounds 1 and 2 (five models), parcel lockers in round 3 (two Haiku, one Sonnet).
Each file was graded against a list fixed beforehand, round 3 by me.

| | Points | Right | Small form mistake | Wrong meaning | Missing |
|---|---|---|---|---|---|
| Round 1 | 5 x 11 | 37 | 10 | 5 | 3 |
| Round 2, page rewritten, one point added | 5 x 12 | 54 | 2 | 4 | 0 |
| Round 3, page with D32 to D48, new system | 3 x 13 | 35 | 4 | 0 | 0 |

On the 11 points of round 1, round 2 got 49 of 55 right. What moved: the flag line from 0 to 5 of 5, the nightly job from 1 to 5, the state table from 1 to 3. Whose appointment it
is, the added point, was right in 5 of 5. Still weak then: the state table, the promise about booking and the harms, with 3 of 5 each.

Round 3 had no wrong meaning. Its four small mistakes would all have been reported by the parser or a rule. One mistake outside the list would have been silent: all three forgot that a pickup code
typed by the user is a secret in the *request* too. The page and FLOW026 say so now.

**Limits:** the page explains and the graders are models too. The page was corrected again after round 3, and that last version has not been tested.

## 5. Published work

"Both" means that industry and universities wrote it together. Strength is my judgment of how much the source can carry, not of its quality.

| Fact we rely on | Source | Who they are | How strong | Decision |
|---|---|---|---|---|
| **Stored things and states** | | | | |
| Of 112 Azure software-bug incidents, 31% were fault detection or handling; a state model plausibly reaches only about 10-15% (note author's inference). | [Liu et al., Cloud incident bugs, HotOS 2019](https://people.cs.uchicago.edu/~shanlu/paper/hotos19_azure.pdf) (link not opened) | Both: U. Chicago, Microsoft Research | Strong for the 31% (small n, one company); weak for 10-15% | D01, D26 |
| MongoDB spent 10 weeks with 2 engineers mapping server traces to a specification and dropped it; generating tests from a specification worked. | [Davis, Hirschhorn, Schvimer, eXtreme Modelling in Practice, PVLDB 2020](https://arxiv.org/abs/2006.00915) | Industry: MongoDB | Strong: first-hand, cuts both ways | D01, D26 |
| Writing a Windows USB driver as P state machines found and fixed over 300 bugs. | [Desai et al., P language, PLDI 2013](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/pldi212_desai.pdf) | Both: Microsoft, Institute of Science and Technology Austria | Moderate: no control group | D01, D26 |
| About two thirds of 123 upgrade failures came from two versions disagreeing on data; of those, 60% persisted data, 40% messages. | [Zhang et al., Software Upgrade Failures, SOSP 2021](https://www.cs.purdue.edu/homes/yonglezh/pub/upgrade-sosp21.pdf) | Academic: Purdue, Chicago, Toronto | Strong: direct study | D01, D26 |
| Servers on two schema versions can corrupt data; safe change needs intermediate states. | [Rae et al., Schema Change in F1, VLDB 2013](http://www.vldb.org/pvldb/vol6/p1045-rae.pdf) | Both: Google, U. Wisconsin-Madison | Strong: mechanism with formal model | D01, D26 |
| Rollback is unsafe after a format change unless you first ship read-both, write-old, then switch. | [Pokkunuri, Rollback safety, AWS Builders' Library, 2019](https://builder.aws.com/content/3F04j2yRAAMBuPSPs50xwXZqg01/ensuring-rollback-safety-during-deployments) | Industry: AWS principal engineer | Strong practice; no measurements | D01, D26 |
| **Waiting and failing** | | | | |
| 92% of catastrophic failures studied came from mishandled signalled errors; simple tests of handlers could catch 58%. | [Yuan et al., Simple Testing, OSDI 2014](https://www.eecg.utoronto.ca/~stumm/Papers/Yuan-OSDI-14.pdf) | Academic: Toronto | Strong; old, data systems only | D20, D21 |
| A Stripe idempotency key names one operation: changed parameters error; v1 keeps keys at least 24 h and replays results, 500s included (v2: 30 days). | [Stripe, Idempotent requests, year not in notes](https://docs.stripe.com/api/idempotent_requests) | Industry: Stripe | Strong: primary docs | D20, D21 |
| If the outcome is still unknown after 24 h, retry with neither the old nor a new key: reconcile. | [Stripe, Advanced error handling, year not in notes](https://docs.stripe.com/error-low-level) | Industry: Stripe | Strong: primary docs | D20, D21 |
| Of 156 timeout bugs, 47% were a wrong timeout value and 31% a missing timeout. | [Dai et al., Timeout Problems in Cloud Server Systems, IC2E 2018](https://tingdai.github.io/files/understanding_IC2E18.pdf) | Academic: NC State, Chicago | Moderate: share of timeout bugs, not incidents | D20, D21 |
| Retry policy sustains over 50% of studied metastable failures. | [Huang et al., Metastable Failures in the Wild, OSDI 2022](https://www.usenix.org/system/files/osdi22-huang-lexiang.pdf) | Both: Penn State, UNH, Twitter | Moderate: about 22 public cases | D20, D21 |
| **Order claims** | | | | |
| 511 of 555 specifications (92%) matched a pattern; "after A comes B" 44%, universality 21%, absence 15%, precedence 5%. | [Dwyer, Avrunin, Corbett, Specification Patterns, ICSE 1999](https://www.cs.colostate.edu/~france/CS614/Readings/Readings2011/PropPatterns2p411-dwyer.pdf) | Academic: Kansas State, UMass, Hawaii | Moderate: verification, not business apps; 304 from authors' circle | D06 |
| **Hostile use** | | | | |
| On impossible coding tasks, GPT-5 cheated in 76% of one set and 2.9% of another. | [Zhong, Raghunathan, Carlini, ImpossibleBench, arXiv 2025](https://arxiv.org/abs/2510.20270) | Both: CMU, Anthropic | Strong that it happens; rates vary by task set | D07, D08 |
| 57 students using STRIDE had precision 0.81 but recall 0.36. | [Scandariato, Wuyts, Joosen, Microsoft's threat modeling technique, Requirements Eng. 2015](https://lirias.kuleuven.be/retrieve/245643) | Academic: KU Leuven | Moderate: students | D07, D08 |
| After threat-model training, 20 of 25 still used it at 30 days; mitigations blocked 541 intrusion attempts in 120 days. | [Stevens et al., The Battle for New York, USENIX Security 2018](https://www.usenix.org/conference/usenixsecurity18/presentation/stevens) | Both: Maryland, Wake Forest, NYC Cyber Command | Moderate: no checklist control | D07, D08 |
| Interviews (13 people, 7 organizations) found threat-model follow-up lacking; mandates risk tick-box lists. | [Verreydt et al., Threat modeling in Dutch organizations, SOUPS 2024](https://www.usenix.org/system/files/soups2024-verreydt.pdf) | Academic: KU Leuven | Moderate: interviews | D07, D08 |
| OWASP marks its abuse-case sheet historical: reviewers found abuse cases rarely used. | [OWASP, Abuse Case Cheat Sheet, year not in notes](https://cheatsheetseries.owasp.org/cheatsheets/Abuse_Case_Cheat_Sheet.html) | Community; not in the notes | Moderate: judgment, no data | D07, D08 |
| Broken access control kept its place as number one of the web risks in 2025. Every application tested had some form of it. | [OWASP Top 10, A01:2025](https://top10.owasp.org/2025/A01_2025-Broken_Access_Control) | Community of practitioners | Moderate: test data from companies | D08 |
| The first entry of the list for APIs: the caller changes the number of the object and gets somebody else's data. Called extremely common and easy to exploit. | [OWASP API Security Top 10, API1:2023](https://api-security.owasp.org/editions/2023/en/0xa1-broken-object-level-authorization) | Community of practitioners | Moderate: expert judgment | D08 |
| **Proof** | | | | |
| At Google, 70% of 1,502 high-priority bugs had a mutant that would have flagged them; filtering raised useful mutants from 15% to 89%. | [Petrovic et al., Does mutation testing improve testing practices?, ICSE 2021](https://arxiv.org/abs/2103.07189); [Practical Mutation Testing at Scale, TSE, arXiv 2021](https://arxiv.org/abs/2102.11378) | Both: Google, Passau, Washington | Strong: industrial scale, one company | D09, D12 |
| 8-17% of tests generated from faulty code enforce the bug; 2.4-4.8% reveal it. | [Charoosaei, Richter, Papadakis, LLM-Generated Tests for Regression Testing, arXiv 2026](https://arxiv.org/abs/2610.11835) | Academic: SnT Luxembourg | Moderate: injected faults, one small model, preprint | D09, D12 |
| **Links between requirements and code** | | | | |
| With traceability links, 71 subjects were 24% faster and gave 50% more correct solutions. | [Maeder, Egyed, Do developers benefit from requirements traceability?, EMSE 2015 (SE 2016 abstract)](https://dl.gi.de/items/690677a5-bbad-45af-8843-2380ea5ee92f/full) | Academic: Johannes Kepler University (from a search) | Strong: controlled experiment; only abstract read | D10 |
| EARS templates turned 36 raw requirements into 47 and reduced all eight problem types. | [Mavin et al., Easy Approach to Requirements Syntax, RE 2009](https://ccy05327.github.io/SDD/08-PDF/Easy%20Approach%20to%20Requirements%20Syntax%20(EARS).pdf) | Industry: Rolls-Royce | Weak: one small study, self-rated | D10 |
| **Words** | | | | |
| Two people pick the same term for a thing less than 20% of the time. | [Furnas et al., The vocabulary problem, CACM 1987 (abstract record)](https://api.openalex.org/works/doi:10.1145/32206.32212) | Industry: Bell Communications Research | Strong for first guesses; only abstract read | D13, D31 |
| Novice accuracy with Perl's C-style syntax (.432) was not significantly better than with random keywords (.341). | [Stefik, Siebert, Programming Language Syntax, TOCE 2013](https://doi.org/10.1145/2534973) (link not opened) | Academic: UNLV, Washington Univ. | Moderate: small samples; authors' group designs a rival language | D13, D31 |
| **Rule language** | | | | |
| Google: developers called 74% of compile-time findings real problems, 21% for checked-in code; review checks must stay under 10% effective false positives. | [Sadowski et al., Static Analysis Tools at Google, CACM 2018](https://6826.csail.mit.edu/2020/papers/google-analysis-cacm.pdf) | Industry: Google | Strong: company data | D14-D17 |
| Facebook: same analysis had near-zero fix rate as a batch list, over 70% at code review. | [Distefano et al., Scaling Static Analyses at Facebook, CACM 2019](https://discovery.ucl.ac.uk/10084236/1/O%27Hearn%20AAM%20scaling-static-analysis-at-facebook.pdf) | Industry: Facebook | Strong: company data | D14-D17 |
| **Running it** | | | | |
| At Microsoft Teams, only 40% of incidents were code or config bugs; rollback was 22.4% of mitigations. | [Ghosh et al., How to Fight Production Incidents?, SoCC 2022](https://www.microsoft.com/en-us/research/wp-content/uploads/2022/09/3542929.3563482.pdf) | Industry: Microsoft | Strong: one service | D25-D29 |
| Among missed-detection repair items, over 40% lacked a monitor. | [Ganatra et al., Detection Is Better Than Cure, FSE 2023](https://jonathanmace.github.io/papers/ganatra2023detection.pdf) | Industry: Microsoft | Strong: selected sample, partly GPT-labelled | D25-D29 |
| Google outage triggers 2010-2017: binary push 37%, config push 31%. | [Google, SRE Workbook Appendix C, year not in notes](https://sre.google/workbook/postmortem-analysis/) | Industry: Google | Moderate: company publication | D25-D29 |
| Knight Capital lost over $460M: one of 8 servers missed an update, a flag was reused, rollback worsened it. | [SEC Release 34-70694, 2013](https://www.sec.gov/files/litigation/admin/2013/34-70694.pdf) | Regulator (neither) | Strong: official findings, one case | D25-D29 |
| Second-hand: 53% of Chrome release toggles lasted over 10 releases. | [Rahman et al., Feature Toggles, MSR 2016, as cited by Mahdavi-Hezaveh et al.](https://arxiv.org/pdf/1907.06157) | Academic; affiliations not checked | Moderate: original not read | D25-D29 |
| Uber's Piranha made cleanup diffs for 1,381 flags; 65% landed unchanged. | [Ramanathan et al., Piranha, ICSE-SEIP 2020](https://2020.icse-conferences.org/details/icse-2020-Software-Engineering-in-Practice/16/Piranha-Reducing-Feature-Flag-Debt-at-Uber) | Both: Uber, UC Riverside | Strong practice; abstract only | D25-D29 |
| One step better postmortem score went with a 34% lower incident rate next quarter (10 teams). | [Pham et al., PostScore, arXiv 2026](https://arxiv.org/pdf/2612.21360) | Both: RMIT, Microsoft | Weak: observational, LLM-judged, new preprint | D25-D29 |
| Of recurring incidents in one email service, 93.8% reappeared within 20 days. | [Chen et al., RCACopilot, EuroSys 2024](https://arxiv.org/pdf/2305.15778) | Both: Microsoft, UIUC | Moderate: one service | D25-D29 |
| Roughly 70% of outages come from changes to a live system. | [Treynor Sloss, SRE book, introduction](https://sre.google/sre-book/introduction/) | Industry: Google, founder of its SRE group | Moderate: a company figure without the data | D25-D29 |
| **From the second look** | | | | |
| Three simple checks of error handlers would have prevented over 30% of the catastrophic failures studied; they found 143 bugs and bad habits in nine systems. | [Yuan et al., OSDI 2014, the conference page](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/yuan) | Academic: Toronto | Strong; old, data systems only | D34 |
| Tests full of mocks cost much upkeep and rarely found bugs. The real thing comes first. | [Trenk, Bly, Software Engineering at Google, ch. 13, 2020](https://abseil.io/resources/swe-book/html/ch13.html) | Industry: Google | Moderate: experience, no number | D33 |
| Tests through the whole system are slower and fail by chance more often. Keep them for what small tests cannot show. | [Software Engineering at Google, ch. 14, 2020](https://abseil.io/resources/swe-book/html/ch14.html) | Industry: Google | Moderate: experience | D33 |
| In five systems nearly every second unintended difference between two copies was a fault; 107 were confirmed. | [Juergens et al., Do Code Clones Matter?, ICSE 2009](https://arxiv.org/pdf/1701.05472) | Academic: TU Munich | Moderate: copies inside one language | D35 |
| Meta labels data down to the column and checks where it goes, logs too. | [Dong et al., Privacy Aware Infrastructure, 2024](https://engineering.fb.com/2024/08/27/security/privacy-aware-infrastructure-purpose-limitation-meta/) | Industry: Meta | Moderate: own report; works while the program runs | D36 |
| A label sits on the place that stores the data, and writing there needs a label at least as strict. | [Myers, Liskov, Decentralized Label Model, TOSEM 2000](https://www.cs.cornell.edu/andru/papers/iflow-tosem.pdf) | Academic: Cornell, MIT | Strong: formal | D36 |
| A database grants adding, changing and deleting separately. | [PostgreSQL, Privileges](https://www.postgresql.org/docs/current/ddl-priv.html) | The project itself | Strong: primary docs | D37 |
| Stored logs need protection from change, for example an account that can only write. | [OWASP, Logging Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html) | Community of practitioners | Moderate: judgment | D37 |
| A holder goes on writing after its time is up. The thing it writes to has to refuse. | [Kleppmann, How to do distributed locking, 2016](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) | Author of a standard book on data systems; Cambridge | Strong: argument with an example | D38 |
| Every session needs two time limits, for idle and in total. | [OWASP, Session Management Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html) | Community of practitioners | Moderate: judgment | D38 |
| Time needs no notation of its own. This speaks against D38. | [Lamport, Real-Time Model Checking is Really Simple, 2005](https://lamport.azurewebsites.net/pubs/charme2005.pdf) | Industry: Microsoft Research | Strong: formal | D38 |
| Several flags that can contradict each other make states that should be impossible. Use one status. | [React, Choosing the State Structure](https://react.dev/learn/choosing-the-state-structure) | The project itself | Moderate: advice | D39 |
| A mistake in a list of permissions shows up as a refusal. A mistake in a list of exclusions lets somebody in, and nobody sees it. | [Saltzer, Schroeder, 1975](https://web.mit.edu/Saltzer/www/publications/protection/Basic.html) | Academic: MIT | Strong: a classic argument | D40 |
| Django can ask for a login on every page; a public page then has to say that it is one. | [Django 5.2, LoginRequiredMiddleware](https://docs.djangoproject.com/en/5.2/ref/middleware/) | The project itself | Strong: primary docs | D40 |
| Requests per second are a poor measure of load, because the cost of one request drifts. This speaks against D40. | [Forero Cuervo, Handling Overload, SRE book 2016](https://sre.google/sre-book/handling-overload/) | Industry: Google | Moderate: experience | D40 |
| The length of a queue says little. The time spent in it works at every speed. | [Nichols, Jacobson, Controlling Queue Delay, CACM 2012](https://people.engr.tamu.edu/xizhang/ECEN619/research_papers/ACM_COMMUNICATIONS_2012_2208917.2209336_Controlling_Queue_Delay_Van_Jacobson.pdf) | Industry: Pollere, PARC | Strong, for network packets | D30, D47 |
| Missing access checks were found from code alone: 13 new holes and 3 false alarms in 11 applications. | [Son, McKinley, Shmatikov, RoleCast, OOPSLA 2011](https://www.cs.utexas.edu/~mckinley/papers/rolecast-oopsla-2011.pdf) | Both: UT Austin, Microsoft Research | Moderate: small, old PHP and JSP | D40, D47 |
| 68.5% of 92 practitioners called outdated models a bad or terrible problem. | [Forward, Lethbridge, report TR-2008-07](https://www.site.uottawa.ca/eng/school/publications/techrep/2008/TR-2008-07-Survey-On-Software-Modeling-Forward-Lethbridge.pdf) | Academic: Ottawa | Weak: no random sample | D41 |
| A map between model and code may have gaps, as long as the tool shows them. | [Murphy, Notkin, Sullivan, Software Reflexion Models, 1995](https://www.cs.kent.edu/~jmaletic/cs63902/Papers/Murphy95.pdf) | Academic: Washington, Virginia | Moderate: one system | D41 |
| A specification can only speak of what the program and the world share. | [Zave, Jackson, Four Dark Corners, TOSEM 1997](https://pamelazave.com/4dc.pdf) | Industry: AT&T Research | Strong: argument | D42 |
| Call graphs for Java miss a median of about 12% of the calls that really happen. | [Sui et al., ICSE 2020](https://2020.icse-conferences.org/details/icse-2020-papers/47/On-the-Recall-of-Static-Call-Graph-Construction-in-Practice) | Academic: Massey, Wellington, Athens | Strong; abstract page | D43 |
| 50.8% of the suppressed warnings in the projects studied hid nothing, and some later hid new ones. | [Hu et al., FSE 2025](https://people.ece.ubc.ca/mjulia/publications/Suppressed_Static_Analysis_Warnings_FSE2025.pdf) | Academic: Stuttgart, UBC | Strong; Python only | D44 |
| A reason was required, and 53% of the entries said "no reason provided". | [Grizzle et al., drug alerts, 2007](https://ajmc.s3.amazonaws.com/_media/_pdf/AJMC_07octGrizzle573to78.pdf) | Academic: Arizona | Moderate: hospitals, not software | D44 |
| For small languages: only what is needed, few elements, no second concept for one fact. | [Karsai et al., Design Guidelines, 2009](https://arxiv.org/pdf/1409.2378) | Academic: Vanderbilt, RWTH Aachen | Weak: experience | D45 |
| On over 8% of the 5,000 biggest web sites, stored values flow unchecked into dangerous places. | [Steffens et al., NDSS 2019](https://www.ndss-symposium.org/ndss-paper/dont-trust-the-locals-investigating-the-prevalence-of-persistent-client-side-cross-site-scripting-in-the-wild/) | Academic: CISPA, TU Braunschweig | Strong | D46 |
| A tool that compares comments with code was wrong in 38.8% of its reports. | [Tan et al., iComment, SOSP 2007](https://www.cs.purdue.edu/homes/lintan/publications/icomment_sosp07.pdf) | Academic: Illinois | Moderate: old, C only | D47 |
| Legal periods run from the end of a calendar year, and a year has no fixed length. | [German Commercial Code, section 257](https://www.gesetze-im-internet.de/englisch_hgb/englisch_hgb.html); [Temporal, durations](https://tc39.es/proposal-temporal/docs/duration.html) | Law; standards body | Strong | D47 |
| Kubernetes moved its proposals out of the issues into files, because issues are hard to search and do not show who approved. Work in flight stays in issues. | [Miles, Beda, the KEP process, 2017](https://raw.githubusercontent.com/kubernetes/enhancements/master/keps/sig-architecture/0000-kep-process/README.md) | Industry | Moderate: one project | D48 |
| Every value that is still open needs a reason, an owner and a date. | [NASA Systems Engineering Handbook, appendix C](https://www.nasa.gov/reference/appendix-c-how-to-write-a-good-requirement/) | Government agency | Moderate: practice | D48 |
| **Labels** | | | | |
| A security label can be an ordered level plus a set of categories, forming a lattice. | [Sandhu, Lattice-Based Access Control Models, IEEE Computer 1993](https://profsandhu.com/journals/computer/i93lbacm.pdf) | Academic: George Mason | Strong: formal | D23 |
| **Steps of software development** (page 05, section 4) | | | | |
| 18 knowledge areas. Operations, architecture and security are new in version 4. | [SWEBOK Guide v4](https://en.wikipedia.org/wiki/Software_Engineering_Body_of_Knowledge); [its table of contents](https://sfia-online.org/en/tools-and-resources/bodies-of-knowledge/swebok-software-engineering-body-of-knowledge/resources-folder/swebok-table-of-contents.pdf) | IEEE Computer Society, 2024 | Strong as a list | 05 |
| 30 processes, from the needs of the business to disposal. | [ISO/IEC/IEEE 12207:2017, contents](https://cdn.standards.iteh.ai/samples/63712/0bc6d9107eeb46d88dbc7b628b12cf4b/ISO-IEC-IEEE-12207-2017.pdf) | Standards bodies. A 2026 edition exists; I read the 2017 one | Strong as a list | 05 |
| 19 practices of secure development. | [NIST SP 800-218, version 1.1](https://nvlpubs.nist.gov/nistpubs/specialpublications/nist.sp.800-218.pdf) | NIST: Souppaya, Scarfone, Dodson, 2022 | Strong as a list | 05 |
| 34 capabilities that go with fast and safe delivery. | [DORA capability catalog](https://dora.dev/capabilities/) | Google Cloud's research program | Strong as a list | 05 |
| What Google asks before a launch. | [SRE book, appendix E](https://sre.google/sre-book/launch-checklist/) | Google, about 2005, shortened by them | Moderate: one company | 05 |

## 6. Taken from the owner's other language project

I skimmed the lessons and the grammar of `lithos` and changed nothing there. Four things shaped this review: a state table must answer every step and name its final states (D01);
one word list drives messages, docs and tools (D13); polls must test writing, not only reading (section 4); and a printed repair must be applied literally in a test (N05). Not taken: states in
the signature of a function, and a dot in front of every choice. Both read well there and would need a second notation here.

## 7. What the evidence does not show

- No controlled study compares defect rates with and without a declared state or invariant model. Ranking the state facet is judgment.
- The incident data is mostly infrastructure. No breakdown for ordinary business apps counts broken stored-data invariants.
- No study measures the payoff of model-derived obligations in a static checker.
- No study shows misuse cases or attack trees beat checklists, or per-element STRIDE beats brainstorming.
- No study shows that linking incidents to tests, or decisions to automated checks, reduces repeats or defects.
- No independent controlled study shows EARS reduces ambiguity or improves agent-written code.
- No comparison of code-pattern rules with query rules, and none on how developers react to an "unknown" verdict.
- No study compares overloaded with redundant keywords; no comprehension data for `except` or `only` in rules.
- Nobody has tested these words with people. Before version 1 it is worth asking three developers to read the one-page sheet aloud and say what they think happens.
