# Language audit: every word of `.grmb`, and what `boundary ... via` should mean

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** planned

> **2026-12 language rulings (ticket 01MAJ03CS6HNK6JBC1NFRGBDSB):** deleted: `growth`, `utilization`, `fanout`, `condition`, `refines`, `allocates`, `blocked_by`, `transport`, `always`, the `hotfix` keyword and the node-local sanitizer spelling; deferred: `dimension`, `taint`, guarantee `offers`/`needs`, rule-form `exempt`, `for atomic/compensate/within`, multi-`via`, `forbid`. A word survives only if a rule reads it; `surface` is kept (SYS014). LANGUAGE.md carries the per-word status.

One purpose: audit the grimble language (surface grammar, keywords, semantics) against the owner's rules, and design `boundary` + `via`. A review; it changes no other page. Abbreviations: ES [evidence-strength.md](evidence-strength.md), EF [evidence-foundations.md](evidence-foundations.md), SP [step-properties.md](step-properties.md), CP [code-proofs.md](code-proofs.md), CC [concurrency.md](concurrency.md), DS [distributed-stacks.md](distributed-stacks.md), LK [links.md](links.md), RR [reach-rules.md](reach-rules.md), IA [independent-approval.md](independent-approval.md), KR [keyword-renames.md](keyword-renames.md), CAP [capabilities.md](capabilities.md).

The owner's rules, used as the tests below: (R1) implicit is fine except where ambiguous; (R2) no ceremony: no word without a consequence; (R3) a keyword has teeth in both directions, like `mut` (something is rejected without it, something is rejected with it); (R4) unknown fails closed; (R5) one debt vocabulary: `sorry`, `accept`, `assumed`; (R6) the Haiku litmus.

**The litmus was run for this page, once.** Two fresh Haiku agents with no repository context: *blind* (60 one-line snippets, "what does the bracketed word mean, what would a checker do") and *reverse* (42 concept descriptions, "name it": first choice and two runners-up). One sample each, so a single miss is a signal and not a measurement; where it disagrees with CP 12's earlier poll, both are reported.

## 0. Headline findings

