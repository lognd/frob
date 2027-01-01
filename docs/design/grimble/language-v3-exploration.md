# Language v3 exploration: system, actor, goal, step, scenario, impl and where evidence lives

> **Status:** draft | **Owner:** grimble | **Decisions:** section 11 open | **Audience:** contributor | **Implementation:** planned (design only, nothing built)

One purpose: play with what the planning layer can declare, answer five owner questions, and recommend one syntax. A proposal: it edits no other page and no code. Pre-v1, so every old spelling may be removed with an MDL000 that names the new one (KR 1). Abbreviations: GR [grmb-planning-grammar.md](grmb-planning-grammar.md) 11, CO [cohesion.md](cohesion.md), KR [keyword-renames.md](keyword-renames.md), SP [step-properties.md](step-properties.md), CP [code-proofs.md](code-proofs.md), ES [evidence-strength.md](evidence-strength.md), DG [design-guarantees.md](design-guarantees.md), IA [independent-approval.md](independent-approval.md), DF [debt-forms.md](debt-forms.md).

Examples: [examples/crunk-v3.grmb.draft](examples/crunk-v3.grmb.draft) (the live `design/usecases/crunk.grmb` rewritten) and [examples/irrigator-v3.grmb.draft](examples/irrigator-v3.grmb.draft) (an IoT controller with a timer, a device and an external feed). Rule ids below are provisional names `V3-xxx`; numbers are assigned at slice time.

## 1. Verdict

The owner's five questions have one root: **the language writes proof at the end of a line about something named earlier, and it describes goals and actors by name only.** The recommendation:

| # | Owner question | One-line answer |
|---|---|---|
| 1 | what else can a system or actor declare | System: three things already exist and are enough (`on_fault`, `non_goal`, `assumed`), one is promoted (named `assumed`). Actor: one new declaration with teeth, `never uses STEP`; one optional (`channel`). Everything else on the owner's list is rejected for having no checkable consequence (section 3, 4) |
| 2 | are goals mature | No. A goal is a name plus a test. A mature goal adds a statement in the actor's words, a measurable `bound` bar, `survives`, `critical`, an `approval` tier and derived obstacles. Three of the six reuse words that already exist (section 5) |
| 3 | evidence layout | Move evidence off the scenario's bottom block. **Unit evidence per arm lives on the step**; **system evidence per path lives at the path's terminal**; acceptance lives on the goal (sections 6, 9) |
| 4 | `for` at the end | Retired from `verified_by` and from `impl`. The arm comes first: `exists verified_by "tests/init.rs::reinit";` (section 7). Zero new keywords |
| 5 | scenario-level evidence | A path is a leaf of the arm tree, so evidence attaches to the terminal: `end err(refused) verified_by "...";`. The success leaf owes one test, every leaf of a `critical` scenario owes one, and the other leaves are covered by composition of their arms' unit tests (section 9) |

Keyword cost of the whole proposal: **0 required new words**, 3 optional (`channel`, `approval`, `assuming`), 1 retired role (`for` loses two of its three meanings and `impl ... for` becomes `in scenario`). The one parser cost is that an arm line begins with an identifier, not a keyword (section 7, "where this breaks cohesion").

## 2. The test every new declaration must pass

LA R1 to R6 and CO's "no word without a consequence" become one question: **name the finding that fires when the declaration is violated and the finding that fires when it is unused.** A declaration with neither is documentation, and `///` already is documentation. Each candidate below is scored on that, plus keyword weight.

## 3. system

**Today.** `system NAME { on_fault POLICY; non_goal N; aliases }` (GR 11.2, 15). A system is a prefix plus one fault policy.

**Problems.** The system states what it does under fault and what it refuses to be, but nothing about what it stands on (assumptions), nor how good it must be (quality bars), so those live in prose.

