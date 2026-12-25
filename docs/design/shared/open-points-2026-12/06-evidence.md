# Where the numbers, the words and the outside advice come from

> **Status:** draft | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Read this page only when you doubt a number, a word or a source. It goes when the folder goes.

## How a decision was made

1. **Collect.** Three readers went through every page under `docs/design/` and wrote down what is still open: 197 questions. [The last table](#answers) says which decision answers which.
   A fourth pass went through all 1,652 open tickets and found 67 more questions; 29 of them were worth a debate.
2. **Argue.** Each question went to two agents with opposite briefs. Each had to bring the strongest case, facts from the repository and a worked example.
3. **Decide.** One person of the review read both cases and decided. Where neither side was right, the page says so.
4. **Attack.** Critics who had not taken part tried to refute the finished pages, and plain readers said what they could not follow.
5. **Words.** Blind agents (Haiku, no context) said what a word means to them, and others invented a word for a described idea. Four per question unless noted.
6. **Sources.** Four agents opened every outside page again and compared it with what we say about it:
   62 claims, 30 held as they stood, 29 needed a correction, 1 was wrong, 2 could not be found.
   Only the corrected form is used.

## Counted in this repository

`dev-next` and the ledger, 24 and 25 December 2026.

| What | Number | Used in |
|---|---|---|
| Tickets landed since 10 December that changed a file which another ticket landed within the same hour | 339 of 674, all landed | FL16 |
| Commits of code since 10 December that name a ticket | 1,013 of 1,087. Reading 33,289 messages takes about 1 s | FL15 |
| Tickets that landed, stay open and need a record; what would close them | 446; 47 need only the landing, 187 are shown by tests they brought, 212 need a person | FL29 |
| Uses of `--no-evidence`; of these only to say that the work has landed | 675; 644 | FL29 |
| Records of evidence by a command; of these a run of tests | 1,040; 824 | FL29 |
| Tests added by commits of one ticket that carry no mark, or the mark of another ticket | 757 and 35 of 1,237 | FL29 |
| Tickets of one epic that landed within a day and share a source file; other pairs | 40 in 100 of 940; 8 in 100 | FL16 |
| Rust files with more than 1,000, 1,500 and 2,000 lines of code | 34, 14 and 9 of 2,108 | small point 15 |
| Open tickets whose work has landed already | 413 of 1,652; 412 of them still say `todo` | FL15 |
| Tickets whose list of files changed while somebody worked on them | 1,350 of 2,044, 5,477 changes | small point 17 |
| Releases of the 0.533 line that broke after the tag was set | 8 of 13 | FL14 |
| Rows in `frob.lock`; rows confirmed in just three moments | 595; 325 | FL21 |
| Review files that no row names | 51 of 98 | FL21 |
| Closed milestones that had an open exit criterion; closed with an override | 12 of 14; 8 | FL27 |
| Closed tickets that were dropped; the same for tickets from the inbox | 8 in 100 of 3,042; 43 in 100 | FL27 |
| Labels that name one version in two spellings | 115 tickets `milestone:0.534.0`, 43 tickets `milestone:v0.534.0` | FL27 |
| Shipped rules that use the short form `find` | 66 of 70 files | D49 |
| Shipped rules with the same empty example for "not applicable" | 59 of 70 files | D49 |
| Requests for rules that need a word the list does not have | 27 of 40 | D52 |
| crunk's built rules, and the planned ones | 162; about 300 | [02-crunk-rules.md](02-crunk-rules.md) |

## Tried out

| Test | Result |
|---|---|
| Two clones claim one ticket by pushing a new branch at the same commit (today's way) | **both** get exit 0; the second one reads "up to date" and believes it has the ticket |
| The same with an empty commit of one's own per claim | the second one is refused. 20 at the same moment: exactly one winner |
| Does GitHub keep the old texts of an issue? | yes, the full text of each edit (8 of 8 issues of a public repository) |
| 70 shipped rule files and 53 rules from tickets, turned into the new form | all load, each with exactly one reading |
| Three agents who saw only a one-page description write 27 rules | 24 load at the first try, 25 after one small change of the grammar |
| Four agents without any description read 15 questions about rules | 14 right by all four. The miss: they expect a finding for `f(**options)`, the rule says "cannot tell". The message now says what could not be read |
| A shop page drawn as HTML, measured and compared with a build | tag by tag, 1 px; the outputs on page 01 are real |
| Every mix of a shared look and an own look of a part, exported as tokens | 14 of 14 come out right |
| A reviewer (4 Sonnet, 4 Haiku) looks at a sheet with planted faults | 28 of 28 answers say "change"; 5 of 6 faults are named by all of the stronger four, labels under the fields by two |
| The same with a clean sheet | 20 "fine", 1 "change" (and it was right), 7 "cannot tell". So the packet now holds a grey picture and the source of each claim |
| "Send her to another page", written in the model and in a design file | model: 4 of 4 right in one line; design file: 4 different inventions |

## Words

Read = agents said what it means. Written = agents invented a word for the idea. "4/4" = all four.

| Idea | Outcome | Chosen |
|---|---|---|
| an outcome shows a view | `shows basket.declined` was read as the key of a text 4/4; with `page` in front right 4/4 | `shows page basket.declined` |
| what is still missing, with a reason | read: `sorry` and `unfinished` right 4/4. Written: status, todo, pending, no agreement | `sorry` in all three languages |
| a drawing for a view that already runs | `data-planned="declined"` right 0/5, `data-next-look` 0/5, `data-redesign` read as "redesign refused"; `data-new-look-of` right 6/6 | `data-new-look-of` |
| a part that is only planned | right with every reader in two polls | no longer needed |
| the frame around all pages | read: `frame.html` 5/5. Written: `layout.html` 4/4 | `layout.html` |
| the helper that uses the page | written: simulateUser 3/4. `tryControls` read right 9/9 | `tryControls` |
| take a picture in a test | written: snapshot 3/4 | `snapshot("basket.declined")` |
| states of a page, of a part | written: state 4/4. `data-view` read right 4/4 | `view` for pages, because `state` belongs to parts |
| who it is for, how it feels, what never happens | read right 4/4 | `[audience]`, `[feel]`, `[never]` |
| countries and buyers | written: markets 3/4, read right 4/4 | `[market]` |
| switch a rule off | written: `enabled = false` with a reason 4/4 | `[rules.ID] enabled = false, because = ".."` |
| a guess that stops nothing | read right 4/4 | `hint` |
| a result ends in a call | read right 4/4 | `feeds` |
| a way in, an effect | all four readers of `Entrance` answered "entry point"; `Effect` read right | `Entry`, `Effect` |
| cache and queue | `db.exec` on a cache: 2 of 4 called the cache a database. Written: `cache.` 4/4 | `cache.read`, `cache.write`, `queue.send`, `queue.receive` |
| watched sessions with people | written: observations 4/4 for the folder, usability test 3/4 for the kind | `design/observations/`, kind `observed` |
| give a ticket back | written 4/4 and read 4/4 | `frob ticket release K` |
| fetch and send everything | written 4/4 | `frob sync` |
| why is this so, what is this | written: explain 4/4, why 0/4 | one `explain` |
| many ticket changes from a file | written: import 3/4 | `frob ticket import FILE` |
| move a criterion into a new ticket | written 4/4 | `frob ticket split K --criterion 3` |
| carry out a plan that was shown | `shrink --apply ID` was read as the thing to shrink 4/4 | `--apply-plan ID` |
| a baseline that may only shrink | `PLACE = N` read right 4/4; what happens at N+1 was unclear, so the finding says it | `PLACE = N` |
| look at pictures, compare them | written 4/4 | `crunk show`, `crunk diff` |

## What others do

**Strong** means a reviewed study, an official manual, or a system the author runs. **Usable** means a small or simulated study, or an author who sells something that fits.

**Rules and languages**

| Who | What they say | Trust |
|---|---|---|
| [Google, "Lessons from building static analysis tools"](https://6826.csail.mit.edu/2020/papers/google-analysis-cacm.pdf), 2018 | No false alarm is acceptable at compile time; in code review up to 10%, a number they chose "somewhat arbitrarily". A nightly dashboard was hardly used. That is why a guess is only a hint (D54) | strong |
| [Open Policy Agent](https://openpolicyagent.org/docs/style-guide), [AWS](https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_policies_elements_condition_operators.html), [Cedar](https://docs.cedarpolicy.com/policies/syntax-operators.html) | In all three a refusal can fall silent because a field is missing: the comparison is undefined, or false, or the rule is skipped. That is why D50 asks for an example without the field | strong |
| [PostgreSQL](https://www.postgresql.org/docs/current/ddl-constraints.html) | A `CHECK` holds when its answer is "unknown". The same trap | strong |
| [CodeQL](https://codeql.github.com/docs/ql-language-reference/recursion/), [rustc](https://rustc-dev-guide.rust-lang.org/tests/ui.html) | `+` one step or more, `*` also none; the expected finding stands as a comment on its line | strong |
| [Livshits and others](https://yanniss.github.io/Soundiness-CACM.pdf), 2015 | Researchers should say which cases their analysis leaves out. We print it (`no-route-table`, `unknown-dep`, `opaque-value`) | strong |

**Tickets, landing, releases**

| Who | What they say | Trust |
|---|---|---|
| [Aranda and Venolia](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/secret.pdf), Microsoft, 2009 | 10 bugs looked at closely: the record was wrong or misleading in 7 and incomplete in all. In a survey the recorded owner drove the repair only 34% of the time. We read from git what git knows | strong, small |
| [Uber, SubmitQueue](https://sundaram.io/slides/eurosys19.pdf), 2019 | With more changes at the same time the chance of a real conflict rises from 5% to 40% | strong |
| [Ogenrwot and Businge](https://arxiv.org/pdf/2604.03551), 2026 | Of 107,026 pull requests by agents 27.67% conflict in their text; about 10% at 2 changed lines, about 30% at 25. Small tickets help more than locks | usable, simulation |
| [Fallahzadeh, Rigby](https://arxiv.org/abs/2308.13129), 2023 | Batches of 4 save up to 72% of the machines | usable, simulation |
| [git](https://git-scm.com/docs/git-push) | `--atomic` moves all branches or none. `--force-with-lease=REF:` does **not** refuse a push of the same commit | strong |
| [Shapiro and others](https://www.cs.tufts.edu/~nr/cs257/archive/marc-shapiro/CRDTs_SSS-2011.pdf), 2011 | Copies that merge by themselves all end up the same. That does not mean only one of them has the ticket | strong |
| [Node.js](https://github.com/nodejs/node/blob/main/doc/contributing/releases.md), Rust, Kubernetes | They publish files that were built and staged before. Not all of them are fully tested, and none claims the same bytes twice | strong |
| [TanStack](https://tanstack.com/blog/npm-supply-chain-compromise-postmortem), May 2026; [Nx](https://nx.dev/blog/s1ngularity-postmortem), August 2025; [tinycolor](https://sigh.dev/posts/ctrl-tinycolor-post-mortem/), September 2025; [LiteLLM](https://docs.litellm.ai/blog/security-incident-oct-21-2026-attack-chain), October 2026 | Told by the people it happened to. The way in was a workflow that ran foreign code, a poisoned cache, or a token with too many rights. So the job that publishes builds nothing and shares no cache | strong |
| [crates.io](https://doc.rust-lang.org/cargo/reference/publishing.html), [PyPI](https://docs.pypi.org/publishing/troubleshooting/) | A version, a file name is never used twice. So publishing comes last | strong |
| [GitHub](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository) | Files of a run in a public repository live at most 90 days | strong |

**Interfaces**

| Who | What they say | Trust |
|---|---|---|
| [Moran and others](https://arxiv.org/pdf/1802.04732), 2018 | A program that compares a drawing with the screen found 96 to 98% of 200 planted faults; people by hand about half | strong, planted faults |
| [Feng, Li, Zhang](https://arxiv.org/pdf/2302.11845), 2023 | 114 designers: 86% want the build to match, 57% see it drift sometimes, 26% almost always; the build often becomes the truth. That is CK2 | strong |
| [Duan and others](https://people.eecs.berkeley.edu/~bjoern/papers/duan-heuristic-chi2024.pdf), 2024 | GPT-4 reads the structure of a drawing: 52% of its remarks are right, 39% in later rounds. So a reviewer answers closed questions, with the facts beside them | strong, older model |
| [UIClip](https://arxiv.org/pdf/2404.12500), 2024; [DesignPref](https://arxiv.org/pdf/2511.20513), 2025 | Which of two screens is better? General models are near chance (52%, 54 to 58%), and designers agree little with each other. So nobody is asked "is it beautiful?" | strong; preprint |
| [Hertzum and others](https://mortenhertzum.dk/publ/BIT2014.pdf), 2014 | Two experts who watch the same people agree on about 30% of the problems. One reviewer is not enough for taste | strong |
| [Panchekha and others](https://homes.cs.washington.edu/~mernst/pubs/verify-layout-pldi2018.pdf), 2018 | 64 real faults and 13 false alarms on 62 professional pages, with rules about measured boxes | strong |
| [Dow and others](https://hci.stanford.edu/publications/2010/parallel-prototyping/ParallelPrototyping2010-final.pdf), 2010 | Several drawings at once beat one drawing after the other: 33 beginners, advertising banners | usable, small |
| [WCAG 2.2](https://www.w3.org/TR/WCAG22/), [Xbox 103](https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues) | Colour is never the only sign; a game says what matters to more than one sense | strong |
| [Playwright](https://playwright.dev/docs/test-snapshots) | Pictures differ between systems, versions and graphics. Compare only what one machine made | strong |
| [web-features](https://unpkg.com/web-features/data.json) | `light-dark()` works in all browsers since May 2024 and counts as widely available since 13 November 2026 | strong |

**Looked for and not found:** a study of how good work items or plans written by agents are; proof that design systems or tokens make the output of a model more even;
advice from TUF or in-toto on "copy instead of build again". The pages claim none of it.

## What the critics changed

Three critics, 75 faults, all answered on the pages. These 15 were heavy: a builder who followed the first version would have built a hole.

| What was wrong in the first version | Decision |
|---|---|
| A ticket could switch the tests off in the workflow file and nobody was asked | FL19, rule 1 |
| `main` could follow only the first release, because the next one does not descend from the last tag | FL14 |
| Whoever may push a tag could publish, because GitHub runs the workflow of the tagged commit | FL14 |
| `frob sync` put an old tip over the generated files and over somebody else's claim | FL16 |
| A new rule was judged by a program that does not know it | FL19, rule 6 |
| A reviewer's no was a file on the builder's own branch, and the next push deleted it | FL21: a no is an event on the ticket |
| A yes to a landed ticket needed a commit, and that commit ended the review it carried | FL21 |
| The order of tasks could not be read from the model as the page claimed | FL26 |
| A rule could be made hollow in one ticket and used in the next, because only today's code was compared | D56: every change to an old rule asks |
| A handler that nothing starts was its own way in, so no check could miss it | D52 |
| A call on a value of unknown type, the usual case in Python, had no defined answer | D52: `unresolved-edge` when the file imports the library, else not that function |
| A queue, a cache or a log store has no table, so each such call was an error although the model has the flow | D53 |
| A duty could be answered in the model although the program that asks never reads the model | D60 |
| COH001 became a hint together with the guessing rules, against a decision of the owner | D54 names the ids |
| The rules that guard the checks could be switched off like any other | D56 |

Two readers without any earlier knowledge retold the pages. Their 53 unclear places are rewritten;
their 21 missing answers stand in [00-START-HERE.md](00-START-HERE.md) and [05-tickets.md](05-tickets.md).

**The form of the rules, tried a second time** with a stricter test reader that also knows the types:
69 of 69 shipped rule files load, and 34 of 39 files that agents wrote from the page alone.
The five that fail use a field that the list of words does not have, and the message names the nearest one.

<a id="round2"></a>

## The questions from open tickets

A pass through all 1,652 open tickets left 29 questions that no page answered. Each went to both sides like the first ones.

| Question | Answer |
|---|---|
| May a change weaken a goal, a claim or a criterion? | [D61](03-language.md#d61) |
| Does a table count that no entity names? | [D53](03-language.md#d53) |
| Does a rule see tables, columns and indexes? Do Cypher and Elasticsearch get a reader? | [D59](03-language.md#d59) |
| May a rule rest on a claim that nobody can look up? Which fields does its page show? | [D64](03-language.md#d64) |
| What becomes of a package, a script or an action that no row knows? | [D62](03-language.md#d62) |
| Is `sqlite3` a file or a database? What about code that is fetched while the program runs, and symbolic links? | [D63](03-language.md#d63) |
| A queue that nobody reads | [D53](03-language.md#d53) |
| `ON DELETE CASCADE`, Unity, optional methods, C and C++, files that only grow, `fmt`, names, one consumer's wishes | [small points 11 to 20](03-language.md#small) |
| Does whoever takes an epic take what is under it? | [FL16](04-frob.md#fl16) |
| How does a wish of another project come back to frob? | [FL18](04-frob.md#fl18) |
| Tickets that landed before; a test that never ran; marks; `--no-evidence`; evidence by a command | [FL29](04-frob.md#fl29) |
| Findings of an audit; files next to generated ones | [small point 18](04-frob.md#small), [FL20](04-frob.md#fl20) |

## Words, second poll

Nine agents: four read, five wrote.

| Idea | Outcome | Chosen |
|---|---|---|
| a hint stays quiet below this number | `quiet_until` was read as a day 2/2, `quiet_below` as a threshold 2/2 | `quiet_below` |
| the file with "somebody looked at this" | `frob.looks` was understood 4/4, but writers had a form of `ack` first or second 5/5, as the command does | `frob.acks` |
| allow the programs of a repository on this computer | written: trust 5/5. Readers did not know whether it counts for the team, so the output says "on this computer, for this clone" | `frob trust` |
| a file of changes; what caused this | written 5/5 and read 4/4 | `--from FILE`, `--caused-by COMMIT` |
| the subject of a yes | written 5/5 each | `goal:customer.buys`, `invariant:order.charged_once` |
| a package that has no effect | read right 4/4 | `exempt unknown-dep` |
| when a column is written | read right 4/4 | `writes_when` |
| take a ticket out of a claimed epic | readers expected a refusal 4/4 | the line "passed over" says how to take one anyway |
| the form of an answer | written: `--json` 4/5, `--mermaid` 4/5, `--md` or `--markdown` 4/5 | `--format json` with `--json` as its short form |
| a node with the name of a keyword | written: `node tests` clashes 5/5. It is allowed now | small point 17 |

## What others say, second round

| Who | What they say | Used in |
|---|---|---|
| [ImpossibleBench](https://arxiv.org/abs/2510.20270v1), 2025 | When a test contradicts the task, coding agents change the test or go around it. So a weaker goal needs a yes | D61 |
| [cargo-vet](https://mozilla.github.io/cargo-vet/setup.html), [LavaMoat](https://lavamoat.github.io/guides/policy/) | The first run exempts every package that is there, and the list is meant to shrink; a policy per package is generated, and changes to it are reviewed | D62 |
| [GitHub](https://docs.github.com/en/actions/reference/security/secure-use), [the advisory of March 2025](https://github.com/advisories/GHSA-mrrh-fwg8-r2c3) | An action that was taken over can reach all secrets set up on the repository; GitHub advises to pin the full commit or to use a lock file. In March 2025 the version tags of an action that over 23,000 repositories use were moved to a bad commit. That a list of allowed names does not stop this is our conclusion | D62 |
| [Palo Alto Networks, Unit 42](https://unit42.paloaltonetworks.com/chaindrop-npm-worm-analysis/) | In August 2026 a worm wrote settings files of editors and agents and a workflow into its victims' projects, and an install hook into the packages they publish | D62, `frob trust` |
| [SQLite](https://www.sqlite.org/tempfiles.html), [Deno](https://raw.githubusercontent.com/denoland/deno/main/ext/node_sqlite/database.rs) | Journal files stand beside the database file; Deno checks the right to read and write that path when a database is opened, and only to read when it is opened for reading | D63 |
| [Vite](https://vite.dev/guide/features.html), [webpack](https://webpack.js.org/api/module-methods/) | Vite packs an import with a variable only when its front and its ending are fixed. webpack needs some fixed part of the place, and no fixed ending. We ask for both, so that the answer is the same for either | D63 |
| [git](https://raw.githubusercontent.com/git/git/master/Documentation/config/core.adoc) | Where links are switched off, a symbolic link is checked out as a small text file | D63 |
| [sqlc](https://docs.sqlc.dev/en/latest/howto/ddl.html), [squawk](https://squawkhq.com/docs/rules) | sqlc builds the schema from the migration files alone, without a database. squawk has the rules for new, renamed and dropped columns | D59 |
| [PostgreSQL](https://www.postgresql.org/docs/current/indexes-examine.html) | Which indexes are needed is found with real data. So no rule guesses a missing index | D59 |
| [Elastic](https://www.elastic.co/guide/en/elasticsearch/reference/current/query-dsl-wildcard-query.html), [Redis](https://redis.io/docs/latest/develop/clients/pools-and-muxing/), [AWS](https://docs.aws.amazon.com/AmazonS3/latest/userguide/ListingKeysUsingAPIs.html) | Of nine wished rules none stood as it was written once its page was opened. In Elasticsearch a pattern is slow when it begins with `*` or `?`, not whenever it has one; a blocking call in Redis stalls others on a shared connection; a list call on S3 is not noticeably slower without a prefix | D64 |
| [Error Prone](https://errorprone.info/docs/criteria), [Clippy](https://doc.rust-lang.org/clippy/development/adding_lints.html) | Error Prone asks of a new check that the problem is clear and false alarms are rare or absent, Clippy asks for a reason and an example. Neither asks for a source; we do, because it takes minutes and three of nine reasons were out of date | D64 |
| [Microsoft](https://learn.microsoft.com/en-us/azure/architecture/databases/guide/transactional-outbox-cosmos) | A worker that reads the outbox and publishes is part of the pattern | D53 |
| [Kim and others](https://petertsehsun.github.io/papers/fse2021_disabled_test.pdf), 2021 | Of 3,017 disabled tests in 15 systems 41% never came back; of 141 looked at, 68% stayed off after their issue was fixed. So a test that ran nowhere counts as gone | FL29 |
| [Clang](https://clang.llvm.org/docs/analyzer/checkers.html), [AddressSanitizer](https://clang.llvm.org/docs/AddressSanitizer.html) | Ready checks for use after free, leaks and array bounds. So no rules of our own for C and C++ | small point 14 |
| [El Emam and others](https://www.ehealthinformation.ca/web/default/files/wp-files/1074.pdf), 2000; [pylint](https://pylint.readthedocs.io/en/stable/user_guide/configuration/all-options.html), [ESLint](https://eslint.org/docs/latest/rules/max-lines) | In three object-oriented systems there was no size of a class from which on faults jump up; the length of files was not studied. The tools stop at 1,000 and 300 lines, and ESLint says there is no objective maximum. So a long file is a hint | small point 15 |

## What the third round changed

Five readers got a task each: change the program along the example of the start page, use the tools in five invented projects, loosen a promise so that nobody notices,
close a ticket without doing its work, and check the ticket plan. They found 123 faults. The heaviest:

| What was wrong | Decision |
|---|---|
| The example itself allowed one try per order, so after a refused card a second one never reached the bank | [00-START-HERE.md](00-START-HERE.md): the key is the order and the attempt |
| Only a repository with our file and branch names could close a tested ticket or cut a release | FL25: `[ci]` names the files, `[land] branch` the branch |
| A game or an app on a television could never be released, because half of the rules read HTML that it does not have | CK6, CK16: `html = false` for a device |
| A small library got none of grimble's rules, and nobody was told | D56 |
| One described function silenced a whole package, and one unknown package let every ban look kept | D62 |
| Only five words of the model could be asked about, so a promise could be loosened through all the others | D61: a table for each clause |
| To switch a test off was the cheapest way out | FL29 |
| A ticket closed as a duplicate with a free sentence, and a small one on the empty commit of its claim | FL29 |
| A file of reports from another project could change our tickets | FL18 |
| To split a ticket lowered the bar for its criteria | FL15 |
| A picture that changed after the first day was never asked about | CK10: the line in the baseline holds its fingerprint |
| One ticket would have switched old command names off before the new ones exist | the column *goes with* in [08-commands.md](08-commands.md) |

## Words, third to fifth poll

| Idea | Outcome | Chosen |
|---|---|---|
| start beside somebody else's claim | today's `--anyway` was read as "mine now" 4/4, `--shared` and `--beside` as "we both hold it"; `--without-claim` right 3/3 | `--without-claim` |
| close a ticket that says the same as another | written 4/4 | `--duplicate-of K2` |
| fetch only | `sync --fetch-only` read right 4/4; written: `frob pull` 4/4 | `--fetch-only`; `pull` and `push` are answered with it |
| two conditions behind `only after` | with a comma read as "either" 4/4 between outcomes of one step, as "both" 4/4 between two steps. Written: `or`, `and` | the comma stays and means what they read: one of these outcomes, all of these steps |
| files that need a second person | `guards` was not understood, `needs_review` right 4/4 | `needs_review` |
| what a number in the baseline counts | `package.json::zx = 14` was read as a version 4/4; `14 calls` and `286 lines` right 4/4 | the unit stands behind the number |
| a device whose pages are not HTML | `html = false` under `[device.tv]` right 3/3, `medium = "native"` 1/3. Written: `html = false`, `has_html = false` | `html = false` |
| which box answers which duty | `{ buy = "law.eu.order_button" }` understood as the element 4/4; the other way round read as "the button must say buy" by all | the box stands on the left |
| close old tickets with a list | read right 4/4 | `ticket repair --close-list FILE` |

<a id="round4"></a>

## The fourth round: what no list had asked

Four readers compared every setting, flag, event and mark that exists today with the pages. 302 stay, 360 more have an answer on the pages, 93 had none. Together with their
questions that made 46 drafts. Each went to an opponent who looked for the best case against it in the code and on the pages.
**One draft held, 40 were changed, five were wrong.** The five opponents also brought 40 questions that no draft had asked. The heaviest of both kinds:

| Draft or gap | What the opponent found | Now |
|---|---|---|
| which way a setting is looser was sorted by who reads it | the close reads `[pm]` from the work tree, and scripts named in `[agent]` start on everybody's computer | sorted by what a value decides; the text of those files counts like the setting (FL31) |
| `--json` only, and the switch to JSON in a pipe stays | an agent has no terminal, so it would never see the last line that FL24 makes for it | text everywhere, JSON when asked (FL24) |
| `frob trust` asks nothing and starts at once | an agent types it too, in a foreign clone | it shows the list and asks; only a person on a terminal can answer (FL20) |
| Tailwind's settings are read without node | three of the five rules asked for what Tailwind compiles, and would never have decided again | a class is judged by its text ([CK5](01-crunk.md#ck5), rule 8) |
| tutorial pages are reviewed through their links | the 36 pages have no heading and not one link | the whole page is the thing that is reviewed (FL21) |
| nobody had said when a try is finished, what a repair is, or who reverts after 30 minutes | - | [FL30](04-frob.md#fl30) |
| a yes to `ticket:K` covered every later question about the ticket | a harmless yes, then a second criterion removed without touching code | one entry per question (FL21) |
| what a replayed command keeps, and in which order events count | a clock five minutes slow brings back the conflict that FL17 abolishes | the order never depends on a clock (FL17) |
| the first draft of "a gap that only counts" named six families of rules | there are 86 families, and about 50 can end in "cannot tell" | each rule says it itself ([D65](03-language.md#d65)) |

## Words, sixth to ninth poll

Thirty-two agents who knew nothing about the project. Those who read never saw what the others wrote.

| Idea | Outcome | Chosen |
|---|---|---|
| how a ticket ended | `done` with outcome `wont-fix` was read as "probably nothing was built" 4/4, and `closed (dropped)`, `closed (done)` right 4/4. Written for the endings: built or done, abandoned, given up or dropped, duplicate 7/7 | `done`, `dropped`, `duplicate of K2` |
| the people and programs that may say yes | written: `reviewers` 4/4. `[[approval.principal]]` read right 2/2, `[reviewers.NAME]` 3/3 | `[reviewers.NAME]` |
| the branch that work lands on | `[land] branch` right 2/2, `[tickets] ref` 0/2. Written: `branch` 2, `base` 2 | `[land] branch` |
| the files a ticket will probably change | `--files`, `--scope`, `--paths`, `--likely-files` and `--touches` were all read as a limit that flags or blocks, 10/10. Written: `--touches` first 3/3 | `--touches`, and the output says "a guess, it limits nothing" |
| why the tool cannot tell | `reason=` beside `because=` right 1/2, `cause=` 2/2, and the cause in the place of the rule 3/3 | `accept unresolved-edge on api for ...` |
| a line of a check that cannot tell | 3 of 4 did not know whether the work may land. With "both kinds stop this ticket" 6/6 knew | the last line says it |
| a language that no rule reads | "not judged: 214 python files, 9 rules do not read python": nothing to repair, and not known to be fine, 6/6 | that line |
| many places a rule could not judge | the line in `frob next` read as "nobody has to act now" 6/6 | one hint per rule |
| allow the programs of a repository | 4/4 expected to be shown the list and asked first. With the list and one question 6/6 knew that nothing runs yet, and that a yes is for this computer and this clone, also for later changes on the default branch | `frob trust` prints the list and asks |
| an empty list | "nobody is allowed" 3/3; off is `enabled = false` 3/3 | the same |
| a change that users do not notice | written: `--no-entry` 3, `--internal` 1 first, and 4/4 had `--internal` in their list. Read right 6/6 | `frob changelog new K --internal 'REASON'` |
| waiting | written: `--wait 9m` 4/4; "same command again to go on" understood 4/4 | `--wait 9m` |
| how many places were not judged, in the last line | beside `not_judged=296` everybody took `unresolved=2` for the ones to act on, 3/3. Beside `undecided=` 2/3 did | `not_judged` |
| a rule whose gaps are only counted | `unresolved counted because` right 1/3: two thought that it stops. `undecided only counts because` 2/3, `cannot_tell only counts because` 6/6 | `cannot_tell only counts because` |
| does an accepted gap cover a second call | nobody could say, 3/3. With a number, `calls=2`, a third one is new, 6/6 | the number; since the tenth poll `count=N` |
| the limit of untested tickets | `untested=8/24`: 24 read as the limit by 0/3. `untested=8 limit=24` 6/6 | `untested=8 limit=24` |
| a repair that is late | after `repair due 19:54` nobody knew what follows. "repair by 19:54, or the next landing takes M3D8WXA back" 6/6 | the whole sentence |
| the state of all landings | `status --view landing` read right 3/3. Written: `--landing` 2, `--queue` 1 | `status --view landing` |
| what has to change before a line for users is due | `when_changed` was understood 3/3, but nobody knew whether it stops anything. Written: `require` 3/3 | `required_when_changed` |
| a library that may not be imported | written: `package` 3/3, a table with `forbid` in its name 3/3. What such a row lets through: right 12/12, `requests_mock` among the questions | `[[tables.forbidden_import]]` |
| let the program repair what it can | written first: `frob check --fix` 3/3 | `check --fix` |

## What others say, fourth round

| Who | What they say | Used in |
|---|---|---|
| [SPARK](https://docs.adacore.com/spark2014-docs/html/ug/en/source/how_to_run_gnatprove.html) (AdaCore), [Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html) (Klabnik, Nichols, Krycho) | A check that could not be proved does not fail GNATprove unless a team asks for it, and each can be justified in the code and is counted apart. The Rust compiler refuses what it cannot prove, and `unsafe` is the way out that everybody sees | D65 |
| [Sadowski and others](https://6826.csail.mit.edu/2020/papers/google-analysis-cacm.pdf), Google, 2018 | A check that stops the build must have practically no false alarms. One that comments in review is switched off when more than 10% of its remarks are called not useful | D65 |
| [Distefano and others](https://6826.csail.mit.edu/2020/papers/facebook-infer-cacm.pdf), Facebook, 2019 | The same analysis was almost never answered as a list over night, and over 70% of its reports were fixed when they came with the change. Reporting only what is certain is not their advice | D65 |
| [Bessey and others](http://www.cs.columbia.edu/~junfeng/19sp-e6121/papers/coverity.pdf), Coverity, 2010 | Code that cannot be parsed is not checked, and customers blame the tool for it | D65 |
| [Christakis and Bird](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/07/ase-2016.pdf), Microsoft, 2016 | Asked whether they want fewer false alarms or fewer misses, developers split in half. Checks that do not matter to them are what annoys them most | D65 |
| [typescript-eslint](https://typescript-eslint.io/rules/no-unsafe-call/), [mypy](https://mypy.readthedocs.io/en/stable/running_mypy.html) | To use a value whose type is unknown is a finding of its own; an import without types is reported, and switching that off for everything is advised against | D65 |
| [CodeQL](https://docs.github.com/en/code-security/concepts/code-scanning/tool-status-page) | How many files of each language were read stands on a page of its own, apart from the findings | D65: "not judged" |
| [Keep a Changelog](https://keepachangelog.com/en/2.0.0/) (Olivier Lacan), [Kubernetes](https://www.kubernetes.dev/docs/guide/release-notes/) | Only what users notice goes in. Kubernetes blocks a change without a note, and one says `NONE` where there is nothing to tell | FL32 |
| [changesets](https://changesets.dev/guide/getting-started), [towncrier](https://towncrier.readthedocs.io/en/stable/tutorial.html) | changesets advises against blocking; towncrier has a kind that is recorded and not printed. So whether to block is not settled, and that there must be a way out is | FL32 |
| [Command Line Interface Guidelines](https://clig.dev/) (Prasad, Firshman, Tashian, Parish), [GitHub's `gh`](https://cli.github.com/manual/gh_help_formatting) | Text for people first, JSON when asked. `gh` prints plain lines into a pipe, never JSON by itself. We found no widely used tool that switches to JSON because of a pipe alone, and no comparison that says whether agents do better with JSON | FL24 |
| [Anthropic](https://www.anthropic.com/engineering/writing-tools-for-agents), 2025 | Keep answers to an agent short, and where something is cut off say how to get the rest | FL24 |

No study was found that measures how people react to a count of unjudged places beside the findings. What we expect of it is written as something to measure.

## The fifth and last round

Nine readers used the finished pages: one wrote a rule, a model and a page file from them alone, one walked through a year of ordinary days, two took the place of the builders,
one tried to cheat, and the others read what comes late, what is asked and what merges. Two more agents read old tickets, one 90 by lot and one those that merge.
They found 140 things: 59 grave, 71 middling, 10 small. All are answered on the pages or in the tickets.
**This round did not run dry.** The loop ends here because the owner asked for an end, not because a round found nothing. Whoever builds will find more; it goes into a comment on the ticket.

| Who | What came out | Where |
|---|---|---|
| wrote six rules from page 07 alone | all six load at the first try. 12 gaps: reading `os.environ["A"]`, a call inside a transaction, printing a count, fields that can be missing | D49, D52, D53 |
| walked from day to day | the ordinary day holds. Open were a patch during a release, a hole that nobody may see, the version that judges, the first day without a remote | FL14, FL33, FL35, FL30 |
| tried to cheat | a pull request from outside could bring its own yes along; once taken over it could run its own workflow with the secrets. Both are closed | FL18, FL21 |
| read what comes late | a revert could never get green when its ticket had repaired old debt | FL30 |
| read the 90 old tickets | 37 fit as they are. So the 311 that had been called untouched were all read: 164 fit, 148 cases needed something (76 a new text, 54 are built already, 12 overtaken, 6 double) | 05-tickets.md |

One count belongs to it: of 591 calls in this repository that name a library function, a rule could follow only 35 to a function with known parameters. Asking every rule
for the parameters would have made nearly every place undecided, so only a rule that asks for them needs them (D65, L28).

### Words, tenth poll

| Meant | What readers and writers did | Word |
|---|---|---|
| a transaction as a thing | written `db.tx` 2/2, `db.transaction` second. Read right 2/2: only the call inside the block | `db.transaction` |
| a field that can be missing | `doc?` written 2/2, read 2/2 | `doc?` |
| findings that were there before | written `baseline`, `inherited`, `preexisting`. `on_base=800` read right 2/2 | `on_base=` |
| the version that judges | written `frob_version` 2/2 | `frob_version` |
| the two workflows of a release | written `build` and `publish` 2/2 | `[ci] build`, `[ci] publish` |
| what outsiders use | written `surface` and `public_surface`. `interface` was taken for a folder, `public-surface` read right | `public-surface` |
| an exception for several findings | written `count` 2/2, read right 1/1 | `count=N` |
| a reason | on the command line `--reason` 1, `--because` 1; in files `because` 1, `reason` 1 | `--reason`, `because` |

### Version, folders, holes: both sides

| Question | The side that lost, at its best | Why it lost |
|---|---|---|
| FL33: a line for the version | The installer's file has the number anyway, and one computer has one frob for eight repositories. A line there makes all of them refuse as soon as one moves. `min_frob_version` was never kept | No settings file fits two versions, so the file is written for one already. At home another version runs and only says so; the refusal was the real objection |
| FL34: a table `[project.NAME]` | A library's number is a promise to people who never see the shop: a new checkout makes `taxes` 3.0.0 though nothing in it changed. A second site cannot satisfy rules about "the same on every page" | The version stands without a project's name in 14 places of the design. Today nobody needs it; until then an `exclude` with a reason leaves the package alone |
| FL35: prepare it in one clone | It leaves by the same door as every release, and nobody can publish from a second place | In December the first cut broke in three of five rounds, and once a run is red the repair already lies open. In the end the files still leave by the one door |

**Kept for the day somebody needs it.** `[project.NAME]` has three keys: `paths`, `version = "own"`, `design = "FOLDER"`, at least one of the last two. A row takes a folder out and
needs a yes; it can state no rule, so nothing looser hides in it. Tags are then `NAME-vX.Y.Z`. And for FL35: the files of the copy's own run can be published before the commits go out,
as Django does. That opens the registries to files made elsewhere, so it waits until outsiders depend on the programs.

### What others say, fifth round

| Who | What they say | Used in |
|---|---|---|
| [Go](https://go.dev/blog/toolchain) (Russ Cox), [Fedora](https://developer.fedoraproject.org/tech/languages/go/go-installation.html) | The `go` line is a minimum, and an older program fetches the newer one. Fedora switches the fetching off | FL33: frob fetches nothing |
| [Ruff](https://docs.astral.sh/ruff/settings/#required-version), [Terraform](https://developer.hashicorp.com/terraform/language/expressions/version-constraints) | The version stands in the settings file; a program that does not fit stops and fetches nothing | FL33 |
| [Bazelisk](https://github.com/bazelbuild/bazelisk/blob/master/README.md), [Corepack](https://github.com/nodejs/corepack/blob/main/README.md) and [its issue 612](https://github.com/nodejs/corepack/issues/612) | A launcher can run any version. When a signing key changed, the one of Node broke builds everywhere | FL33: no launcher |
| [golangci-lint](https://golangci-lint.run/docs/welcome/install/ci/) | Install one fixed version in CI, or a new linter turns every build red at once | FL33 |
| [Ruff's own comparison](https://github.com/astral-sh/ruff/tree/main/python/ruff-ecosystem), [GODEBUG](https://go.dev/doc/godebug) | Old and new are run over the same projects and compared; new behaviour can be taken over later than the new program. We found no tool that compares on the user's own code when it updates | FL33: both versions judge |
| [ESLint](https://eslint.org/blog/2022/08/new-config-system-part-1/) (Nicholas Zakas), [9.12](https://eslint.org/blog/2024/10/eslint-v9.12.0-released/) | Files that add up from folder to folder were a main source of trouble. Later it had to give large repositories a file per project back | FL34, against us in part |
| [Cargo RFC 3389](https://rust-lang.github.io/rfcs/3389-manifest-lint.html), [Biome](https://biomejs.dev/guides/big-projects/), [Ruff](https://docs.astral.sh/ruff/configuration/) | Cargo has one table and refused settings by folder, partly because the answer hung on where one stands. The other two allow a file per folder that does not inherit unasked | FL34 |
| [Lerna](https://lerna.js.org/docs/features/version-and-publish), [release-please](https://raw.githubusercontent.com/googleapis/release-please/main/docs/manifest-releaser.md), [Changesets](https://raw.githubusercontent.com/changesets/changesets/main/docs/guide/fixed-packages.md) | All can keep a number per package in one file at the top, at the price of more decisions and longer tags | FL34: the form kept for later |
| [Winters](https://abseil.io/resources/swe-book/html/ch16.html), Google, 2020 | One version of each dependency for all; a strong default, not a law | FL34 |
| [curl](https://raw.githubusercontent.com/curl/curl/master/docs/VULN-DISCLOSURE-POLICY.md) | Grave holes are repaired on a private branch that becomes public at most 48 hours before the release; small ones in the open | FL35 |
| [Go](https://go.dev/doc/security/policy) and [its issue 44918](https://github.com/golang/go/issues/44918), [Rust](https://www.rust-lang.org/policies/security) | Three ways by weight. Private releases that skipped the usual machines had faults nobody saw. Rust publishes the change first and builds after it | FL35: the copy has its own runs |
| [GitHub](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/collaborating-in-a-temporary-private-fork-to-resolve-a-repository-security-vulnerability), [OpenSSF](https://raw.githubusercontent.com/ossf/oss-vulnerability-guide/main/maintainer-guide.md) | No workflow runs in the temporary private fork. OpenSSF recommends that fork all the same, with tests at home | FL35, against us in part |
| [Django](https://raw.githubusercontent.com/django/django/main/docs/internals/howto-release-django.txt), [Node.js](https://raw.githubusercontent.com/nodejs/node/main/doc/contributing/releases.md), [OpenJS](https://openjsf.org/blog/openjs-security-update-q2-2026), 2026 | Django uploads the files and pushes the commits afterwards. Node prepares in a private organization; its test machines used to be locked during that time, and fixes failed at the last moment | FL35 |

No source measures how long a repair may lie open before the files are out, or what one settings file costs against many.

<a id="answers"></a>

## Which decision answers which old question

The line numbers are those of commit `d36e76d8b1c`. A page is amended or closed by the docs tickets of its area.

| Page under `docs/design/` | Lines that ask, and the answer |
|---|---|
| `crunk/crunk.md` | [CK5](01-crunk.md#ck5): 40, 78, 87, 88, 93, 327, 345, 429; [CK2](01-crunk.md#ck2): 40, 44, 80, 83, 207, 214, 261, 266, 286, 349, 405, 408; [CK4](01-crunk.md#ck4): 78, 79, 117, 134, 135, 160; [CK13](01-crunk.md#ck13): 78, 85; [CK8](01-crunk.md#ck8): 79, 119, 244, 403, 410; [CK1](01-crunk.md#ck1): 81, 82, 404; [CK3](01-crunk.md#ck3): 82, 408; [CK6](01-crunk.md#ck6): 83, 84, 147, 315, 324, 412; [CK14](01-crunk.md#ck14): 84, 412; [CK7](01-crunk.md#ck7): 85, 139; [CK10](01-crunk.md#ck10): 261; [CK9](01-crunk.md#ck9): 322, 347; [CK15](01-crunk.md#ck15): 325, 328; [CK11](01-crunk.md#ck11): 404, 411 |
| `crunk/research/synthesis.md` | [CK8](01-crunk.md#ck8): 15, 155, 286; [CK9](01-crunk.md#ck9): 15, 20, 45, 69, 151, 155, 171, 287, 289, 294, 313, 327; [CK6](01-crunk.md#ck6): 17, 165; [CK1](01-crunk.md#ck1): 62, 106; [CK16](01-crunk.md#ck16): 130, 164, 167; [CK13](01-crunk.md#ck13): 155; [CK15](01-crunk.md#ck15): 169 |
| `dup.md` | [small point 10](03-language.md#small): 89 |
| `frob/distributed-tickets.md` | [FL18](04-frob.md#fl18): 146, 725; [FL15](04-frob.md#fl15): 159, 317; [FL16](04-frob.md#fl16): 171, 213, 222, 687, 690; [FL27](04-frob.md#fl27): 373; [FL17](04-frob.md#fl17): 649, 654 |
| `frob/evidence-classes.md` | [FL28](04-frob.md#fl28): 245, 283, 295, 345 |
| `frob/pm-and-releases.md` | [FL27](04-frob.md#fl27): 27, 89, 92, 119, 132, 433, 542, 548, 567, 579; [FL26](04-frob.md#fl26): 425, 490, 496; [FL14](04-frob.md#fl14): 517, 550, 569, 570, 571, 638, 825; [small point 10](04-frob.md#small): 888, 901 |
| `frob/tickets.md` | [FL18](04-frob.md#fl18): 59, 1197, 1306, 1406, 1408, 1481, 1509, 1621, 1639; [FL17](04-frob.md#fl17): 148, 227, 233, 242, 359; [FL15](04-frob.md#fl15): 186, 381, 812, 880, 915, 920, 921; [small point 9](04-frob.md#small): 210; [FL27](04-frob.md#fl27): 211, 321, 326, 330, 335, 337, 350, 379, 581, 610, 615, 616, 622, 628, 815, 981, 984, 985, 990; [FL16](04-frob.md#fl16): 399, 412, 482, 502; [FL23](04-frob.md#fl23): 619 |
| `grimble/boundaries.md` | [D55](03-language.md#d55): 82 |
| `grimble/capabilities.md` | [small point 1](03-language.md#small): 446; [small point 2](03-language.md#small): 483 |
| `grimble/code-proofs.md` | [D55](03-language.md#d55): 366, 420 |
| `grimble/cohesion.md` | [D53](03-language.md#d53): 40 |
| `grimble/conformance.md` | [small point 5](03-language.md#small): 98 |
| `grimble/debt-forms.md` | [small point 12](04-frob.md#small): 106, 210; [small point 13](04-frob.md#small): 197; [D58](03-language.md#d58): 267 |
| `grimble/distributed-stacks.md` | [D53](03-language.md#d53): 120, 265; [D51](03-language.md#d51): 263 |
| `grimble/evidence-foundations.md` | [small point 7](04-frob.md#small): 230 |
| `grimble/grmb-entities.md` | [small point 3](03-language.md#small): 26 |
| `grimble/grmb-planning-grammar.md` | [small point 7](03-language.md#small): 70, 242; [CK1](01-crunk.md#ck1): 351, 365 |
| `grimble/grmb-rules.md` | [small point 5](03-language.md#small): 284; [CK1](01-crunk.md#ck1): 287 |
| `grimble/independent-approval.md` | [CK2](01-crunk.md#ck2): 251; [FL22](04-frob.md#fl22): 320; [FL21](04-frob.md#fl21): 337, 390-391 |
| `grimble/output-atoms.md` | [D58](03-language.md#d58): 219 |
| `grimble/pilot-code-illion.md` | [small point 6](03-language.md#small): 597, 599, 604, 616 |
| `grimble/review-2026-12/01-decisions.md` | [FL26](04-frob.md#fl26): 1903; [D54](03-language.md#d54): 1992; [D52](03-language.md#d52): 1992 |
| `grimble/review-2026-12/02-tickets.md` | [D52](03-language.md#d52): 1370 |
| `grimble/review-2026-12/09-open-questions.md` | [D54](03-language.md#d54): 88 |
| `grimble/step-properties.md` | [D53](03-language.md#d53): 81, 393 |
| `grimble/vmodel-v2.md` | [small point 5](03-language.md#small): 190; [FL28](04-frob.md#fl28): 361 |
| `grimble/work-truth.md` | [D51](03-language.md#d51): 180 |
| `shared/adoption.md` | [FL25](04-frob.md#fl25): 49, 66-69, 72, 74, 110, 178, 200; [FL24](04-frob.md#fl24): 71; [D54](03-language.md#d54): 199 |
| `shared/architecture.md` | [small point 8](04-frob.md#small): 147, 178; [FL23](04-frob.md#fl23): 351, 382, 405-408 |
| `shared/build-test-ci.md` | [small point 4](04-frob.md#small): 105; [small point 1](04-frob.md#small): 231 |
| `shared/charter.md` | [CK16](01-crunk.md#ck16): 171, 418; [FL23](04-frob.md#fl23): 541, 746-748; [FL24](04-frob.md#fl24): 563-565, 608-610 |
| `shared/cli-contract.md` | [FL23](04-frob.md#fl23): 99, 375, 398, 436-437, 450-453, 782; [FL24](04-frob.md#fl24): 247-252, 253-258, 268, 271; [FL27](04-frob.md#fl27): 337, 338, 760, 761, 815; [small point 2](03-language.md#small): 386; [small point 10](04-frob.md#small): 772 |
| `shared/config-consolidation.md` | [FL24](04-frob.md#fl24): 59; [small point 11](04-frob.md#small): 86, 192; [FL21](04-frob.md#fl21): 113, 122, 134, 135, 168, 213; [FL28](04-frob.md#fl28): 174, 346; [FL23](04-frob.md#fl23): 358 |
| `shared/discoverability.md` | [FL24](04-frob.md#fl24): 155 |
| `shared/drift-lock-v2.md` | [FL21](04-frob.md#fl21): 40, 44, 57, 63, 68, 79, 119, 122; [small point 15](04-frob.md#small): 48 |
| `shared/grl-spec.md` | [D56](03-language.md#d56): 164, 221, 853, 925, 933; [D49](03-language.md#d49): 194, 235, 295, 435, 543, 749, 768, 1003, 1005, 1596; [D51](03-language.md#d51): 233; [D50](03-language.md#d50): 363, 578, 647, 794 |
| `shared/grl-v2/03-core.md` | [D49](03-language.md#d49): 32, 183, 235, 253, 254, 326, 366; [D50](03-language.md#d50): 72, 186; [D56](03-language.md#d56): 133, 239, 244, 299, 402; [D51](03-language.md#d51): 186 |
| `shared/grl-v2/04-surface-syntax.md` | [D49](03-language.md#d49): 225, 312, 584 |
| `shared/grl-v2/05-grimble-unification.md` | [D52](03-language.md#d52): 77 |
| `shared/grl-v2/05a-check-mapping.md` | [D52](03-language.md#d52): 57 |
| `shared/grl-v2/08-migration.md` | [D49](03-language.md#d49): 5 |
| `shared/packs-and-plugins.md` | [D57](03-language.md#d57): 44, 63, 81, 94, 108, 254, 828, 840, 873; [D56](03-language.md#d56): 108, 249; [small point 4](04-frob.md#small): 282, 286; [D58](03-language.md#d58): 908, 1649, 1654; [small point 8](03-language.md#small): 1116; [D53](03-language.md#d53): 1190 |
| `shared/pages-2026-12/README.md` | [FL21](04-frob.md#fl21): 244, 250; [small point 14](04-frob.md#small): 249 |
| `shared/refactoring.md` | [FL24](04-frob.md#fl24): 98; [FL21](04-frob.md#fl21): 118, 142 |
| `shared/release-reuse-dev-artifacts.md` | [FL14](04-frob.md#fl14): 19, 25, 27, 36, 45, 48, 59 |
| `shared/rules.md` | [CK9](01-crunk.md#ck9): 39, 55; [D58](03-language.md#d58): 39; [small point 9](03-language.md#small): 58, 727; [CK2](01-crunk.md#ck2): 176; [FL22](04-frob.md#fl22): 674, 675, 698, 705, 745, 750, 1024, 1076; [FL27](04-frob.md#fl27): 735, 819; [D54](03-language.md#d54): 735; [FL23](04-frob.md#fl23): 795, 934-935; [D56](03-language.md#d56): 817; [small point 4](03-language.md#small): 1157; [FL20](04-frob.md#fl20): 1852, 1854, 1865, 1888; [CK16](01-crunk.md#ck16): 1938; [D52](03-language.md#d52): 1938; [D60](03-language.md#d60): 1938; [D59](03-language.md#d59): 1938 |
| `shared/security.md` | [FL19](04-frob.md#fl19): 117, 230, 231, 310, 316, 523, 648; [FL20](04-frob.md#fl20): 192; [D57](03-language.md#d57): 257, 292, 298, 337, 345; [D58](03-language.md#d58): 607 |
| `shared/sibling-contract.md` | [small point 13](04-frob.md#small): 234, 344; [small point 12](04-frob.md#small): 240; [small point 11](04-frob.md#small): 434; [small point 14](04-frob.md#small): 502; [CK1](01-crunk.md#ck1): 763 |
| `shared/throughput-2026-12/01-design.md` | [FL15](04-frob.md#fl15): 224, 327, 340; [FL14](04-frob.md#fl14): 262, 291, 581; [FL28](04-frob.md#fl28): 337, 447, 472 |
| `shared/throughput.md` | [FL16](04-frob.md#fl16): 272 |
| `shared/universal-model.md` | [D52](03-language.md#d52): 120 |
| `shared/verb-cohesion.md` | [FL24](04-frob.md#fl24): 36, 44, 54, 64, 68; [FL21](04-frob.md#fl21): 49-50, 133; [FL22](04-frob.md#fl22): 51-52, 229; [FL25](04-frob.md#fl25): 55; [FL23](04-frob.md#fl23): 58, 60, 127, 231; [CK10](01-crunk.md#ck10): 78; [CK15](01-crunk.md#ck15): 188 |
