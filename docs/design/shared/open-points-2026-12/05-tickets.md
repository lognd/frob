# Tickets: what to build, and in which order

> **Status:** draft | **Owner:** frob | **Decisions:** none of its own | **Audience:** contributor | **Implementation:** planned

124 new tickets with 619 points. 233 existing tickets are merged into others, 295 close, 342 get a new text, 126 a note, 24 a new parent.
The full text of every ticket stands in the ledger (`frob ticket show HANDLE`). Where this page and the ledger differ, the ledger is right: tickets change after they are entered.

**C** crunk, **L** rule language, packs and laws, **R** sources of rules, **F** tickets, landing and releases, **O** the plan itself. A name in backticks is a ticket in the ledger.

## 1. Order of work

Four people or agents can work side by side from the first day: one on crunk (C01), one on the rule language (L02, then L22), one on tickets and landing (F12, then F05 and F09),
one on the pages (C26, L20, F35, F36).
Three small ones come before everything else. L01 and F38 close two holes: what a pack and what a foreign repository can start on this computer.
F12 gives the form of the ledger a number, and every ticket that changes this form waits for it.
The three programs meet only in F08 (approvals), F18 (old debt), F20 (what all commands share), F31 (the document between them), and L18 and L19 (laws).

| Wave | What it is about | Tickets (points) | Sum |
|---|---|---|---|
| 0 | First: the plan itself, two holes to close, a number for the form of the ledger, and the pages | C26 (5), F12 (5), F35 (5), F36 (5), F38 (3), L01 (3), L20 (5), O01 (1) | 32 |
| 1 | Words and forms: whatever is written later is written in them | C01 (8), C02 (5), C03 (5), C04 (5), C05 (3), F04 (8), F05 (3), F08 (8), F09 (8), F15 (5), F18 (8), F19 (5), F20 (8), F27 (5), F31 (5), F32 (2), F41 (3), F42 (5), F46 (8), F48 (5), L02 (8), L04 (8), L05 (2), L22 (5) | 135 |
| 2 | What stands on the new forms | C06 (5), C07 (8), C08 (3), C14 (5), C15 (3), C31 (5), F01 (8), F02 (5), F06 (3), F07 (8), F10 (5), F11 (8), F13 (5), F16 (5), F17 (5), F21 (5), F22 (5), F24 (3), F25 (5), F28 (5), F29 (8), F33 (2), F34 (2), F37 (3), F39 (8), F40 (3), F43 (5), F44 (2), F45 (5), F47 (3), F49 (5), F50 (3), F51 (2), F52 (2), F53 (5), F54 (3), F56 (3), F57 (5), F58 (5), L03 (5), L06 (5), L07 (8), L08 (8), L12 (5), L13 (5), L14 (8), L25 (8), L26 (3), L28 (8), R01 (3) | 244 |
| 3 | What stands on wave 2 | C09 (8), C12 (3), C16 (3), C17 (8), C18 (8), C23 (3), C28 (5), C29 (5), F03 (3), F14 (5), F23 (3), F26 (8), F30 (3), F55 (3), L09 (5), L10 (5), L11 (5), L15 (5), L16 (3), L17 (5), L21 (3), L27 (5), R02 (5), R03 (2), R04 (2) | 113 |
| 4 | The parts that need the running page, laws | C10 (8), C11 (8), C13 (3), C19 (5), F59 (5), L18 (8), L19 (5), L23 (3), L24 (5), R05 (8) | 58 |
| 5 | What only makes sense when all of it is there | C20 (8), C21 (8), C22 (3), C24 (5), C25 (3), C27 (5), C30 (5) | 37 |

Longest chain: C01 -> C04 -> C05 -> C07 -> C11 -> C21 -> C20, 48 points. A wave is only a sensible order and blocks nothing. What a ticket really waits for stands under
*Needs*, also inside one wave.

The landing plan ([throughput-2026-12](../throughput-2026-12/00-START-HERE.md)) and the review of the language
([review-2026-12](../../grimble/review-2026-12/00-START-HERE.md)) go first where something here waits for them. Older tickets that others wait for:

| Older ticket | Title | Points | Who waits | First in wave |
|---|---|---|---|---|
| `0P0JKSZ` | CI: nextest retries and flaky list (throughput a6) | 1 | F48 `RTR9H3Q` | 1 |
| `M3C4TJB` | Quick checks for one ticket or one batch on GitHub: quick.yml | 5 | F16 `CTBW2QM`, F18 `D68TRGQ`, F48 `RTR9H3Q`, `TTT7E5Z` | 1 |
| `R82EFWD` | Full test run after every landing, and a mark on the commit that passed | 5 | F43 `QT44EGV`, F47 `AMTS5B7`, F48 `RTR9H3Q` | 1 |
| `TTT7E5Z` | `frob land` remembers nothing: each call looks, takes the next step and returns | 8 | F04 `SVKN680`, F50 `A88AEVY`, F53 `94S94DM` | 1 |
| `A9JS95F` | The run uploads its lists; `frob test fetch` gets them and the shots; `frob sync` writes the results | 3 | F54 `DC6EE48` | 2 |
| `RR97YFM` | Generated files stop carrying the version number | 2 | F02 `CBSR4E7` | 2 |
| `Y418002` | Untested limit, and a status that says landed, tested and red | 5 | F49 `44V7XH8` | 2 |
| `YM52KS9` | Proof for bug tickets once per batch, in a side job of the full run | 3 | F29 `JNJ6GVN` | 2 |
| `ZTYHK91` | From whatever starts the program to everything it can reach: one walk | 8 | L07 `YBCD8HT` | 2 |
| `ZWS7PY0` | Search for the ticket behind a red full run | 5 | F30 `VAGHTAV`, F49 `44V7XH8` | 2 |
| `0AWK372` | `entity`, stage 1: a stored thing with a key and its writers | 5 | F26 `33F4FG3`, L10 `DTYVWEB` | 3 |
| `224BNT8` | Who may: `only WHO else OUTCOME enforced_by "guard"` on steps and pages | 3 | F26 `33F4FG3`, L11 `7NY6AGA` | 3 |
| `7B3K1PX` | Strangers meet a `limit` | 5 | F26 `33F4FG3`, L11 `7NY6AGA` | 3 |
| `01MANDE06G845K2P44V9EDE64N` | The plan of work stays in the ledger: a design row says only what it `delivers` | 5 | F26 `33F4FG3` | 3 |
| `F27YVDP` | Hostile use: `adversary;` on an actor and `scenario S blocks HARM` | 5 | F26 `33F4FG3` | 3 |
| `G6771V5` | Slow lane: command timing, fuzz, cone comparison, binaries, macOS | 3 | F55 `JXJ3HB1` | 3 |
| `S33HS5R` | `enforced_by`: what stops the mistake | 3 | L11 `7NY6AGA`, R03 `XTKWJCC` | 3 |
| `FV38CSJ` | `evidence 2 kinds`, derived and written | 3 | C22 `8XNR91G` | 5 |

## 2. What must land together

| In one commit | Why |
|---|---|
| L22: the 66 shipped rule files that stay, the end of the four that go, the programs that read them, the end of the old reader | from then on a file in the old form does not load. L02 comes before it and only adds the new reader, so nobody notices. [09-converted-rules.grl.txt](09-converted-rules.grl.txt) is the start |
| L07, L08: the new kind and every shipped rule that matched names for it | otherwise two answers to one question stand side by side |
| F18 with the baseline file; F19 with all 98 old comments; F42 with the review files; F17 with `frob.lock` | the number of findings must be the same before and after |
| F20, F41 and C25: the names of one program each, with help, tutorials, hooks, CI files and pages | an old name does not run. F20 comes early (wave 1), because every later ticket prints command names. It takes away only names whose replacement exists on that day |
| L16 with the lines in the baseline | effects that nobody has allowed turn red here on that day. L24 takes the lines away again |
| F46: the 42 settings that move, the readers in all three programs, this repository's `frob.toml` | each move makes the file unreadable for the pinned checker, so there is one such day and not forty |
| L25 with the few places that stop from then on (7 today) | they are repaired in the same change, or the baseline takes them over under a ticket |
| F01 and F02: how a release is cut, and the workflows it starts | the cut waits for a run that only the new workflow gives |
| F31: `gob.sibling/2` in all three programs | the programs are released together, so there is no mixed state |

F39 lands before `H4C0KCZ` and `J18C9GB`: the two ways around a proof (`--no-evidence`, evidence by a command) close only when the ordinary door is open.
Every other old name goes with the ticket that brings its replacement. [08-commands.md](08-commands.md) says for each command which one that is.

## 3. Changing over while we work with the tools

- **Builders use the installed program,** not the one they are changing. A new name or form reaches them with the next version they install, and the message for an old name says the new one.
- **The checker on GitHub is the pinned one** of the last green full run (FL3). It learns a new form one full run after the ticket that brings it.
  Until then the ticket stands on the list of repairs.