| Candidate | Checkable consequence | Verdict |
|---|---|---|
| `on_fault` | AMB001, AMB008 (exists) | keep |
| `non_goal N;` | PLAN027 when realized (exists) | keep; require a `///` reason line (V3-S03, Warn) so a non-goal says why |
| `assumed NAME "text" because= owner= until=;` | VMOD023 stale or unapproved (DF, IA); scenarios that rely on it print `met on assumptions`; unused is V3-S01 (Warn) | **promote**: today `assumed` exists on `double` and on a node (`assumed "S" on N`); a system-level named assumption is the same debt form with one more place to stand. 0 new words |
| `assuming NAME;` on a scenario or goal | the link that makes an assumption matter: a scenario that `assuming`s a stale assumption is not clean | **recommended, optional** (1 word, contextual) |
| quality bar (latency, availability, scale) | `bound` is already the budget claim (GR 4.4, D158, CLAIM003 unproven). A system-wide bar is a `claim`, a per-goal bar is a `bound` clause on the goal (section 5) | no new word; **do not add `quality`** |
| `constraint` | `never ...` and `forbid` are the constraint vocabulary (CO, F2, CAP) | reject: a second word for `never` |
| `environment` (prod, dev, test) | none: nodes already carry kind and trust, and which environment a run happened in is a run record (ES), not a model fact | reject |
| `glossary` / `term` | none a tool can check; `aliases` already covers the one checkable part (two names, one entity) | reject; revisit if a lint wants "name not in glossary" (no demand) |
| `stakeholder` | folded into `actor` (a stakeholder who never acts is an actor with an `approval` role, section 5) | reject as a separate keyword |
| `risk` | a risk with severity and a mitigation field is a register row; the checkable form of a risk is `survives` (a goal that survives an outage) and `assumed` (a fact outside the tool's view) | reject: the checkable half is already two words |
| `scale` / `volume` | rate arithmetic along a chain is numbers nobody ties to code (DG row 13, "accounting") | reject |

**Recommendation.** Add nothing to `system` except a named `assumed` (and optional `assuming`). The system block stays small on purpose: what it stands on (`assumed`), what it refuses to be (`non_goal`), what it does when it breaks (`on_fault`). **Cost:** 0 required, 1 optional.

## 4. actor

**Today.** `actor NAME : KIND { in node REF; attr K = V; }`. Kinds `human external timer device`.

| Candidate | Checkable consequence | Verdict |
|---|---|---|
| `in node`, `attr period` | SYS015, PLAN007 (exist) | keep |
| **what the actor may NOT do**: `never uses STEP;` in the actor body, or `never ACTOR uses STEP;` at top level | V3-X01 (Error): some scenario triggered by the actor has a path containing the step. Unresolved when a chain contains `sorry` or an unknown include. V3-X02 (Warn, vacuous): the step is used by no scenario at all | **recommended**. The first real teeth an actor declaration gets. 0 new words: `never` is the prohibition word (CO R7), `uses` already means "path contains" in DG (`always STEP uses atom`); the object's type (a step, here) says which. Same precedent as `via` taking a unit or a node (CO G7) |
| permissions (what it may do) | positive permission is already ownership: an actor performs the steps named `ACTOR.x`. A `may` list would restate it, and `may` means a capability grant (CAP) | reject |
| `channel cli, ui;` how the actor reaches the system | PLAN007 today hard-codes "human needs `cli`/`ui`, external needs `handler`". `channel` makes that table data: V3-C01 (Error) an impl of this actor's step uses a realization kind outside its channels. Default = today's table, so no existing file changes | **optional**: worth a word only because it removes a hard-coded table and gives packs (a `device` with `isr` and `driver`) a place to say it |
| `trust` | R9 (CO): class and node trust are unrelated, and BD already fires FLOW002 where a crossing needs a boundary. A declared actor trust would be a second answer to the same question | reject |
| `intent` / purpose text | `///` is that line; goals say what the actor wants | reject |
| `frequency`, `volume`, `rate` | a timer's `attr period` exists and means something (it drives retry and `within` arithmetic). A human's "10 times a day" feeds nothing | reject, except `period` which stays |
| `accepts GOAL` (stakeholder acceptance) | the acceptance belongs on the goal, section 5 | reject on the actor |

**Recommendation.** One new capability with teeth: `never uses`. One optional: `channel`. **Cost:** 0 required, 1 optional.

```
actor reviewer : human {
  channel cli;
  never uses ci.runs_check;            // a person never plays the pipeline's step
}
```

## 5. goal

**Today.** A goal leaf is a name; it holds `verified_by` (PLAN005), `requires` (MDL030), and nests as variants or `one_of`. A goal says **nothing about what achieved looks like**, so reading `check_contrast` tells you only that something is called that and a test exists.

**What a mature goal has** (KAOS, iStar, Gherkin `Rule`, user-story practice), and what each needs to be more than text:

| Part | Spelling | Checkable consequence | Cost | Verdict |
|---|---|---|---|---|
| outcome in the actor's words | the leaf's `///` line, required | V3-G01 (Warn) goal with no statement; the first doc line is what `frob ticket plan` prints as the Gherkin `Rule` | 0 | **yes** |
| measurable bar | `bound latency <= 2 s;` inside the goal (subject is the goal; it desugars to the same claim on every scenario that satisfies it) | CLAIM003 unproven, CLAIM001 refuted (exist) | 0 | **yes**: the bar becomes a claim, not a sentence |
| survivable outages | `survives weather_api;` inside the goal (DG G1 with the subject elided) | CLAIM001 new form (DG 6) | 0 (DG already adds it) | **yes**; not designed here |
| criticality | `critical;` (exists, ES 5) | two kinds of evidence, VMOD021 | 0 | keep. **No MoSCoW or numeric priority**: it gates nothing |
| who accepts | `approval human;` (tier word from IA: `none review dual human`) | V3-G02 (Error at release; Unresolved before) the goal has no live independent approval at that tier for its current fingerprint (the goal text, its scenarios' charts). Fits IA's "no self-approval" | 1 word, IA must land first | **recommended, optional** |
| refinement | nested block, `one_of`, `requires` (exist) | MDL030, PLAN018 | 0 | keep |
| rationale | none: `because` is a debt key (CO G5), so a goal "because" would be a fourth meaning. The statement line and `non_goal` carry the why | none to check | 0 | reject as a word |
| obstacles (what could stop it) | **derived, never written**: the non-`ok` terminals of every scenario that satisfies the goal; `frob explain goal G` prints them with their evidence state | a goal whose scenarios have no failing terminal prints `obstacles: none stated`, no finding | 0 | **yes** (derived) |
| acceptance evidence | `verified_by` on the leaf, as today (ES: acceptance goes through the actor's real affordance; `manual` is gone) | PLAN005 | 0 | keep |
| dependencies | `requires` (exists) | | 0 | keep |

A leaf goal after the change (IoT file, section 10):

```
goal clock {
  /// Soil below the dry mark at a tick gets water within the tick.
  water_when_dry {
    bound latency <= 20 s;
    survives weather_api;
    critical;
    approval human;
    verified_by "tests/accept/test_watering.py::test_dry_soil_gets_water";
  }
}
```

**Stretch honesty.** `approval` rests on IA slices that are planned, not built, and on a notion of "the goal's fingerprint" that does not exist yet. `bound` in a goal needs a metric vocabulary beyond `latency`. Both are listed as optional for that reason; the statement line, `critical` and derived obstacles are free.

**One idea considered and not adopted:** give a goal its own outcome type (`goal ci.gate_web_change : { passed, blocked }`) and map scenario terminals onto it, so "blocked with a reason" counts as the goal *achieved* rather than as `end err`. It is the right model of crunk's gate (a blocked change is the gate working) but it doubles the vocabulary for terminals and no rule would read it. Revisit if the report needs the distinction.

## 6. step

**Today.** One line per step (`step web_author.runs_init : { ok, exists };`), then a separate `impl STEP for *` block per step, then evidence at the bottom of each scenario. Three places to read one fact.

**Owner's preferred shape (accepted).** Group steps by owner, as `goal web_author { ... }` already does, and nest the realization and the evidence in the step:

```
step web_author {
  /// `crunk init`: writes crunk.toml, the token sheet and the buckets.
  runs_init : { ok, exists } {
    in node crunk;
    cli init "crates/crunk/src/init/mod.rs";
    ok     verified_by "crates/crunk/tests/it/init.rs::init_in_empty_vite_project_then_check_exits_zero";
    exists verified_by "crates/crunk/tests/it/init.rs::reinit_without_force_is_usage_error_and_force_succeeds";
  }
}
```

| Question | Recommendation |
|---|---|
| the step's own impl | the body of the step **is** the impl for every scenario that uses it (`impl S for *`). A step with `;` in place of a body has no impl (PLAN003 as today). A realization is `KIND [NAME] "SELECTOR";`, as the live files write it (CO G4 drops the `=`) |
| an impl specific to one scenario | `in scenario NAME { realizations }` inside the step. `in` already takes a model item (`in node`); this replaces `impl S for SCENARIO` and retires that meaning of `for` (CO G2) |
| arms | a leading outcome name, section 7 |
| step properties | the same leading rule: `idempotent verified_by "...";` replaces `verified_by "..." for idempotent;` (SP 3.1). A property is a part of the step like an arm is |
| a header without a block | stays legal: `step system { logs_fault; }` |
| the old three-place form | `step A.b : {..};` plus `impl A.b for * {..}` remain readable for one release (fmt rewrites), then MDL000 |

**Checkable consequence** (the point of nesting): **PLAN006 moves from the scenario to the impl.** Today an arm is owed system-level evidence by the scenario that uses it; there, one step used by three scenarios needs the test cited three times, and a step used by none (PLAN014) owes nothing. In v3 each outcome arm of an impl-bound step owes one unit-level test, once (V3-A01 `arm-unverified`, Error, the same severity as today's PLAN006). ES already says the impl owns component-level evidence; the grammar finally lets it write it.

**Cost:** 0 words. **Migration finding** (the live crunk model): moving to per-arm unit evidence exposes exactly one gap that the old layout hid, `web_author.runs_fix.ok` (no test of the clean run). The example writes it as `verified_by sorry`.

## 7. Spelling the arm and its evidence (owner points 3 and 4)

The owner dislikes `for` at the end of `verified_by SEL for STEP.VARIANT;`, and CO G2 already found that `for` has three meanings. Seven spellings, the same arm each time:

| # | Spelling | Reads as | Thing proven comes... | New words | Multi-test | Properties (`idempotent`) | Scenario terminal |
|---|---|---|---|---|---|---|---|
| E1 (today) | `verified_by "t" for runs_init.exists;` | "t verifies, for exists" | last | 0 | repeat line | `for idempotent` | no |
| E2 | `proves runs_init.exists by "t";` | "proves exists by t" | first | 2 (`proves`, `by`) | `by "a", "b"` | `proves idempotent by` | awkward |
| E3 | `exists { verified_by "t"; verified_by "u"; }` | an arm block | first | 0 | natural | `idempotent { ... }` | awkward |
| **E4** | **`exists verified_by "t";`** | "exists is verified by t" | **first** | **0** | `exists verified_by "t", "u";` | `idempotent verified_by "t";` | `end err(x) verified_by "t";` (same shape) |
| E5 | `evidence { ok: "t1"; exists: "t2"; }` | a table | first | 1 (`evidence`) | list | row | no |
| E6 | `runs_init : { ok = "t1", exists = "t2" }` (evidence inside the outcome set) | the type carries its proof | first | 0 | no | no | no |
| E7 | `verified_by "t" covers exists;` | "t covers exists" | last | 1 (`covers`) | repeat | `covers idempotent` | no |

**Recommendation: E4.** Why:

- **The subject comes first, as every other sentence does** (CO G1: a verb sentence, subject first: `A calls B`, `never A uses B`, `G survives B`). E4 is `SUBJECT verified_by EVIDENCE;`, the same verb the language already has on every item. E2 and E7 add a verb for what `verified_by` already says.
- **It removes a meaning, it does not add one.** `for` stays only where it names a part of the item: `accept CAP001 on api for fs.read` (CO G2's own rule). `verified_by ... for` and `impl ... for` go. G2 closes.
- **Zero new keywords.** E5 needs `evidence`; E7 needs `covers`; E2 needs two.
- **One shape on step, property and terminal** (section 9). E3 is E4 with braces: allowed as the spelling for an arm with a long list (`exists { verified_by "a"; verified_by "b"; }` is the same as the comma form).
- **E6 is the tempting one and the wrong one.** Putting tests in the outcome set makes the header unreadable (`{ ok = "crates/crunk/tests/it/init.rs::init_in_empty_vite_project_then_check_exits_zero", ... }`) and loses the one-glance Sig facet (ES: the outcome set is the step's signature, and changing a test must not change the signature).

**Parse rule.** Inside a step body, a line that starts with an identifier equal to a variant of the step's outcome set, or with a step property word, then `verified_by`, is an arm line. A name that is neither is MDL006 ("not an outcome of this step"), and the message lists the outcomes. A variant named like a reserved word is already MDL000 (the live `accept` finding).

**Where this breaks cohesion.** (1) Every other body clause begins with a keyword; an arm line begins with an identifier. Precedent: `survives`, `all`, `but` are already contextual in claims (DG 6), and arms in a chain begin with an identifier (`exists => ...`). (2) `uses` takes a step in `never X uses S` and an atom in DG's `always S uses A`; the operand's type disambiguates, the way CO G7 allows for `via`. (3) Terminal evidence (section 9) puts a clause inside a chain, where CO E4 says "the holder of an obligation is the item whose body the promise is written in". It is still the holder's own text; only the position moves.

## 8. impl

**Today.** `impl STEP for SCENARIO|* { realization; in node; on page; chain; verified_by }`.

**Problems.** A second declaration per step, with a `for` that reads as the third meaning, and two places that must stay consistent (PLAN003: a step with no impl).

**Recommendation.** The impl is the body of the step (section 6). The keyword `impl` survives only in the rare top-level form that binds code to a step declared elsewhere (a library of steps, a split file): `impl web_author.runs_init { ... }`, and `in scenario NAME { ... }` for the scenario-specific override.

| Candidate | Verdict |
|---|---|
| keep `impl S for *` as the only form | rejected: the step line and the impl line always change together |
| body of the step | **recommended** |
| `impl S in scenario NAME` | recommended for the override (`in` takes a model item) |
| `bind S to "path"` | rejected: new word, and `to` is a data direction in flows (CO) |

**Checkable consequence:** unchanged rules (PLAN003, PLAN004, PLAN007, MDL031 for an override whose scenario does not use the step), plus V3-C01 if `channel` is adopted. **Cost:** 0, and `impl` loses its mandatory use.

## 9. scenario, and where its evidence goes (owner point 5)

**Today.** A chain, then a block of `verified_by "t" for STEP.VARIANT;` lines, one per (step, arm), mixing three levels of test: an arm's unit test, the journey's system test, and (for crunk) CLI tests that are all of them at once.

**The ES pairing** (13.3): requirements goal to acceptance test, scenario to system test, impl to component test. So the levels already name where each kind of evidence belongs:

| Level | Holder | Where it is written (v3) | Owed |
|---|---|---|---|
| acceptance | goal leaf | `verified_by` on the leaf (as today) | one per leaf (PLAN005) |
| system | scenario **path** (a leaf of the arm tree) | on the path's terminal | success leaf: one (PLAN005 today); every leaf if the scenario is `critical` |
| component | impl, per arm | on the step, E4 | one per arm and per property (V3-A01, PLAN006 moved) |

**What is a path?** The scenario is a tree of arms; every leaf is a terminal (`end ok`, `end err(x)`), so a leaf **is** one path: trigger, the arms taken, terminal (the Gherkin `Scenario`, GR 11.10). That makes "per path ending" unambiguous, and `retry max N` loops need no path of their own because the exhausted case ends in a terminal too.

Candidates for attaching system evidence:

| # | Spelling | Verdict |
|---|---|---|
| S1 | bottom block with a path address: `verified_by "t" for ci.runs_check.ok > ci.runs_tokens_check.drifted;` | rejected: it is today's block with a longer `for` |
| S2 | named paths: `path gate_blocked { ... }` blocks, evidence inside | rejected: names every leaf, and a rename touches the chain and the block |
| **S3** | **terminal-attached: `drifted => end err(gate_failed) verified_by "t";`** | **recommended** |
| S4 | per arm of the chain (`finding => verified_by "t"; end err`) | rejected: that is the unit's arm, already on the step (E4); doing it twice is the duplication v3 removes |
| S5 | none at the scenario: only unit evidence per arm | rejected: wiring between steps would be untested; the success leaf is the integration test |

**The composition rule (the checkable teeth).** A failing leaf with no evidence of its own is **covered by composition** when every arm on it has live unit evidence (V3-A01 holds). The reasoning: the chain's wiring is type-checked by the model (MDL022 to MDL025, exhaustive arms); each arm's behaviour is tested at the unit; only the success path exercises the real hand-offs, and it owes a system test. A leaf of a `critical;` scenario or goal owes its own (V3-P01, Error): `critical` means two kinds of evidence (ES 5), and composition is one kind. `frob explain scenario` prints, per leaf, `own`, `composed` or `owed`.

| Rule | Fires when | Severity |
|---|---|---|
| V3-P02 `success-leaf-unverified` | the scenario's first `end ok` leaf has no evidence (replaces PLAN005 for scenarios) | Error |
| V3-P01 `critical-leaf-unverified` | a leaf of a critical scenario has none of its own | Error |
| V3-P03 `leaf-composed` | a leaf has no evidence of its own and every arm on it is covered | silent; printed by explain |
| V3-P04 `leaf-unreachable-arm` | a leaf is composed but an arm on it has no unit evidence | = V3-A01 on the arm; the leaf shows `owed` |

**Stretch honesty.** Composition is an argument, not a proof: two arms that are each correct can still compose wrongly through shared state. That is why the success leaf always owes a real test and why `critical` overrides it. If the owner finds that too generous, the safe default is the stricter one: every leaf owes evidence (set `composition = false` in the profile; section 11 decision 5).

**Scenario-level kinds.** The level of a test is derived (ES E2: kind, level and strength are never written), so S3 needs no `system` or `integration` word: a test that reaches the affordance and calls no impl unit directly counts as `acceptance` anywhere it is cited; one that reaches two or more impls counts as `system`; a test on one impl unit is `component`. A `critical` scenario therefore cites a leaf test that really crosses the chain.

## 10. Examples and what they prove

- [examples/crunk-v3.grmb.draft](examples/crunk-v3.grmb.draft): the whole live model (system, 3 actors, 6 goals, 12 steps, 6 scenarios, 12 impls; 236 lines today) in the recommended syntax. The three declaration blocks collapse: 12 impl blocks vanish into 12 step bodies, and the bottom evidence blocks vanish into arm lines. Every citation in the live file appears once as an arm line or on a leaf, or it is reported in the file's header comment.
- [examples/irrigator-v3.grmb.draft](examples/irrigator-v3.grmb.draft): a garden irrigation controller. A `timer` actor (`clock`), a `device` actor (`soil_probe`), an `external` actor (`weather_api`) with `never uses`, a fallible step (`reads_moisture` with `sensor_fault`), an external call with `timeout` under `within`, a restart policy, a named system `assumed`, a goal with `bound`, `survives`, `critical` and `approval`, and a scenario ending in several leaves with composition and critical rules visible.

## 11. Decision table

| # | Decision | Options | Recommendation | Default if the owner says nothing |
|---|---|---|---|---|
| 1 | arm evidence spelling | E1 today; E2 `proves ... by`; E3 block; **E4 `arm verified_by`**; E5 table; E6 in outcome set; E7 `covers` | E4 (E3 as its brace form) | E4 |
| 2 | step body is the impl; `impl S for X` | keep both; **body only, `in scenario` override**; keep `impl` only | body of step, `impl STEP { }` kept for split files | body of step; old form rewritten by fmt for one release |
| 3 | per-arm evidence owner | scenario (today); **impl** | impl (PLAN006 moves; V3-A01) | impl |
| 4 | scenario evidence position | S1 bottom with address; S2 named paths; **S3 terminal**; S4 per arm; S5 none | S3 | S3 |
| 5 | composition for non-critical failing leaves | **on** (composed when arms covered); off (every leaf owes) | on, with `composition = false` profile switch | on |
| 6 | actor `never uses` | add; skip | add | add |
| 7 | actor `channel` | add; skip | add | skip (the table stays hard-coded) |
| 8 | system named `assumed` (+ `assuming`) | `assumed` only; `assumed` + `assuming`; skip | `assumed` + `assuming` | `assumed` only |
| 9 | goal statement line required | Warn; Error; none | Warn, to Error at the warnings burn-down | Warn |
| 10 | goal `bound` and `survives` clauses | add both; `survives` only (DG); skip | add both; `bound` needs metric vocabulary beyond `latency` | `survives` as DG decides; `bound` waits for metrics |
| 11 | goal `approval` tier | add after IA slices; skip | add after IA lands | skip |
| 12 | goal outcome type (`passed`, `blocked`) | add; skip | skip | skip |
| 13 | rejected declarations (`risk`, `stakeholder`, `glossary`, `environment`, `constraint`, `scale`, `intent`, `trust`, MoSCoW priority) | confirm; reopen any | confirm all | confirm |
| 14 | `for` | keep one meaning (part of an item, `accept ... for`); remove everywhere | keep one meaning | keep one meaning |
| 15 | realization `=` | live files use none; GR 11.7 text has `KIND [NAME] = SELECTOR` | follow CO G4: no `=` | no `=` |
| 16 | scenario header word | `satisfies` (live files); `realizes` (GR 11.6 table, KR 3) | follow the live checker | `satisfies` in the examples; unresolved in the docs (KR 3 keeps both) |

## 12. Grammar delta (EBNF, only what changes; style of GR 11.1)

```
(* system: a named assumption joins on_fault and non_goal *)
system_cl   = on_fault | non_goal | assumed_sys ;
assumed_sys = "assumed" name string debt_keys ";" ;           (* debt_keys: because, owner, until; DF 4 *)
non_goal    = doc "non_goal" name ";" ;                       (* doc line now expected: V3-S03 *)

(* actor *)
actor       = doc "actor" name ":" kind ( ";" | "{" { actor_cl } "}" ) ;
actor_cl    = in_node | attr | channel | actor_never ;
channel     = "channel" real_kind { "," real_kind } ";" ;     (* real_kind: ui api cli handler isr driver topic + packs *)
actor_never = "never" "uses" step_ref { "," step_ref } ";" ;  (* subject elided: this actor *)
top_never   = "never" actor_ref "uses" step_ref { "," step_ref } ";" ;

(* goal leaf *)
goal_leaf   = doc name [ "requires" ref { "," ref } ] ( ";" | "{" { goal_cl } "}" ) ;
goal_cl     = verified_by | critical | bound_g | survives_g | approval | sorry_cl ;
bound_g     = "bound" metric "<=" quantity ";" ;              (* subject elided: this goal's scenarios *)
survives_g  = "survives" ref { "," ref } ";" ;                (* DG 6 with the subject elided *)
approval    = "approval" tier ";" ;                           (* tier: none | review | dual | human; IA 4 *)

(* step: grouped by owner; the body is the impl *)
step_group  = "step" owner "{" { step_item } "}" ;           (* owner: actor_ref | "system" *)
step_item   = doc name [ ":" [ "open" ] outcome_set ] { step_fact } [ "within" quantity ]
              ( ";" | "{" { step_cl } "}" ) ;
step_fact   = "idempotent" | "atomic" ;
step_cl     = realization | in_node | on_page | chain | critical
            | arm_ev | scn_override | "compensate" step_ref ";" ;
realization = real_kind [ name ] selector ";" ;               (* no "=" (CO G4) *)
arm_ev      = part "verified_by" ( evidence_list ";" | sorry_tail ";" )
            | part "{" { verified_by } "}" ;
part        = outcome_name | step_fact | "within" | "compensate" ;   (* a part of THIS step *)
scn_override= "in" "scenario" scenario_ref "{" { step_cl } "}" ;
impl        = "impl" step_ref ( ";" | "{" { step_cl } "}" ) ;        (* only for split files; no "for" *)

(* scenario: assuming, and evidence on the terminal *)
scenario    = doc "scenario" name [ "satisfies" goal_ref { "," goal_ref } ]
              [ "fails" "with" variant_set ] [ "assuming" name { "," name } ] "{" scn_body "}" ;
terminal    = "end" ( "ok" | "err" "(" variant ")" ) [ "verified_by" evidence_list ] ";" ;
verified_by = "verified_by" ( evidence_list | sorry_tail ) ";" ;  (* on goals, scenario bodies, impls, pages: unchanged *)

(* removed *)
(*   verified_by SEL for PART ;       -> PART verified_by SEL ;                  *)
(*   impl STEP for ( SCENARIO | "*" ) -> body of the step / "in scenario" block   *)
```

Parse notes: `part` is checked against the enclosing step (MDL006 when it names nothing); `end ok verified_by "t";` is the one place a clause appears inside a chain, and a terminal with no `verified_by` is exactly today's terminal; `assuming` and `channel` are contextual words, reserved only in their clause positions, so no existing name breaks; `approval` is reserved in a goal body only.

## 13. Migration

One mechanical step (`grimble fmt --migrate-v3`): (1) merge each `step A.b ...;` and its `impl A.b for *` into a grouped `step A { b ... { ... } }`; (2) rewrite each scenario-level `verified_by T for S.V;` onto the step's arm line `V verified_by T;` (when S is an impl-bound step; PLAN006 then holds on the impl) and, where the scenario's test is a distinct journey test, onto the leaf the pair lies on; (3) rewrite `verified_by T for idempotent;` to `idempotent verified_by T;`. No semantic change except that arm coverage is owed once, on the impl: a step used by three scenarios owes its arms once instead of three times. The old spellings are MDL000 with the new spelling in the message after one release (KR 1).

## 14. Rejected, in one list

Table form E5, `proves ... by` (E2), `covers` (E7), evidence inside the outcome set (E6), named paths (S2), a bottom block with path addresses (S1), a `risk`/`stakeholder`/`glossary`/`environment`/`constraint`/`scale` block on the system, actor `trust`/`intent`/`frequency`/`permissions`, goal MoSCoW priority and goal `rationale`, `impl S to PATH`. Reasons are in the tables above: each has no finding that fires either way, or restates a word that exists.
