# Binding semantics over U (G02)

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Provenance: DRAFT under T-0001 (a v1-format id that migrates with an alias);
written under ticket 01M3Z712KRPYF3DQG6ZFCWVPS7 (G02). It makes
section 13 precise: what "binds" means, which of four
ranked sources produces each fact, how the sources merge, what each of
the twelve v1 binding mechanisms became, how bindings survive commits
and renames, and the drift and binding rules SYS001-SYS012 as predicates
over the relation with their polarity and their Unresolved conditions.
Where this file and docs/design/grimble/grmb-spec.md section 6.5 or 10 disagree, this file
wins; section 11.3 lists every disagreement and every id this file
renumbers.

Inputs: grmb-spec.md (entities E, the selector grammar and the
specificity order of 6.5, the relation B and its four ranks in section
10, MDL001-018, open questions 1-12), sections 12 to 14
(declared clauses, the four sources, identity and rename, partial
languages) and the cell set of section 7, shared/universal-model.md 2.2, 2.6, 3, 4 and 7.1
(identities, symrefs, fidelity, the answer lattice, polarity, Theorem 3,
the facet digests), docs/design/shared/code-model.md section 2 (symref grammar; its former sections 6 and 7,
cross-language `binds` and capability binding, are now sections 15 and 7), notes/v1/strata.md section
4 (the twelve v1 mechanisms), notes/review/grimble-review.md (H1, M5,
M12, L2) and notes/research/lint-requirements.md (R28-R30, Q32, Q36,
Q42, the Prolog and notebook examples).

## Contents

Normative: sections marked normative state the language or its checks; informative sections explain or record. Implementation status is per file (implemented, partial, planned).

| Sections | File | Purpose | Implementation |
|---|---|---|---|
| 2, 3 | [binding-sources.md](binding-sources.md) | The four ranked sources of binding facts, how they merge, and how SCIP and LSP occurrences enter | implemented |
| 4, 5, 12, 13, 14, 15 | [binding-identity.md](binding-identity.md) | What binds means, identity over time (lock, rename, drift on partial languages), the twelve v1 mechanisms and cross-language binds edges | implemented |
| 6 | [binding-rules.md](binding-rules.md) | SYS001-SYS012 as predicates over B with polarity and Unresolved conditions | implemented |
| 7 | [binding-capability-matrix.md](binding-capability-matrix.md) | The per-node, per-atom capability matrix, its cells, census and CAP exceptions | implemented |
| 8, 9, 10, 11 | [binding-corpus-and-open.md](binding-corpus-and-open.md) | What grimble-bind needs from gob-ir and gob-walk, worked examples, the corpus outline and open questions | partial |

## 1. Definitions

### 1.1 The three sets

- E: the entities of one model (grmb-spec 10.1): the units of kind node,
  flow, contract, claim, vmodel, boundary and pack in the U term of the
  model's .grmb files. An entity has a full name; its identity is
  `(module, full name)` (grmb-spec 5.5).
- I: the identities of the code term (shared/universal-model.md 2.2): every
  `unit` of every artifact in the walked snapshot, including the units of
  the model's own .grmb files and of documents. An identity is
  `(symref, unit kind)`: the symref (docs/design/shared/code-model.md section 2) is the
  human name and the anchor, the unit kind guards against a symbol that
  changes kind, and the facet digests are facets of the identity, not the
  identity (grimble-review H1 (b); shared/universal-model.md 2.2). A multi-part
  unit (Prolog clauses of one predicate, partial classes) is ONE identity
  (shared/universal-model.md 2.6).
- S = {Must, May, Unknown}, ordered Must > May > Unknown, the one status
  vocabulary of the design set (section 15).

### 1.2 The relation B

grmb-spec 10.2 states `B subset of E x I x S`. This file refines it with
a ROLE, because an entity binds to code in several different ways and the
rules over B must not confuse them:

```
B  subset of  E x Role x I x S x Prov
Role = owns | producer | consumer | shape | runnable | ref | evidence
```

| Role | Entity kind | Clause or directive that contributes | Cardinality in I |
|---|---|---|---|
| owns | node | `owns SEL`; `grimble:binds design:node/N` | a function: each identity has at most one owner (2.6) |
| producer | flow | `producer SEL`; `grimble:binds design:flow/F role=producer` | a set |
| consumer | flow | `consumer SEL`; `... role=consumer` | a set |
| shape | contract | `shape SEL` | exactly one identity is required (SYS003 kind `ambiguous-singleton` otherwise) |
| runnable | vmodel (test) | `runnable SEL` | exactly one test unit per clause is required (a test may repeat the clause, or carry `manual because="..."`) |
| ref | vmodel (artifact) | `ref "SYMREF"` | exactly one unit (a code unit or a document anchor) |
| evidence | claim | `evidence tests SEL`, `evidence ref "SYMREF"`, `frob:tests` on a test (grmb-spec 8.3) | a set |

