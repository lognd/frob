# Binding: queries, worked examples, corpus and open questions

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** partial

One purpose: the supporting material of binding: required queries (normative), worked examples (informative), corpus outline (normative for tests) and open questions (informative).

Split from [binding.md](binding.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "binding.md N" names the section below. Other sections: see the [index in binding.md](binding.md#contents).

## 8. Queries grimble-bind needs from gob-ir and gob-walk

Names are the proposal of this design; the answer forms follow
shared/universal-model.md 4.1 (Exact, Bounds, Unknown, NotApplicable). G07 (selectors)
and the gob-ir ticket expose them; the numbers are the Q-ids of
docs/design/shared/universal-model.md section 5 where one exists.

### 8.1 gob-walk (G07)

| Query | Signature in prose | Answer | Notes |
|---|---|---|---|
| `Selector::parse` | selector text and the base span of that text in its file, giving a `Selector` or a list of syntax errors with spans mapped back into the file | Result | grmb-spec 6; spans offset-corrected; the escapes of a string literal are mapped through a source map (11.1 question 3) |
| `sel` (Q32, first half) | a `Selector` and a snapshot, giving the identities with a status each plus the hidden placeholders | Bounds over `(Identity, Status)` and `Hidden(artifact, reason)` | grmb-spec 6.4; `hi` includes the placeholders, `lo` never |
| `match_table` | a list of `(Key, Selector)` pairs and a snapshot, giving for each identity the rows `(Key, status, specificity vector, which glob matched, path of facts)` and per Key the hidden list | one pass | the only way to evaluate all `owns` selectors at once; grimble-bind implements the owner merge on it; the generic part stays in gob-walk so leases and crunk can reuse it (grimble-review M12) |
| `specificity` | a `Selector` and one of its matching globs, giving the six-component vector of grmb-spec 6.5 | Exact | total order; a compare function is exported |
| `literal` | a `Selector`, giving a symref text if it is a LITERAL selector | Option | grmb-spec 6.4 item 5 |
| `by_construction_empty` | a `Selector`, whether it can match nothing whatever the repository holds | Yes or No | MDL010 |
| `unseen` | an artifact, giving the reason it hides units (opaque, hole, phase, F0, unreadable, oversized) | Option of reason | the source of hidden placeholders |

### 8.2 gob-ir and the adapters

| Query | Signature in prose | Answer form | Used for |
|---|---|---|---|
| `resolve_symref` (Q22) | symref text, giving one identity, candidates or not-found | One, Ambiguous, NotFound | directive operands, vmodel `ref`, evidence `ref` |
| `symbols(a)` (Q04) | an artifact, giving its units | Exact or Bounds | SYS001, SYS005 subjects |
| `kind(u)`, `visibility(u)` (Q06, Q07) | a unit | Exact; Yes, No, Unknown, NotApplicable | predicates, SYS005 |
| `attributes(u)` (Q08) | a unit | Exact | `attr(...)` predicate; pack inference triggers |
| `facet_digest(i, f)` (Q38) | an identity and a facet | Exact, Absent or Unknown | FLOW021, SYS007 |
| `contract(i)` (Q39) | an identity | Exact or Unknown | FLOW015 |
| `by_digest(f, d)` (Q42) | a facet and a digest | the identities | SYS008 |
| `at_revision(rev)`, `diff_symbols(old, new)` (Q43) | two revisions | Exact lists of New, Gone, Sig, Body, Doc, Attr changes | SYS007, SYS008 |
| `parse_status(a)`, `opaque_regions(a)` (Q02, Q17) | an artifact | Exact | unseen remainder, opaque cone |
| `fidelity(lang)` | a language tag | Exact level F0-F4 and the capability cells | the `fidelity` condition |
| `contains(u)`, `parent(u)` (Q27) | a unit | Exact | the containment chain of 2.2 |
| `edges(u, kinds)`, `referrers(t, kinds)` (Q28, Q29) | a unit | Bounds with status | `end-owner`, SYS013, occurrences of section 3 |
| `binds(u)` (Q36) | a unit | Bounds over C edges | cross-language reach (grimble-bind supplies it) |
| `test_items(scope)` (Q35) | a scope | Exact, Bounds or NotApplicable | SYS010, SYS011 |
| `effects(u)` (Q34) | a unit | Bounds over the atom registry | section 7 |
| `detectors(lang, atom)` | language and atom | NotApplicable, None or Some(precision) | section 7 |
| `package_of`, `module_path` (Q23) | an artifact | Option | manifest-based inference (2.3 item 6) |
| `scip_occurrences(a)` | an artifact | occurrences with adapter id and version, or Unknown | section 3 (a new query; open question 11.2.9) |

Also needed from neighbours: from gob-directives, the directives of the
`grimble` namespace with their attached unit and span; from gob-lock, the
typed entries and the `renamed` chain (G05). grimble-bind exports the rows
of B, with provenance and status, in the sibling JSON (docs/design/grimble/grmb-spec.md section 20.2),
for frob to display:

```
{ "entity": "node/gob", "role": "owns", "identity": "crates/gob-walk/src/lib.rs::walk",
  "kind": "function", "status": "must", "source": 2,
  "origin": { "anchor": "node/gob/owns[0]", "specificity": [1,1,-1,-1,0,0] } }
```

and the `hidden` residuals as rows with `"status": "unknown"` and a `reason`
(G03 fixes the schema).

## 9. Worked examples

### 9.1 This repository: crates as nodes, the sibling call as a flow

The model is grmb-spec section 13. Rows of B, with the rank that gave them:

| Entity | Role | Identity | Status | Rank and origin |
|---|---|---|---|---|
| node/gob | owns | `crates/gob-walk/src/lib.rs::walk` | Must | 2, `node/gob/owns[0]` (`crates/gob-*/**`), specificity (1,1,-1,-1,0,0) |
| node/frob | owns | `crates/frob-ledger/src/lib.rs` (its module unit) | Must | 2, `crates/frob-*/**`, (1,1,-1,-1,0,0); `crates/frob/**` has vector (1,2,-1,0,0,0) but does not match this file |
| node/frob | owns | `crates/frob/src/main.rs::main` | Must | 2, `crates/frob/**` |
| flow/f_walk | producer | `crates/gob-walk/src/lib.rs::walk` | Must | 2, `producer` literal path |
| flow/f_walk | consumer | `crates/frob-check/src/snapshot.rs` (module unit) | Must | 2, literal file path |
| contract/walk_result | shape | `crates/gob-walk/src/lib.rs::WalkResult` | Must | 2, literal |
| claim/no_frob_to_grimble | evidence | `crates/frob/tests/it/wiring.rs` (and its tests) | Must | 2, file selector gives the file and its test units |

Checks over these rows. `f_walk : gob -> frob` has a producer owned by `gob`
and a consumer owned by `frob`: no SYS003 `end-owner`. Had the consumer been
`crates/gob-check/src/lib.rs` (owned by `gob`), `end-owner` would fire naming
the consumer and the owner. No two `owns` selectors match one file, so no
SYS002.

The sibling call. frob invokes the grimble binary and reads
`grimble check --json`. Two different things: the CALL is control (frob
holds `may exec at "crates/frob-check/src/sibling/mod.rs::*"`, a capability), the
RESULT is data. The data flow runs from grimble to frob, so the existing claim
`noflow frob -> grimble` (D28: products do not depend on each other) remains
true over declared flows, which is why the flow is declared in that direction.
The claim holds over declared flows only; the automatic code `static` item is
not issued for this pair (the declared flow `grimble -> frob` withdraws it), and
the boundary test the claim cites carries the dependency half:

```
flow f_sibling : grimble -> frob {
  label Internal;
  producer "crates/grimble-check/src/sibling.rs::emit";
  consumer "crates/frob-check/src/sibling/mod.rs::read";
  contract sibling_doc;
}
contract sibling_doc {
  shape "crates/grimble-check/src/sibling.rs::SiblingDoc";
  versioning(scheme=integer, current="1", compat=backward);
}
```

Today the producer and shape paths name files of crates that do not exist:
MDL005 (Warn) for each, SYS004 and SYS009 suppressed, B has no rows for them
(a model describing the future). When G09 creates the file, rows appear:
producer at Must (a literal path), shape Must, consumer Must once
`crates/frob-check/src/sibling/mod.rs` exists. Then `grimble ack flow/f_sibling`
records two flow entries; the Contract facet of `SiblingDoc` (its normalized
fields and types) is `shape_contract` in both. Adding a field to `SiblingDoc`
changes `S_live`: FLOW015 judges the member change for the reader under
`compat=backward` (an unsafe change is an Error; a safe one is clean), and
FLOW021 reports an end whose signature digest no longer matches its pin. The
body of `emit` changing without the shape changing is SYS007 (Body facet), not
FLOW015.

### 9.2 A Python service calling a Rust library over FFI

Model (a repository with `svc/` in Python and `crates/scorer/` in Rust):

```
node svc : trusted { owns "svc/**"; }
node scorer : trusted { owns "crates/scorer/**"; }
flow f_score : svc -> scorer {
  label Internal;
  transport ffi;
  contract score_request;
}
contract score_request { shape "crates/scorer/src/lib.rs::ScoreRequest"; }
```

The flow names no `producer` or `consumer` clause. The ends are bound by
explicit directives in the code, rank 1, because the pyo3 module name is a
manifest fact and inference would be May at best:

```python
# svc/app.py
# grimble:binds design:flow/f_score role=producer
# grimble:binds crates/scorer/src/lib.rs::py_score via="manual"
def score(req): return _scorer.py_score(req)
```

```rust
// crates/scorer/src/lib.rs
// grimble:binds design:flow/f_score role=consumer
#[pyfunction] pub fn py_score(req: ScoreRequest) -> f64 { ... }
```

Rows: `(flow/f_score, producer, svc/app.py::score, Must, rank 1)` and
`(flow/f_score, consumer, crates/scorer/src/lib.rs::py_score, Must, rank 1)`;
C: `(svc/app.py::score, crates/scorer/src/lib.rs::py_score, Must, manual, rank 1)`.
Owners: `svc` owns the Python function (rank 2, `svc/**`, Must) and `scorer` the
Rust function: the `end-owner` check passes. Call graph: the call in
`score` to `_scorer.py_score` crosses the C edge, so an undeclared-flow rule
(SYS013) sees one resolved edge from owner `svc` to owner `scorer`, covered by
`f_score`.

If the pyo3 pack is enabled and the flow asks `attr infer = pyo3::pyfunction`,
the rule proposes the same pair at May with `Inference{pack=pyo3, rule=
pyfunction}` in provenance; the rank 1 rows win and the rank 3 rows are
`overridden` provenance. If the rule proposed a DIFFERENT consumer (a different
function of the same module), rank 1 still wins and no finding fires (inference
never conflicts, 2.3 item 5). If the Rust file were later split so that `py_score`
moved, the directive's symref operand would not resolve: SYS003 `dangling-operand`
on the Python side (a symref operand; with SYS008 not applicable because the
directive is not an ack entry). Contract skew works across languages because
FLOW015 compares the Contract facet of `ScoreRequest`, a language-neutral
normalization (docs/design/shared/code-model.md section 2), never the Python or Rust Sig digests.

### 9.3 A notebook: identities per cell, owner May

`analysis.ipynb` (lint-requirements.md 7.4) has cells a1 (markdown), b2 (`def load`),
c3 (`df = load(...)`), d4 and e5 (`!pip install foo`). Identities:
`analysis.ipynb#cell=b2::load`, `analysis.ipynb#cell=c3`, and so on; a markdown
heading is `analysis.ipynb#load-data`. The model:

```
node etl : trusted { owns "analysis.ipynb"; }
node loaders : trusted { owns "analysis.ipynb::load"; }
```

- `etl`: the file selector; every cell unit is contained Must; the cell e5 is
  `Opaque{ShellEscape}`, so e5 contributes a hidden placeholder to `etl`'s
  `owns` (an opaque region may define names). The row for `b2::load` is
  Must (specificity (2,1,0,0,0,0): level 2, a literal file with no `::`).
- `loaders`: the selector `analysis.ipynb::load` has level 3 (symbol). A literal
  selector resolves by the order of docs/design/shared/code-model.md section 2, unique qualname
  first. In this notebook `load` is defined once, in b2, so a unique
  resolution gives Must. If a cell b7 redefines `load` (legal: a shared
  namespace), there are two candidates and the rows become May for both cells
  with `Inference`-free provenance `Selector{... candidates = 2}`.
- Owner of `b2::load` with the redefinition: candidates `etl` (Must, vector
  (2,1,0,0,0,0)) and `loaders` (May, vector (3,1,0,0,1,0), higher). The
  possible-worlds function (2.2): `loaders` is more specific and may match,
  so `etl` is dominated only if `loaders` is Must; it is not, so
  `owner = Bounds{lo = {}, hi = {etl, loaders}}`: owner May. SYS002 does not
  fire (no Must tie); SYS005 and CAP rules over `b2::load` are Unresolved
  with `may-only-owner`; the fix is a clearer selector (`#cell=b2::load`).
- Acks. With nbformat 4.5 each cell has a stable id, so the identities are
  stable and `grimble ack` can key `analysis.ipynb#cell=b2::load`. With an older
  notebook the cell index is positional: identities are Unstable, refused as a
  lock key, and the ack falls back to a file-level entry (5.5).
- Digests: Body is over the cell `source` only, never outputs or execution
  counts (otherwise every run is drift); the file digest churns on each run
  and is never an ack key.

### 9.4 A Prolog predicate with clauses: a multi-part identity

```prolog
% kb/family.pl
ancestor(A, D) :- parent(A, D).
ancestor(A, D) :- parent(A, X), ancestor(X, D).
```

Both clauses form ONE identity `kb/family.pl::family.ancestor/2` (the name and
arity are the name, so `ancestor/3` would be another identity); the two clause
spans are parts with roles. Model: `node kb : trusted { owns "kb/**";
}` and a flow with `consumer "kb/family.pl::family.ancestor/2"`.

- The consumer row is Must: a literal path to one identity (Q22 resolves the
  multi-part unit as one, not as the ambiguity error between two identities).
- The facets: Sig is `ancestor/2` and its mode declarations; Body is the
  ORDERED composition of both clauses (clause order is semantic in Prolog, so
  reordering changes Body, correctly); Doc is the PlDoc block. Editing either
  clause is a Body change: SYS007 fires for an ack of that identity.
- A dynamic predicate (`seen/1`) has `Body = Absent`: an ack can cover its Sig
  and Attr only, and P0 on Body is NotApplicable for it, not Unresolved.
- Binding through a `call/N`: a rule that reads whether `ancestor/2` is reached
  from the flow's producer gets `hi` = every predicate (the module has
  `Opaque{DynamicDispatch, may_read_scope}`): rank 3 inference and
  reachability are Unresolved, but the ownership row of `ancestor/2` is
  unaffected (ownership is by containment, not by call).
- Rename. A recursive predicate renamed from `ancestor/2` to `forebear/2`
  also edits its own recursive clause, so the Body digests differ and the
  heuristic does not pair them: SYS007 `gone` fires and the human re-acks. A
  non-recursive predicate renamed without touching its clauses has an equal
  Body and is paired at May by SYS008 (when its body is not trivial).

### 9.5 Deny by default and an exemption that cannot hide a use (D75)

Node `frob` (grmb-spec 13) has no grant for `net.listen` and no exemption; the
model says nothing more. A Rust file under `crates/frob/**` calls
`TcpListener::bind`. Cell `(frob, net.listen)`: item 3 of 7.2 finds
`Use_lo` with no covering grant, so the cell is `undeclared` and CAP001
fires. With the file clean the same cell is `denied` (blank) and nothing
fires: deny by default makes the blank cell a decision, and CAP003 is
retired.

Now a model `template gen_proto` exempts `net.listen` for
`lang(rust) & attr(generated_by = "protoc")` (grmb-spec 4.7). Three
cases for a generated file `E(n, a)` covers:

| Observed in the generated file | Cell | Finding |
|---|---|---|
| no use, typed detector complete | `excused` (template and reason shown) | none; the exemption is listed and counted in `check --json` |
| `TcpListener::bind` (Must use) | `uses` | CAP004 Error; CAP001 is not also raised (one root cause) |
| a call the detector reports May, or the file is F1 | `unknown` | CAP004 Unresolved with the reason (`may-use`, `fidelity`, `no-detector`), never a pass |

If the model also granted `may net.listen at "crates/frob/gen/**"`, the
template and the grant overlap: SYS012 fires on the model alone (6.12),
before any code is read.

## 10. Conformance corpus outline for crates/grimble-bind/tests

Location `crates/grimble-bind/tests/corpus/`, run by gob-mdtest (one case per
directory, an `expect` file, D51). A case holds a small repository tree
(code files in several languages, a `.grmb` model, optionally a pack, a
lock and a previous revision) and the expected rows of B with provenance
and the expected findings with reasons.

| Case | What it proves |
|---|---|
| `rank1/entity-operand/` | `design:node/N`, `design:flow/F role=` bind at Must; the sugar spellings give the same rows |
| `rank1/symref-operand/` | resolved Must, ambiguous gives May rows and SYS003 `ambiguous-operand`, unresolved SYS003 `dangling-operand` |
| `rank1/directive-directive/` | two nodes for one identity: Unknown owner, SYS003 `directive-directive` |
| `rank1/directive-selector/` | a directive against a Must selector of another node: SYS003 `directive-selector`, owner stays the directive's |
| `rank1/directive-breaks-tie/` | a directive naming one of two tied nodes resolves the tie, no SYS002, no SYS003 |
| `rank1/directive-vs-may/` | a directive against a May selector: no finding, `overridden` fact |
| `rank1/through-phase/` | a directive attached through a May edge gives a May row |
| `rank2/status-literal/` | literal Must; a glob Must where a literal would be; May under an Unknown attribute |
| `rank2/specificity/` | the total order of grmb-spec 6.5 on the six components, including `src/**` against `src/*/mod.rs` |
| `rank2/tie/` | two Must nodes tied: SYS002, owner Unknown; a May tie: SYS002 Unresolved |
| `rank2/possible-worlds/` | a May more-specific candidate over a Must broader one gives Bounds, not Exact |
| `rank2/hidden/` | an artifact with opaque, hole, phase gives a hidden placeholder; SYS004 never fires; Unresolved `unseen-remainder` |
| `rank2/f0-file/` | file selector owns an F0 file; symbol selector gives only a placeholder |
| `rank2/empty/` | MDL005 versus SYS004 versus MDL010; one root cause one finding |
| `rank3/fill-only/` | inference never adds to a rank 1 or 2 clause; requested by `attr infer` only |
| `rank3/tie/` | ties give no owner and no finding |
| `rank3/overridden/` | rank 3 against rank 1 or 2 is provenance only |
| `rank3/manifest-missing/` | `inference-unavailable`, Unresolved on the rule that needed the row |
| `rank4/foreign/` | `Exact(None)` without a remainder, Unknown with one; SYS001 granularity and directory roll-up |
| `merge/set-roles/` | status max over ranks for a set role; provenance lists every rank |
| `merge/order-independence/` | shuffling file and clause order gives an identical B |
| `merge/singleton/` | `shape`, `runnable`, `ref` with two Must: SYS003 `ambiguous-singleton` |
| `merge/end-owner/` | flow endpoint node versus producer owner: SYS003 `end-owner`, external node exempt |
| `scip/external/` | external index rows are May, never Must |
| `scip/same-adapter/` | same adapter version takes the edge's status; different version is external |
| `scip/stale/` | digest mismatch drops the occurrence with `index-stale` |
| `scip/anonymous/` | anonymous units exported `local`, no rank 3 row |
| `lsp/live-not-admitted/` | a live LSP answer never reaches `check` |
| `mech/b1-b12/` | one case per v1 mechanism of section 4: its v1 input, the source it becomes, the finding id |
| `identity/move-entity/` | an entity moved between files keeps its identity |
| `identity/renamed-from/` | the lock entry migrates, MDL012, no SYS008 |
| `identity/body-rename/` | unique candidate: SYS008 May Advisory; several: all listed; trivial body: SYS007 `gone` |
| `identity/rename-prefix/` | a directory move reported once with the prefix mapping |
| `identity/rename-and-edit/` | a renamed and edited body is not paired and is SYS007 `gone`; after `--rename` an edited body is SYS007 `facet` |
| `identity/unstable/` | positional identity refused as a lock key; file-level fallback |
| `ack/refuse-may/` | an ack of a May row or an Unknown facet is refused with the rows |
| `rules/sys001/` ... `rules/sys012/` | per rule: a firing case, a clean case and each Unresolved condition of section 6, with reason codes |
| `rules/sys005-vacuous/` | modeled selector over an all-F1 language: required Unresolved `vacuous` |
| `rules/sys006-matrix/` | the truth table of `S_p`, `S_c`, `S_live` (equal, one behind, both behind), Unknown on each side |
| `rules/sys007-kinds/` | `facet`, `gone`, `scheme`; F0 and F1 Unresolved |
| `rules/sys012-hierarchy/` | a template exemption for `fs` against a grant `may fs.read` with overlapping selection; disjoint selections are clean; unknown atom is MDL016, not SYS012 (G14) |
| `rules/cap004/` | an excused atom observed in covered code: CAP004, no CAP001; a May or Unknown use, a missing detector and an F1 file give Unresolved, never a pass; a grant covering the same use still gives CAP004 |
| `matrix/cells/` | each cell (uses, undeclared, declared-unused, denied, excused, not-applicable, unknown), the May-owner effects (7.2), the `no-code` row |
| `matrix/not-applicable/` | detector-declared NotApplicable versus a template exemption; a node-level `excuses` is MDL018 |
| `example/deny-default/` | 9.5: the three template cases and the CAP001 case |
| `matrix/exemption-order/` | 7.2 order: an observed use in excused code is evaluated before the exemption, so the cell is never `excused` over a use |
| `matrix/aggregate/` | Rust plus Python plus CSS node: the per-language breakdown and the one Unresolved per node |
| `example/frob-repo/` | the model of grmb-spec 13 over a small copy of this repository: expected rows of 9.1 |
| `example/ffi/` | 9.2 |
| `example/notebook/` | 9.3, both nbformat versions |
| `example/prolog/` | 9.4 |

## 11. Open questions

### 11.1 Answers proposed to grmb-spec.md's open questions

3. Selector text across crates (slice the text from the .grmb token stream and
   re-parse in gob-walk, or a token-level parser). PROPOSED: slice and
   re-parse is acceptable, under two conditions. (i) `Selector::parse` takes
   the base span of the text, returns spans already mapped into the .grmb file
   (and through the escape table of a string literal), so a finding can point at the
   clause and at a glob within it. (ii) B stores only the clause anchor and the
   glob index of the matching branch, never a token index, so provenance stays
   valid when the clause is reformatted. gob-walk then needs no knowledge of
   `.grmb` tokens. Binding semantics needs nothing finer than the clause range.
4. Kernel verdict and V-model closure rule ids. Binding decides two of them
   and proposes the rest. Decided: no-evidence is SYS010; unresolved vmodel
   links are SYS011 (here). PROPOSED for G16: V-model closure rules
   VMOD001 (orphan requirement), VMOD002 (unjustified design), VMOD003
   (untested artifact), VMOD004 (orphan test), VMOD005 (trace cycle); claim
   verdicts CLAIM001 (REFUTED, Error with the witness), CLAIM002 (an
   `assumed` claim past its review date, Error as in v1), and UNPROVABLE with
   no id of its own when the cause is a missing binding (it is SYS010) so
   one root cause is one finding.
6. Directive-form exceptions in .grmb. PROPOSED: yes, allow
   `[[grimble.exception]]` records in `exceptions.toml` with `target =
   "design:node/cli"` (the logical-location form, resolved through the rename
   chain of 5.5), so a tool-written exception (`frob accept`) never edits a
   `.grmb` file. The clause form stays for hand-written exceptions; the rule
   becomes "one spelling per exception", not "one spelling per file kind". The
   `design:` target costs nothing new (the code-side form already exists) and
   it removes the only place where frob would have to rewrite a model.
9. Claim verbs (`grimble:effects` and the rest) on `.grmb` units. PROPOSED:
   MDL013 for the claim verbs (`grimble:effects`, `core`, `shell`, `calls`), keep `frob:doc`, `frob:ticket`, `frob:todo`,
   `frob:invariant`, `frob:decision`, `frob:deprecated` and `frob:until`. A claim
   about a model entity ("this node has no effects") is already expressible as
   the absence of grants plus the detector matrix (section 7), which is measured
   rather than asserted; an accepted verb that never fires is an invisible
   variable (D22) and a reviewer cannot tell it from a working check.
12. `renamed_from` versus a generated ULID. PROPOSED: no ULID. A code identity
    has nowhere to carry one, so the body-facet heuristic (5.4) and the explicit
    `grimble ack --rename` are needed anyway; adding ULIDs only for entities
    would add noise to every model file and create a second identity scheme.
    The failure it prevents (an entity renamed and its body edited in one commit
    without `renamed_from`) costs a re-ack of a handful of entries, reported
    as SYS007 `gone` with the unpaired candidate listed, which is cheap and
    visible.

### 11.2 Raised by this design

1. SYS012 (RESOLVED by D75, 2026-10-04). The ticket title "exemption without
   matching grant" was ambiguous. The owner removed node-level exemptions
   (they exist only in matrix-build templates) and redefined SYS012 as the
   check that a template exemption does not contradict a grant in the model
   (6.12), implemented in G14. The alternative reading, an exemption that no
   detector or grant could involve, is not a rule. The same decision made
   a blank cell mean "denied" (deny by default), retired CAP003 and added
   CAP004 (excused but used, 7.2 item 3).
2. Rule ids. SYS001-SYS012 as the ticket gives them renumber section 12 and grmb-spec (11.3); undeclared-flow and surface need ids
   (reserved SYS013 and SYS014 here). Is renumbering acceptable before any
   crate exists (it is, nothing consumes the old ids), or should the old ids
   keep their numbers and the ticket's list get new ones?
3. Lock schema. G05 must carry: an entity-kind entry, flow entries with
   `end_contract` and `shape_contract`, and the `renamed` chain. Is `end_contract`
   needed in addition to the facet digests of the end symbol (it is the
   Contract facet, which is a fifth facet in the same scheme)?
4. A code-side rename marker. Entities have `renamed_from`; code identities
   have only the heuristic and `ack --rename`. A `grimble:renamed_from SYMREF`
   directive on the new unit would make a code rename deterministic (Must) at
   the price of a verb and a comment to remove later. Wanted?
5. The inference trigger (`attr infer`). Making inference explicit keeps D22 but
   adds a line per entity. A pack could instead declare default-on rules for
   a node kind; that makes inference ambient and is refused here. Revisit if
   adoption cost shows up in the migration design (M10).
6. The `design:` operand scheme for `grimble:binds` and exceptions needs a row
   in the directive registry of docs/design/shared/code-model.md section 4 and a typed validator
   (resolved in grimble-bind, since only grimble knows entities).
7. May-owner policy for the matrix. A May owner currently makes cells Unresolved
   and never fires; an adopter with many macros may want a configurable
   "treat May owners as owners" mode for CAP002 shrinking. It breaks the
   honesty contract, so it is refused here.
8. SYS001 granularity. One finding per artifact with a directory roll-up is
   proposed; if the report should instead list directories only, the rule's
   subject becomes a directory.
9. `scip_occurrences` is a new gob-ir query; is the exported same-adapter
   SCIP in scope for the first gob-ir ticket or later?
10. `rename_min_tokens` (12) and `rename_min_group` (5) are guesses; they should
    be tuned on this repository's own history before G12 lands.
11. Severity defaults of the table in section 6 (SYS007 Error, SYS001 and SYS005
    Warn then Error under strict) are proposals for the owner.
12. One root cause, one finding between SYS010 and the kernel's UNPROVABLE
    verdict: is the verdict suppressed when SYS010 fires, or does the status
    output show both with the finding as the cause?
13. Call versus data flow. 9.1 declares the sibling flow grimble to frob (the data)
    and the call as a capability; should the model have a `call` edge distinct
    from `flow`, so `noflow` and call permissions can be stated about calls
    without conflating them with data?

### 11.3 Disagreements with other documents and renumbered ids

This file's ids and rules win. The edits that accompany it:

1. section 13 now points here instead of repeating the sources. The
   drift table of its section 4 is superseded by section 6 here (ids and
   conditions); a sentence under that table says so.
2. Id mapping, old to new (section 12 and grmb-spec):

| Old id (alias) | Old meaning | New id | Notes |
|---|---|---|---|
| SYS001 SYS-EMPTY-SELECTOR | selector matches zero symbols | SYS004 | per binding clause |
| SYS002 SYS-AMBIGUOUS | two equally specific selectors | SYS002 | unchanged id, now Must ties only |
| SYS003 SYS-UNMODELED | public or effectful symbol with no node | SYS005 | opt-in by `modeled` |
| SYS004 SYS-UNDECLARED-FLOW | edge between owners with no flow | SYS013 | reserved, not in the ticket's twelve |
| SYS005 SYS-UNIMPLEMENTED-FLOW | flow, empty producer or consumer | SYS004 (both ends) or SYS009 (one end) | |
| SYS006 SYS-CONTRACT-SKEW | contract facet digests differ | retired | FLOW015 for members, FLOW021 for ends (binding-rules 6.6) |
| SYS007 SYS-CHANGED | body digest changed since ack | SYS007 | adds kinds `gone`, `scheme` |
| SYS008 SYS-RENAMED | vanished, same-digest appears | SYS008 | Advisory, May pairing |
| SYS009 SYS-SURFACE | public symbol outside `surface` | SYS014 | reserved |
| (none) | FOREIGN, decided in docs/design/grimble/grmb-spec.md section 20.1 | SYS001 | new |
| (none) | conflicting bindings; `SYS-CONTRACT-AMBIGUOUS` | SYS003 | new |
| (none) | claims without evidence, vmodel links, template exemption versus grant | SYS010, SYS011, SYS012 | new (SYS012 redefined by D75 as a matrix-build check, G14) |

3. grmb-spec.md: the references to SYS001, SYS002, SYS005 and SYS009 in its
   text (MDL005, 4.1, 4.2, 4.3, 6.4, 6.5, 10.3, 13 and 14.1) follow the table
   above; a pointer sentence under 10.3 records that this file refines its
   conflict rules. The two refinements: (i) rank 1 against a different Must
   at rank 2 is the finding SYS003 `directive-selector` (grmb-spec 10.3 rule 1
   kept it an advisory fact; a mismatch between a code attestation and the model
   is the case the v1 proposal said must be a finding); (ii) within rank 1, two
   different nodes on one identity are SYS003, not SYS002 (a contradiction is
   not a tie that more specific text can break). The owner function gains the
   possible-worlds reading of 2.2.
4. SYS013 (undeclared flow, the old SYS004) and SYS014 (surface, the old SYS009)
   keep their conditions from section 12 and are assigned to the
   grimble-bind second ticket (G12); they are rules over B and edges (B6, B5 of
   section 4) and are not specified further here.
5. Section 15 describes `binds` as an inference; this file adds
   that the explicit `via="manual"` form is rank 1 of the relation C (1.4), the
   same source ordering as for B.
