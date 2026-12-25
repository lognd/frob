# Boundaries: a trust or label change that is bound to a flow, a level pair, an enforcer and evidence

> **Status:** draft | **Owner:** grimble | **Decisions:** owner rulings A, B, C, E of [language-audit.md](language-audit.md) 10 applied; section 14 open | **Audience:** contributor | **Implementation:** planned

One purpose: specify the `boundary` item after the owner's rulings, so that nothing about it floats free: every boundary is bound to one flow, one level pair, the code that enforces it and the evidence that the code refuses. It replaces LA 3 (the recommended design of the audit), CP 4 B1, CP 10 row 1 and CP slice 12. A proposal; it edits no other page (section 13 lists the edits owed). Abbreviations: LA [language-audit.md](language-audit.md), LK [links.md](links.md), CP [code-proofs.md](code-proofs.md), RR [reach-rules.md](reach-rules.md), EF [evidence-foundations.md](evidence-foundations.md), IA [independent-approval.md](independent-approval.md), CC [concurrency.md](concurrency.md), ES [evidence-strength.md](evidence-strength.md), CAP [capabilities.md](capabilities.md), SP [step-properties.md](step-properties.md). Examples use the bank of SP 7.

| Ruling | Owner's answer | What this page does with it |
|---|---|---|
| A | keep `boundary NAME endorse FLOW : A -> B` (or `declassify`); the sentence is the `///` doc | section 1; the head binds flow, direction and levels, so they are never inferred |
| B | delete `when`; no `ensures` | section 1 and 6.3: the `///` sentence is required and is one facet of the boundary's fingerprint |
| C | enforcer checked by **entry port**, enforcer shapes G1-G3, `via` only on zero or several candidates | sections 3 to 5 |
| E | `clearance` is required, no default | section 2 row 3; slice B0 |

