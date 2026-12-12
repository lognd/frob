# Binding: the four ranked sources

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** implemented

One purpose: which of the four ranked sources (directive, manual, SCIP/LSP, inference) produces each fact of the relation B and how conflicting sources merge. Normative.

Split from [binding.md](binding.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "binding.md N" names the section below. Other sections: see the [index in binding.md](binding.md#contents).

## 2. The four ranked sources

Each fact has exactly one source. The sources are ranked; a lower number
is stronger.

| Rank | Source | Status it can give | Written by |
|---|---|---|---|
| 1 | explicit `grimble:binds` directive | Must (when its operand resolves uniquely) | a human, in code or in a .grmb file |
| 2 | model selector (`owns`, `producer`, `consumer`, `shape`, `runnable`, `evidence`) | Must or May, per grmb-spec 6.4 | a human, in a .grmb file |
| 3 | pack inference (and external index occurrences, section 3) | May | a data pack rule, requested by the model |
| 4 | nothing | Unknown | nobody: the residual of an unseen remainder, never a missing row |

### 2.1 Source (a): explicit directives

Syntax. The verb is `grimble:binds` (the namespace and the verb registry
are the shared ones of docs/design/shared/code-model.md section 4; grmb-spec 8.2 lists it).
Its operand has two forms, distinguished by a scheme prefix because a
bare path could be either:

```
// grimble:binds design:node/cli                 on a code unit: that unit is owned by node cli
// grimble:binds design:flow/f_walk role=producer  on a code unit: that unit is a producer of f_walk
# grimble:binds crates/scorer/src/lib.rs::py_score via="manual"   on a code unit: a C edge (1.4)
// grimble:binds crates/gob-walk/src/lib.rs::walk                  inside a .grmb entity: that entity binds that identity
```

1. Code side, entity operand `design:<kind>/<full name>` (the logical
   location of grmb-spec 5.5 and 9.1): the directive's TARGET unit (the
   unit the comment attaches to by the rule of docs/design/shared/code-model.md section 4)
   gets a Must row for the named entity. The role is `owns` for a node,
   the `role=` attribute for a flow (`producer` or `consumer`, required),
   `shape` for a contract, `runnable` or `ref` for a vmodel, `evidence`
   for a claim. `design:` is a new operand scheme (open question 11.2.6).
2. Code side, symref operand: a C edge from the target unit to the named
   identity (`via` defaults to `manual`).
3. Model side, symref operand inside a .grmb entity (grmb-spec 8.2): the
   entity gets a Must row for the resolved identity; for a flow it
   precedes a `producer`, `consumer` or `contract` clause and names the
   end by a `role=` attribute as in form 1.
4. The v1-derived spellings `grimble:node N`, `grimble:channel F
   role=R` and `grimble:boundary B` (section 12) are
   sugar for form 1 and produce the same rank 1 row; they remain
   code-side only (MDL013 in a .grmb file, grmb-spec 8.2).
   `grimble:effects` attests a capability, not a binding, and belongs to
   grimble-capabilities (G14).

Resolution of the operand. A symref operand resolves by the symref
resolution order of docs/design/shared/code-model.md section 2 (exact, unique qualname,
unique suffix; query Q22). A unique resolution gives status Must. Two or
more candidates give May rows for each candidate and the finding SYS003
kind `ambiguous-operand` (the author wrote an ambiguous directive; it is
never silently narrowed). No resolution gives no row and SYS003 kind
`dangling-operand` (the v1 SYS001 "dangling is an error"). An entity
operand that names no entity of the model is `dangling-operand` too.

A rank 1 row is a statement by the author that is true by authorship, so
its status is Must independent of the fidelity of the language it sits
in, provided the operand resolved Must and the target unit is Must (a
directive that attaches to a unit through a May edge, for example inside
an unexpanded `phase`, gives a May row).

Conflicts inside rank 1 (the ticket's "MDL/SYS error"; it is SYS003, not
an MDL rule, because it needs the code snapshot to know two operands name
one identity):

- Two directives bind one identity to two different nodes (`owns`):
  SYS003 kind `directive-directive`. `owner(i)` is Unknown with both
  nodes in `hi`; no downstream rule treats the identity as owned by
  either.
- Two directives bind one flow end to the same identity: not a conflict
  (a duplicate, MDL017-like Advisory from the directive validator).
- A directive that binds identity i to node X while the rank 2 owner of
  i is Must and is a different node Y: SYS003 kind `directive-selector`
  (2.5 gives the exact condition). `owner(i)` stays X, so one wrong
  directive produces one finding, not a cascade.

### 2.2 Source (b): model selectors

For each entity clause that carries a selector, `sel` (grmb-spec 6.4,
owned by gob-walk, G07) yields `Answer<Set<Identity>>` with a status per
identity; B receives one row per identity, status Must for `lo` and May
for `hi \ lo`, and one `hidden(r)` placeholder per unseen remainder. The
rules are exactly those of grmb-spec 6.4 and are only restated where the
binding relation needs them:

1. Must exactly where a literal path would be. A glob is Must for the
   identities whose membership depends only on Must facts (PATH
   membership, a Must containment chain, predicates that evaluated Yes).
   It becomes May along a May or Unknown fact: an edge through an
   unexpanded `phase`, a predicate that evaluated Unknown (an attribute
   the adapter does not provide), a literal path with several candidates.
   Over-approximation is allowed in May rows and never in Must rows
   (shared/universal-model.md 4.4 soundness contract).
2. Containment is Must at F1 and above. A file selector (`"crates/frob/**"`)
   owns every unit the file contains at Must; a unit the adapter could not
   enumerate (a macro, an `opaque` region) is a hidden placeholder, not a
   missing row.
3. F0 artifacts. A file-level selector gives the file's module unit
   at Must; a symbol-level selector (`::qualname`) gives only a hidden
   placeholder on an F0 file, so an F0 file is ownable but its symbols are
   never claimed by a symbol selector.
4. Per-role rows. A selector in `producer` contributes rows with role
   `producer`, one in `owns` role `owns`, and so on. The owner function
   (2.6) reads only `owns` rows, the specificity vectors of grmb-spec 6.5
   and the status of each; every other role is a set.
5. Provenance. Each row records the clause anchor (`node/cli/owns[1]`),
   the matching glob of a compound selector, its specificity vector and
   the chain of facts that gave the status (the `path` field of 1.3).
   `grimble explain <entity-or-symref>` prints it.

Specificity and ties. Specificity is the six-component vector of
grmb-spec 6.5, larger is more specific, and the order is total on
selectors, so the winner never depends on a tool. TIES (two nodes with
the same maximal vector on one identity) make the owner Unknown with
both nodes in `hi`, and SYS002 fires when both rows are Must; a tie is
never broken by file order or name. A tie involving a May row makes SYS002
Unresolved (it may not be a tie), not fired.

Possible-worlds reading of the owner answer (this tightens grmb-spec 6.5
step 2, which compared only equal-specificity May candidates; see 11.3).
Let C(i) be the candidate rows of rank 2 for identity i, each a node with
a specificity vector and a status. Each May candidate may or may not match
in the true program; owner(i) is what the highest-specificity MATCHING
candidate would give in each such world:

- `Exact(Some(X))` iff X is a Must candidate and every other candidate has
  a strictly lower specificity vector (May or Must).
- Unknown with SYS002 iff two Must candidates tie at a maximal vector and
  no candidate has a strictly higher vector.
- Otherwise `Bounds{lo = {}, hi = H}` where H is every candidate not
  dominated by a strictly more specific Must candidate, plus `None`
  (FOREIGN) when no Must candidate exists, plus the hidden placeholder when
  the identity's artifact has an unseen remainder.

### 2.3 Source (c): pack inference

A data pack (grmb-spec section 1; the pack format is G04) may contribute
INFERENCE RULES: declarative rows that propose bindings from names and
attributes. A rule is data, never code or grammar:

```
[[infer]]
id        = "cargo.crate-owns-dir"        # rule id, pack-qualified as cargo::crate-owns-dir
applies   = { entity = "node", attr = "cargo::package" }   # which entities may ask for it
role      = "owns"
from      = { adapter = "cargo-manifest", fact = "package.dir", match = "attr:cargo::package == package.name" }
status    = "may"                          # a rule can never write must
reason    = "a Cargo package owns its directory"
```

1. An entity ASKS for inference with `attr infer = pack::rule_id;` (a
   pack-qualified attribute in the Attr facet). There is no ambient
   inference: with no request, rank 3 contributes nothing (D22, no invisible
   variables), and the inference request is part of the model's digest.
2. A rule's rows have status May and nothing else. Provenance carries the
   pack name and version, the rule id and the names or attributes that
   triggered it (`Inference{pack, pack_version, rule, evidence}`), so every
   inferred row is attributable and pack drift (G04's registry drift-lock) is
   visible.
3. Fill-only. A rank 3 row is admitted for `(e, role)` only where the
   entity has no rank 1 or rank 2 clause for that role, or its clause is
   an inference request. It never adds to, narrows or contradicts a rank 1
   or 2 row. For the function role `owns` the same holds per identity: rank 3
   is consulted for identity i only when ranks 1 and 2 gave no candidate
   (grmb-spec 6.5 step 3).
4. Ties at rank 3 give no owner (May on every tied node) and never a
   finding: inference never creates SYS002 (grmb-spec 10.3 rule 3).
5. Rank 3 never creates a conflict. A rank 3 row against a rank 1 or
   rank 2 row of a different entity is kept as an advisory `overridden`
   fact in provenance (shown by `grimble explain`), never a finding. Only
   Must against Must can be SYS003.
6. Manifest facts. Inference needs facts U does not carry in its term
   (the module name of a PyO3 module comes from `#[pymodule]` plus
   `pyproject.toml`; an assembly directory from an `.asmdef`). They come from
   the F2 manifest adapter (docs/design/grimble/grmb-spec.md section 20.2): inference that depends
   on a manifest fact is May at best until that adapter exists; where the
   manifest is absent the rule yields nothing and reports no finding (a rule
   that was requested and could not run is `sys-unresolved/inference-unavailable`
   in `grimble explain`, and Unresolved on the rule that needed the row).

### 2.4 Source (d): nothing

Rank 4 is not a source of rows with content; it is the honest
representation of what the other three could not see. It produces:

1. The residual `(e, role, hidden(r), Unknown)` for each unseen remainder r
   of 2.2, so that the Answer's `hi` is never empty merely because the
   adapter lost sight of code.
2. For an identity with no rank 1-3 candidate: `owner(i) = Exact(None)`
   (FOREIGN) if the identity's artifact has no unseen remainder, and Unknown
   otherwise (the identity might be claimed through hidden units, grmb-spec
   10.3 rule 5).
3. For a selector that matches nothing: empty `lo`, empty `hi` if and only if
   nothing was hidden. That is the SYS004 condition and never reads clean
   by default; with a hidden placeholder the rule says Unresolved.

The Unresolved findings that rank 4 causes carry the reason-code family
`sys-unresolved/<reason>`, the one name this file gives to the "SYS-UNRESOLVED"
of section 13. It is a reason code family, not a rule id. The
reasons are: `unseen-remainder`, `may-only-owner`, `fidelity`,
`opaque-cone`, `no-detector`, `index-stale`, `inference-unavailable` and
`vacuous`. Findings roll up per rule and artifact by reason, as
shared/universal-model.md 4.2 says.

### 2.5 The merge rule

Input: the rank 1-4 rows for one identity i and one role. Output: the rows
of B and the findings of 2.1-2.4.

1. FUNCTION ROLE (`owns`). The owner is chosen from the rows of the
   strongest rank that has any:
   - rank 1 present: the node of the directive row(s). One distinct node:
     that node, Must. Two distinct nodes: Unknown and SYS003 kind
     `directive-directive`.
   - else rank 2 present: the possible-worlds function of 2.2.
   - else rank 3 present: the node of the rule, May; ties give no owner.
   - else rank 4: `Exact(None)` or Unknown (2.4).
   Rows of weaker ranks are NOT deleted: they stay in B with their
   provenance as `overridden` facts.
2. SET ROLES (`producer`, `consumer`, `shape`, `runnable`, `ref`,
   `evidence`). Membership of i in `B(e, role)` is independent of other
   entities. The row's status is the MAXIMUM status over the ranks that
   produced it (a pair reached by a Must glob and a May glob is Must;
   grmb-spec 10.3 rule 4); its provenance lists every contributing rank,
   strongest first. Rank 3 is fill-only as in 2.3 item 3.
3. THE CONFLICT FINDING (Must against Must, never silent). Let X be the
   node of a rank 1 owner row for i with status Must, and let T be the
   TOP SET of rank 2: the Must candidates at the maximal specificity
   vector among Must candidates of rank 2. Then:
   - if T is empty, or X is in T: no conflict (the directive fills a gap
     the selectors left, or breaks a tie that SYS002 would have reported;
     the SYS002 finding is suppressed because the directive resolved it);
   - if T is non-empty and X is not in T: SYS003 kind `directive-selector`,
     naming the directive site, the clause anchors of T and their
     specificity vectors. The owner stays X.
   A rank 1 Must row against a rank 2 row that is only May is never a
   conflict; it is an `overridden` fact. A rank 2 Must against a rank 3 row
   is never a conflict (2.3 item 5).
4. THE SINGLETON CHECK. For a role that must name exactly one identity
   (`shape`, `runnable`, `ref`): if `lo` holds two or more identities
   the result is SYS003 kind `ambiguous-singleton` naming them (this
   closes the finding id grmb-spec 4.3 reserved as
   `SYS-CONTRACT-AMBIGUOUS`: it is SYS003). If `lo` is empty and `hi`
   is empty the entity has no code (SYS004 for `shape`, SYS011 for
   `runnable` and `ref`).
5. STRUCTURAL CONSISTENCY (kind `end-owner`). For a flow `A -> B` every Must
   identity of `producer` must have `owner = Exact(Some(A'))` where A' is the
   node that resolves from A, and every Must identity of `consumer` the
   node of B, unless the endpoint is an `external` node that owns no code.
   Otherwise SYS003 kind `end-owner` (the model contradicts itself about
   who owns the code a flow end names). May owners give no finding.
   The finding is per clause, not per unit: one `producer` (or `consumer`)
   clause that reaches several wrong-owner units reports once. A single
   wrong-owner unit keeps the per-unit message; two or more fold into one
   SYS003 giving the count of units, the owners with their unit counts,
   and a sample of at most 3 units (`+N more` for the rest). The per-unit
   rows are not lost: every unit keeps its own row in the `bindings` of
   `grimble check --json`. A May or Unknown owner that is not the end node
   folds the same way into one Unresolved SYS003 per clause.
6. IDEMPOTENCE AND ORDER. The result does not depend on file order, on the
   order of clauses, or on which file declared what (grmb-spec 3.3). B is
   a set; ties are symmetric.

### 2.6 The final owner function

`owner : Identity -> Answer<Option<Node>>` is the function of grmb-spec
6.5 with the possible-worlds tightening of 2.2 and the merge of 2.5:

```
owner(i) =
  if rank-1 rows exist for (owns, i):    their node (Must), or Unknown + SYS003 if two nodes
  elif rank-2 rows exist:                possible-worlds of 2.2 (SYS002 on a Must tie)
  elif rank-3 rows exist:                the node, May (a tie: no owner, no finding)
  elif i has an unseen remainder:        Unknown
  else:                                  Exact(None)       -- FOREIGN
owner(path) = owner of the module unit of that file
```

### 2.7 Properties

1. Determinism. B is a pure function of (snapshot, model, enabled packs,
   index inputs of section 3). No clock, no network, no live language
   server.
2. Monotonicity in information. Adding a fact (a directive, a more precise
   adapter, an enabled pack) can move a row Unknown to May to Must, and can
   add rows; it never changes a Must row into a row for a different
   entity without a visible source change, because Must rows come only from
   Must facts.
3. Honesty (the instance of shared/universal-model.md Theorem 3). A binding rule
   fires only from `lo` rows (P+) or only when `hi` is empty (P-), and is
   certified clean only from complete `hi` (P+) or a Must row in `lo`
   (P-). A rank 3 row or a hidden placeholder alone can therefore make a
   rule Unresolved, never fire it and never clear it.
4. Locality and incrementality. A row depends on (selector text, the set
   of files matched, the U terms of those files); the cache key is that
   triple's digests, so an edit in one file recomputes only the selectors
   whose file set or matched terms changed (gob-cache; section 8).

## 3. How SCIP and LSP occurrences enter

"The human symref is canonical, SCIP is derived" (section 13,
section 15): the symref is the name of an identity; a SCIP
symbol is a derived spelling. An OCCURRENCE (a use or definition site
with a symbol, from a SCIP index or an LSP definition or references
response) is one more input to rank 3 and is admitted under these rules.

1. What an occurrence is used for. Occurrences supply two things to B and
   C, and nothing else: (i) the identities an occurrence's symbol maps to
   (resolution of a symref operand that is ambiguous in the scope graph),
   and (ii) reference facts used by builtin inference rules, for example
   `builtin::referrers-of-shape`: for a contract e whose `shape` identity s
   is Must, the referrers of s in artifacts owned by the flow's `to`
   node are candidate `consumer` identities, and the identities that
   construct s in artifacts owned by the `from` node candidate `producer`
   identities. These are rank 3 rows, status May, provenance
   `Inference{pack = builtin, rule = referrers-of-shape, evidence = the
   occurrence sites}`, requested by `attr infer = builtin::referrers-of-shape`
   like every inference.
2. External index: always May. An index produced by an external tool (a
   rust-analyzer or scip-typescript run in a `[[check.tool]]` stage, an LSIF
   or SCIP file checked in or cached) is a May source. It is never Must,
   whatever its content, because the tool is not covered by the adapter
   soundness contract (shared/universal-model.md 4.4) and its notion of
   resolution is its own.
3. Same-adapter index: Must only for what the adapter proves. When gob-ir
   itself exports the SCIP index (the "SCIP derived from U" of shared/code-model.md
   section 6) and the index records the adapter id and version of every
   document, an occurrence whose adapter id and version equal the running
   adapter's takes the STATUS OF THE SCOPE-GRAPH EDGE it was derived from
   (Must stays Must, May stays May). It is upgraded to Must only because it
   is the adapter's own Must edge, not because it is an index. An index with
   a different adapter version, or no version, is treated as external (item
   2) and never upgraded.
4. Staleness. An occurrence is valid only for the file content it was
   computed from. The digest of the document at index time is part of the
   stage's cache key (external) or the export (same-adapter); a document
   whose current file digest differs gives Unknown, with reason
   `sys-unresolved/index-stale`, and the occurrence is dropped from rank 3.
5. Mapping a SCIP symbol to an identity. A SCIP symbol string maps to a
   symref through its descriptors and the document path, then through Q22.
   One candidate: that identity; several: May rows for each; none: the
   occurrence is counted in provenance as unmapped and dropped. SCIP needs a
   package and version for external symbols; an unknown version is written
   as `.` as SCIP allows (grimble-review L2).
6. Anonymous and multi-part units. SCIP is exported only for named units;
   anonymous units are marked `local` (grimble-review L2), so no rank 3 row
   about an anonymous unit comes from an index, and an `Unstable` positional
   identity is never a B anchor for an ack (section 5.5).
7. LSP. A live language-server answer is not admitted in `grimble check`
   (it is not a pure function of the snapshot, 2.7 item 1). The same answers
   are admitted only when materialized as an index file by a pinned tool
   stage (item 2). A live LSP may be used by `grimble explain` and by the
   editor, with every row labelled `live`, and is never an input to a
   finding.
8. Provenance. A row that used occurrences records the index, the tool and
   its version (external) or the adapter id and version (same-adapter), and
   the occurrence sites, so a reviewer can reproduce it.