- **The form of the ledger.** F12 comes first and gives it a number: a program that does not know the number stops and says which version reads it.
  Each ticket that changes what the ledger stores raises the number and brings its conversion along: F04, F05, F06, F09, F11, F13, F14, F27, F29, F39, F45, F49, F53.
  A newer program reads the older ledger by converting while it reads, and writes nothing into it. The installed one goes on writing.
  Once a published program knows the new form, one `frob ticket repair` writes all steps at once, after the owner's word, and everybody updates on that day.
- **Claims.** On the day F09 lands, whoever holds a ticket runs `frob work K` once in the worktree. That puts the claim commit on the branch that exists.
  Nothing else changes for work in progress.
- **Command names.** F20 lands on a quiet evening after a green full run, alone in its batch.

## 4. What becomes of what is stored today

| Today | Becomes | With |
|---|---|---|
| 70 rule files in the old form | 66 in the new form, same findings on this repository; `SCOPE001`, `GRL101`, `GRL102` and `GRL104` go | L22 |
| 595 rows in `frob.lock` | the pins of packs. A look that has not landed stands in `frob.acks`. On the first day nothing is asked, because the comparison is with the base | F17 |
| 98 review files | the 47 that a row names get their subject and stay; the other 51 do not say what they approve and go | F42 |
| sums per rule in the baseline file | one line `PLACE = N` per place, with its unit where N is a measure; same number of findings | F18 |
| 98 comments `waive`, `defer`, `hotfix` | `accept` with owner and end, or `exempt` with a reason | F19 |
| leases, claims, `ticket/` and `parked/` branches | claims on `try/`; branches without a claim stay until their holder deletes them | F09 |
| 225 settings in `frob.toml` | 74 stay, 42 move, 109 go with the feature they belong to | F46, then the ticket that 08-commands.md names |
| nine rows `[[owner]]` and half of `layering.rs` | rows of `[[tables.forbidden_import]]` and `[[tables.home]]` | L27 |
| 1,982 names in `callee_trivial`, the mark `required` | go; each rule says what a place does that it cannot judge | L25 |
| `ticket-doctor-baseline.toml` | goes; what no right ledger can hold is mended, the rest are lines in `frob next` | F12 |
| 976 events "no changelog line" | their reasons become comments | F53 |
| 80 tickets with persona, capability and the rest of a story | the story becomes the first sentence of their text | F27 |
| 446 tickets that landed and are still open | the first complete full run closes about 234 of them, one list with one yes the rest. Nobody closes them by hand before | F39, `79RCDVV` |
| 1,040 records of evidence by a command | stay readable and count as a landing | `J18C9GB` |
| 86 lines for actions in `design/model.grmb` | go; an action is vetted instead | `8VGYP6H` |
| 31 rows `[[pure_dependency]]` | `exempt unknown-dep` lines of this repository | `48V59XB` |
| the date 0.532.0, which passed in October | moved with a reason, or dropped | F44 |
| exit criteria of open milestones | criteria of tickets, where one is still wanted | F27 |
| `design/scenes`, `screens`, `flows`, `content`, `voice`, gallery files | page files, drawings, `must` lines, texts in the message files | C07, C20 |

The counts are of 25 December 2026.

Six of the landed tickets must not close with the others, because the reviews of December gave them more work: `6YW8PKD`, `JJ9WAQ3`, `GWVT437`, `TDH9PBC`, `YQPMRNQ`, `11QE91E`.
Each has a criterion for that work, so it stays open by itself.

## 5. The new tickets

### crunk

