# Binding: the drift and binding rules over B

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** implemented

One purpose: the drift and binding rules (SYS family) stated as predicates over the relation B. Normative; each rule has a corpus case in crates/grimble-bind/tests/corpus.

Split from [binding.md](binding.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "binding.md N" names the section below. Other sections: see the [index in binding.md](binding.md#contents).

## 6. The drift and binding rules over B

This section restates the model overview's earlier drift table (SYS001-SYS009, removed from section 12) as
predicates over B, the facets and the scope graph. The ids SYS001-SYS012
are the ticket's set; they differ from the earlier ids (the earlier table of the model overview) and grmb-spec in places, and 11.3 gives the exact mapping and the
two ids (SYS013, SYS014) reserved for the rules that no longer fit the
twelve. Every rule is generated once with the `Rule` derive in
`grimble-bind` (ownership and binding rules, G11; the drift rules SYS007 and SYS008
(SYS006 is retired)
and the reserved ids G12; SYS012 is a matrix-build rule owned by G14; the exact split is the implementation tickets').

Every rule declares polarity (shared/universal-model.md 4.2). A rule evaluated
over a subject whose answer is Unknown reports Unresolved, never clean; a
subject that is NotApplicable is excluded from the subject set; a rule
that examined zero subjects over a scope that was not wholly NotApplicable
reports Unresolved("vacuous"), required when the rule is flagged
`must_measure` (docs/design/shared/cli-contract.md section 2). An `accept` cannot park an Unresolved
finding (EXC016).

Severity column: proposed defaults; Warn rules become Error under
`[grimble] strict = true` where the table says "strict".

| Id | Alias | Polarity | Severity | Subject | `must_measure` |
|---|---|---|---|---|---|
| SYS001 | SYS-UNOWNED | P- | Warn (strict: Error) | an artifact in the walk | no |
| SYS002 | SYS-AMBIGUOUS-OWNER | P+ | Error | an identity with two Must owners tied | no |
| SYS003 | SYS-BINDING-CONFLICT | P+ | Error | a binding row set or an operand | no |
| SYS004 | SYS-ENTITY-WITHOUT-CODE | P- | Warn | a binding clause of an entity | no |
| SYS005 | SYS-UNMODELED | P+ | Warn (strict: Error) | a unit in a `modeled` selector | yes |
| SYS006 | SYS-CONTRACT-SKEW | retired | - | a flow binds no code, so it has no acked ends (language-v2.md 3.1) | no |
| SYS007 | SYS-CHANGED | P0 | Error | a lock entry | yes |
| SYS008 | SYS-RENAMED | P0 over the Body digest, May pairing | Error | a Gone anchor with entries | no |
| SYS009 | SYS-FLOW-END-UNBOUND | P- | Warn | a flow end | no |
| SYS010 | SYS-CLAIM-WITHOUT-EVIDENCE | P- | Warn | a claim above L1 | no |
| SYS011 | SYS-VMODEL-LINK-BROKEN | P- | Error | a vmodel `ref` or `runnable` | no |
| SYS012 | SYS-EXCUSE-GRANT | P+ | Error | a template exemption and an atom | no |
| SYS013 | SYS-UNDECLARED-FLOW | P+ | Error | an import or call edge of the symbol graph | no |

### 6.1 SYS001 unowned (P-)

- Subject: each artifact in the walk that is not excluded by `[grimble]
  exclude`. The model's own `.grmb` files are artifacts and are ownable like
  any other.
- Frob-owned artifacts are not subjects. frob's own files belong to no
  node of the design model, so asking whether a node owns them is
  vacuous. They are excluded from SYS001's universe (and from its subject
  count) rather than given an implicit owner: an implicit `frob ledger`
  node would put a model entity the user never wrote into the owner
  function, SYS002 ties, `bindings` rows and acks, and would still need
  the owned set passed in. The exclusion needs no change to `gob.sibling/1`:
  grimble reads the one configurable path itself from the shared
  `frob.toml`. The frob-owned set is final and closed:
  - the ledger directory, `[tickets] dir` of `frob.toml` (default
    `tickets`), everything under it, matched by whole path components;
  - `changelog.d/`, the release fragments;
  - `frob.lock`, frob's ack lock;
  - `.frob/`, frob's per-worktree local state.

  Every other unowned file is still reported, including `grimble.lock`
  and the model's own files. The set is `grimble_bind::frob_owned`.
- Predicate: `owner(i) = Exact(None)` for EVERY unit i of the artifact,
  including its module unit; that is, no node owns any part of it. An
  artifact some node owns in part is not SYS001 (the unowned remainder is
  SYS005's concern where modeled).
- Fires: the good thing (an owner) is not in `hi`: the artifact has no
  unseen remainder and every unit is `Exact(None)`.
- Certified clean: some unit has an owner in `lo` (Exact(Some(n))).
- Unresolved: some unit's owner is Bounds with a May-only owner
  (`sys-unresolved/may-only-owner`); the artifact has an unseen remainder
  (`unseen-remainder`); the artifact is F0 and only a symbol selector could
  own it (`fidelity`).
- Granularity: one finding per artifact, rolled up by directory in the
  report, so a repository with ten thousand unowned files is one line per
  directory, not ten thousand.
- Dedup: SYS005 subsumes SYS001 for any artifact under a `modeled`
  selector (one root cause, one finding).
- Required mark: none; unowned code is a model completeness question
  (FOREIGN is Warn until `[grimble] strict`, docs/design/grimble/grmb-spec.md section 20.1).

### 6.2 SYS002 ambiguous owner (P+)

- Subject: an identity i.
- Predicate: two nodes X and Y such that both have a Must row of rank 2 for
  i, both at the maximal specificity vector among all rank 2 candidates of
  i (2.2), and no rank 1 row exists for i.
- Fires: the pair is in `lo` (both Must). The finding names both clause
  anchors and the shared specificity vector. `owner(i)` is Unknown.
- Certified clean: no tie is possible in `hi`.
- Unresolved: a tie that includes a May row (`may-only-owner`): the tie
  may not exist.
- Suppressed when a rank 1 directive names one of the tied nodes (2.5
  item 3: the directive resolved the tie).
- Required mark: none.

### 6.3 SYS003 binding conflict (P+)

One rule with a `kind` attribute on each finding. All kinds fire from `lo`:

| Kind | Predicate | Notes |
|---|---|---|
| `directive-directive` | two rank 1 rows for one identity and role `owns`, two different nodes | `owner` is Unknown |
| `directive-selector` | 2.5 item 3: a rank 1 Must owner X not in the top set of the Must rank 2 candidates | `owner` stays X |
| `ambiguous-singleton` | `lo(e, role)` has at least 2 identities for `shape` or `ref`, or one `runnable` clause (grmb-spec 4.5.2) resolves to at least 2 | covers the id grmb-spec 4.3 reserved |
| `end-owner` | a Must `producer` (or `consumer`) identity of flow `A -> B` has owner Exact Some(n) with n not the node of A (of B), excluding `external` endpoints | the model contradicts itself |
| `dangling-operand` | a `grimble:binds` entity operand names no entity, or a symref operand resolves to nothing | the v1 dangling-directive error |
| `ambiguous-operand` | a symref operand has several candidates | rows are May for each |

- Unresolved: the identity's owner is only Bounds (the conflict may not
  exist) for `end-owner`; the operand resolution is Unknown because the
  target artifact is F0 or opaque (`unseen-remainder`) for the operand kinds.
- Required mark: none; a conflict is a loud finding, not a measurement.
- Dedup: a `directive-selector` on identity i suppresses SYS002 for i.
- Exceptions: an `accept` of SYS003 is legitimate only on `directive-selector`
  (a reviewed override, with a reason naming why the selector cannot be
  changed); the EXC budget rules apply.

### 6.4 SYS004 entity without code (P-)

- Subject: one binding CLAUSE of an entity, identified by its anchor
  (`node/cli/owns[1]`): each `owns` of a node, `producer` and `consumer` of a
  flow, `shape` of a contract, `runnable` of a vmodel, `ref` of a vmodel
  that names a code unit, `evidence tests` of a claim. A node with no
  `owns` is not a subject (an external system); a flow with neither a
  `producer` nor a `consumer` clause has two subjects that both fire as one
  finding ("flow without code").
- Predicate: `hi(e, role)` restricted to that clause's rows is empty (no
  Must, no May, no hidden placeholder).
- Fires: `hi` is empty. This is the old SYS001 "selector matches zero
  symbols" of section 12, now per clause.
- Certified clean: `lo` of the clause holds an identity.
- Unresolved: `hi` holds only May rows or placeholders (the selector
  matches files that hide units, or an F0 file under a symbol selector).
- Suppressed: when the clause's PATH matches no file in the walk, MDL005 (Warn)
  already says so and suppresses this finding (grmb-spec MDL005): a selector
  naming code that does not exist yet is a model describing the future, one
  warning, not two.
- Both flow ends empty: SYS004 once per flow; one end empty and the other
  not: SYS009, not SYS004.
- Required mark: none.

### 6.5 SYS005 code without entity (P+, opt-in)

- Subject: each unit u of the identities selected by the `[grimble] modeled`
  selector list (grimble.toml). When the list is empty the rule has no
  subjects and is not run; there is no repo-wide default.
- Predicate: u is in `lo(modeled)`; `visibility(u) = Yes public` OR
  `effects(u)` has an atom in its `lo`; AND `owner(u) = Exact(None)`.
- Fires: an offender is in `lo` (u's public or effectful status and its
  lack of owner are both Exact). The finding names the first atom or the
  visibility and points at the unit.
- Certified clean: no offender in `hi`.
- Unresolved: `visibility(u)` is Unknown and no effect is in `lo`
  (`fidelity`); `owner(u)` is Bounds containing `None` (`may-only-owner`);
  `u` is in `hi(modeled)` but not `lo` (the modeled selector is May on it).
  NotApplicable: a language with neither visibility nor effects (a CSS file
  has effects `net` impossible and no visibility): the unit leaves the subject set.
- Required mark: yes. `must_measure`: with `modeled` non-empty, if every
  selected unit has Unknown visibility and no effect answer (all F1), the rule
  examined zero subjects and its vacuous Unresolved is required, so opting in
  to a check the languages cannot measure is a gate failure, not a quiet pass.
- Dedup: subsumes SYS001 for artifacts under `modeled`.

### 6.6 SYS006 contract skew (retired)

SYS006 no longer runs: a flow binds no code of its own, so no flow has acked ends
to compare, and `grimble.lock` keeps its `flows` table only for older files that
nothing reads. The text below is the historical design.

- Subject: a flow F with a `contract` clause naming contract K, whose
  producer and consumer ends each have a `grimble.lock` flow entry.
- Predicate. Let `S_live = Contract(shape(K))` (the Contract facet of K's one
  `shape` identity), `S_p` and `S_c` the `shape_contract` digests recorded
  in the producer and consumer entries. P0: when all three are Exact,
  - fires if `S_p != S_c` (the two ends were attested against different
    versions of the contract) or `S_live != S_p` or `S_live != S_c` (the
    contract changed since an end was acked: that end is behind);
  - the finding names which end is behind and both digests.
  - certified clean if the three are equal.
- Unresolved (P0 needs Exact on every side): `S_live` is Unknown, Absent or
  touches an opaque cone (`opaque-cone`); the shape identity's language is
  F0 or F1 (`fidelity`: the Contract facet needs the normalized signature);
  the shape row is May (`may-only-owner`: it is not known which identity
  the contract names).
- Not applicable (not Unresolved): a flow with no `contract`, or with only
  one end acked (no skew can exist: SYS009 or an "unacked" line in
  `grimble status`, not a finding here).
- Versioning: `versioning compat=` of the contract (grmb-spec 4.3) says what
  skew is ALLOWED to be: with `compat=backward` and a consumer ack behind,
  the finding is meant to be Warn (the producer may have moved forward); with
  `compat=none` or unspecified it is Error. The severity model has no Warn
  yet, so every SYS006 skew is an Error today. The versioning attributes
  never change whether skew exists, only its (intended) severity.
- Required mark: yes (`must_measure`): an acked flow whose every contract
  facet became Unknown (a language downgrade) must not pass.

### 6.7 SYS007 changed since ack (P0)

- Subject: a `grimble.lock` entry (symbol, entity or flow end).
- Predicate. For each acked facet f of identity i (Sig, Body, Doc, Attr, and
  Contract for flow ends): `Facet(i, f)` live against the recorded digest.
  Both Exact and different: fires. Both Exact and equal: clean.
- Kinds: `facet` (a digest differs), `gone` (the anchor is absent and has no
  SYS008 candidate, 5.4), `scheme` (the recorded `digest_scheme` or `.grmb`
  major differs: every entry is stale with the recorded reason, never
  re-keyed).
- Unresolved: `Facet` is Unknown (F0 or F1 language: `fidelity`; the facet's
  stream touches an `opaque` or `hole`: `opaque-cone`); for `gone`, a
  same-language artifact that is new since the ack has an Unknown Body digest
  and could hold the moved identity (`opaque-cone`).
- NotApplicable: an Unstable identity (5.5) has no entry; an entry that SYS008 reports.
- Required mark: yes (`must_measure`): all entries Unknown after a fidelity
  change is the failure the ack was meant to prevent.
- The exception state `REATTEST` (shared/rules.md) is evaluated by the same
  digest comparison and is not a separate rule.

### 6.8 SYS008 renamed (May pairing, Error)

- Subject: a Gone anchor with at least one lock entry.
- Predicate: 5.4: `by_digest(Body, recorded)` over the New identities of the
  same kind and language is non-empty and the Body is not trivial.
- Fires: an Error, with the candidates and the command that accepts one
  (`grimble ack --rename OLD NEW`). The pairing is May, so every candidate is
  listed and none is picked, and SYS007 does not also fire for the entry; the
  finding blocks at the default `--fail-on` until someone acks the rename.
- Unresolved: the New set contains a same-language identity whose Body digest
  is Unknown (`opaque-cone`), so a candidate may be hidden; reported once, not
  per anchor.
- Required mark: none.

### 6.9 SYS009 flow end unbound (P-)

- Subject: a flow end (role `producer` or `consumer`) where the flow's endpoint
  node owns code (the node has an `owns` clause; an `external` node or a node
  with no `owns` is exempt, since nothing could bind).
- Predicate: `hi(F, role)` is empty for this end while `lo(F, other role)` is
  non-empty (the other end is bound). If both ends are empty: SYS004 for the flow.
  If the flow has a missing clause for the end (no `producer` clause at all)
  it is the same as an empty `hi`.
- Fires: `hi` empty (this is the old SYS005, "producer or consumer selector
  empty"). The finding names the missing end and the endpoint node.
- Certified clean: `lo` of the end holds an identity.
- Unresolved: `hi` holds only May or hidden rows (`unseen-remainder`,
  `fidelity`).
- Required mark: none.

### 6.10 SYS010 claim without evidence (P-)

- Subject: a claim that writes evidence and is not `assumed` (`proof` and
  `default_proof` were removed; a claim without evidence is decided by its own
  checker, evidence-strength.md 8).
- Predicate: `hi(claim, evidence)` has no test unit. `evidence ref` rows
  (document anchors) count as evidence.
- Fires: `hi` empty or every row resolves to a unit that `test_items` says is
  not a test (the "evidence" is not runnable).
- Certified clean: `lo` holds a test unit (or an allowed anchor).
- Unresolved: `test_items` is Unknown for the language (`fidelity`), or the
  evidence rows are May (`may-only-owner`).
- NotApplicable: the language of the selected units has no test convention
  (`test_items` NotApplicable): those units leave the subject set; if the
  whole evidence set leaves it, the finding is Unresolved("vacuous"), not clean.
- Relation to the kernel: the kernel's UNPROVABLE verdict for the same claim
  (grmb-spec 8.3) is the same root cause; SYS010 is the finding and the verdict
  remains in the status output (one root cause, one finding; open question
  11.2.12).
- Required mark: none.

### 6.11 SYS011 vmodel link broken (P-)

- Subject: a vmodel `ref` (artifact) or `runnable` (test).
- Predicate: `hi(v, ref)` or `hi(v, runnable)` is empty: the document anchor
  does not exist (Q22 NotFound over the document's slugs) or the runnable
  names no test unit. Several test units from ONE clause is SYS003
  `ambiguous-singleton`; several `runnable` clauses are not (each is
  judged alone and a failing one is reported on that clause, grmb-spec
  4.5.2). A `manual` test has no `runnable` and no subject here. A table-row
  id or explicit `{#ID}` anchor is a unit of the document (grmb-spec
  4.5.1) and resolves through Q22 like a heading slug. Today only one
  `runnable` and heading slugs are implemented (tickets ~P7APFVH, ~ADSY7K8).
- Fires: `hi` empty and the target artifact (a document or a test file) is
  in the walk and not opaque.
- Certified clean: `lo` holds exactly one identity of the right kind.
- Unresolved: the artifact is F0 and the link names a symbol in it
  (`fidelity`); `test_items` Unknown (`fidelity`).
- Not this rule: a link between vmodel entities that is ill-formed
  (MDL014) and the five kernel closure rules (G03, G16).
- Required mark: none.

### 6.12 SYS012 template exemption contradicts a grant (P+)

D75 redefines this rule. It is a matrix-build check implemented in G14
(grimble-capabilities), not in G11 with the other SYS rules; the id stays
in this family because it was already allocated. Before D75 it checked a
node-level `excuses` clause against that node's own grants. Node-level
exemptions no longer exist (grmb-spec 4.8, MDL018), so the rule now checks a
matrix-build TEMPLATE exemption (grmb-spec 4.7, packs-and-plugins.md 6.7) against the
grants of the model.

- Subject: a template exemption `exempt A at S` (from a `template` entity or
  an enabled pack) and a grant `may A' at G` of some node n in the model.
- Predicate: A' overlaps A in the atom hierarchy (`A` equals A', is an
  ancestor of A' as `fs` of `fs.read`, or a descendant) AND the exemption
  selection `S` overlaps the grant scope (the grant's `at` selector, by
  default n's `owns` set): some unit is in both `sel(S)` and the grant
  scope, or the overlap cannot be shown empty. All of these are facts of
  the model and the pack: no code is read and no detector can be Unknown
  (the atom must be known: an atom in no registry is MDL016 and the
  exemption is then not a subject).
- Fires: the exemption and the grant are both in `lo` (model facts, always
  Exact). The finding names the template, the exemption, the node and the
  grant and which to remove: the template says the atom does not apply to
  that code, the grant says the node may use it, and both cannot hold.
- Certified clean: no overlapping (exemption, grant) pair exists.
- Unresolved: never, for a known atom. (An overlap that depends on an
  attribute unknown at the adapter's fidelity is decided conservatively
  as overlapping: the contradiction is reported, because the rule reads
  model facts only and a possible overlap is itself a model defect.)
- Why this rule exists: a template exemption and a grant for the same code
  and atom would make the matrix cell ambiguous (section 7) and let the
  exemption's reason hide a real grant. It is the model-side twin of CAP004,
  which catches the same contradiction against OBSERVED use.
- Not this rule: a use observed in excused code is CAP004 (section 12), not SYS012.
- Required mark: none.

### 6.12a SYS013 undeclared flow (P+)

- Subject: one Imports or Calls edge of the snapshot's symbol graph (gob-symbols:
  TS and TSX imports, calls and JSX component uses, Python, C# and Rust calls),
  read through the same owners and flows as every other rule; there is no
  language-specific path.
- Predicate: both ends are owned at Must by different nodes A and B, the edge
  is Must, and no flow connects A and B in either direction (B6: a flow is
  directed data movement, grmb-spec 4.2, and code edges run with or against
  it, so direction matters for label checks only).
- Fires: once per ordered owner pair, listing the edges (Error).
- Certified clean: the edge is inside one owner, or a flow in either direction between the two owners declares it.
- Not checked: an end no node owns (FOREIGN) and an import of a package outside
  the repository.
- Unresolved (`unresolved-edge`): the edge is May, or Unknown with no target
  (dynamic callee, unbound name); (`may-only-owner`): an end is owned only at
  May or its file hides what owns it. One finding per reason and owner, with
  the count; an Unknown edge is never clean.
- Not applicable: fewer than two nodes that own code, or no edge in the snapshot.
- Required mark: none.

### 6.12b SYS015 step pair across nodes, owner-derived (P+)

`grimble-model` checks each `Succ` pair of a scenario against the declared nodes (an impl
`in node`, else the actor's `node`). Binding adds the node an impl without `in node` takes from
the owner of the code its realization selectors hit (`owner(u)` of the bound identities, the
`behaviour` module).

- Subjects: `succ` pairs of the planning graph with an owner-derived endpoint.
- Node of an impl: the unique Must owner across every hit of its realization clauses.
- Fires (Error): the two nodes differ and no flow runs from the first to the second.
- Unresolved (`may-only-owner`): an impl places the step but no single node is decidable (a hit
  owned at May, Unknown or Foreign, or impls disagreeing). A step use whose node is Unknown is
  never clean.
- Pairs whose nodes are all declared stay with the model, so a pair is never reported twice.

### 6.13 Summary of conditions

| Condition | Meaning | Rules that report it |
|---|---|---|
| `unseen-remainder` | a matched artifact holds opaque, hole, phase or an unreadable file | 001, 003, 004, 009 |
| `may-only-owner` | the owner or row is May only | 001, 002, 003, 005, 006, 010 |
| `fidelity` | F0 or F1 language for a facet or capability the rule needs | 001, 004, 005, 006, 007, 009, 010, 011 |
| `opaque-cone` | the facets or edges the rule reads touch opaque or hole | 006, 007, 008 |
| `no-detector` | no detector for an atom in a language | (section 7, CAP rules) |
| `index-stale` | an external or exported index no longer matches the file digest | any rule reading a rank 3 row |
| `inference-unavailable` | a requested inference rule lacked its manifest fact | any rule reading that row |
| `vacuous` | zero subjects over a scope that was not wholly NotApplicable | 005, 006, 007 (required), 010 |