1. **`boundary` is today the cheapest waiver in the language.** One line with no owner, no date and no evidence silences FLOW001 or FLOW002, and nothing in the model or the code is checked against it. `when "..."` is parsed, folded and printed but no rule checks it (owner ruling B, 2026-12-15: delete it; `///` carries the sentence). Every other escape (`accept`, `assumed`, `sorry`) costs more than the construct that is supposed to be the security control.
2. **CP's check-unit rule has the wrong shape for most frameworks.** "A path from the consumer to the trusted node that does not pass through the check unit" assumes the handler calls the verifier. With FastAPI `Depends`, Spring filters, Express middleware and decorators the framework calls it *beside* the handler, so no path passes through it and every honest boundary would look bypassed (or, read loosely, none would). The check must quantify over **entry ports**, not over paths (section 4).
3. **Three spellings of one idea already exist**: the `boundary ... declassify` item (model lattice), `provides secret.declassify via SEL` (CLAIM005 lexical taint), and the planned `taint { sanitize SEL }` item of CAP 9. The boundary's enforcer would be a fourth unless they are joined.
4. **Ten reserved words are parsed but carry no rule-visible meaning** (section 5.1 lists who reads each; this corrects an earlier claim that nothing reads them: the parser, the checker's value checks, the fold and one plan-index edge do). Decide per word: keep with teeth (a rule that reads it) or delete. ES already deletes seven more.
5. **The debt vocabulary is five forms, not three**: `defer` and `hotfix` exist beside `sorry`/`accept`/`assumed`, plus `attests`, `excuse`, a baseline, and (in four draft pages) `accept` of an Unresolved finding, which EXC016 forbids.
6. **Blind-poll misses that matter**: `-!>` (read as a forbidden transition), `exclusive` on a step (read as "outcomes are mutually exclusive"), `critical` (read as priority), `always` (read as "on every path"; DS defines it as "on some path"), `when` on a boundary (read as a checked guard condition), `via` on a grant (read as a location, which is `at`).

# Part 1. `boundary` and `via`

## 1. What exists today

Read on branch `experimental`: `grimble-model` (`parse.rs`, `ast.rs`, `check.rs`, `kernel.rs`, `fmt.rs`), `grimble-bind` (`relation.rs`, `caps.rs`, `caps/taint.rs`), [grmb-entities.md](grmb-entities.md) 4.6 and [grmb-grammar-scoping.md](grmb-grammar-scoping.md) 4.10.

```
boundary = "boundary" name ( "endorse" | "declassify" ) ref ":" ident "->" ident [ "when" string ] ( ";" | "{" { alias_etc } "}" ) ;
boundary b_vet endorse f_install : foreign -> trusted when "checksum_verified";
```

| Fact | Where | Consequence |
|---|---|---|
| The flow ref must resolve to a flow; `A`, `B` must be on the right lattice (trust for `endorse`, label for `declassify`) | `check.rs` `Header::Boundary` arm: MDL006, MDL009 | the only checks on the item itself |
| FLOW002 is silent when some `endorse` boundary on the flow has `from <= source trust` and `to >= destination trust` | `kernel.rs` `flow_findings` | a boundary is consumed purely as a suppressor |
| FLOW001 is silent when a `declassify` boundary whose `from` equals the flow's label lowers it to within the destination's `clearance` | `kernel.rs` | the same. One line `declassify f : Secret -> Public;` clears a `Secret` flow into any node |
| `when` is stored as `Header::Boundary { when, .. }` and printed by `fmt`; the kernel matches it with `..` | `ast.rs:606`, `kernel.rs:77` | **no rule reads it.** Ceremony today (R2) |
| A boundary has no code binding | `relation.rs:592`: "a boundary, pack or template has no code binding" | nothing in the code is compared with it |
| `verified_by` in a boundary block is MDL000 | grmb-entities 4 common clauses | it cannot carry evidence, though ES 3, SP 7.1 and DS 4 all write it |
| The `grimble:boundary` code directive is reserved and not registered | `grimble-bind/src/lib.rs:25` | no code-side spelling either |
| `via` is reserved for `may ATOM via SEL` (only through this provider), `provides ATOM via SEL` (SEL is a capability boundary: the walk stops there and callers see the declared effect), and the `grimble:binds via=` key | grmb-lexical 2.6; `caps.rs` `boundary_atoms` | `via` already means "goes through this symbol". The waypoint `via` was removed (D152); grmb-lexical says it is "reserved only for capability grants" |
| CLAIM005: a secret-named env read that reaches a print, log or HTTP call fires unless it passes a symbol declared `provides secret.declassify via SEL`; one function at a time, Python and Rust, opt-in | `caps/taint.rs` | a second, code-level "declassify boundary", unrelated to the item |
| TYPING004: a TypeScript `as T` on `JSON.parse`/`.json()` data that no validator call (`parse`, `safeParse`, `validate`, `decode`) receives | `grimble-lints` `typing004` | a validation-at-the-boundary detector with its own validator vocabulary, connected to nothing in the model |

**Designed, not built.** ES 3 and 5: `verified_by` accepted on a boundary; every boundary is derived critical (two kinds of evidence); PLAN005 covers it at `subsystem` level. CP 4 (B1), 10, slice 12: a check unit, inferred from a pack `verifier` row or named with `via`; PLAN063 `boundary-bypassed`; PLAN070 `plan-check-unit-unclear`. LK 6.1: `link-begs-flow` applies to boundary obligations.

**Undecided, or decided in a way this page disputes.**

| # | Question | State |
|---|---|---|
| U1 | The surface form. The owner's example is `boundary "only signed-in users reach the ledger" when "..." via "...";` (a sentence as the name, no direction, flow or lattice pair). No page has that grammar | open (decision A) |
| U2 | What "passes through" means: on the call path, or attached to the entry | CP says path; disputed (finding 2) |
| U3 | Where the check unit may live. CP: "a unit of the higher-trust node". For `declassify` the redactor is in the *sending* node; for a gateway or CDN edge (DS 4 `b_signed`) it is in a third node | not designed |
| U4 | Several enforcers on one flow (authentication, then authorisation; two routers) | not designed |
| U5 | `verifier` rows do not exist in any pack; until they do every boundary is PLAN070 (CP 13 item 6) | open |
| U6 | Whether `when` survives, and what it is for | not asked anywhere |
| U7 | Rule family: PLAN063 and PLAN070 are planning ids; a boundary is an architecture entity judged by the FLOW family | disputed (section 7 row 4) |
| U8 | A negative boundary test (forged token refused) never reaches the consumer side, yet RR 2's `subsystem` row needs "a producer-bound unit and a consumer-bound unit each reached" | contradiction, not noticed |

## 2. Prior art

Three searches were run and confirmed the starred rows; the others are from memory and should be checked before being quoted.

| System | Mechanism | Names the enforcer? | Bypass story | What is actually proved |
|---|---|---|---|---|
| Pydantic* | `Model.model_validate(raw)` returns a model; the *type* then means "validated". `strict=True` refuses coercion. `validate_assignment` is off by default. `model_construct()` builds an instance with no validation | no: the type is the enforcer | `model_construct`, attribute assignment without `validate_assignment`, `cast`, `# type: ignore`, unpickling, using the raw dict after validating it | nothing statically; a type checker proves "this parameter is a `User`", and `User` is only as good as its constructors |
| Zod, class-validator | `schema.parse(x)` returns a typed value; `safeParse` returns a result. class-validator decorates a class but validates only when `validate()` or a pipe is called | Zod: the schema. class-validator: nobody; a decorated class that was never validated has the same type | `x as T` (TYPING004), a forgotten `ValidationPipe`, `plainToInstance` without `validate` | Zod: the parsed value's type. class-validator: nothing; the type lies. Lesson: **a marker on the data is not a check; the returned value of the check is** |
| Rust newtype, typestate ("parse, don't validate") | a private constructor in one module; functions demand the newtype | yes, structurally: the module that owns the constructor | `pub` field, `Deserialize` derive, `unsafe`, `transmute`, a second constructor | the compiler proves routing: holding the value means the constructor ran. It proves nothing about what the constructor checks |
| CodeQL* | sources, sinks, **barriers** (sanitizers) and **barrier guards** (validators: flow stops when a check returns a given value). Since 2.25.2 both can be declared in models-as-data YAML | yes, per query, as a predicate or data row | flow that reaches the sink without crossing a barrier is the finding | routing only, over-approximately: "no flow avoids the barrier". The barrier's correctness is assumed |
| Pysa, Semgrep taint, Joern | Pysa: `Sanitize[...]` in `.pysa` models. Semgrep: `pattern-sanitizers`, optionally by side effect. Joern: a path query that excludes nodes | yes, as analysis configuration outside the code | as CodeQL; Semgrep is mostly intraprocedural | routing, with stated unsoundness |
| FastAPI* `Depends` / `Security` | a dependency declared on a path, a router or the app; its return value is injected as a parameter | yes, at the registration | a route on a router without the dependency; `dependency_overrides` left on; `include_router` before the dependency is set. FastAPI does not deny unlisted routes | nothing by the framework. Statically: "this registration carries this dependency" is a readable fact |
| Spring Security | a filter chain per URL pattern (`authorizeHttpRequests`) and method security (`@PreAuthorize`) | yes: configuration, or an annotation | matcher order, a permissive `anyRequest`, self-invocation skipping the proxy, a second servlet | deny-by-default is possible (`anyRequest().denyAll()`), which is the fail-closed shape |
| Eiffel, Dafny contracts | `require` / `ensure`; Dafny proves them, Eiffel checks at run time | the contract is on the callee; the caller owes the precondition | Eiffel: contracts compiled out | Dafny proves correctness, at a cost no application team pays. Vocabulary lesson: the property a check establishes is an **`ensures`**, not a `when` |
| Capability systems (E, Wasm components, Capsicum) | holding an unforgeable reference *is* the permission | the issuer | ambient authority (globals, the file system) | routing by construction. `provides C via S` is already this |

**What the prior art teaches.**

1. **Name the enforcer once, where the entry is registered, or let a type name it.** Every system that works binds the check to the entry point (a filter, a dependency, a constructor), never to "somewhere on the path".
2. **The strongest proof is a value, not a call.** If the enforcer returns a token type and the protected code demands it, routing is a typing fact and bypass detection reduces to "who else can construct the token".
3. **Every such scheme has a small, known list of forgeries** (`model_construct`, `as T`, `transmute`, a derive). A bypass check is a refuter over that list.
4. **Nobody proves the predicate.** All of them prove routing and assume the sanitizer is right. The predicate needs a test, and specifically a *negative* one.
5. **Default-deny is the fail-closed form**: an entry nobody classified is the finding (Spring `denyAll`), not an entry that was classified wrongly.

## 3. Recommended design

### 3.1 Statement and surface

A boundary says: **data of level `A` on flow `F` becomes level `B` only by passing enforcer `E`.** The lattice pair is the conversion (`foreign -> authenticated`, `Pii -> Internal`); `E` is the one unit that performs it. The head stays as it is, because the name is the identity that `accept`, `explain` and evidence cite, and the sentence is the `///` doc facet the language already has:

```
/// only signed-in users reach the ledger
boundary b_session endorse f_web_api : authenticated -> trusted ensures "session token verified";
boundary b_session endorse f_web_api : authenticated -> trusted ensures "session token verified" via "api/auth.py::verify_session";

boundary = "boundary" name ( "endorse" | "declassify" ) ref ":" ident "->" ident "ensures" string [ "via" selector ] ( ";" | "{" { verified_by | alias_etc } "}" ) ;
```

`via` is written only when the enforcer is not derived (3.3). `when` becomes `ensures` and required (decision B): the blind poll read `when` as a guard the checker evaluates, the reverse poll proposed `establishes | asserts | guarantees`, and Eiffel and Dafny already use `ensures` for exactly this. Its consequence: it is the name of the class C obligation in every message, and it is part of the boundary's fingerprint, so editing it stales the evidence.

### 3.2 What the code-side check is: entries, not paths

An **in port** is LK 3.1's fact: a route registration, a queue subscription, an RPC method, a CLI entry. The in ports *of a boundary* are those in the flow's destination node that the flow's `consumer` selector covers, plus any in port there that a derived or declared link from the source node's out ports reaches. An enforcer `E` **covers** a port in one of three shapes, a closed list in the manner of CP 11:

| Shape | Recognised as | Typical code |
|---|---|---|
| **G1 token** | `E` returns a type `T`; the port's handler has a parameter of type `T`; `T` is constructed only inside `E` | a Pydantic model or Zod schema result, a Rust newtype, `user: User = Depends(current_user)` |
| **G2 attachment** | a framework row says the registration runs `E` before the handler: path, router or app `dependencies`, middleware, a decorator, a Spring filter or `@PreAuthorize`, a NestJS guard | `APIRouter(dependencies=[Depends(verify_session)])`, `router.use(auth)` |
| **G3 dominating call** | the handler `Must`-calls `E` and every state-changing use is dominated by the non-rejecting branch of that call | `if not verify(sig, body): raise ...` at the top of a webhook handler |

`E` must be **able to refuse**: it has a rejecting exit (a raise, an error return, a 401/403 row). An enforcer that cannot refuse is refuted, as a compensation that writes nothing is (CP 8).

### 3.3 Deriving the enforcer; when `via` is written

| Situation | Result |
|---|---|
| exactly one refuse-capable unit covers **every** in port of the boundary | inferred; `grimble explain boundary NAME` prints it and the shape per port. Nothing written (R1) |
| several such units cover every port (session check, then a rate limiter that can 429) | prefer the one with a `Must` use of a pack `verifier` row; still several: **FLOW005**, write `via` |
| no unit covers every port, and one covers most | not ambiguity: the uncovered ports are **FLOW004** `boundary-bypassed`, naming the candidate |
| no candidate at all | **FLOW005**, write `via`; the ports are then judged against it |
| `via` written, and it equals what would be inferred | reported once as unneeded (the PLAN065 treatment); not an error |
| `via` names a unit that is not refuse-capable, or is test code, or owned by a node that is neither end of the flow nor declared on its path | **FLOW005** with the reason |

So `via` has teeth in both directions (R3): without it an ambiguous boundary is rejected; with it, every port not covered by that unit is rejected and the evidence must reach that unit. For `declassify` the enforcer is in the **sending** node and the ports are that node's out ports on the flow (U3); a gateway enforcer in a third node is legal only when the flow is split into two flows through that node, which makes the model say what the deployment does.

The adapters that supply G2 are rows, not grammar, and are the same rows LK K4 needs for `di` and function-value ports: FastAPI (`Depends`, `Security`, router and app `dependencies`), Starlette and Express middleware, Flask `before_request`, Django middleware and decorators, Spring filter chain and method security, NestJS guards and pipes, axum `layer` and extractors, tRPC middleware. G1 needs constructor facts for Pydantic, Zod, dataclasses and Rust structs. Until a framework has rows, its boundaries need `via` and are judged by G3 only, which is honest and cheap.

### 3.4 Bypass refutation (FLOW004), each from a `Must` witness

| Reason | Witness |
|---|---|
| `port-bypassed` | an in port of the boundary with complete registration facts and no enforcer of any shape |
| `port-unmodelled` | an in port in the destination node that no flow's `consumer` covers and that a lower-trust node's out port reaches. Default-deny: an entry nobody classified |
| `token-forged` | G1: `T` is constructed outside `E`: `model_construct`, a struct literal outside the owning module, `as T`, `cast`, `object.__new__`, `transmute`, a `Deserialize` derive on `T` |
| `token-mutated` | G1: a field of a `T` value is assigned outside `E` and `T` is neither frozen nor validated on assignment |
| `raw-after-check` | G3: the value passed to `E` is used by a state-changing use instead of, or as well as, `E`'s result ("validate, then use the raw one") |
| `enforcer-overridden` | a product-code write to a framework override table (`dependency_overrides`, a permissive matcher placed before the covered one) |
| `enforcer-never-refuses` | `E` has no rejecting exit |
| `link-into-boundary` | a declared `link` whose `to` is a unit behind the ports and whose `from` is in a lower-trust node: a link is a new in port and must be covered (an addition to LK 6.2: a link cannot launder trust, as it cannot launder capabilities) |

Unknown fails closed (R4): a route table built by calls, a port whose registration is `Unknown`, an unresolved decorator on a handler: **Unresolved, required**, never "covered". A refutation needs none of this to be complete, so FLOW004 can ship before any proof exists.

### 3.5 Proved, and what needs a test

A boundary owes two obligations, and they must not be confused:

| Obligation | Class | Says | Discharged by |
|---|---|---|---|
| `sealed` | B | every way in goes through `E` | until CP slice 1: nothing; only FLOW004 refutes. After: a certificate (3.7). Never by a test: a test shows one route |
| `ensures` | C, derived critical (ES 5) | `E` establishes the predicate | two kinds of evidence, and at least one item must be **negative**: it enters at an in port of the boundary and its assertion derives from `E`'s rejecting exit (forged token refused, tampered signature refused) |

Not proved by anything here, printed by `explain` as limits: that `E` is correct beyond its tests; that production runs this router and not another; that no other process reaches the store around the node (that is `never` and the store grants); a session revoked after the check.

RR 2's `subsystem` rule (U8) is amended for this owner only: the two anchors are an in port of the boundary and `E`, not a producer unit and a consumer unit. A rejecting test never reaches the consumer; today's rule would refuse exactly the test that matters.

### 3.6 Interactions

- **Links (LK).** In ports come from LK's port facts, so this design needs K0 and benefits from K1 and K4; it needs no link. `link-begs-flow` stands. New: `link-into-boundary` above, and LK invariant 10 gains "adding a link never removes a FLOW finding" (already implied; now tested).
- **Concurrency (CC): the validate-then-mutate gap.** Four cases. (1) The raw value is used after the check: `raw-after-check`. (2) The validated object is changed after the check: `token-mutated`. (3) `E` reads a store (a balance, a permission row) that a later write depends on: this is CC's check-then-act, and PLAN066 already demands `exclusive` on the step; the boundary adds only that `E`'s reads are part of the step's read set. (4) A suspension point between the check and the use on a cooperative runtime, with the checked state changing meanwhile: not decided statically; a stated limit, as CC 10 does for its own. No new rule in cases 3 and 4.
- **Proof certificates (CP).** `sealed` is a universal claim, so it is issued only with a certificate: CP's P1, P2, P4 (decorators and middleware are implicit calls) and P6 over the destination node's port set, plus one premise of its own, **port-complete**: every registration in the node is a `Must` fact. It rests on no effect row, so it does not need CP slices 3 or 5. A certificate that rests on a declared link or a `via` unit in a framework with no rows is `proven on assumptions`. It discharges `sealed` only; `ensures` is never static.
- **`provides ... via` and taint.** A `declassify` boundary's enforcer *is* the sanitizer of CAP 9 and of CLAIM005. One declaration should serve all three: CLAIM005 and the planned taint pass read the enforcers of `declassify` boundaries, and `provides secret.declassify via` and the `sanitize` clause are retired (section 7 row 3).

### 3.7 Example

```
error FLOW004 boundary b_session: bypassed (port-bypassed)
  enforcer    api/auth.py::verify_session            inferred: covers 6 of 7 in ports of flow f_web_api (G2, router dependency)
  uncovered   api/routes_admin.py:14  @admin.post("/ledger/adjust")   admin = APIRouter()   no dependency, no token parameter
  reached by  web/src/admin/adjust.ts:9  call("POST", "/ledger/adjust")   [derived link, http, Must]
  fix         register the route on the covered router, or take `session: Session` as a parameter

error FLOW005 boundary b_webhook: the enforcer is unclear (no-candidate)
  ports       api/webhooks.py:8  @app.post("/paynet/settle")   no dependency, no token parameter, no verifier call found
  fix         name it: boundary b_webhook endorse f_paynet_api : foreign -> trusted ensures "webhook signature verified" via "api/webhooks.py::check_signature";
```

Slices: (B1) `verified_by` on a boundary, `ensures`, the negative-item rule: model-only, no code facts. (B2) ports and G3 with a written `via`: FLOW004 `port-bypassed`, `raw-after-check`, `enforcer-never-refuses`. (B3) G2 rows per framework and inference; FLOW005. (B4) G1 constructor facts and the forgery list. (B5) the `sealed` certificate, after CP slice 1. B1 alone ends finding 1 of section 0.

# Part 2. The language

## 4. Method

Sources: `crates/grimble-model/src/keywords.rs` (75 reserved, 8 item heads, 32 planning words), grmb-lexical 2.6, grmb-entities 4, the planning grammar 11.1, grmb-selectors-exceptions 7, and the ten draft pages. "Consequence" is what a checker does differently because the word is there. "None found" means: no rule in `grmb-rules.md` names it and a grep of `crates/grimble-*/src` for its AST variant outside parse, fmt, fold and text found no reader. That grep is by variant name and is not a proof of absence. Litmus column: **B** blind, **R** reverse (first choice shown when it differs), "-" not polled.

## 5. Every word

### 5.1 Architecture layer (implemented)

| Word | Meaning | Consequence | Litmus | Overlap | Action |
|---|---|---|---|---|---|
| `node`, `: LEVEL` | a component and its trust | owner of code; trust drives FLOW002, FLOW003, `ceiling`, gating of unknowns | B pass (`foreign`); R `external` | `foreign` vs `kind external` say one thing twice | keep; derive `kind external` from "owns nothing" or drop one |
| `kind` | node kind (`component store queue cache gateway external test`) | `test` selects the profile; `external` forbids `owns`; `store` and others read by DS, CC | - | the vmodel `kind`, which ES deletes | keep on node only |
| `owns` | code the node owns | every binding rule | R pass | - | keep |
| `clearance` | highest label that may rest here | FLOW001. **Default `Secret`**, the most permissive value | B pass; R `ceiling` | `ceiling` (reverse poll gave `ceiling` for this concept) | keep; **required, no default** (decision E; built on dev-next, MDL008) |
| `may` ... `at` / `via` / keys | grant; location; only through a provider | CAP001, CAP002, CAP005, CAP007 | `may` B pass, R `allow`; `at` pass; `via` **B fail** (read as a location) | `at` vs `via` | keep; doc line "at = where the call is written, via = the wrapper it must go through" |
| `forbid` (CAP 2) | denies an atom, overrides grants | CAP001. Used by SP 7.1 and CC; **absent from `keywords.rs`**, and I found no clause parser for it (only a lexer word list) | B pass; R `deny` | `ceiling ... forbids`, `never` | keep; add to the table or stop using it in designs |
| `provides ATOM via SEL` | SEL is the sanctioned wrapper for an effect | stops effect propagation; callers judged by the declared effect | B weak; R `wrapper` | `offers`; "boundary" in CAP prose | keep; see row `boundary` for the declassify form |
| `ceiling L forbids ...` | nodes at or below L may not be granted atoms | rejects a grant | B pass; R `quarantine` | `forbid`, `clearance` | keep. `ceiling`, `forbids`, `uses`, `except`, `outside` are contextual and missing from the keyword table: list them |
| `policy`, `use NAME` | a named bundle of grants; include it | grants apply | B pass | `use "file"` (file include) is the same word | keep |
| `surface` | intended public API | SYS014 is "reserved"; **none found** | B pass; R `api` | - | delete until SYS014 exists. Read by: `parse.rs` (clause), `fold.rs` (attr), `check.rs` (clause-placement lists); no rule |
| `flow`, `label` | a data path between nodes; its confidentiality | FLOW001-003, SYS015; `label` required | B pass | - | keep |
| `rate` | flow rate | FLOW003 (foreign flow without one) | - | - | keep |
| `age`, `size`, `latency`, `utilization`, `growth` | flow quantities and `bound` metrics | feed only `bound` claims, and every `bound` is Unresolved today (CLAIM003). `growth`, `utilization`: **none found**. Read by: `growth` in `parse.rs`, `fold.rs`, `check.rs` (quantity unit check); `utilization` only in `check.rs` (a metric name accepted in `bound`) | - | DS `offers age` | keep `age`, `size`, `latency` with the `bound` work; per word: `growth`, `utilization` keep-with-teeth or delete |
| `fanout`, `condition`, `transport` | flow annotations | parsed (`parse.rs`), value-checked (`check.rs`: `condition` must be `on_ok`/`on_err`, `transport` must be a known atom), folded to attrs (`fold.rs`); **no rule consumes the result** (LK would compare `transport` with a link's mechanism) | B plausible guesses, unverifiable | LK mechanism | per word: `fanout`, `condition` keep-with-teeth or delete; `transport` keep only if LK reads it |
| `producer`, `consumer` | code ends of a flow | SYS drift rules; reach anchors; the in ports of section 3 | - | - | keep |
| `contract`, `shape`, `versioning` | a data shape | `shape` required; binding rules; `versioning` consequence not verified | - | - | keep; verify `versioning` |
| `claim` | wrapper for one proposition | carries name, evidence, debt | - | - | keep |
| `noflow`, `reach` | no path / some path between nodes, over **declared flows only** | CLAIM001 | B pass; R `isolated` | `never`, `always` | keep; doc must say "declared flows" until CP N1-N3 |
| `never N uses A` | negative guarantee over code | CLAIM004; holds by silence today (CP F4) | pass | `forbid` (grant side) | keep |
| `bound` | a quantity limit | CLAIM003 always (undecided) | B pass | `within` | keep; it is the one home for budgets |
| `attests "..." on N` | an owner's statement with no proposition | requires `assumed`; never decided | B pass | `assumed`, `accept` | merge: an `attests` claim is an `assumed` with a sentence (section 7 row 9) |
| `assumed` | owner-asserted fact with a date | MDL008 for keys. link-staleness-opinion found **no code that compares `until` with today** | pass both | - | keep; make the date bite |
| `proof Ln` | required rung | default from config; opaque ladder. ES deletes it | B weak | CP certificate | delete (ES) |
| `evidence`, `tests`, `runnable`, `manual`, `vmodel`, `level`, `ref` (as evidence) | major-2 evidence spellings | MDL012 bridges; ES replaces all with `artifact`, `decision`, `verified_by` | - | `verified_by` | delete with ES slice 9. KR 3 still lists `manual` as "unchanged": fix |
| `satisfies`, `decides` | lower row meets higher; a decision governs | VMOD status roll-up; demotion gate | pass | `realizes` | keep |
| `verifies`, `refines`, `allocates`, `blocked_by`, `supersedes` | other V-model edges | `verifies` and `supersedes` are value-checked; **no rule found** for `refines`, `allocates`, `blocked_by`. Read by: `refines` has one plan-index edge (`plan_index.rs:501`); `allocates` and `blocked_by` appear only in the edge-verb name table (`ast.rs`), nothing consumes them. R gave `verifies` for the `verified_by` concept | - | `verified_by`; `satisfies` | delete `verifies` (ES removes the `kind test` row it served); per verb: keep-with-teeth (a rule) or delete. vmodel-v2 was not read: confirm first |
| `boundary`, `endorse`, `declassify`, `when` | section 1 | suppresses FLOW001/002; `when`: **none** | `boundary` B pass, R `gate`; `endorse` B pass, R `promote`; `declassify` pass; `when` **B wrong, R fail** | `provides secret.declassify via`; `taint sanitize` | DECIDED 2026-12-15: keep the head and the three words (A); delete `when`, `///` carries the sentence (B); `via` only on ambiguity (C). `when` is read by `parse.rs`, `fold.rs`, `fmt.rs` and no rule |
| `accept` | a decided finding stands, owned, dated | parks one finding; REATTEST; not for Unresolved (EXC016) | B pass; R `waiver` | `defer`, `hotfix` | keep |
| `defer`, `hotfix` | park a finding on a ticket | as `accept`, with a ticket; `hotfix` differs only by an expiry frob applies | B could not tell them apart | `accept`, `sorry` | DECIDED (D): debt forms consolidated, permanent vs temporary distinguished (debt-forms.md: `sorry`, `accept`, `exempt`, `assumed`); `defer`, `hotfix` fold into `accept ticket=` |
| `template`, `extend`, `excuse`, `excuses` | reusable node shape; add list clauses; atom does not apply | CAP004, MDL018 | B pass; R `exempt` | `accept` | keep; `excuse` to `exempt` (KR, confirmed) |
| `pack`, `version`, `digest` | pinned vocabulary pack | MDL004 | - | - | keep |
| `module`, `part of`, `namespace`, `use`/`include`, `as`, `alias`, `renamed_from`, `attr`, `for`, `on`, `of` | structure and identity | scoping; MDL012 on `renamed_from`, `include` | - | `include` is also a chain element | keep; `include` (file) is deprecated, delete at v1 |

### 5.2 Planning layer (implemented)

| Word | Meaning | Consequence | Litmus | Overlap | Action |
|---|---|---|---|---|---|
| `system`, `actor`, `goal`, `step`, `scenario`, `impl`, `page` | item heads | the PLAN family | - | - | keep |
| `realizes` | a scenario implements a goal | PLAN goal coverage | B pass; R `implements` | `satisfies` | keep both (KR 3) |
| `requires` | goal precedence | ordering rules; PLAN on crossing a system | B pass | DS `needs` (R gave `requires` for it) | keep |
| `one_of`, `exclusive` (group) | alternatives; at most one | MDL034, coverage | B pass | CC's step `exclusive` | keep |
| `non_goal` | out of scope | PLAN027 | pass | - | keep |
| `closed`, `open`, `unknown`, `_` | outcome set is fixed or may grow; the arm for the rest | exhaustiveness (MDL022), PLAN011 | B pass | - | keep; `closed` is the default and need not be written: report it as unneeded |
| `->`, `=>`, `end`, `ok`, `err` | chain, match, terminals | typing of scenarios | - | - | keep |
| `-!>` | continue on `ok`, collect the rest | error-set typing | **B wrong** (confidence 2); R `try` | - | KR keeps it with a doc fix; the poll says a doc fix is not enough (decision F) |
| `fails with` | the scenario's declared error set | checked against collected errors | B pass | - | keep |
| `handle` | arms for collected errors | exhaustiveness | B pass | - | keep |
| `retry`, `max`, `within`, `else` | repeat policy | MDL027, AMB003, PLAN016 | B pass | step `within` | keep |
| `ambient` | default fault policy | AMB rules | B guessed from the rest of the line; R `supervise` | - | `on_fault` (KR): B pass |
| `escalate` | hand the fault to the enclosing policy | AMB | **B pass, R first choice** | - | DECIDED (F): re-polled 5 times with Haiku, `propagate` won 4 of 5 (`escalate` reads as paging a human or raising severity). KEEP `propagate` |
| `terminate`, `restart` | fault policies | AMB; `restart` joins the repeated set (CP 8) | B: "the system is shut down" (scope unclear) | - | keep; doc line for `terminate`'s scope |
| `idempotent` | twice equals once | PLAN016 | pass both | - | keep |
| `sorry` | owed, not written | PLAN015; taints dependents | B roughly; R `pending`, `owed` | `defer`; V2 `planned:` | keep (D180) |
| `verified_by`, `for` | cites evidence, optionally for one obligation | PLAN005, PLAN006, VMOD014 | R `verifies` | `verifies` | keep |
| `chain`, waypoints, `entry`, `from`, `in node`, `on page`, `handler =` / `ui =` | impl realization and page graph | PLAN030-034 (planned), SYS015 | - | `in` | keep; `chain` rules are unbuilt, so today a waypoint chain is close to ceremony |
| `title` | bridged doc | MDL012 | - | `///` | delete at v1 |

### 5.3 Words the draft pages add

| Word | From | Consequence (as designed) | Litmus | Overlap | Action |
|---|---|---|---|---|---|
| `atomic`, `compensate S` | SP, CP | PLAN060, 061, 063 | pass both | - | keep |
| `within Q` on a step | SP | PLAN062, 063; derives `timeout` | B pass; R `bounded`, `deadline` | `bound latency`; `retry ... within` | keep; one word, three positions, one meaning ("a time budget"): say so once |
| `exclusive` on a step | CC | PLAN066-068 | **B wrong**: "the outcomes are mutually exclusive"; R `serialized`, then `exclusive` | `one_of exclusive` | rename (CC decision 1 option B): `serial` or `isolated`. Reusing a token to save a lexer entry is not worth a wrong guess |
| `shared N = SEL : D` | CC | RACE001, RACE002 | pass both | - | keep |
| `critical;` | ES, CP 9 | two kinds of evidence; no `sorry`, no `assumed` beneath it | **B wrong** ("high priority"); R `dual` | derived critical | keep the word (CP 12 polled it better); every message must say "needs two kinds of evidence" |
| `artifact NAME : LEVEL`, `decision` | ES | replace `vmodel { kind; level; }` | B pass (`decides`) | - | keep |
| `dimension`, `order`, `values`, `quantity`, `carried` | DS | lattices for guarantees | `carried` B weak; R `levels`, `lattice` | goals already write `attr dimension = action` | keep in packs; a model-level `dimension` item is rarely needed: decide if it is grammar at all |
| `offers`, `needs` | DS | GUAR001-004 | B pass; R misread `offers`, gave `requires` for `needs` | `provides`, `requires` | keep; four near-synonyms now exist, so each needs its one-line gloss in grmb-lexical |
| `config SEL` | DS | binds an offer to committed files | - | - | keep |
| `always S uses A` | DS | CLAIM006 | **B wrong**: "every path"; the design means "some path" | `reach` | drop the adverb (`claim { S uses A; }` is the honest dual of `never S uses A`), or keep `always`, define it as every path and make it class C |
| `link N : MECH { from; to; key; assumed }` | EF, LK | an edge every analysis reads; VMOD022, VMOD023 | B weak (read as a data channel); R `bridge`, `edge`, then `link` | `flow`; grammar productions named `link` (vmodel edges, chain arrows) | keep (CP 12: the owner's word); rename the two productions |
| `double`, `unit`, `stands_for` | EF 6.2 | a test fake counts only with a contract test | B pass; R `fake` | `link` (both are `assumed`) | keep |
| `via` on a boundary | CP 10; section 3 here | FLOW004, FLOW005 | B: "names the code that implements or evidences the check; the checker confirms it exists" (right about naming, wrong about the consequence); R `checker`, `verifier` | `verified_by` (the blind reader said "evidences") | keep `via`: it matches its three other uses. The doc line and FLOW004 must carry the meaning: "every way in goes through this unit" |
| `reach explicit` | RR 4.2 | replaced by `link` (EF 9b) | - | `link` | delete from RR |
| `on_fault`, `propagate`, `exempt` | KR | renames | `on_fault`, `exempt` confirmed; `propagate` confirmed 4 of 5 | - | see `escalate` |

## 6. Ceremony, and missing words

**Words with no consequence today (R2): delete, or attach the rule first.** `when` (boundary), `surface`, `fanout`, `condition`, `growth`, `utilization`, `refines`, `allocates`, `blocked_by`, and (until LK) `transport`; and a written `closed`. Deleted by ES and still in the table: `proof`, `evidence`, `tests`, `runnable`, `manual`, `vmodel`, `level`. Reserving a word "for a future rule" is how a table reaches 115 entries.

**Ceremony the tool could infer (R1).**

| Written today | Could be derived |
|---|---|
| `kind external` on a `foreign` node that owns nothing | from the two facts |
| `in node N` on an impl | from the owner of the `handler` unit; write it only when the unit is owned at May |
| `producer` / `consumer` selectors when both nodes have one matched port pair | LK's derived links |
| a `timeout` variant on a step with `within`; a `duplicate` arm | CP 8.5 derives both; SP 7.1 still writes `timeout` by hand |
| `impl ... for *` | the default when a step has one impl |
| `because=` on a grant whose `via` already says why | arguable: keep (grants are security) |
| the `claim NAME { ... }` wrapper around a one-line proposition with no evidence and no debt | `never jobs uses net;` at item position, named by its text; the wrapper only when it carries `verified_by` or `assumed` |
| `verified_by` on a boundary's `sealed` obligation | never owed: it is class B |

**Places where inference is ambiguous and a word must be required.**

| Place | Why |
|---|---|
| `clearance` | the default `Secret` makes an unclassified node accept everything. Trust has no default for this reason; clearance should have none either, or default to the lowest label |
| the enforcer of a boundary with zero or several candidates | section 3.3 |
| `via` on a grant when a provider exists for the atom | a direct use and a use through the wrapper are different permissions; a grant that does not say which is the wider one |
| the scope of `terminate` and `restart` (the scenario, the system) | the blind reader took `terminate` to shut the system down |
| `open` on a step bound to a foreign actor | a `closed` set on code the system does not own is a claim nobody can keep; require the word either way |
| which flow a link or a step rides when two flows join the same nodes | CP 10 picks "any at-least-once" by R4; fine for `R`, ambiguous for labels |

## 7. Inconsistencies between the new designs

| # | Topic | Conflict |
|---|---|---|
| 1 | **Two debt shapes for an unknown** | SP 4 (`accept CAP008`, `accept PLAN006`), DS 3.5 ("the only way past is `accept`") and RR 4.1 park an Unresolved finding with `accept`. EXC016, EF 9b and CC 4.2 forbid exactly that; the exits are a grant with an open slot, a `link`, or `verified_by sorry`. CP 8 says `accept` cannot discharge an undecided verdict *under critical*, implying it can elsewhere |
| 2 | **Two link objects** | EF 4: mechanisms are grammar words (`reflection`), whole-body digests, `until` required. LK: mechanisms are pack rows (`reflect`, plus `event db spawn ffi`), a site fingerprint, an ack. link-staleness-opinion: no required date at all. RR 4.2 still defines `reach explicit` |
| 3 | **Three sanitizer spellings** | `boundary ... declassify`, `provides secret.declassify via SEL` (shipped, CLAIM005), `taint { sanitize SEL }` (CAP 9, unparsed). Section 3.6 joins them |
| 4 | **Rule ids** | PLAN063 is `plan-fact-refuted` (SP 6), `plan-keyword-refuted` (CP 12, proposed), and carries reasons from three pages for two entity kinds (step keywords: CP 8.4 and CC 4.1, 4.3; boundaries: CP B1). PLAN070 is a planning id on an architecture entity. "Step fact" (SP, grammar) and "step keyword" (CP) are one thing. CAP006 means "unresolved use, Warn" in CAP 13 and something else in code; CAP008 supersedes the former |
| 5 | **Two proof mechanisms, two premise lists** | the `proof L1..L5` rung ladder (implemented, `[grimble] default_proof`) against ES ("no `proof`") and CP's certificate. Inside the new pages: CP P1-P10 and CC Q1-Q8 are separate lists with a separate "premises certificate" (CC 5.3). And "automatic `static` item" (ES 4, SP 1) is the old name for what CP says may only exist with a certificate |
| 6 | **Who approves** | LK 7 and CAP 10: an attester at a TTY, `unattested`. IA: a tier per risk class, `unapproved`, and a human need not be present. `owner=` is "who carries it" (IA 6.3) and "the attester" (SP 4) |
| 7 | **Levels** | four reach levels (ES 4.1), five (RR 2), a different order (SP 5), and EF 9b merges them into anchor sets. "component" means a node kind, a reach level and a V-model row (`component_design`) |
| 8 | **Critical** | ES 5: every boundary and every `never`/`noflow` claim is derived critical. CP 9: critical follows need, never reach. CC 6: reach (overridden by a note). EF gap 5: the second kind for a `never` claim is a ritual. A `retry` raises the tier; a `restart` that repeats the same write does not (CP 9.1) |
| 9 | **Derived or written** | SP 3.4 and PLAN062 require the author to write `timeout`; CP 8.5 derives it. SP 3.3 requires `S` in each failure arm; CP derives its placement (still CP's open decision 1) |
| 10 | **`attests` + `assumed` + `accept` + `sorry`** | a weakness the team lives with can be written four ways, with four different gates |
| 11 | **Boundary evidence** | grmb-entities: `verified_by` on a boundary is MDL000. ES, SP, DS examples write it. RR's subsystem rule cannot be met by the test it needs (U8) |
| 12 | **Defaults** | unknown fails closed (SP 4, CP rule 2) against: `clearance` defaults to `Secret`; an unresolved use gates only below `trusted` today (CP F1); a `never` claim holds by silence (CP F4); `noflow` holds over declared flows only |
| 13 | **KR against ES and this poll** | KR keeps `manual` (ES deletes it) and renames `escalate` (the poll here passes it both ways) |
| 14 | **`grmb-lexical` 2.6** | says `via` "has no planning meaning" and is reserved "only for capability grants"; CP adds it to boundaries. `forbid`, `ceiling`, `forbids`, `uses`, `except` are grammar words outside the table the keyword test checks |

## 8. A minimal core

What a model needs in order to say everything the rules check. Everything else is a pack row, a derived fact, or deletable.

| Group | Words | Count |
|---|---|---|
| structure | `module`, `use`, `namespace`, `pack`, `template`, `extend`, `alias`, `attr` | 8 |
| architecture | `node`, `kind`, `owns`, `clearance`, `flow`, `label`, `rate`, `producer`, `consumer`, `contract`, `shape` | 11 |
| authority | `may`, `forbid`, `at`, `via`, `provides`, `ceiling` | 6 |
| trust change | `boundary`, `endorse`, `declassify`, `ensures` (and `via`) | 4 |
| claims | `never`, `noflow`, `reach`, `bound` | 4 |
| planning | `system`, `actor`, `goal`, `step`, `scenario`, `impl`, `page`, `realizes`, `requires`, `one_of`, `open`, `retry`, `handle`, `fails with`, `on_fault`, `end` | 16 |
| step promises | `idempotent`, `atomic`, `compensate`, `within`, `serial` (CC's `exclusive`) | 5 |
| evidence | `verified_by`, `for`, `artifact`, `decision`, `satisfies`, `critical` | 6 |
| debt (R5) | `sorry`, `accept`, `assumed` | 3 |
| escapes that are graph facts | `link`, `double`, `shared` | 3 |
| guarantees | `offers`, `needs` | 2 |

About 68 words against roughly 140 today counting the drafts. The cut is: the ten unread words, the seven ES deletions, `defer` and `hotfix`, `attests`, `excuse`/`excuses` folded into one `exempt`, the unread V-model verbs, `dimension` moved to packs, `always`, and the major-2 bridges at v1.

## 9. Cleanup tasks, ranked

| # | Task | Why first |
|---|---|---|
| 1 | Boundary slice B1: accept `verified_by` on a boundary, require the predicate, require one negative item; amend RR 2 for it | closes the cheapest waiver in the language with no code facts |
| 2 | One rule for unknowns: remove every `accept` of an Unresolved finding from SP 4, DS 3.5, RR 4.1 and state the three exits once, in grmb-selectors-exceptions 7 | R5; four pages contradict a shipped rule |
| 3 | Per parsed-but-meaningless word (`when` is already deleted by ruling B; `surface`, `fanout`, `condition`, `growth`, `utilization`, `refines`, `allocates`, `blocked_by`, `transport`): keep-with-teeth or delete, after confirming against vmodel-v2 and the corpus; MDL000 names nothing to migrate to | R2; pre-v1 is the only free moment |
| 4 | DONE on dev-next: `clearance` required, no default (MDL008); migrate the corpus when it merges | R4; one line of kernel |
| 5 | Reconcile the link pages into LK: delete EF 4's grammar and RR 4.2, record the pin decision | two grammars for one item before either is built |
| 6 | Rule-id pass: split boundary findings into FLOW004/FLOW005; one slug for PLAN063; "step keyword" everywhere; retire the CAP006 row of CAP 13 | ids freeze at 0.533 |
| 7 | Rename the step fact `exclusive` and fix `always` (section 5.3) before either is implemented | both failed blind |
| 8 | Add the missing words to `keywords.rs` and the 2.6 table (`forbid`, `ceiling`, `forbids`, `uses`, `except`, `outside`), with the test that compares table and parser | the table is "the single source" and is not |
| 9 | Join the sanitizer spellings: CLAIM005 reads `declassify` boundary enforcers; deprecate `provides secret.declassify` | section 7 row 3 |
| 10 | Boundary slices B2-B3 (ports, G3, G2 rows, FLOW004/005), shared with LK K0 and K4 | the bypass refuter |
| 11 | One premise list: fold CC's Q1-Q8 into CP's certificate; replace "automatic `static` item" in ES and SP with "certificate" | section 7 row 5 |
| 12 | Report unneeded words (`closed`, a redundant `via`, `in node`, a hand-written derived arm) through the one PLAN065-style rule | keeps R2 true after the cleanup |

## 10. Owner decisions

All six decided on 2026-12-15.

| | Question | Decision |
|---|---|---|
| A | Boundary head | KEPT: `boundary NAME endorse FLOW : A -> B` (or `declassify`); design in boundaries.md |
| B | The predicate | `when` DELETED; the `///` doc carries the sentence |
| C | Enforcer check | by entry port; `via` written only on ambiguity |
| D | Debt forms | consolidated; permanent vs temporary distinguished (debt-forms.md: `sorry`, `accept`, `exempt`, `assumed`) |
| E | `clearance` default | `clearance` required, no default; built on dev-next (MDL008) |
| F | Polled symbols | `escalate`/`propagate` re-polled 5 times with Haiku: `propagate` won 4 of 5 (`escalate` reads as paging a human or raising severity). KEEP `propagate`; keep `-!>` |

### 10.1 Haiku litmus results, 2026-12-15

- Pass: `accept`, `exempt`, `assumed`, `sorry`, boundary `endorse`, `enforcer`, `double`, `clearance`, `enforced`.
- FAIL: `routed` (read as "delegated"). Rename before slice B2; candidates `covered`, `mediated`.

## 11. What was not read

- **Read in full**: `keywords.rs`; CP; LK; KR; the README index; grmb-entities 4 (top), 4.4, 4.6; grmb-grammar-scoping 4.10; grmb-lexical 2.6; `kernel.rs` flow findings; the boundary arms of `parse.rs` and `check.rs`.
- **Read in part** (summary, grammar, rule tables, decisions; not every section): SP (1-6, 7.1, 7.4, 8-10), CC (1-4.2, 6, 7, 12), ES (3, 5-7 and the header lines), EF (3, 4, 9), DS (3.1, 3.2, 3.5, 3.6, 7), IA (1, 2, 4, 6.3, 11), RR (2, 4.2), link-staleness-opinion (1-3), CAP (2, 5.3 by grep, 9), grmb-selectors-exceptions (7.1), the planning grammar EBNF.
- **Not read**: vmodel-v2 (so the V-model verbs' consequences are from a grep only), planning-semantics, planning-binding-and-chains, planning-ambient-faults beyond a grep, the binding pages, the rule-family pages, grmb-rules beyond greps, grmb-model-substrate, every `.grmb` corpus file, and `grimble-bind` beyond `caps.rs` comments, `taint.rs` header and `relation.rs:592`. No ticket body was read. No code was run; `grimble check` was not run against any claim here.
- **Prior art**: three web searches (Pydantic `model_construct`; CodeQL barriers and barrier guards in models-as-data; FastAPI dependency scopes). Pysa, Semgrep, Joern, Spring Security, Zod, class-validator, Eiffel, Dafny and the capability systems are from memory.
- **Litmus**: one Haiku sample per direction; snippets carried surrounding syntax, which helps the blind reader (`ambient` was guessed from `restart max 3`). Words not polled are marked "-".

## Re-poll (coordinator, one Haiku sample)

- `routed` renamed to **`mediated`** (decided). Ranking: `mediated` ok (clearest about control) > old `routed` ok (path only) > `covered` poor (reads as tests or insurance).
- Owner ruling 2026-12-15: the final word is **`sealed`** (the owner reads a castle, drawbridge and moat: every way in is sealed). `guarded` was interim: "guard" overlapped the port/enforcer vocabulary and concurrency.md `guarded_by`; `mediated` and `routed` came earlier (`mediated` was chosen from one sample). Not re-polled.
- `pure`: good. Add "no side effects" to its page and say plainly whether determinism is implied.
- `explain critical`: good; the output names the requirement the failure breaks.
- `duplicate` read as "makes a copy" (poor) when asked as the idempotent-safe-repeat modifier; keep `idempotent` (passed earlier) as the only spelling and do not introduce `duplicate` in that sense.