`may ... at SEL` and `surface SEL` bind capability scopes and the public
surface; they are evaluated with `sel` on demand (section 7 and SYS014 of
11.3), not stored in B, exactly as grmb-spec 10.2 says.

`bind` builds B once per snapshot: it loads the model (stamping the ledger
state of ticket-bounded accepts, which fail closed without a readable
ledger), reads `grimble.lock`, gates the flows against the base ref (a new or
widened flow with no live `flow` approval in the lock is judged as if the edit
were absent, and is listed as pending; l9-l12.md section 9), builds the
relation and the owners, builds the symbol graph only when a rule needs it,
evaluates the rules (with the outage analysis when the model has a `survives`
claim or a `critical;` goal), then the drift rules over the lock, then the
grant approvals. A model that declares no entity and no plan item binds
nothing and returns an empty B, because every file reading as unowned would
be noise.

A ROW is `(e, role, i, s)`. For each `(e, role)` the relation yields an
`Answer<Set<Identity>>` of the shared/universal-model.md 4.1 shape:

- `lo(e, role)`: the identities with a Must row.
- `hi(e, role)`: `lo` plus the identities with a May row plus one HIDDEN
  placeholder `hidden(r)` for every unseen remainder r (grmb-spec 6.4
  step 4: an artifact the selector matched that holds an `opaque`, an
  unexpanded `phase` or a `hole`, or an unreadable or oversized file; an
  F0 artifact under a symbol-level selector). A hidden placeholder is the
  Unknown row of grmb-spec 10.2, and it is never in `lo`.

"`hi` is empty" in this file always means: no Must row, no May row AND no
hidden placeholder. A selector that cannot see part of the code is
therefore never reported as matching nothing.

### 1.3 Facts and provenance

A FACT is a row with its provenance. Provenance is never optional and is
what makes every finding explainable:

```
Prov {
  source:   1 | 2 | 3 | 4              // the rank of section 2
  origin:   Directive { site, via }     // rank 1: where the directive sits, its via= value
          | Selector  { anchor, glob, specificity, path }
                                         // rank 2: clause anchor (node/cli/owns[1]),
                                         // which glob of a compound selector matched,
                                         // the specificity vector (grmb-spec 6.5), and the
                                         // chain of edges that gave the status
          | Inference { pack, pack_version, rule, evidence }
                                         // rank 3: the pack, the rule id, the names or
                                         // attributes that triggered it
          | Residual  { reason }         // rank 4: the unseen remainder and why
  adapter:  AdapterVersion             // adapter id and version of the artifact's language
  snapshot: Digest                     // the walk digest the row was computed against
}
```

B is DERIVED: recomputed on every check from the snapshot, the model and
the enabled packs; it is a pure function of them (determinism, 2.7). It is
never stored. What persists across commits is the lock (gob-lock) and the
model; section 5 says how rows are carried.

### 1.4 The companion relation C (identity to identity)

Section 15 defines the cross-language edge `binds(a, b,
via)`. It relates two code identities, not an entity and an identity, so
it is a second relation, called C here:

```
C  subset of  I x I x S x Via x Prov            Via = manual | pyo3 | pybind11 | ctypes | wasm-bindgen | jni | napi | ...
```

C is produced by the same four ranks (rank 1: `grimble:binds SYMREF
via="manual"` in code, rank 3: attribute and stub inference, `#[pyfunction]`,
`.pyi`; rank 4 is a missing counterpart, which BIND002 reports). B and C
share the merge rules of section 2; the BIND family itself (BIND001,
BIND002) is out of scope of this file. The graph query `binds(sym)`
(shared/universal-model.md Q36) returns C, so that the call graph crosses a
binds edge (section 9.2).

### 1.5 Notation used by the rules of section 6

- `B(e, role)` is the Answer of 1.2; `lo(.)` and `hi(.)` read its bounds.
- `owner(i)` is the function of 2.6: `Answer<Option<Node>>`.
- `Facet(i, f)` is `Exact(digest) | Absent | Unknown` (Q38); `Contract(i)`
  is the Contract facet.
- `SG` is the scope graph; an edge has a status in S.
- `L(i)` is the language tag of i and `F(L)` its fidelity (shared/universal-model.md
  3.3); `opaque-cone(i)` is true when the facets or edges a rule reads for i
  touch an `opaque` or `hole`.