| Ticket | Title | Points | Wave | Needs | Decision | Takes over |
|---|---|---|---|---|---|---|
| C26 `EETW9ET` | Rewrite crunk.md from the decisions | 5 | 0 | O01 `R2Z5V4R` | CK1 to CK16 | `GPGEHYN` |
| C01 `YEFSNYC` | crunk: design values have one home and change along one axis | 8 | 1 | - | [CK5](01-crunk.md#ck5) | `85RNKPA`, `AADJ4WY`, `BRWXEPY`, `NCGNQTB` |
| C02 `4QSVN62` | crunk: exports of the design values, right in all nested modes | 5 | 1 | C01 `YEFSNYC` | [CK5](01-crunk.md#ck5) | `0EKNKRR`, `20HD3JN`, `6P5M6PK`, `AFBJWRQ`, `CGGZ5PD`, `DFWKG0Y`, `N87B0DN`, `NYR4ZD1`, `TFT4Q69`, `ZYG9KKW` |
| C03 `70AFY9M` | crunk: import the values a project already has | 5 | 1 | C02 `4QSVN62` | [CK5](01-crunk.md#ck5) | `WE66NKK` |
| C04 `YAM0YXR` | crunk: one brief, and `[crunk]` in the host config | 5 | 1 | C01 `YEFSNYC` | [CK6](01-crunk.md#ck6), [CK8](01-crunk.md#ck8) | `01TATRV`, `3S2KCRQ`, `7M7PW4Q`, `89TM10N`, `8GT8Y61`, `H8RZ5FM`, `XYWMHB5` |
| C05 `J9EP0HC` | crunk: texts are read from the message files that ship | 3 | 1 | C04 `YAM0YXR` | [CK7](01-crunk.md#ck7) | - |
| C06 `B70KN13` | crunk: a part is one HTML file with one element per form | 5 | 2 | C01 `YEFSNYC` | [CK4](01-crunk.md#ck4) | `7TFNH0Q` |
| C07 `3F7RBQJ` | crunk: page files and drawings | 8 | 2 | C05 `J9EP0HC`, C06 `B70KN13` | [CK1](01-crunk.md#ck1), [CK2](01-crunk.md#ck2), [CK5](01-crunk.md#ck5) | `94K2SXJ`, `BJGWWVW`, `ZNB22WE` |
| C08 `853Y3EQ` | crunk: the built-in solver reads width queries | 3 | 2 | C07 `3F7RBQJ` | [CK5](01-crunk.md#ck5), [CK16](01-crunk.md#ck16) | - |
| C14 `36ESK9K` | crunk: `sorry` on the thing, and the rules nobody can switch off | 5 | 2 | C07 `3F7RBQJ` | [CK8](01-crunk.md#ck8) | - |
| C15 `0NJDCMP` | crunk: a rule says what it needs, and what is missing is owed | 3 | 2 | F20 `HQNBX4F` | [CK16](01-crunk.md#ck16) | `1FFP9MJ`, `5CBPE36`, `87W3EK8`, `A5394QY`, `T8JE20M` |
| C31 `KDXNHWV` | crunk reads the theme of Tailwind as text and starts no node | 5 | 2 | C01 `YEFSNYC` | [CK5](01-crunk.md#ck5) | `1M86D3K`, `75G7HWS`, `A1EAQQ1`, `YMSSMA3` |
| C09 `V12GDGP` | crunk: the project's own tests take the shots | 8 | 3 | C04 `YAM0YXR` | [CK2](01-crunk.md#ck2) | - |
| C12 `5CKDD3F` | crunk: `must` lines hold on the drawing and for ever on the build | 3 | 3 | C07 `3F7RBQJ`, C09 `V12GDGP` | [CK3](01-crunk.md#ck3) | - |
| C16 `0CPH1WX` | `crunk show`: pictures and a table of facts for a page, a view or a part | 3 | 3 | C07 `3F7RBQJ`, C09 `V12GDGP` | [CK15](01-crunk.md#ck15) | `55Q8XSB`, `BPHRVYA` |
| C17 `A2EVEBQ` | The model says when a view is seen: `shows page NAME.VIEW` | 8 | 3 | C07 `3F7RBQJ` | [CK1](01-crunk.md#ck1) | `K3DCHRZ` |
| C18 `AC37SN4` | crunk: the new rules on accessibility that read files | 8 | 3 | C05 `J9EP0HC`, C15 `0NJDCMP` | [CK9](01-crunk.md#ck9) | `5XMSVFB`, `6DZTBDN`, `74DKBAW`, `79PZZ9K`, `EDQ6MZY`, `F8CXR6Q`, `H9PHX4R`, `JFG1VCJ`, `JGEK1XJ`, `WBN4AQ5` |
| C23 `TB9KYPH` | crunk: one list for pictures, icons, fonts and sounds | 3 | 3 | C07 `3F7RBQJ`, F08 `AVBJXE0` | [CK13](01-crunk.md#ck13) | `157ZVFN`, `T8FKH30` |
| C28 `FJTQMBH` | crunk: new rules on texts, links and what search engines read | 5 | 3 | C05 `J9EP0HC`, C15 `0NJDCMP` | [CK9](01-crunk.md#ck9) | `7PX2ZBW` |
| C29 `5JJ0HS9` | crunk: new rules on mails, movement, themes and type | 5 | 3 | C04 `YAM0YXR`, C15 `0NJDCMP` | [CK9](01-crunk.md#ck9), [CK16](01-crunk.md#ck16) | `Z80TDP9` |
| C10 `7RB8AAE` | crunk: `tryControls`, and the eight rules that need it | 8 | 4 | C09 `V12GDGP`, C15 `0NJDCMP` | [CK2](01-crunk.md#ck2), [CK16](01-crunk.md#ck16) | - |
| C11 `VAJA1F5` | `crunk diff`: one comparison for drawing against build and before against after | 8 | 4 | C07 `3F7RBQJ`, C09 `V12GDGP` | [CK2](01-crunk.md#ck2) | `46YF7FZ`, `CFF3C0J`, `HP35SPH`, `WNQ6NF3` |
| C13 `Q1356VD` | crunk: the look of a part is read from the running code | 3 | 4 | C11 `VAJA1F5`, F54 `DC6EE48` | [CK4](01-crunk.md#ck4) | - |
| C19 `TT8H9ZD` | crunk: the new rules that read a drawing or the shots | 5 | 4 | C09 `V12GDGP`, C18 `AC37SN4`, C28 `FJTQMBH`, C29 `5JJ0HS9` | [CK9](01-crunk.md#ck9), [CK16](01-crunk.md#ck16) | `MP4BYVK` |
| C20 `XS0PBK4` | crunk: what becomes of the 162 built rules | 8 | 5 | C19 `TT8H9ZD`, C21 `2NJJ9RN` | [CK9](01-crunk.md#ck9) | `3ANT5NJ`, `DXEWCF8`, `FQDF1R7`, `MS2NSS1`, `R4QF44G`, `S6ZZMBP`, `SJCNR5X`, `VHNS5D8` |
| C21 `2NJJ9RN` | crunk: somebody looks before a release | 8 | 5 | C11 `VAJA1F5`, C14 `36ESK9K`, F45 `RGEMTAR` | [CK9](01-crunk.md#ck9), [CK10](01-crunk.md#ck10) | `2JSD5RA`, `APA6QSA`, `F1K8G1Z`, `G8D4F4K`, `G8W5PAB`, `VMW9A1J` |
| C22 `8XNR91G` | Sessions with real people count as evidence: `observed` | 3 | 5 | C17 `A2EVEBQ`, `FV38CSJ` | [CK11](01-crunk.md#ck11) | - |
| C24 `D8DC773` | crunk: games use the files that exist | 5 | 5 | C06 `B70KN13`, C09 `V12GDGP` | [CK14](01-crunk.md#ck14) | `82AY7J8`, `NA31YR6` |
| C25 `CPFSV1Y` | crunk: the commands of CK15 | 3 | 5 | C16 `0CPH1WX`, C21 `2NJJ9RN` | [CK15](01-crunk.md#ck15) | `8J1ABWG`, `9GV158B`, `BCG9A27`, `HV4VJWH` |
| C27 `0HNEAVT` | crunk: quickstart, guide and tutorial for the new files | 5 | 5 | C25 `CPFSV1Y`, C18 `AC37SN4`, C28 `FJTQMBH`, C29 `5JJ0HS9` | [CK1](01-crunk.md#ck1), [CK6](01-crunk.md#ck6), [CK15](01-crunk.md#ck15) | `0WT6HRZ`, `12T3NNH`, `44Z1GYV`, `5Q62WJ4`, `683MC69`, `MNCEFT7`, `S5BNBE8`, `X70TMP5`, `ZBMG6AR`, `ZE3GSJV` |
| C30 `VDNQY6D` | A look at a page from frob: the shots are fetched, both halves of the packet are joined | 5 | 5 | C21 `2NJJ9RN`, F31 `VPRDXWY`, F54 `DC6EE48` | [CK10](01-crunk.md#ck10), [FL21](04-frob.md#fl21) | - |

### The rule language, packs, laws and sources

| Ticket | Title | Points | Wave | Needs | Decision | Takes over |
|---|---|---|---|---|---|---|
| L01 `0P75YPW` | A pack cannot hand out a permission of the program: `may own::process` covers `process.spawn` | 3 | 0 | O01 `R2Z5V4R` | [D57](03-language.md#d57) | - |
| L20 `N1TZ5F3` | Rewrite the pages on rules and packs from the decisions | 5 | 0 | O01 `R2Z5V4R` | [D49](03-language.md#d49), [D51](03-language.md#d51), [D56](03-language.md#d56), [D57](03-language.md#d57), [D58](03-language.md#d58), D61 to D65 | `67ZV166`, `KB68QEB`, `XHP31H9` |
| L02 `BG2FRTQ` | GRL: one form for a rule, read by a new reader beside the old one | 8 | 1 | O01 `R2Z5V4R` | [D49](03-language.md#d49), D15, D17 | `30DCPAM`, `6XC3ENS`, `CEQCNSF`, `R2YW0RN`, `WGDSH79` |
| L04 `B9QNN5K` | GRL: one list of words, with supplier, age and changes | 8 | 1 | L22 `WD6A4FA` | [D51](03-language.md#d51), D13 | `53R1R5B`, `MKPGQP2`, `YMH3XW7` |
| L05 `WWVA11M` | Numbers of new rules come from a command, not from a ticket | 2 | 1 | O01 `R2Z5V4R` | [D51](03-language.md#d51) | - |
| L22 `WD6A4FA` | GRL: every shipped rule file in the one form; the old reader goes | 5 | 1 | L02 `BG2FRTQ` | [D49](03-language.md#d49) | `G6YQBDT` |
| L03 `BEFMYXZ` | GRL: missing equals nothing, unreadable is Unresolved and names the place | 5 | 2 | L28 `09TZS3N` | [D50](03-language.md#d50) | - |
| L06 `FQA655T` | A rule that guesses says `hint` and stops nothing | 5 | 2 | L07 `YBCD8HT`, L08 `KZ89MH0` | [D54](03-language.md#d54) | - |
| L07 `YBCD8HT` | GRL: `Entry`, every place where somebody outside can start our code | 8 | 2 | L04 `B9QNN5K`, `ZTYHK91` | [D52](03-language.md#d52), D32 | `G2X6W6B` |
| L08 `KZ89MH0` | GRL: `Effect`, a library call that does something outside | 8 | 2 | L28 `09TZS3N` | [D52](03-language.md#d52), [D53](03-language.md#d53) | - |
| L12 `5B25CD6` | A project's rules run once, in the program that knows their words | 5 | 2 | L14 `5D7YEEB` | [D56](03-language.md#d56) | `GK2C4T9`, `GM92SVF` |
| L13 `7R880N0` | One place to set a rule: `[rules.ID]` | 5 | 2 | L12 `5B25CD6`, F46 `2GE981V` | [D56](03-language.md#d56) | `W3A8EBX` |
| L14 `5D7YEEB` | Packs: one loader, the name in front of everything, one switch, one pin | 8 | 2 | L01 `0P75YPW`, L04 `B9QNN5K` | [D57](03-language.md#d57) | `2439BMN`, `FRFVJVQ`, `W1YKCKD` |
| L25 `EF314ME` | Each rule says what it does when it cannot judge: it stops, it is owed, or it is counted | 8 | 2 | L22 `WD6A4FA`, F22 `VMJ8Y1K`, F46 `2GE981V` | [D65](03-language.md#d65) | `B3XPXBG`, `DKF9N8K` |
| L26 `WCA7JE9` | An exception for something undecided names the cause and the number of places | 3 | 2 | L25 `EF314ME` | [D65](03-language.md#d65), [FL22](04-frob.md#fl22) | `ZQR3MCD` |
| L28 `09TZS3N` | GRL: the full name of a call, also through an alias, a typed variable and a factory | 8 | 2 | L04 `B9QNN5K` | [D50](03-language.md#d50), [D52](03-language.md#d52) | `GX02TY9` |
| R01 `3YWG79Y` | A shipped rule names its source, or it does not load (PACK011) | 3 | 2 | L14 `5D7YEEB`, F29 `JNJ6GVN` | [D64](03-language.md#d64) | `W4H2Z2Y` |
| L09 `CGZAPZP` | GRL: where a result goes (`feeds`), keys of more files, and what runs after an error | 5 | 3 | L07 `YBCD8HT`, L08 `KZ89MH0` | [D52](03-language.md#d52) | `BJ4HZK1`, `EMT1JYG`, `MATNJYX`, `NH163QX`, `Z45GAQ9` |
| L10 `DTYVWEB` | Stores, caches and queues: the client library says which product it is | 5 | 3 | L08 `KZ89MH0`, `0AWK372` | [D53](03-language.md#d53) | `3PFA95C`, `AZ2MT42`, `M0AG6FT`, `P0BQRA2`, `V9E6M2A`, `Z8MCJZ9` |
| L11 `7NY6AGA` | The tool finds who checks at the door | 5 | 3 | L07 `YBCD8HT`, L08 `KZ89MH0`, `7B3K1PX`, `224BNT8`, `S33HS5R` | [D55](03-language.md#d55) | `X8NGY6Z` |
| L15 `YC4DKB4` | `grimble pack update`, and one copy of every shipped pack | 5 | 3 | L14 `5D7YEEB` | [D57](03-language.md#d57) | `9SMH9AS` |
| L16 `EZQBTT7` | No levels for effects: what is normal here stands in one `policy` | 3 | 3 | L14 `5D7YEEB` | [D58](03-language.md#d58) | - |
| L17 `YWJN5RY` | One reader for SQL in code; sqlfluff and squawk for `.sql` files | 5 | 3 | L08 `KZ89MH0`, F07 `G9GAAN5`, L07 `YBCD8HT` | [D59](03-language.md#d59) | `4V8BH51`, `6M7AGD4`, `8ATR031`, `Q6B9F49`, `S85YXVC` |
| L21 `1XEQP1F` | Which guessing rules are good enough to report: 40 places by lot | 3 | 3 | L06 `FQA655T` | [D54](03-language.md#d54) | - |
| L27 `N52KMQ0` | Who may use which package, and where a function has to stand: two tables | 5 | 3 | L13 `7R880N0`, L08 `KZ89MH0`, F21 `FC7Y93F` | [D56](03-language.md#d56) | - |
| R02 `P8DVYRX` | Sources for the 66 rule files that ship | 5 | 3 | R01 `3YWG79Y`, L15 `YC4DKB4` | [D64](03-language.md#d64) | - |
| R03 `XTKWJCC` | A later migration that drops the constraint breaks the link (VMOD024) | 2 | 3 | L17 `YWJN5RY`, `S33HS5R` | [D59](03-language.md#d59) | - |
| R04 `JHWJZMZ` | clang-tidy as a shipped tool, with a use after free as its planted mistake | 2 | 3 | F07 `G9GAAN5` | [D54](03-language.md#d54) | - |
| L18 `GGB94G1` | Laws: countries and four facts in the config, duties as rows, a report that never says "compliant" | 8 | 4 | L07 `YBCD8HT`, L14 `5D7YEEB`, F45 `RGEMTAR` | [D60](03-language.md#d60) | `B0QHQEG`, `PP5A0CS` |
| L19 `615ND82` | crunk: what the laws ask of a screen | 5 | 4 | L18 `GGB94G1`, C10 `7RB8AAE` | [D60](03-language.md#d60), [CK9](01-crunk.md#ck9) | `9WT0FJ7` |
| L23 `FCSX8XS` | `status --view law`: what the laws ask and where it stands, without the word "compliant" | 3 | 4 | L18 `GGB94G1` | [D60](03-language.md#d60) | - |
| L24 `BG9JG8Y` | The effects of this repository that nobody had allowed get their permission | 5 | 4 | L16 `EZQBTT7` | [D58](03-language.md#d58) | - |
| R05 `FYRX3XT` | Sources for the 374 rules that are written in Rust | 8 | 4 | R01 `3YWG79Y` | [D64](03-language.md#d64) | - |

### Tickets, landing, releases, commands

| Ticket | Title | Points | Wave | Needs | Decision | Takes over |
|---|---|---|---|---|---|---|
| F12 `C7ER33C` | One number for the form of the ledger, and a doctor that only reads | 5 | 0 | O01 `R2Z5V4R` | [FL17](04-frob.md#fl17) | `90BA848`, `BGJZZQT`, `M80FFM1` |
| F35 `A9ZTK1G` | Rewrite the pages on tickets, evidence and landing from the decisions | 5 | 0 | O01 `R2Z5V4R` | FL14 to FL18, FL27 to FL30, [FL32](04-frob.md#fl32) | - |
| F36 `CSP8WNH` | Rewrite the pages on approvals, tools and commands from the decisions | 5 | 0 | O01 `R2Z5V4R` | FL19 to FL25, [FL31](04-frob.md#fl31) | - |
| F38 `67386VG` | Nothing that a repository brings along starts before `frob trust` | 3 | 0 | O01 `R2Z5V4R` | [FL20](04-frob.md#fl20) | - |
| O01 `R2Z5V4R` | Put the plan for the open points of December 2026 into the repository | 1 | 0 | - | CK1 to CK16, D49 to D65, FL14 to FL35 | - |
| F04 `SVKN680` | Where a ticket stands is read from git and GitHub, not stored | 8 | 1 | `TTT7E5Z`, F12 `C7ER33C` | [FL15](04-frob.md#fl15) | `4M297GB`, `7PHFMX2` |
| F05 `C27RA6M` | A ticket that was opened again can be closed with its old proof | 3 | 1 | F12 `C7ER33C` | [FL15](04-frob.md#fl15) | - |
| F08 `AVBJXE0` | Approvals: one list of subjects, and a yes is a file that lands with its change | 8 | 1 | F42 `R88V2B3`, F46 `2GE981V` | [FL21](04-frob.md#fl21) | `6P66K5V` |
| F09 `A4ARQGS` | A claim is a commit that only one worktree can have made | 8 | 1 | F12 `C7ER33C` | [FL16](04-frob.md#fl16) | `M8R8J20` |
| F15 `MW164ED` | A change to the checks: stricter counts at once, looser needs a yes | 5 | 1 | F08 `AVBJXE0` | [FL19](04-frob.md#fl19) | `7YRJCN8`, `8V3EZNN`, `EFZRD12`, `Z240BGT` |
| F18 `D68TRGQ` | Old debt is `PLACE = N`, and N only goes down | 8 | 1 | F19 `533EG33`, `M3C4TJB` | [FL22](04-frob.md#fl22) | `1FVY00J`, `5XVE7XR`, `A0V64CR`, `F40S713` |
| F19 `533EG33` | Two words for "leave this": `accept` ends, `exempt` is on purpose | 5 | 1 | O01 `R2Z5V4R` | [FL22](04-frob.md#fl22), D44 | `X1JVQD0` |
| F20 `HQNBX4F` | Commands: frob's names, and what all three programs share | 8 | 1 | F09 `A4ARQGS`, F18 `D68TRGQ`, F38 `67386VG` | [FL23](04-frob.md#fl23), [CK15](01-crunk.md#ck15) | `9WP0BY9`, `XKTCQ3S` |
| F27 `614SC7T` | No planning rule can fail a check | 5 | 1 | F12 `C7ER33C` | [FL27](04-frob.md#fl27) | `S3ECPQF` |
| F31 `VPRDXWY` | `gob.sibling/2`: the one document between the programs | 5 | 1 | O01 `R2Z5V4R` | FL14 to FL28, small points 11 to 13 | `P5D84WD`, `PNNE3YY` |
| F32 `Z2Y4DFP` | The race against hand-written rules ends | 2 | 1 | O01 `R2Z5V4R` | FL14 to FL28, small point 4 | `4E3SVYY`, `NGWJJ4E`, `RR0WAK8` |
| F41 `TQ11TP4` | Commands: grimble's names | 3 | 1 | F20 `HQNBX4F` | [FL23](04-frob.md#fl23) | - |
| F42 `R88V2B3` | An approval file is named by its content; the old rows and the files nobody can read go | 5 | 1 | O01 `R2Z5V4R` | [FL21](04-frob.md#fl21) | - |
| F46 `2GE981V` | `frob.toml`: every setting has one place and says in the code which way is looser | 8 | 1 | O01 `R2Z5V4R` | [FL31](04-frob.md#fl31) | `4F0H755`, `NXAQ460` |
| F48 `RTR9H3Q` | `frob test record`: one result file says how a run ended | 5 | 1 | `R82EFWD`, `M3C4TJB`, `0P0JKSZ` | [FL30](04-frob.md#fl30), [FL28](04-frob.md#fl28) | - |
| F01 `GJKTPRV` | `release cut`: each call does the next step, and only a green run gets the tag | 8 | 2 | F43 `QT44EGV`, F20 `HQNBX4F`, F45 `RGEMTAR`, F48 `RTR9H3Q`, F04 `SVKN680` | [FL14](04-frob.md#fl14) | - |
| F02 `CBSR4E7` | Publishing copies the tested files; `main` moves last | 5 | 2 | F01 `GJKTPRV`, `RR97YFM`, F53 `94S94DM` | [FL14](04-frob.md#fl14) | - |
| F06 `E74AAYP` | `ticket split K --criterion N`: what is ready may land | 3 | 2 | F04 `SVKN680`, F13 `3AJ7CTA` | [FL15](04-frob.md#fl15) | `0QJJYKA` |
| F07 `G9GAAN5` | Tools: the lock file says which version, and a planted mistake shows that we understand the answer | 8 | 2 | F15 `MW164ED` | [FL20](04-frob.md#fl20) | - |
| F10 `VXG6BM5` | `frob sync` fetches and sends everything; `ticket release` gives a ticket back | 5 | 2 | F09 `A4ARQGS`, F11 `1PJ77XK`, F04 `SVKN680`, F05 `C27RA6M`, F46 `2GE981V` | [FL16](04-frob.md#fl16), [FL23](04-frob.md#fl23) | - |
| F11 `1PJ77XK` | The ledger never holds a conflict: unsent commands are carried out again | 8 | 2 | F12 `C7ER33C` | [FL17](04-frob.md#fl17) | `NQX43GT` |
| F13 `3AJ7CTA` | A criterion is named by its words, and to take one away needs a yes | 5 | 2 | F11 `1PJ77XK`, F45 `RGEMTAR` | [FL17](04-frob.md#fl17) | - |
| F16 `CTBW2QM` | `[generated.NAME]`: which command writes which files | 5 | 2 | `M3C4TJB`, F07 `G9GAAN5` | [FL20](04-frob.md#fl20), FL11 | `6FV77F5`, `MPGA3CB`, `SD0M99M` |
| F17 `J05P4X4` | Looks stand in `frob.acks` until they have landed; `frob.lock` keeps the pins of packs | 5 | 2 | F08 `AVBJXE0` | [FL21](04-frob.md#fl21) | - |
| F21 `FC7Y93F` | One `explain`, and `symbol show` | 5 | 2 | F20 `HQNBX4F` | [FL23](04-frob.md#fl23), [FL24](04-frob.md#fl24) | - |
| F22 `VMJ8Y1K` | Every command ends with the same last line | 5 | 2 | F20 `HQNBX4F` | [FL24](04-frob.md#fl24) | `7VYS0DH` |
| F24 `79JRKBW` | `ticket import FILE`: many changes at once, all or nothing | 3 | 2 | F12 `C7ER33C` | [FL24](04-frob.md#fl24) | - |
| F25 `7AXYM4K` | How far a repository goes along: a number that `check` holds it to | 5 | 2 | F15 `MW164ED`, F43 `QT44EGV` | [FL25](04-frob.md#fl25) | - |
| F28 `G6NPQ56` | `frob next` and `status --view work`: one order, one meaning of "can start" | 5 | 2 | F04 `SVKN680`, F27 `614SC7T` | [FL27](04-frob.md#fl27) | - |
| F29 `JNJ6GVN` | A test run proves something only when its lists are complete | 8 | 2 | F54 `DC6EE48`, `YM52KS9`, F10 `VXG6BM5`, F45 `RGEMTAR` | [FL28](04-frob.md#fl28) | `3A1W4FQ`, `53BEMST` |
| F33 `DR265C4` | A test for code that does not exist yet | 2 | 2 | O01 `R2Z5V4R` | FL14 to FL28, small point 7 | `5J61JYM` |
| F34 `19AG1K6` | A rule cannot be silenced by a comment line | 2 | 2 | L22 `WD6A4FA` | FL14 to FL28, small point 5 | - |
| F37 `6F25WV2` | The files of a ticket are read from git; SCOPE001 goes | 3 | 2 | F09 `A4ARQGS` | [FL16](04-frob.md#fl16) | `68CKM5V` |
| F39 `ETW1G9M` | Which tests came with a ticket is read from git, and that closes it | 8 | 2 | F13 `3AJ7CTA`, F29 `JNJ6GVN` | [FL29](04-frob.md#fl29) | `5H5DB7Q`, `5NY91XN`, `BZC52PK`, `C707FRF`, `XYNJEZ7` |
| F40 `EW7FRMM` | A test that ran on no system is gone, and the ticket that switched it off stays open | 3 | 2 | F29 `JNJ6GVN` | [FL29](04-frob.md#fl29) | `DP3S737` |
| F43 `QT44EGV` | One run on `release/X.Y` tests, builds and starts everything that will be published | 5 | 2 | `R82EFWD` | [FL14](04-frob.md#fl14) | - |
| F44 `G70TPM9` | `milestone update` and `drop`, and an epic moves to another version with a reason | 2 | 2 | F27 `614SC7T` | [FL27](04-frob.md#fl27) | - |
| F45 `RGEMTAR` | A no, and every answer about a ticket, a page, a law or a release, is an event in the ledger | 5 | 2 | F08 `AVBJXE0`, F12 `C7ER33C` | [FL21](04-frob.md#fl21) | - |
| F47 `AMTS5B7` | Coverage is asked for at a release, and only where a number stands | 3 | 2 | F46 `2GE981V`, `R82EFWD` | [FL30](04-frob.md#fl30), [D65](03-language.md#d65) | `6F4HC02` |
| F49 `44V7XH8` | A red run: who repairs, what counts as a repair, and when the change is taken back | 5 | 2 | `ZWS7PY0`, `Y418002`, F04 `SVKN680` | [FL30](04-frob.md#fl30), FL7 | `V2F3AGK` |
| F50 `A88AEVY` | Landing in other repositories: without workflows, without GitHub, or where nobody may push | 3 | 2 | `TTT7E5Z`, F56 `DD1WMSJ` | [FL30](04-frob.md#fl30), [FL25](04-frob.md#fl25) | - |
| F51 `VQG5ZXM` | The settings of one computer stand outside of the repository | 2 | 2 | F46 `2GE981V` | [FL31](04-frob.md#fl31) | - |
| F52 `RRYJXZ6` | What is left over of a ticket that has landed | 2 | 2 | F10 `VXG6BM5` | [FL16](04-frob.md#fl16) | - |
| F53 `94S94DM` | A line for users is asked for when the change shows that they can notice it | 5 | 2 | F46 `2GE981V`, `TTT7E5Z`, F04 `SVKN680`, F27 `614SC7T` | [FL32](04-frob.md#fl32) | - |
| F54 `DC6EE48` | `frob test fetch` gets the lists of a run by itself, all parts of them, and the shots | 3 | 2 | `A9JS95F`, F56 `DD1WMSJ` | [FL28](04-frob.md#fl28), [CK10](01-crunk.md#ck10) | - |
| F56 `DD1WMSJ` | The workflows end with the one file that says how the run went | 3 | 2 | F48 `RTR9H3Q`, F46 `2GE981V` | [FL30](04-frob.md#fl30), [FL28](04-frob.md#fl28) | - |
| F57 `TWAA8BX` | `frob_version`: one exact version judges, at home any version runs | 5 | 2 | F48 `RTR9H3Q`, F15 `MW164ED` | [FL33](04-frob.md#fl33) | - |
| F58 `JK6VS88` | One settings file, at the top of the repository (CFG003) | 5 | 2 | L13 `7R880N0` | [FL34](04-frob.md#fl34) | - |
| F03 `KB1SDTD` | A patch release is made of tickets that carry `release:X.Y.Z` | 3 | 3 | F02 `CBSR4E7` | [FL14](04-frob.md#fl14) | - |
| F14 `HEETH8G` | The mirror writes issues and reads two things back: title and summary | 5 | 3 | F10 `VXG6BM5` | [FL18](04-frob.md#fl18) | `DSJ5F79` |
| F23 `9VB48QF` | A proposal is applied by its name: `--apply-plan ID` | 3 | 3 | F22 `VMJ8Y1K` | [FL24](04-frob.md#fl24) | - |
| F26 `33F4FG3` | `ticket plan`: one ticket for each thing the model still owes | 8 | 3 | F23 `9VB48QF`, `01MANDE06G845K2P44V9EDE64N`, `0AWK372`, `F27YVDP`, `7B3K1PX`, `224BNT8` | [FL26](04-frob.md#fl26) | `8GVH66V`, `GXQTWXH` |
| F30 `VAGHTAV` | `status --view quality`: which tickets broke the full run, and which a bug names as its cause | 3 | 3 | F29 `JNJ6GVN`, `ZWS7PY0` | [FL28](04-frob.md#fl28) | `GEP7VM1` |
| F55 `JXJ3HB1` | The slow lane tries old proofs again, and one that does not hold opens its ticket | 3 | 3 | F29 `JNJ6GVN`, `G6771V5` | [FL28](04-frob.md#fl28) | - |
| F59 `MQQNTEF` | A hole that nobody may see yet: repaired in a private copy, `release cut V --from PLACE` | 5 | 4 | F02 `CBSR4E7` | [FL35](04-frob.md#fl35) | - |

### Existing tickets that take over others

| Ticket | Title | Takes over |
|---|---|---|
| `1DR1HHS` | cycle list and cycle assign read every cycle event file with its own git lookup, twice per verb | `Q7KZZT6` |
| `3CG90M7` | Receiver typing precision debt: remaining unresolved-edge env.read accepts on node crunk | `PMMB8PC` |
| `3YQ4DRA` | README and quickstart list everything `frob init` writes | `GW7PKGJ` |
| `4FA4PC8` | Docs batch: dates, crunk browser setup, dead links, overclaiming fragment | `TTGSYRC` |
| `4XKPXZ1` | Speed up frob check: parallelise error-flow linking and PROC002 scan | `5WMESKQ` |
| `6796F8V` | org T1: unify test layout to tests/it/main.rs per crate | `GAT7S84` |
| `7B3K1PX` | Strangers meet a `limit` | `6YTWET9` |
| `7NNQ0GC` | The test on the end of a scenario comes in where its first step comes in | `84P9467`, `KW1JD5F` |
| `7R6ZJDE` | Resolve callees in cargo-fuzz targets so the ffi unresolved-edge accept on crunk_toml.rs can be deleted | `P05K2EE` |
| `7Z3BNBX` | A function value belongs to the node that wrote it | `HH3WNMF` |
| `8R96SGE` | grimble-bind: PLAN006 counts arm-consumed pairs (subjects_examined 0) | `J2N5090` |
| `GNZ9G03` | Add shared repo-fixture command helper to gob-testsupport | `EVTXSRY` |
| `GZ1F15P` | The label moves from the flow to the contract, and a field may have its own | `2EAXR0A` |
| `HGEKVVD` | frob check burndown: fix the 76 errors that block CI on experimental (run 50139030371) | `KFW0FJ8` |
| `HGGY94N` | grimble explain makes effective authority readable | `9GFT0VX` |
| `HWZXYC7` | Fast lands: quick checks before landing, all tests after it in batches; red has an owner, a deadline and a limit | `N7PFN4Q` |
| `MARXY0C` | Page: one build folder per worktree, or old test programs run | `47VQGQE` |
| `N0YNJ7H` | Pack rows for images and runbooks | `SHM3Q68`, `TTQYWR4` |
| `N4YHAN3` | Structural tests run as a group of their own | `HJB23XZ` |
| `NY6546T` | One sum for time: every `within` the user waits for | `9D3NAYY` |
| `PW11PWV` | Pinned checker: a green full run saves the self-check program and its cache | `D3P5ENJ`, `Y2BMZGN` |
| `Q9AET8E` | One missing runner (pytest) aborts the whole frob test; no per-framework skip, and --dry-run does not preflight runners | `S6KHXYZ` |
| `R67PVHD` | Remove the forms nobody uses | `JENQFNB` |
| `RBWCFS7` | After silence, ask before you undo: exact rules for PLAN060, PLAN061, PLAN062 | `NM42NAB` |
| `S24T511` | A rule about `File` sees every tracked file, also in `public/` | `4RBRQHB` |
| `SEY4N5D` | grimble-arch: DEAD001 treats Unknown-status edges with a target as May | `Z4ECHME` |
| `ST0KS1S` | A piece of a schema file can be a `shape`: OpenAPI first, then protobuf | `73E4B3S` |
| `TTT7E5Z` | `frob land` remembers nothing: each call looks, takes the next step and returns | `5TV4PKB`, `BGVDVTD`, `BW6A58W`, `GXBA9WG`, `K6C7GRP`, `PE1ZYMW`, `T59TP30` |
| `TTZWGSZ` | Clearer words in one change set, each old word answered with the new one | `FPERYX5` |
| `WCDWA64` | grimble shell: find -exec rm and python3 -c are not reported as fs.write or process.spawn | `WBY8WZP` |
| `XNSAJAT` | language v3 slice docs: Docs for language v3: LANGUAGE page, grammar EBNF delta, tutorial pages and generated references updated | `8PDCWHE` |
| `XQQ2X31` | Doors: `offers ATOM via U` once, `may ATOM via U` at each caller | `C4K8FA6`, `GM7XVER`, `MR40VBB` |
| `Y0Y36YX` | touched-set test selection misses tests that fake a changed function signature | `VZBDJTE` |
| `Y418002` | Untested limit, and a status that says landed, tested and red | `1FP0W7M`, `RF2CFQZ`, `YVJVKGA` |
| `YHZ568C` | What code does in a browser needs a permission: `storage`, `page.listen`, `frame.allow` | `0MVPEG2`, `HGGVNZ8` |
| `Z8NT3D4` | land lock takeover replaces the lock file after the grace even when a different holder now owns it | `6RY4M0Q` |
| `ZFPG874` | A database in a file is a file: `fs.read` and `fs.write` on its path | `CP330EE`, `G0ADCGG` |

### By decision

New tickets first, then existing ones whose text or note names the decision.

| Decision | New | Existing |
|---|---|---|
| [CK1](01-crunk.md#ck1) | C26 `EETW9ET`, C07 `3F7RBQJ`, C17 `A2EVEBQ`, C27 `0HNEAVT` | `87NBWGN`, `S9QMR7K` |
| [CK2](01-crunk.md#ck2) | C26 `EETW9ET`, C07 `3F7RBQJ`, C09 `V12GDGP`, C10 `7RB8AAE`, C11 `VAJA1F5` | `01M7ETKAPM2000N80NA0W5NAM5`, `P28FR5V`, `R2C2421`, `S9QMR7K`, `TRNE065` |
| [CK3](01-crunk.md#ck3) | C26 `EETW9ET`, C12 `5CKDD3F` | - |
| [CK4](01-crunk.md#ck4) | C26 `EETW9ET`, C06 `B70KN13`, C13 `Q1356VD` | - |
| [CK5](01-crunk.md#ck5) | C26 `EETW9ET`, C01 `YEFSNYC`, C02 `4QSVN62`, C03 `70AFY9M`, C07 `3F7RBQJ`, C08 `853Y3EQ`, C31 `KDXNHWV` | `G46XB70` |
| [CK6](01-crunk.md#ck6) | C26 `EETW9ET`, C04 `YAM0YXR`, C27 `0HNEAVT` | `01M7ETKAPM2000N80NA0W5NAM5`, `R2C2421`, `Y84J9PT` |
| [CK7](01-crunk.md#ck7) | C26 `EETW9ET`, C05 `J9EP0HC` | `S9QMR7K` |
| [CK8](01-crunk.md#ck8) | C26 `EETW9ET`, C04 `YAM0YXR`, C14 `36ESK9K` | `CQB4PRH` |
| [CK9](01-crunk.md#ck9) | C26 `EETW9ET`, C18 `AC37SN4`, C28 `FJTQMBH`, C29 `5JJ0HS9`, C19 `TT8H9ZD`, L19 `615ND82`, C21 `2NJJ9RN`, C20 `XS0PBK4` | `279BWA9`, `8TTVV88`, `N134SE7`, `SSFY6KD`, `VZRVR0A`, `WE914SW`, `Y84J9PT` |
| [CK10](01-crunk.md#ck10) | C26 `EETW9ET`, F54 `DC6EE48`, C21 `2NJJ9RN`, C30 `VDNQY6D` | `A9JS95F` |
| [CK11](01-crunk.md#ck11) | C26 `EETW9ET`, C22 `8XNR91G` | `CTG18WY` |
| [CK12](01-crunk.md#ck12) | C26 `EETW9ET` | - |
| [CK13](01-crunk.md#ck13) | C26 `EETW9ET`, C23 `TB9KYPH` | - |
| [CK14](01-crunk.md#ck14) | C26 `EETW9ET`, C24 `D8DC773` | `01M7ETKAPM2000N80NA0W5NAM5` |
| [CK15](01-crunk.md#ck15) | C26 `EETW9ET`, F20 `HQNBX4F`, C16 `0CPH1WX`, C25 `CPFSV1Y`, C27 `0HNEAVT` | `4FA4PC8`, `87NBWGN`, `AYA6294`, `D6Q1A36`, `EH2QNMQ`, `FMD56N7`, `HFD9PDF`, `P28FR5V`, `RZ38RBF`, `SMYHYYC`, `TRNE065` |
| [CK16](01-crunk.md#ck16) | C26 `EETW9ET`, C08 `853Y3EQ`, C15 `0NJDCMP`, C29 `5JJ0HS9`, C10 `7RB8AAE`, C19 `TT8H9ZD` | `4FA4PC8`, `TEARA6H`, `WE914SW` |
| [D49](03-language.md#d49) | L20 `N1TZ5F3`, L02 `BG2FRTQ`, L22 `WD6A4FA` | `29SBPRD`, `3DA91F7`, `65VJBP7`, `6N5T3SV`, `77PDYGS`, `87NBWGN`, `AA91V7Z`, `AF89CA1`, `B7EJ1YK`, `CXPEYKD`, `GNDF5YN`, `QAB910Z`, `QS5SN3E`, `RFX8DJX`, `VW9HXGT`, `YT6XYAK` |
| [D50](03-language.md#d50) | L28 `09TZS3N`, L03 `BEFMYXZ` | `ZHB0RTE` |
| [D51](03-language.md#d51) | L20 `N1TZ5F3`, L05 `WWVA11M`, L04 `B9QNN5K` | `02R275A`, `09CJ83S`, `1YB26XK`, `369JNE8`, `3V0WSN0`, `3VM7F8C`, `3XK4H4V`, `5KR8FTB`, `6N5T3SV`, `870VBCF`, `8D47X8P`, `9FRPGDP`, `AKFGNHT`, `AMFY9DS`, `B7EJ1YK`, `BAJ16FR`, `D71CSNJ`, `DPXBMZ7`, `FFVW7WX`, `FWRW85A`, `JBEEJ2B`, `M0XQY5G`, `P89AFAT`, `SW6V62Y`, `XYTGV57`, `Y5YVZ5R`, `YQ3KQSF`, `ZZZPVWP` |
| [D52](03-language.md#d52) | L07 `YBCD8HT`, L28 `09TZS3N`, L08 `KZ89MH0`, L09 `CGZAPZP` | `02R275A`, `09CJ83S`, `0S9ZR42`, `1YB26XK`, `2Y6QSSP`, `369JNE8`, `3YDZ31V`, `48V59XB`, `7EKCR7M`, `7GQ564A`, `7MM2FDD`, `7RY1H0E`, `870VBCF`, `8Z79R41`, `9C8YK7E`, `9FRPGDP`, `AKFGNHT`, `AMFY9DS`, `BRG0VTQ`, `BZ8MG5A`, `CEDTR4B`, `CM1RZAG`, `D71CSNJ`, `DPXBMZ7`, `EWSM4J3`, `J4YX5HQ`, `J8GK72B`, `NR2Z71N`, `P0BC04T`, `R17789X`, `REPG8H8`, `RFX8DJX`, `RJG2NEW`, `SQETY9D`, `SRJKZF4`, `TAY990V`, `VPYYSEE`, `W1SG606`, `XHWWXMS`, `Y5YVZ5R`, `YQ3KQSF`, `ZFPG874`, `ZHB0RTE`, `ZJAD3XB`, `ZTYHK91`, `ZZZPVWP` |
| [D53](03-language.md#d53) | L08 `KZ89MH0`, L10 `DTYVWEB` | `09CJ83S`, `369JNE8`, `3VM7F8C`, `77ZBPRY`, `7BA7S5E`, `8VGNKVM`, `BZ8MG5A`, `D8XJEC0`, `DV558BD`, `E7QEN3V`, `FFP9JWP`, `JBEEJ2B`, `NR2Z71N`, `P89AFAT`, `RBWCFS7`, `RJNCGVN`, `SQETY9D`, `SW6V62Y`, `XYTGV57`, `ZFPG874` |
| [D54](03-language.md#d54) | L06 `FQA655T`, L21 `1XEQP1F`, R04 `JHWJZMZ` | `02R275A`, `0VJVA3Z`, `24CQJDM`, `279BWA9`, `286S0S8`, `2DNK5B5`, `2Y6QSSP`, `3V0WSN0`, `3VM7F8C`, `3XK4H4V`, `3YY9BWD`, `56GWTD8`, `65VJBP7`, `6KZVN3F`, `7RY1H0E`, `870VBCF`, `8D47X8P`, `8VQ159Z`, `94C8N2T`, `99361HW`, `9B2HFXM`, `9YGXSVN`, `BA6CSGY`, `FFVW7WX`, `FWRW85A`, `J8GK72B`, `JBEEJ2B`, `JFZK3SW`, `KZ089FY`, `MTBE4QF`, `N134SE7`, `N9B6EES`, `NWTZF5F`, `RFX8DJX`, `SF024AX`, `SRJKZF4`, `TAY990V`, `VDX2WPZ`, `VPYYSEE`, `WP90GAR`, `WPV35JV`, `ZZZPVWP` |
| [D55](03-language.md#d55) | L11 `7NY6AGA` | `8VQ159Z`, `BRG0VTQ`, `P0BC04T` |
| [D56](03-language.md#d56) | L20 `N1TZ5F3`, L12 `5B25CD6`, L13 `7R880N0`, L27 `N52KMQ0` | `0BTGRT5`, `0KWVKBA`, `2VRWKQH`, `312PN61`, `3DXT5FD`, `56GWTD8`, `6N5T3SV`, `01M48NKS4C0ZDYQCADX7WRK7XC`, `AP3170W`, `B7EJ1YK`, `CMXMFCY`, `K9MYF4Z`, `MTBE4QF`, `NWTZF5F`, `S24T511`, `VD1HRXM` |
| [D57](03-language.md#d57) | L01 `0P75YPW`, L20 `N1TZ5F3`, L14 `5D7YEEB`, L15 `YC4DKB4` | `0S9ZR42`, `126XSWA`, `1YX7CBQ`, `29SBPRD`, `369JNE8`, `3NMT0GQ`, `3XK4H4V`, `3YDZ31V`, `5E0V6W3`, `5QC7VMG`, `72AWMZQ`, `77ZBPRY`, `7GQ564A`, `7RY1H0E`, `870VBCF`, `87NBWGN`, `8VQ159Z`, `9FRPGDP`, `AKFGNHT`, `AMFY9DS`, `BAJ16FR`, `D71CSNJ`, `DG9GPXK`, `DNPJWV6`, `DPXBMZ7`, `FFP9JWP`, `FWRW85A`, `GJVPDC0`, `J8GK72B`, `JJEG95V`, `N0YNJ7H`, `N134SE7`, `REPG8H8`, `RGQ353T`, `RX4A5NZ`, `SRJKZF4`, `W1SG606`, `WR4MGKG`, `XYTGV57`, `Y5YVZ5R`, `YQ3KQSF`, `YTBSVVT`, `Z9D8SR7` |
| [D58](03-language.md#d58) | L20 `N1TZ5F3`, L16 `EZQBTT7`, L24 `BG9JG8Y` | `29SBPRD`, `77PDYGS`, `AHSEB1X`, `BA6CSGY`, `DWSEJYE`, `HGGY94N`, `K1HB2RC`, `WY2V5CG` |
| [D59](03-language.md#d59) | L17 `YWJN5RY`, R03 `XTKWJCC` | `3YDZ31V`, `5KR8FTB`, `7RY1H0E`, `J8GK72B`, `N0YNJ7H`, `P0BC04T`, `R17789X`, `SQETY9D`, `SW6V62Y` |
| [D60](03-language.md#d60) | L18 `GGB94G1`, L19 `615ND82`, L23 `FCSX8XS` | `3DA91F7`, `87NBWGN`, `AF89CA1`, `CXPEYKD`, `N134SE7`, `QS5SN3E`, `RGQ353T` |
| [D61](03-language.md#d61) | L20 `N1TZ5F3` | `69NG6SN`, `EXZKF1W`, `N8GG3Y7`, `WCNZEQ6` |
| [D62](03-language.md#d62) | L20 `N1TZ5F3` | `3PHH2JG`, `48V59XB`, `8VGYP6H`, `FT77QEN`, `QAB910Z` |
| [D63](03-language.md#d63) | L20 `N1TZ5F3` | `EWYEFHB`, `TYS3JE4`, `ZFPG874` |
| [D64](03-language.md#d64) | L20 `N1TZ5F3`, R01 `3YWG79Y`, R02 `P8DVYRX`, R05 `FYRX3XT` | `0BTGRT5`, `869CJC2`, `D71CSNJ`, `MA4YZGM` |
| [D65](03-language.md#d65) | L20 `N1TZ5F3`, F47 `AMTS5B7`, L25 `EF314ME`, L26 `WCA7JE9` | `3YY9BWD`, `56GWTD8`, `9YGXSVN`, `9ZVPK66`, `MA4YZGM`, `MJG5PAQ`, `NAJB2Q5`, `VDX2WPZ` |
| [FL14](04-frob.md#fl14) | F35 `A9ZTK1G`, F43 `QT44EGV`, F01 `GJKTPRV`, F02 `CBSR4E7`, F03 `KB1SDTD` | `0V1YTEE`, `5ZZ33Y0`, `7T6EKPJ`, `87NBWGN`, `G4AHG0P`, `G6771V5`, `HFD9PDF`, `JYT31ND`, `P2QNP8T`, `Q9AET8E`, `QF151ZN`, `SN84YNK` |
| [FL15](04-frob.md#fl15) | F35 `A9ZTK1G`, F04 `SVKN680`, F05 `C27RA6M`, F06 `E74AAYP` | `0SFGQ33`, `4J8S97V`, `79RCDVV`, `891NPH1`, `9ZA9G93`, `AYTWBET`, `CTG18WY`, `F27YVDP`, `M3C4TJB`, `R82EFWD`, `TTT7E5Z` |
| [FL16](04-frob.md#fl16) | F35 `A9ZTK1G`, F09 `A4ARQGS`, F10 `VXG6BM5`, F37 `6F25WV2`, F52 `RRYJXZ6` | `4G8M1BZ`, `4KRT5SF`, `4XQYEP4`, `8G38618`, `C5F8954`, `DW0WFH0`, `DXEV3C6`, `JD80VSS`, `JK7VMHS`, `KE06YDW`, `KY6FVVZ`, `RR15A7Z`, `TTT7E5Z`, `XX5CGS3` |
| [FL17](04-frob.md#fl17) | F12 `C7ER33C`, F35 `A9ZTK1G`, F11 `1PJ77XK`, F13 `3AJ7CTA` | `3YQ4DRA`, `70A6DN3`, `ESD8FAR`, `HNZNW45` |
| [FL18](04-frob.md#fl18) | F35 `A9ZTK1G`, F14 `HEETH8G` | `1J6PKS1`, `72AWMZQ`, `D08W4A6`, `DEPMD5N`, `F58PM80`, `FAEP0MK`, `P7WC0WS`, `SB05K03`, `TDGNRJB` |
| [FL19](04-frob.md#fl19) | F36 `CSP8WNH`, F15 `MW164ED` | `0VJVA3Z`, `96J8B58`, `AB08HB0`, `HNZNW45`, `ZYX1J76` |
| [FL20](04-frob.md#fl20) | F36 `CSP8WNH`, F38 `67386VG`, F07 `G9GAAN5`, F16 `CTBW2QM` | `16QRTD6`, `3DXT5FD`, `41E29JC`, `4ZQPV00`, `72AWMZQ`, `DHZ6KRV`, `JMDMEKV`, `W7RCVSM`, `Z2AVC7A` |
| [FL21](04-frob.md#fl21) | F36 `CSP8WNH`, F42 `R88V2B3`, F08 `AVBJXE0`, F17 `J05P4X4`, F45 `RGEMTAR`, C30 `VDNQY6D` | `0VJVA3Z`, `2NCBBZ7`, `5QC7VMG`, `96J8B58`, `DW0WFH0`, `DXEV3C6`, `EXZKF1W`, `F27YVDP`, `FZAY2B0`, `G46XB70`, `G86D4QQ`, `H4C0KCZ`, `HAW6R9X`, `K1HB2RC`, `N4FDCEP`, `N7SW2D4`, `N8GG3Y7`, `PNPKR4S`, `QQE737S`, `RHMFJ00`, `TMEBGBG`, `TT49G9Z`, `WXXXZNA` |
| [FL22](04-frob.md#fl22) | F36 `CSP8WNH`, F19 `533EG33`, F18 `D68TRGQ`, L26 `WCA7JE9` | `09Y1FZ4`, `0KWVKBA`, `0VJVA3Z`, `3QWZ838`, `4A2NCW7`, `5QC7VMG`, `01M48NKS4C0ZDYQCADX7WRK7XC`, `869CJC2`, `A3PQ5F4`, `ARP70E1`, `B8YH8ND`, `BA6CSGY`, `BSGQXJJ`, `CSV46FG`, `D2KJ3PP`, `F18KDVY`, `F5DFKHP`, `GS46EFY`, `H4C0KCZ`, `KZ089FY`, `MTBE4QF`, `P2H17KX`, `PCWD8CE`, `PNPKR4S`, `R2B1VQR`, `R67PVHD`, `SJGQYW5`, `SPGBHET`, `TMEBGBG`, `V3JTXJE`, `WR4MGKG`, `X0QQ0NM`, `XFXTYZR`, `Y27W0D5` |
| [FL23](04-frob.md#fl23) | F36 `CSP8WNH`, F20 `HQNBX4F`, F41 `TQ11TP4`, F10 `VXG6BM5`, F21 `FC7Y93F` | `15CXZP8`, `1A0YE0J`, `1M0ZSQR`, `2NCBBZ7`, `312PN61`, `32TY40F`, `36H5XDH`, `3YQ4DRA`, `4A2NCW7`, `4FA4PC8`, `4G8M1BZ`, `4ZPCDW2`, `4ZQPV00`, `5SDC9K4`, `6RTJF7J`, `7TKNCJK`, `87NBWGN`, `87S71NW`, `894ZQM6`, `9GDNX2C`, `9WVJV9T`, `A9JS95F`, `AA91V7Z`, `AB08HB0`, `ARP70E1`, `ATZRGJB`, `BPGSTTY`, `BVD1ERV`, `D6Q1A36`, `DEPMD5N`, `EK3NHXE`, `F811C40`, `G4AHG0P`, `G86D4QQ`, `GD3T68Q`, `GDFXDR4`, `GS46EFY`, `GSF7KHT`, `JD80VSS`, `JK7VMHS`, `KY6FVVZ`, `M8QMZ57`, `P2H17KX`, `PA62F5F`, `PNPKR4S`, `QHY4VG1`, `RHMFJ00`, `SMYHYYC`, `TY5XYRE`, `V6DQ3SW`, `WN033XT`, `WR4MGKG`, `WY2V5CG`, `XR1T9B7`, `ZQ0BD9E`, `ZYX1J76` |
| [FL24](04-frob.md#fl24) | F36 `CSP8WNH`, F21 `FC7Y93F`, F22 `VMJ8Y1K`, F24 `79JRKBW`, F23 `9VB48QF` | `6H9G3DT`, `6RTJF7J`, `87S71NW`, `8VGYP6H`, `D6Q1A36`, `EK3NHXE`, `RG9GJ8B`, `WPV35JV`, `XN14A1R` |
| [FL25](04-frob.md#fl25) | F36 `CSP8WNH`, F25 `7AXYM4K`, F50 `A88AEVY` | `3YQ4DRA`, `41E29JC`, `4ZQPV00`, `9MCPYZK`, `C3C65FD`, `MVGMRRK`, `V7BYHH7`, `W7RCVSM` |
| [FL26](04-frob.md#fl26) | F26 `33F4FG3` | `2NZA6AE`, `01MANDE06G845K2P44V9EDE64N`, `AYTWBET`, `BPGSTTY`, `FKR5TXQ`, `Y7JQN8N` |
| [FL27](04-frob.md#fl27) | F35 `A9ZTK1G`, F27 `614SC7T`, F28 `G6NPQ56`, F44 `G70TPM9` | `0BTGRT5`, `15CXZP8`, `2NZA6AE`, `32TY40F`, `3C21CRN`, `4XQYEP4`, `6F88T3M`, `891NPH1`, `ATZRGJB`, `AYA6294`, `BFYVT02`, `G2PQ9Z4`, `G6RDCM1`, `G9FBHTW`, `GSF7KHT`, `HNZNW45`, `K0Q15HB`, `K2SZ0RY`, `MTBE4QF`, `P2QNP8T`, `RRKW0TB`, `XX5CGS3`, `Y7JQN8N` |
| [FL28](04-frob.md#fl28) | F35 `A9ZTK1G`, F48 `RTR9H3Q`, F56 `DD1WMSJ`, F54 `DC6EE48`, F29 `JNJ6GVN`, F30 `VAGHTAV`, F55 `JXJ3HB1` | `0EM6VP1`, `3C21CRN`, `4GN181M`, `4J8S97V`, `79RCDVV`, `87NBWGN`, `97NWH5R`, `9XNT7VK`, `A9JS95F`, `ATZRGJB`, `CTG18WY`, `G4AHG0P`, `HFD9PDF`, `NHFBP7T`, `Q9AET8E`, `QF151ZN`, `R82EFWD`, `S720HNE`, `V6DQ3SW`, `XX5CGS3`, `YM52KS9`, `YWBF32Y`, `ZF83N2B` |
| [FL29](04-frob.md#fl29) | F35 `A9ZTK1G`, F39 `ETW1G9M`, F40 `EW7FRMM` | `35YNWMZ`, `3FM24H2`, `79RCDVV`, `9XNT7VK`, `F27YVDP`, `H4C0KCZ`, `J18C9GB`, `JD9KGJA`, `NHFBP7T`, `SJGQYW5`, `XXPKGAT`, `ZF83N2B` |
| [FL30](04-frob.md#fl30) | F35 `A9ZTK1G`, F48 `RTR9H3Q`, F47 `AMTS5B7`, F49 `44V7XH8`, F56 `DD1WMSJ`, F50 `A88AEVY` | `5ZTFEZX`, `HWZXYC7`, `R82EFWD`, `TTT7E5Z`, `W7RCVSM`, `Y418002`, `ZQ0BD9E`, `ZWS7PY0` |
| [FL31](04-frob.md#fl31) | F36 `CSP8WNH`, F46 `2GE981V`, F51 `VQG5ZXM` | `G7DR0SA`, `M3C4TJB` |
| [FL32](04-frob.md#fl32) | F35 `A9ZTK1G`, F53 `94S94DM` | - |
| [FL33](04-frob.md#fl33) | F57 `TWAA8BX` | - |
| [FL34](04-frob.md#fl34) | F58 `JK6VS88` | - |
| [FL35](04-frob.md#fl35) | F59 `MQQNTEF` | - |

## 6. The other changes

Merging and closing happens in one go, once the owner has agreed to the list. The list stands as a comment on O01, handle and reason per line. The rest is entered with the new tickets.

- **Merged:** the old ticket is linked as a duplicate and closed. Criteria that are still right were copied into the new one.
- **Closed:** each carries one sentence with the decision that answers it. `frob ticket reopen K --reason TEXT` takes it back.
- **New text and notes:** the old text stands in the history of the ticket.
- **For the owner:** see [00-START-HERE.md](00-START-HERE.md#owner).