Rules used as tests throughout (LA's R1-R6): implicit is fine except where ambiguous; no word without a consequence; a word has teeth in both directions; unknown fails closed; one debt vocabulary; the Haiku litmus. This page adds **no keyword**: it removes `when`, and `via` gains one position.

## 1. Statement and grammar

A boundary says: **on flow `F`, data at level `A` becomes level `B` only by passing the enforcer.** `endorse` raises trust at the receiving node; `declassify` lowers a label at the sending node.

```
boundary = doc "boundary" name ( "endorse" | "declassify" ) ref ":" ident "->" ident
           [ "via" selector { "," selector } ] ( ";" | "{" { verified_by | alias_etc } "}" ) ;
doc      = "///" text { "///" text } ;          (* required on a boundary *)

/// only signed-in users reach the ledger
boundary b_session endorse f_web_api : authenticated -> trusted {
  verified_by "tests/integration/test_session.py::test_rejects_forged_token";
  verified_by "tests/integration/test_session_prop.py::test_any_tampered_token";
}
```

| Part | Written | Why it is written, or why not |
|---|---|---|
| `///` sentence | always | it is what a person and a reviewer read; `explain`, FLOW004 and the review packet print it. A boundary with no sentence is MDL008 |
| name | always | the identity that `accept`, `explain`, evidence and the approval row cite |
| `for sends` / `for returns` | only on a flow with two data directions, when the pair fits one of them | built (language-v2 L5): the boundary acts on that direction only; a direction the flow does not carry is MDL009 `part-not-on-flow`; a boundary with no part acts on every direction |
| `endorse` / `declassify`, flow, `A -> B` | always | what FLOW001 and FLOW002 check; inferring them is where two boundaries on one flow become ambiguous (LA 10 A) |
| `via` | only when FLOW005 asks (section 4) | R1: one candidate is inferred and printed |
| `when "..."` | never | removed: MDL000 "`when` is gone: write the sentence as a `///` line above the boundary". No rule read it (LA 1) |
| `verified_by` | always | the `enforced` obligation (section 6); `verified_by sorry` is the written debt |

## 2. What a boundary is bound to

Five bindings. "Unbound" is always a finding, never a silent pass, and **a boundary no longer silences FLOW001 or FLOW002 by existing**: it trades that finding for the obligations of section 6.

| # | Binding | Bound to | Found by | Unbound is |
|---|---|---|---|---|
| 1 | flow | exactly one `flow` | the head's ref | MDL006 |
| 2 | direction | the lattice of the keyword | `endorse`: `A`, `B` are trust levels and `A < B`. `declassify`: labels and `A > B` | MDL009 (S10) |
| 3 | level pair | the flow's two ends | `endorse`: the boundaries of a flow form **one chain** from the source node's trust to the destination node's trust, each `from` equal to the previous `to`. `declassify`: `A` is the label the flow `sends` or `returns` and `B` is at or below the destination's `clearance`, which is required on every node (ruling E: a node with none is MDL008; the fix line prints the highest label of its inbound flows and never applies it) | MDL009 `pair-not-on-flow`; a gap in the chain is FLOW002 naming the missing step; two boundaries with one `(kind, flow, A, B)` are MDL001 |
| 4 | enforcer | one unit (or a written set), owned by the node at the checking end | inference or `via` (section 4) | FLOW005 |
| 5 | evidence | the enforcer, through an entry port | `verified_by` items judged by section 11 | PLAN005 (none cited), VMOD021 (cited, does not count) |

The sentence is bound last, by judgement: an independent reviewer answers whether the enforcer and the cited tests mean what it says (section 6.3, 10.3). A boundary nothing needs (the flow raises no trust, or its label already fits the clearance) is reported as unneeded, the PLAN065 treatment (non-gating).

## 3. Ports and enforcers

A **port** is LK 3.1's fact: a route registration, a queue subscription, an RPC method, a CLI entry (in), or a client call, a publish, a spawn (out).

| Kind | The checking end | The boundary's ports |
|---|---|---|
| `endorse` | the **receiving** node: the check must run before the data is used | in ports of the destination node that the flow's crossing reaches (the units its `sends` and `returns` pass through, flows-v2.md 3.1), plus any in port there that a derived or declared link from an out port of the source node reaches |
| `declassify` | the **sending** node: a redaction done by the receiver means the data already arrived | out ports of the source node that the flow's crossing reaches or that link to the destination; when the destination has no LK mechanism (a log, a file, stdout) the use sites of the sink atoms (`stdio.write`, `log.*`, `fs.write`, `net.connect`) that the flow's crossing reaches |

An enforcer `E` **covers** a port in one of three shapes, a closed list:

| Shape | Recognised as (`endorse`) | The same shape for `declassify` |
|---|---|---|
| **G1 token** | `E` returns type `T`; the port's handler takes a parameter of type `T`; `T` is constructed only inside `E` | the payload argument at the out port has type `T`, built only inside `E` (`PublicUser`, a `Redacted` newtype) |
| **G2 attachment** | a framework row says the registration runs `E` before the handler: path, router or app `dependencies`, middleware, a decorator, a filter chain, `@PreAuthorize`, a guard | a framework row says the response or message passes through `E` before it leaves: `response_model=`, a serializer class, `@JsonView` |
| **G3 dominating call** | the handler `Must`-calls `E`, and every state-changing use is dominated by the non-rejecting branch of that call | the payload at the out port derives only from `E`'s result |

`E` must be **able to refuse** (`endorse`: a rejecting exit, that is a raise, an error return or a 401/403/422 row) or **able to change** (`declassify`: some path returns something other than its argument). An enforcer that cannot is refuted, as a compensation that writes nothing is (CP 8). G2 and the port facts are pack rows shared with LK K0 and K4; a framework with no rows is judged by G1 and G3 only.

## 4. The enforcer: inferred with one candidate, `via` with none or several

`cand(p)` is the set of units that cover port `p` and can refuse (or change).

| Situation | Result |
|---|---|
| exactly one unit is in `cand(p)` for every port | **inferred**; `grimble explain boundary NAME` prints it, its refusing line and the shape per port. Nothing written |
| several units are in every `cand(p)` (a session check and a rate limiter that can 429) | the one with a `Must` use of a pack `verifier` row (`jwt.decode`, `hmac.compare_digest`, a session-store read) is inferred and the others printed as "not chosen"; still several: **FLOW005** `several` |
| one unit covers most ports and the rest have no candidate | not ambiguity: the rest are **FLOW004** `port-bypassed`, naming the unit |
| the ports divide between different units and none is uncovered (cookie session on one router, API key on another) | **FLOW005** `split`: write `via a, b` or split the flow. A set is **never inferred**: a wrong guess would pass silently (the rate limiter on the second router would be taken for its enforcer) |
| no candidate on any port | **FLOW005** `no-candidate`: write `via`; the ports are then judged against it by G3 |
| `via` written and equal to what would be inferred | reported once as unneeded (PLAN065 treatment), not an error |
| `via` written | teeth in both directions: every port not covered by a named unit is FLOW004, every named unit must cover at least one port (`via-enforces-nothing`), and each named unit owes its own negative item (section 6) |

A `via` unit is refused with **FLOW005** and a reason when it: cannot refuse or change (`via-cannot-refuse`); is test code or a `double` (`via-not-product`); is at the wrong end, that is the sender for `endorse` or the receiver for `declassify` (`enforcer-wrong-end`); is owned by a node below level `B` or by a node that is neither end of the flow (`enforcer-off-flow`, S4); or is an external callee with no `verifier` row (`external-no-row`: wrap it in an owned unit, or add the row).

## 5. Every situation where the binding could be ambiguous

**D** detected with nothing written, **I** inferred and printed, **W** a written word is required. Messages are the first line of the finding; each also prints the sentence and a `fix` line.

| # | Situation | Outcome | Message |
|---|---|---|---|
| S1 | two boundaries on one flow, different lattices (an `endorse` and a `declassify`) | **I**: independent; each has its own end, ports and enforcer | none |
| S2 | two `endorse` boundaries on one flow (authenticate, then authorise) | **D**: legal only as a chain (section 2 row 3). On every port the enforcer of the earlier step must run first: G2 attachment order, G1 (the later enforcer takes the earlier token) or G3 domination. Equal pairs are MDL001; overlapping pairs are MDL009 | `FLOW004 boundary b_authz: bypassed (order-reversed)  POST /ledger/adjust runs require_admin before verify_session`; order not decidable: Unresolved `order-unknown` |
| S3 | one enforcer serves two boundaries | **I** when they are on two flows (web and mobile into `api`): each boundary keeps its own ports and its own negative item, and `explain` prints `also enforces b_mobile`. **D** when they are two steps of one chain: one check cannot be two conversions | `FLOW005 boundary b_authz: the enforcer is unclear (same-enforcer-in-chain)  verify_session already enforces b_session on this flow; merge the two boundaries or name the second check` |
| S4 | the flow has several entry ports | **D**: the rule is universal, every port needs an enforcer; shapes may differ per port and are printed per port | `FLOW004 ... (port-bypassed)` (section 7) |
| S5 | the same handler is reachable through a second port (a queue consumer, a CLI entry, an admin router, a GraphQL resolver) | **D**, default-deny. A network-facing in port (`http`, `rpc`) of the destination node that no flow's `consumer` covers is `port-unmodelled`: anyone can call a listening route. A `queue`, `spawn` or `event` in port is one when an out port of a lower-trust node reaches it; a declared link from a lower-trust node into a unit behind the ports is `link-into-boundary` | `FLOW004 boundary b_session: bypassed (port-unmodelled)  api/routes_admin.py:14 POST /ledger/adjust belongs to no flow`. Reported once per port, on the boundary of the lowest-trust flow into the node |
| S6 | the boundary's flow is split across nodes (a gateway or CDN edge checks, the service trusts) | **W**, in the model, not with `via`: an enforcer in a third node is `enforcer-off-flow`. Write two flows through the gateway node and put the boundary on the first; a direct route into the service is then S5 | `FLOW005 boundary b_signed: the enforcer is unclear (enforcer-off-flow)  edge/auth.py::check is owned by node gateway, which is not an end of f_play; model the hop: flow web -> gateway, flow gateway -> api` |
| S7 | the enforcer lives in a shared library node | **I** when that node's trust is at or above `B` and the enforcer site (attachment, parameter or call) is in the destination node; otherwise `enforcer-off-flow` | as S6, with "is below `trusted`" |
| S8 | the enforcer is renamed or moved | **I** when inferred: found again; the `enforcer` facet (6.3) carries over when exactly one unit has the old body digest. **D** when `via` was written | `MDL006 boundary b_webhook: via "api/webhooks.py::check_signature" resolves to nothing; api/security/webhook.py::check_signature has the same body: update the selector` |
| S9 | a refactor makes the tool infer a different enforcer (the session dependency is removed and the rate limiter is now the one unit on every port) | **D** by the pin: the inferred unit is in the approval's fingerprint, so the approval is stale and names old and new. Also by evidence: the negative item's asserted refusal (401) is not a rejecting exit of the new unit (429): `not-negative` (section 11). A new second candidate on every port is FLOW005 `several` | `boundary b_session: approval stale (enforcer)  was api/auth.py::verify_session, now api/limits.py::throttle; if intended, a new review is needed, else restore the dependency` |
| S10 | direction mix-ups | **D**: wrong lattice; `endorse` that lowers or `declassify` that raises; the enforcer at the wrong end | `MDL009 boundary b_payout: declassify lowers a label, and Internal -> Secret raises it; write the pair as before -> after`; `MDL009 boundary b_x: endorse takes trust levels; Pii and Internal are labels: use declassify`; `FLOW005 ... (enforcer-wrong-end)` |
| S11 | framework-wired enforcers (`Depends`, filters, middleware, decorators): nothing "passes through" on the call path | **I** by G2 rows. A framework with no rows: G1 and G3 only, so usually **W** | `FLOW005 ... (no-candidate)  no enforcer rows for framework "bottle"; name the unit with via` |
| S12 | the enforcer is in a base class | **I**: G3 on the framework's entry method (`dispatch`, `handle`) through a resolved inheritance chain, or a G2 row for the mixin. A subclass that overrides the covered method without calling up is a `Must` witness. An unresolved or multiple-inheritance order is Unresolved | `FLOW004 ... (enforcer-overridden)  api/views.py:40 AdminView.dispatch overrides AuthView.dispatch and does not call it` |
| S13 | middleware order: the enforcer is attached after the route, under another path prefix, or behind a layer that answers first (a cache) | **D** where the framework row says order matters (Express, Koa, Spring matchers, axum layers) and the order is readable; else Unresolved | `FLOW004 ... (enforcer-after-port)  app.ts:12 app.use("/api", router) is registered before app.ts:19 app.use(auth)`; `order-unknown` when registration order spans files the adapter cannot order |
| S14 | conditional enforcer | attachment under a condition that folds true: an enforcer; folds false: none (`port-bypassed`); reads config or the environment: **Unresolved** `enforcer-conditional`, required. A G3 call that does not dominate (`if user.is_staff: verify()`) is `port-bypassed` with the line it fails to dominate. A product-code write to an override table is `enforcer-overridden`. A skip **inside** `E` (an allow-list) is `E`'s correctness: evidence and the reviewer's question, not routing | `FLOW004 boundary b_session: undecided (enforcer-conditional)  api/app.py:22 if settings.AUTH_ENABLED: app.add_middleware(Auth); make it unconditional, or cite a test that enters at each port` |
| S15 | async and queue hops | **D**. A subscription is an in port like a route (S5). A token that crosses a queue is rebuilt by deserialisation: `token-forged`, unless only out ports of the same node reach that subscription (the value was built by `E` earlier, over a derived link). Endorsement never travels to another node: that hop is another flow with its own FLOW002. A check followed by an `await` before the use is CC's check-then-act (PLAN066), not a boundary finding | `FLOW004 ... (token-forged)  jobs/worker.py:9 Session.model_validate_json(msg) builds the token outside verify_session, on topic "tasks" that node web can publish to` |
| S16 | generated code | committed generated code is code. **Ports made at run time** (an auto-CRUD router, an admin site, a schema-built resolver) are a `Must` use of a "generates ports" row: Unresolved `port-unknown`, required. An uncommitted generated enforcer does not resolve (MDL006). An unexpanded attribute macro or unresolved decorator on a handler is Unresolved `enforcer-opaque` until it has a G2 row | `FLOW004 boundary b_session: undecided (port-unknown)  api/admin.py:6 CRUDRouter(schema=Account) registers routes the tool cannot list` |
| S17 | the value is checked, then the unchecked one is used; or the token is changed after the check | **D**: `raw-after-check`, `token-mutated` | `FLOW004 ... (raw-after-check)  api/routes.ts:14 Transfer.parse(raw) returns req, and api/routes.ts:19 writes raw.amount: use the parsed value` |

## 6. What a boundary owes, and its evidence

### 6.1 Obligations

| Obligation | Class | Says | Discharged by | Never by |
|---|---|---|---|---|
| `bound` | A | section 2 rows 1 to 3, and a sentence exists | the model | - |
| `enforcer` | B | one unit (or a written set) is the check | inference, or `via` | evidence |
| `sealed` | B | every port is covered by the enforcer | refuted by FLOW004 from one `Must` witness. Proven only by a **routing certificate** (10.2). A port whose coverage is undecided is discharged for that port by a negative item that enters at that port | a test alone, for the whole boundary: a test shows one door |
| `enforced` | C, derived critical (ES 5) | the enforcer refuses what the sentence says must be refused | two kinds of evidence (ES 5), at least one item **negative** (section 11); with `via a, b`, one negative item per unit | a certificate: nothing static says what a check checks |

### 6.2 Routing certificate against negative test

| | Routing certificate | Negative test |
|---|---|---|
| question | is there a way in that skips the enforcer? | does the enforcer refuse? |
| quantifier | every port (universal) | one port (existential) |
| produced by | the tool, from registration facts; printed by `grimble explain proof BOUNDARY sealed` | the author; cited with `verified_by` |
| cannot show | that the check is right | that no other door exists |
| before CP slice 1 | does not exist: `sealed` reads `not refuted (7 ports covered)`, which is not a pass and not a finding | owed today |
| absent | no finding (FLOW004 still refutes) | PLAN005 / VMOD021, an Error for a critical obligation |

A positive test (a valid token is accepted) is evidence of nothing for a boundary: a system with no enforcer passes it. It may be the second kind; it is never the negative item.

### 6.3 The sentence and the fingerprint (ruling B, decided)

**Decided: the `///` text is hashed, as one facet, and it is cheap.** The fingerprint is facet-wise in the manner of LK 5.2: `sentence` (the doc text with `///` markers removed and whitespace runs collapsed, so re-wrapping changes nothing and any changed word does), `pair` (kind, flow, `A`, `B`), `enforcer` (unit identities, and whether written or inferred), `refusal` (the body digest of each enforcer; for a unit in a generated file, the digest of the generator input its row names), `evidence` (the cited selectors). Ports are **not** a facet: adding a route must not ask for a review; ports are checked by the tool on every run.

What a changed facet does:

| Consumer | Effect of a reworded sentence (or any other changed facet) |
|---|---|
| the boundary's independent approval (10.3) | stale: the reviewer judged "this enforcer and these tests mean this sentence", and the sentence is no longer that one. This is the precise sense in which rewording makes the evidence stale |
| an `accept` on the boundary | stale, as IA 6.2 (the claim it accepted changed) |
| the review packet and the release report | the old and new sentence are shown side by side |
| the cited test items | **not un-counted.** Nothing static relates a test to a sentence, so the only way to clear such a state would be a re-cite nobody reads; a typo fix would void two tests and train blind renewal (LK 5.2's argument against whole-body digests). Reach, mocks and negativity are re-judged on every run anyway, and a release needs passing runs at its commit (EF decision 6) |

Cost: one digest of text the parser already holds, stored in the `[[approval]]` row that IA defines. No new file, no new rule id. The teeth it gives the sentence (R2, R3): without a sentence the boundary is rejected; with one, changing it costs a review.

## 7. Rules and messages

| Rule | Class | Fires when |
|---|---|---|
| FLOW001, FLOW002 (changed) | A | as today, and the suppressing boundary must be `bound` (section 2). When the tool sees a unit covering every port of an uncovered flow, the fix line prints the declaration text with a `NAME` and sentence placeholder; never applied (as LK 8.3) |
| **FLOW004** `boundary-bypassed` | B | Error from a `Must` witness, with a reason. **Unresolved, required** (the word `undecided` in the message) when a port's coverage cannot be decided |
| **FLOW005** `boundary-enforcer-unclear` | B | section 4: `no-candidate`, `several`, `split`, `same-enforcer-in-chain`, `via-cannot-refuse`, `via-not-product`, `via-enforces-nothing`, `enforcer-wrong-end`, `enforcer-off-flow`, `external-no-row` |

FLOW004 reasons. Decided (each needs one `Must` witness and no completeness, so the rule can ship before any proof exists):

| Reason | Witness |
|---|---|
| `port-bypassed` | a port with complete registration facts and no enforcer of any shape |
| `port-unmodelled`, `link-into-boundary` | S5 |
| `enforcer-after-port`, `order-reversed` | S13, S2 |
| `enforcer-overridden` | a product-code write to an override table (`dependency_overrides`, a permissive matcher before the covered one), or S12 |
| `token-forged` | G1: `T` built outside `E`: `model_construct`, a struct literal outside the owning module, `as T`, `cast`, `object.__new__`, `transmute`, a `Deserialize` derive, S15 |
| `token-mutated` | G1: a field of a `T` value assigned outside `E` when `T` is neither frozen nor validated on assignment |
| `raw-after-check` | G3: the value passed to `E` reaches a state-changing use (or the out port) beside or instead of `E`'s result |
| `enforcer-never-refuses`, `enforcer-passes-through` | `E` has no rejecting exit (`endorse`); every path of `E` returns its argument (`declassify`) |

Undecided, required (R4): `port-unknown` (S16, a route table built by calls), `enforcer-conditional` (S14), `order-unknown` (S2, S13), `enforcer-opaque` (S16). Exits, in the one wording of EF decision 10 as it applies under a critical obligation: make the code readable to the adapter; or, for a named port, cite a negative item that enters at it; or a written `verified_by sorry` (an Error at every gate here, because a boundary is critical). `accept` parks a **decided** FLOW004 only (EXC016), at class `accept-critical`, tier `dual`.

```
error FLOW004 boundary b_session: bypassed (port-bypassed)
  says        "only signed-in users reach the ledger"
  enforcer    api/auth.py::verify_session            inferred: covers 7 of 8 in ports of flow f_web_api (G2, router dependency)
  uncovered   api/routes_admin.py:14  @admin.post("/ledger/adjust")   admin = APIRouter()   no dependency, no token parameter
  reached by  web/src/admin/adjust.ts:9  call("POST", "/ledger/adjust")   [derived link, http, Must]
  fix         register the route on the covered router, or take `session: Session` as a parameter

error FLOW005 boundary b_webhook: the enforcer is unclear (several)
  says        "a settlement notice is acted on only when the payment network signed it"
  port        api/webhooks.py:8  @app.post("/paynet/settle")
  candidates  api/webhooks.py::check_signature   G3  called at L11, refuses at L31 (raise HTTPException(401))
              api/schemas.py::SettleEvent        G1  parameter `event: SettleEvent`, refuses with 422
  fix         name the one that makes the data trusted:
              boundary b_webhook endorse f_paynet_api : foreign -> trusted via "api/webhooks.py::check_signature" { ... }

error VMOD021 boundary b_payout: no negative item (not-negative)
  says        "only the payout token and the amount leave for the payment network"
  cited       tests/unit/test_payout.py::test_wire_has_amount   reaches api/payout.py::to_wire, asserts wire["amount"] == 50
  owed        one test that reads what to_wire returns (or the request at api/payout.py:22) and asserts the account number is not in it
```

## 8. One spelling for a sanitizer

Three spellings exist or are planned (LA 0 finding 3). **One remains: the enforcer of a `declassify` boundary.**

| Today | Becomes | Migration |
|---|---|---|
| `boundary NAME declassify FLOW : A -> B [when "..."]` (shipped; suppresses FLOW001 with no code binding) | the one spelling, with section 2's bindings | `when` text moves to the `///` line; add `verified_by`; `via` only if FLOW005 asks |
| `provides secret.declassify via SEL;` on a node (shipped; the opt-in CLAIM005 lexical taint) | removed. CLAIM005 reads as its sanitizer set the enforcers of every `declassify` boundary whose flow leaves the node that owns the function and whose `A` is at or above `Secret`, and runs when such a boundary exists | pre-v1, no bridge: MDL000 "`provides secret.declassify` is gone", and the message prints the replacement with `SEL` as the `via` unit. Where the secret leaves to a log or stdout, the model gains what it was missing: a sink node and a flow (3 lines, printed) |
| `taint NAME { ... sanitize SEL; }` (CAP 9, planned, unparsed) | the `sanitize` clause is never added. A taint's sanitizers are the enforcers of the `declassify` boundaries on flows out of the tainted node whose `A` meets the taint's source label; `source` and `sink` stay | edit CAP 9.1 before it is built |

```
node logs : foreign { kind external;  clearance Internal; }
flow f_api_logs : api -> logs { label Secret;  producer "api/**"; }
/// secrets are masked before anything is logged
boundary b_redact declassify f_api_logs : Secret -> Internal { verified_by "tests/unit/test_redact.py::test_key_is_masked"; ... }
```

Its ports are the `log.*` and `stdio.write` sites under `api/**` (section 3), so CLAIM005's finding and FLOW004 `port-bypassed` are one finding with one fix. TYPING004 (a TypeScript `as T` on parsed JSON with no validator) is `token-forged` seen from the lint side; its validator vocabulary becomes the `verifier` rows, one table.

## 9. How framework enforcers appear (derived, never written)

A boundary item is **never derived**: it owes a sentence and evidence, which are a person's. What is derived is its binding. Derived bindings are not written into the model; `explain` lists them, and FLOW002's fix line offers the declaration when it sees one.

| Framework code | Shape and enforcer | `explain boundary` line | Forgeries checked (FLOW004) |
|---|---|---|---|
| Pydantic: `def settle(event: SettleEvent)`; the framework calls `model_validate` | G1; the enforcer is the model class (its validators), refusing with the 422 row | `POST /paynet/settle  G1 token  event: SettleEvent, built only by validation` | `model_construct`, attribute assignment without `validate_assignment`, `cast`, the raw dict used after validation |
| FastAPI: `APIRouter(dependencies=[Depends(verify_session)])`; `user: User = Depends(current_user)`; `response_model=PublicUser` | G2 (path, router or app); G1 when the result is a parameter; G2 on the way out for `declassify` | `POST /transfers  G2 router dependency  api/routes.py:9` | a route on another router, `dependency_overrides` in product code, `include_router` before the dependency is set |
| Zod: `const req = Transfer.parse(await r.json())` | G3 whose result is used; the enforcer is the schema constant | `POST /transfers  G3  api/routes.ts:14 Transfer.parse` | `as Transfer`, `safeParse` whose `success` is not tested, use of the unparsed value |
| Spring: `requestMatchers("/api/**").authenticated()`; `@PreAuthorize`; `@Valid @RequestBody` | G2 by matcher (order matters) or per method; G1 for a validated body | `POST /api/transfers  G2 filter chain  SecurityConfig.java:31 matcher /api/**` | a permissive matcher placed first, a second servlet or dispatcher, a method reached by self-invocation (Unresolved) |
| Express, NestJS, axum, Django, Flask, tRPC | G2 rows (middleware, guards and pipes, `layer` and extractors, decorators, `before_request`) | as above | S12, S13 |

Until a framework has rows, its boundaries need `via` and are judged by G3 only, which is honest and cheap. One port often has two derived enforcers (a session dependency and a body model); that is why the preference of section 4 and FLOW005 `several` exist.

## 10. Interactions

### 10.1 Links (LK)

- Ports are LK's port facts: this design needs K0, benefits from K1 and K4, and needs no declared link.
- **A link never establishes coverage.** Coverage is a domination fact ("runs before, on every path"); a link is a reachability fact ("may run"). A declared `di` link to `verify_session` adds an edge and covers nothing.
- **A link is a new door.** `link-into-boundary` (S5) is an addition to LK 6.2: a link cannot launder trust, as it cannot launder capabilities. LK invariant 10 already says adding a link never removes a FLOW finding; it gains a test.
- `link-begs-flow` stands, and a negative item should enter at the port by a driver literal: an item that reaches the port across a declared link carries `assumed(NAME)` and is VMOD022 under this critical obligation.

### 10.2 Proof certificates (CP)

`sealed` is a universal claim, so `proven` exists only with a certificate (CP rule 1). Scope `U`: every registration unit of the checking node, the attachment sites, and the enforcer. Premises: CP's P1, P2, P4 (decorators and middleware are implicit calls) and P6, plus three of its own:

| Premise | Holds when | Unresolved reason |
|---|---|---|
| port-complete | every registration in the node is a `Must` fact; no "generates ports" use | `port-unknown` |
| enforcer-decided | every port has an enforcer of one shape, unconditional, with its order decided | `enforcer-conditional`, `order-unknown`, `enforcer-opaque` |
| token-closed (G1 only) | every constructor of `T` is inside `E`. Rust: private fields and no derive, by the compiler. Elsewhere: P3 and P6 over the node, so often Unresolved | `open-edge`, `dynamic` |

It rests on no effect row, so it needs CP slices 1, 2 and 4 only. A certificate resting on a `via` unit in a framework with no rows is `proven on assumptions`. It discharges `sealed` and nothing else; trust level, `accept` and baselines do not turn a premise into Holds. Until slice 1, CP 6 applies: no `proven`, and FLOW004 still refutes.

### 10.3 Independent approval (IA)

A boundary is the one legal way past FLOW001 and FLOW002, so it is an approval subject like every other escape. New class `boundary`, tier `review` (hands-off: one independent principal, never the author); `accept FLOW004` is `accept-critical`, tier `dual`.

| | |
|---|---|
| subject | `boundary:endorse:f_web_api:authenticated>trusted` (canonical; the name is not part of it) |
| fingerprint | the facets of 6.3 |
| packet (IA 5.1) | the sentence as quoted author data; `explain boundary` in full; the enforcer's body; each cited test; the ports and their shapes |
| required questions (IA 5.2) | restate the sentence. Which line of the enforcer refuses (probe: the tool knows it). Does a cited negative test present an input the sentence says must be refused. Does the enforcer have a path that accepts without checking (S14). If `via` is written, is it the unit that performs the conversion. Is there a cheaper honest fix (IA Q2) |
| unapproved or stale | the boundary reads `met, unreviewed`: reported, an Error at `frob land` and release, where IA verifies (decision 1). Costs never lapse: FLOW004 and FLOW005 run with or without an approval (IA invariant 13) |

This is also what makes inference safe to leave implicit: an inferred enforcer is printed **and pinned**, so a refactor that changes it is a new review (S9), not a silent switch.

### 10.4 Concurrency (CC)

No new rule. The raw value used after the check is `raw-after-check`; the checked object changed afterwards is `token-mutated`; an enforcer that reads a store a later write depends on is PLAN066, with the enforcer's reads in the step's read set; a session revoked between check and use is a stated limit.

## 11. The fix to reach-rules.md: a negative test is accepted for a boundary

Today RR 2's `subsystem` row covers boundaries and asks for "a producer-bound unit and a consumer-bound unit each reached". A test that a forged token is refused never reaches the consumer side, so the rule refuses exactly the test that matters (LA 1 U8). The edit, as text for RR 2:

> Remove `boundary` from the `subsystem` row. Add a row: **`boundary`**, owed by the `enforced` obligation of a boundary. A test is at this level iff one counting path **enters at a port of the boundary** (a driver call whose literal matches the port's registration, or a frontier call to the port's handler through the framework's test client) and **that port's enforcer is the boundary's enforcer `E`**; the assertion derives from that entry call. No unit behind the port need be reached. For `declassify`: the path reaches `E` (depth 0 is allowed) or an out port of the boundary, and the assertion reads `E`'s result or the payload at the out port.

Three additions to RR 3, for this obligation only:

| Row | Rule | Verdict |
|---|---|---|
| negative item (new defeater `not-negative`, three-valued) | `endorse`: **yes, negative** when the asserted value or expected raise is one of `E`'s rejecting exits (its status code, its exception type), or is a state read after the entry call asserting no change. **No** when it equals a success exit of the handler and no rejecting exit of `E`. Otherwise undecided | a non-negative item still counts as a kind; the obligation needs at least one negative: VMOD021 `not-negative`. Undecided: Unresolved `negative-undecided`, "assert on the refusal status" |
| negative item, `declassify` | the assertion reads `E`'s output. Whether it asserts **absence** is not decided statically; it is a required reviewer question (10.3) | counts; stated limit |
| `mocked` (row 4, widened) | a patch or override of `E`, of a unit `E` `Must`-calls (the verifier), or of the attachment (`app.dependency_overrides[verify_session]`) | does not count |

EF 5's direct rule needs no change: the anchors are the port and `E`, and nothing bound lies between them. EF 6.2's "foreign dependency stubbed" exclusion stands: a test of `b_webhook` forges the request through the test client and stubs nothing of `paynet`.

## 12. The bank

Changes to SP 7.1. Ruling E adds `clearance` to every node, which makes one hidden problem a finding: `f_api_paynet` carries `Secret` to a node that had the default.

```
node web    : authenticated { owns "web/src/**";  clearance Pii;  ... }
node api    : trusted       { owns "api/**";      clearance Secret;  ... }
node jobs   : trusted       { owns "jobs/**";     clearance Secret;  ... }
node paynet : foreign       { kind external;      clearance Internal; }

/// only signed-in users reach the ledger
boundary b_session endorse f_web_api : authenticated -> trusted {
  verified_by "tests/integration/test_session.py::test_rejects_forged_token";
  verified_by "tests/integration/test_session_prop.py::test_any_tampered_token"; }
/// a settlement notice is acted on only when the payment network signed it
boundary b_webhook endorse f_paynet_api : foreign -> trusted via "api/webhooks.py::check_signature" {
  verified_by "tests/integration/test_webhook.py::test_rejects_bad_signature";
  verified_by "tests/integration/test_webhook_prop.py::test_any_tampered_body"; }
/// only the payout token and the amount leave for the payment network
boundary b_payout declassify f_api_paynet : Secret -> Internal {
  verified_by "tests/unit/test_payout.py::test_wire_has_no_account_number";
  verified_by "tests/unit/test_payout_prop.py::test_wire_never_contains_account"; }
```

```
$ grimble explain boundary b_session
boundary b_session   endorse f_web_api : authenticated -> trusted      "only signed-in users reach the ledger"
  enforcer   api/auth.py::verify_session    inferred: the one unit that covers all 7 in ports and can refuse     refuses  L22 raise HTTPException(401)
             not chosen: api/limits.py::throttle (covers 5 of 7)   api/schemas.py::TransferRequest (covers 1 of 7)
  ports      7 in node api (consumer "api/routes.py::*")   unmodelled 0
             POST /transfers     api/routes.py:31   G2 router dependency   api/routes.py:9  APIRouter(dependencies=[Depends(verify_session)])
             GET  /statement     api/routes.py:58   G1 token               session: Session = Depends(verify_session); Session is built only in verify_session
             ... 5 more, all G2
  sealed   not refuted (7 of 7 covered)   not proven: P4 decorator api/routes.py:57 @cached is not resolved
  enforced   critical: needs 2 kinds, has 2 (test, property)
             negative  test_rejects_forged_token   enters POST /transfers, asserts r.status_code == 401 (= L22)
  approved   2026-12-15 by reviewer:rev-a   facets: sentence, pair, enforcer, refusal, evidence
  limits     that verify_session is right beyond its tests; that production runs this router; a session revoked after the check
```

| # | Boundary or change | How it binds | Finding |
|---|---|---|---|
| 1 | `b_session` as written | enforcer inferred (above); nothing but the head, the sentence and two tests | none |
| 2 | `b_webhook` without `via` | one port, two candidates (`check_signature` by G3, `SettleEvent` by G1), no `verifier` rows in any pack yet | **FLOW005** `several` (section 7). With `via`: bound. When a row for `hmac.compare_digest` lands, the `via` is reported unneeded |
| 3 | `b_webhook`: `check_signature(body, sig)` returns nothing and the handler then parses `body` | G3: the use is dominated by the non-rejecting branch, and there is no result to prefer | none; had the handler read `await request.json()` a second time, `raw-after-check` |
| 4 | `b_payout` | `to_wire(payout) -> Wire`; the argument of `requests.post("payments.example", json=wire)` at `api/payout.py:22` derives only from it (G3, sending node) | none. Before ruling E this flow passed with no boundary at all |
| 5 | a developer adds `admin = APIRouter()` with `POST /ledger/adjust` and no dependency | the port is in `api` and a derived `http` link from `web` reaches it, so it is a port of the boundary though `consumer` does not name it | **FLOW004** `port-bypassed` (section 7). With no caller in `web` it is `port-unmodelled` (S5) |
| 6 | a worker starts consuming topic `tasks` with `Session.model_validate_json(msg)`; `web` can publish to it | S15 | **FLOW004** `token-forged` |
| 7 | the sentence of `b_session` is reworded to "only signed-in staff reach the ledger" | `sentence` facet changed | the approval is stale; tests still count; the reviewer is shown both sentences and the unchanged enforcer, and should reject: nothing checks "staff" |
| 8 | `test_rejects_forged_token` is rewritten to patch `verify_session` and assert the mock was called | RR row 4, widened | VMOD021 `mocked`. The obligation now also lacks a negative item, and that is not reported as a second finding (RR 7 item 7: one finding per obligation) |
| 9 | `b_payout` written as `endorse f_api_paynet : Internal -> Secret` | S10 | MDL009, whose fix line gives both corrections: labels need `declassify`, and the pair is `Secret -> Internal` |

## 13. Slices, and edits owed to other pages

| # | Slice | Needs | Acceptance |
|---|---|---|---|
| B0 | **`clearance` required** (ruling E): MDL008 on a node without it; the fix line names the highest inbound label | nothing | every corpus and `design/*.grmb` model migrated in the same PR; a node with no `clearance` is MDL008; the bank's `f_api_paynet` is FLOW001 until `b_payout` exists; no FLOW001 verdict changes on a model that already wrote every clearance |
| B1 | **Model side**: `when` removed (MDL000 naming `///`); sentence required (MDL008); `via` list parsed and formatted; `verified_by` accepted in the block (MDL000 lifted); pair checks of section 2 (MDL009 reasons, MDL001, chain gaps in FLOW002); PLAN005 covers a boundary | nothing | each row of S10 gives its message; a boundary with no `verified_by` is PLAN005; equal pairs on one flow are MDL001; `fmt` round-trips the `via` list; the audit's headline 1 is closed: no one-line boundary passes |
| B2 | **Ports and a written `via`**: G3; FLOW004 `port-bypassed`, `port-unmodelled`, `raw-after-check`, `enforcer-never-refuses`, `enforcer-passes-through`; FLOW005 `via-*`, `enforcer-wrong-end`, `enforcer-off-flow`; `grimble explain boundary` | LK K0 | corpus case `boundary_bank`: rows 3, 4, 5 and 9 of section 12 give exactly the finding shown; a port with `Unknown` registration is Unresolved, never covered; property test: removing an enforcer never removes a FLOW004, adding a link never removes one |
| B3 | **G2 rows, `verifier` rows, inference**: FastAPI and Starlette, Express, Spring first; FLOW005 `no-candidate`, `several`, `split`, `same-enforcer-in-chain`; S2, S12, S13, S14 reasons; the declaration text in FLOW002's fix line | B2; LK K4 rows | `b_session` binds with no `via`; row 2 is FLOW005 and binds with `via`; adding a `verifier` row makes that `via` unneeded; attaching the enforcer after the route in Express is `enforcer-after-port`; an attachment under `settings.X` is Unresolved `enforcer-conditional`; zero inferred enforcers a reviewer judges wrong on the corpus (a wrong inference is a false accept) |
| B4 | **G1**: constructor facts for Pydantic, Zod, dataclasses, Rust structs; `token-forged`, `token-mutated`; TYPING004 reads the `verifier` rows | B2 | row 6; `model_construct` outside the enforcer is `token-forged`; a Rust newtype with a private field needs nothing; the queue hop inside one node is not a forgery |
| B5 | **Evidence**: RR's `boundary` row, `not-negative`, the widened `mocked` (section 11) | EF slice 6 (the walk) | rows 1, 7 (tests still count) and 8; a test asserting `== 200` is cited: VMOD021 `not-negative`; `explain reach` for `test_rejects_forged_token` ends at the port and names `verify_session` |
| B6 | **One sanitizer**: CLAIM005 reads `declassify` enforcers; `provides secret.declassify` is MDL000 with the replacement; sink-atom out ports; CAP 9.1 loses `sanitize` | B2 | every existing CLAIM005 corpus case gives the same verdict after its model is migrated; the migration message's text parses |
| B7 | **Approval**: class `boundary`, the facets of 6.3, `stale` naming the facet | IA A4 | rewording the sentence stales the approval and un-counts no item; re-wrapping it stales nothing; row 7; S9 (a changed inferred enforcer is `stale (enforcer)`); deleting every approval removes no finding |
| B8 | **Routing certificate** | CP slices 1, 2, 4 | no fixture yields `sealed: proven` with an Unresolved premise; a `CRUDRouter` use voids it (`port-unknown`); the bank proves `b_webhook` and not `b_session` (P4) |

Order: B0 and B1 first (model-only, and they end the cheapest waiver in the language); B2, B3 with LK K0 and K4; B4 to B6 in any order; B7 with IA A4; B8 last. FLOW004 needs no completeness and ships before any proof.

**Edits owed elsewhere** (not made here): RR 2 and 3 (section 11). grmb-entities 4.6, grmb-grammar-scoping 4.10: the grammar of section 1; `clearance` required (4.2 row); `verified_by` on a boundary. grmb-lexical 2.6: `via` gains the boundary position; `when` leaves the table. grmb-rules: FLOW004, FLOW005. CP: B1, section 10 row 1 and slice 12 point here; PLAN063 loses `boundary-bypassed`; PLAN070 is not created (it is FLOW005). ES 3: boundary obligations are `sealed` and `enforced`. CAP 5.3 and 9.1: section 8. LK 6.2: `link-into-boundary`. IA 4: class `boundary`. SP 7.1, DS 4 examples: drop `when`, add the sentence. README index: a row for this page.

## 14. Remaining decisions for the owner

| # | Question | A (recommended) | B |
|---|---|---|---|
| 1 | Is every boundary an approval subject (10.3), and where does `unreviewed` gate? | yes, class `boundary`, tier `review`; an Error at `frob land` and release only | no approval; the fingerprint is only printed in the release report, and S9 rests on the negative test alone |
| 2 | Several enforcers on one flow (section 4 `split`) | allow a written list `via a, b`, never inferred | one enforcer per boundary; the author must split the flow |
| 3 | A sanitizer inside one node (section 8) | one spelling: model the sink as a node and a flow | keep a node-local form for CLAIM005, so two spellings remain |
| 4 | An undecided port (section 7) | a negative item that enters at that port discharges it | only a code or adapter fix does; stricter, and a dynamic route table then has no exit but `sorry` |
| 5 | Several candidates on every port (section 4) | prefer the unit holding a `verifier` row, print the rest | always FLOW005; more `via`, no reliance on pack rows |
| 6 | An enforcer owned by a shared-library node (S7) | allowed when that node's trust is at or above `B` | must be owned by the checking node; a wrapper is then written for every shared check |

## 15. Limits, and what was not checked

- **Not proved by anything here**, printed by `explain` as limits: that the enforcer is correct beyond its tests; that production runs this router and this middleware order; that no other process reaches a store around the node (that is `never` and the store grants); a session revoked after the check; a skip inside the enforcer that its tests do not exercise; whether a `declassify` test asserts absence.
- **Deployment bypass** (a network path around a gateway, S6) is outside code facts; `noflow` and DS GUAR003 cover the committed part.
- **Words.** `sealed`, `enforced`, "port", "enforcer", the reasons of section 7 and the class `boundary` were **not polled**; poll before slice B2. `via` on a boundary was polled in LA 5.3 (the blind reader named the unit correctly and missed the consequence), so FLOW004 and the doc line must carry it: "every way in goes through this unit".
- **Sources.** Read in full for this page: LA, LK, CP, RR, EF, IA, CC; SP 7.1, CAP 9, ES 5 and the MDL rule table by section. Code facts (what `kernel.rs`, `check.rs`, `caps/taint.rs` and `relation.rs` do today) are taken from LA 1 and were not re-read; no code was run. FLOW004 and FLOW005 were checked unused in `crates/` and `docs/` outside LA. The framework rows of section 9 are from LA 2 and from memory, and should be checked per framework in slice B3.

## B2 status and open questions (2026-12-16)

Landed model-only: a written `via` whose selector is statically owned (plain-glob `owns`) must be owned by the checking end (`enforcer-wrong-end`) and, if owned only by a node that is not an end, by one whose trust is at or above the pair's `to` (`enforcer-off-flow`, S7). Raised as **MDL009** because FLOW005 does not exist yet. Not landed (needs LK K0 facts and K2): G3, FLOW004, FLOW005 `via-*`, `explain boundary`.

Open questions, each failing closed in the interim:

1. Reason spelling: should the model-side ownership check keep MDL009 or move to FLOW005 `enforcer-wrong-end`/`enforcer-off-flow` once FLOW005 exists? Interim: MDL009; the later move is a free pre-v1 rename.
2. A `via` selector owned by no node, or by a node whose `owns` is not a plain glob, is skipped, not an error (the doc says an external callee with no `verifier` row is FLOW005 `external-no-row`, which needs code facts). Should an unowned enforcer be an error at model level?
3. A `declassify` enforcer owned by a shared node that is neither end is rejected always (no trust threshold is defined for it; S7 speaks of trust `B`, a trust level, while a declassify pair is labels). Decide the threshold, or confirm that the shared form is endorse-only.
4. Owned by both ends (overlapping `owns`): treated as owned by the checking end, hence accepted.
5. `via-not-product`, `via-cannot-refuse`, `via-enforces-nothing` need code facts and stay with B2 proper.

## Decisions recorded 2026-12-15

Owner rulings A (head kept, truly bound, ambiguity enumerated), B (`when` deleted, `///` carries the sentence), C (entry ports, `via` only on ambiguity), E (`clearance` required) are applied above. The six remaining decisions were delegated to the coordinator, who took the recommended option in each: (1) class `boundary` at tier `review`, gating at land and release; (2) a written `via a, b` is allowed; (3) a sanitizer inside one node is modelled as a node and a flow (one spelling); (4) a negative test entering at an undecided port discharges it; (5) several candidates prefer the unit holding a `verifier` pack row, else FLOW005; (6) a shared-library enforcer is allowed at trust B or above. Ticket ~X8NGY6Z. Kill line: if the Haiku litmus on `sealed`/`enforced`/`enforcer` fails, rename before slice B2.

## Haiku litmus, 2026-12-15

Blind poll (10 snippets): pass (correct reading, med-high or high confidence): `accept` (temporary, expires), `exempt` (permanent; Haiku called it the standing scope decision), `assumed`, `sorry`, `boundary ... endorse`, `enforcer` (read as the component that performs the check), `double`, `clearance`, `enforced` (med). FAIL: `routed` (read as "delegated to another component", low-med). Reverse poll: `exempt`, `double` (Haiku: fake/double), `assumed` (assumption/premise), `sorry` (obligation) matched or near-matched; `accept` got waiver/deferral (acceptable: still temporary); enforcer got guard/gate; routing evidence got mediation/coverage; forged-input evidence got tamper/forgery. Outcome: keep all words except `routed`, which failed. It was renamed to `sealed` by owner ruling (2026-12-15, LA 10.1); `mediated`, `covered` and the interim `guarded` are not used, and no old spelling is kept as an alias. No code, pack or fixture spells the old words.