## Decision records

The decisions homed here, moved from the old design/README.md log. The index is [docs/decisions/README.md](../../decisions/README.md), generated from decisions.toml.

### D66

Binding semantics over U (binding.md, G02; draft pending review): B carries a role and provenance per row; four ranked sources with explicit directives `grimble:binds design:<kind>/<name>` at Must, selectors via the possible-worlds owner function, opt-in pack inference at May (never conflicting), and nothing as Unknown with reason codes; a Must directive against a different Must selector is the finding SYS003, never silently resolved; SCIP and LSP only at May unless produced by the same adapter version; the twelve v1 mechanisms each map to one source; identity is (module, full name) for entities and (symref, unit kind) for code, renames by `renamed_from` or a May body-facet heuristic, acks refuse May rows; rule ids SYS001-SYS012 renumbered (SYS013 and SYS014 reserved); the capability matrix is a view over B

### D75

Owner decision, accepted 2026-10-04. (1) Capabilities deny by default: a regular node's capability that is not granted is denied; observed use without a grant is CAP001 (Error); a blank matrix cell means denied, not unconsidered; CAP003 (CAP-UNEXCUSED) is retired and its id is never reused. (2) Exemptions leave the regular model: a `.grmb` node can no longer carry `excuses ATOM because=...` (MDL018, Error); exemptions exist only in matrix-build templates, declarations in packs or in a `template` entity of a model file that shape how capability atoms apply across languages and unit kinds in the grimble IR, selected by a grmb-spec 6 selector, each with a mandatory reason, listed and counted in `grimble check --json`. (3) CAP004 excused-but-used (Error, P+): code covered by a template exemption is observed using the excused atom; uncertain detection (May or Unknown use, missing detector, F0 or F1) is Unresolved, never a pass; section 7.2 evaluates observed uses before any exemption, so an exemption never masks a use. (4) SYS012 is redefined as a matrix-build check: a template exemption whose selection overlaps a grant `may A` for the same atom or an ancestor or descendant is a contradiction (Error, P+, model facts only); implemented in G14 (grimble-capabilities), not G11. (5) not-applicable stays declared only by detector data

## Section map

Each numbered section below lives in the file named under it; the numbers are the citation numbers of this document ("binding.md section N").

## 2 The four ranked sources
In [binding-sources.md](binding-sources.md#2-the-four-ranked-sources).

## 3 How SCIP and LSP occurrences enter
In [binding-sources.md](binding-sources.md#3-how-scip-and-lsp-occurrences-enter).

## 4 The twelve v1 mechanisms
In [binding-identity.md](binding-identity.md#4-the-twelve-v1-mechanisms).

## 5 Identity and rename over time
In [binding-identity.md](binding-identity.md#5-identity-and-rename-over-time).

## 12 Declared clauses and what they resolve to
In [binding-identity.md](binding-identity.md#12-declared-clauses-and-what-they-resolve-to).

## 13 What "binds" is
In [binding-identity.md](binding-identity.md#13-what-binds-is).

## 14 Identity, the lock and drift on partial languages
In [binding-identity.md](binding-identity.md#14-identity-the-lock-and-drift-on-partial-languages).

### 14.1 Identity, rename and the lock
In [binding-identity.md](binding-identity.md#141-identity-rename-and-the-lock).

## 15 Cross-language binds edges and the call graph
In [binding-identity.md](binding-identity.md#15-cross-language-binds-edges-and-the-call-graph).

## 6 The drift and binding rules over B
In [binding-rules.md](binding-rules.md#6-the-drift-and-binding-rules-over-b).

## 7 The capability matrix as a view over B
In [binding-capability-matrix.md](binding-capability-matrix.md#7-the-capability-matrix-as-a-view-over-b).

### 7.5 The atom registry and the detectors
In [binding-capability-matrix.md](binding-capability-matrix.md#75-the-atom-registry-and-the-detectors).

## 8 Queries grimble-bind needs from gob-ir and gob-walk
In [binding-corpus-and-open.md](binding-corpus-and-open.md#8-queries-grimble-bind-needs-from-gob-ir-and-gob-walk).

## 9 Worked examples
In [binding-corpus-and-open.md](binding-corpus-and-open.md#9-worked-examples).

## 10 Conformance corpus outline for crates/grimble-bind/tests
In [binding-corpus-and-open.md](binding-corpus-and-open.md#10-conformance-corpus-outline-for-cratesgrimble-bindtests).

## 11 Open questions
In [binding-corpus-and-open.md](binding-corpus-and-open.md#11-open-questions).
