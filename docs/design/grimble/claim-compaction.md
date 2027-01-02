# Claim compaction: one quantified claim for a layer fence, and the rest of lithos's boilerplate

> **Status:** draft | **Owner:** grimble | **Decisions:** D1 to D7 argued and decided here (section 5); section 11 is open | **Audience:** contributor | **Implementation:** S1 to S4 built (tickets 01MB9DQ8EEW8S9FEGP1E8R2HQ9: parse, format, lowering to members, MDL009 and the MDL000 near misses; 01MB9EGFYFKQFQ49DP2RZ5JZP1: per-member bind and evidence, the `parent` and `root` finding fields; 01MB9EGGX04CK3PZ5KPZHHJ14G: the text fold of refuted members by (claim, root) and undecided members by (claim, reason), `--json` unchanged); S5 partly built (ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN: `accept ... on C[X, Y]` parse, format and MDL009 `accept-names-member` / MDL006, and the member-removal approval `claim:C` with fingerprint `members=SET` that restores the base members in the bind model; built (ticket 01MB9N5HT87Y0KBT2XFQ21BWS3, a gob-rules change a reviewer must approve): a member accept silences exactly its own finding, because `BoundException` carries the member anchor and a finding covers only when it names that member; built: the removed members' CLAIM001 is judged by the binder against the head's declared flows (ticket 01MB9N5JXSFWQY6R0W4C93J93F), and the parent accept's fix line lists only the refuted members); S6 to S9 planned (ticket 01MB9C04G3TTWZ8GXEZ4892CAZ)

One purpose: replace the 143 generated `noflow` layer claims of lithos (`github.com/lognd/lithos`, `design/model.grmb`), and every other claim that is one pattern over many pairs, with **one claim whose members are derived from node attributes**, and say what happens to the rest of lithos's repetition. It edits no other page; section 9 lists the edits owed. Abbreviations: FV [flows-v2.md](flows-v2.md), LV2 [language-v2.md](language-v2.md), CP [code-proofs.md](code-proofs.md), ES [evidence-strength.md](evidence-strength.md), IA [independent-approval.md](independent-approval.md), GS [grmb-grammar-scoping.md](grmb-grammar-scoping.md), GI [grmb-items.md](grmb-items.md).

The proposal in one line:

```
claim crate_fence { never A depends on B where attr layer of A <= attr layer of B; }
```

It lowers to one ordinary `never X depends on Y` claim per ordered pair of distinct nodes that both carry `attr layer`, for which the comparison holds. Those members produce exactly the findings, evidence obligations and approval keys that hand-written claims would. It adds one contextual word (`where`) and reuses `never`, `depends on`, `flows to`, `attr` and `of`. The ticket's first spelling, `layered by layer;`, came last in the readability polls (section 6).

## 1. The lithos model, measured

The source is a local copy of `design/model.grmb` (2672 lines, `grimble = "2"`, written before LV2). Counts come from a throwaway script, which is not shipped.

### 1.1 Facts

| # | Fact | Consequence |
|---|---|---|
| L1 | 32 crate nodes carry `attr layer = N` with N from 0 to 8. A 33rd node, `repo_support`, owns the rest of the repository, has no layer and has no flows | the rank is a per-node attribute. An ordered list could carry the same information (D1) |
| L2 | every node's `attr layer` equals its **longest-path rank** in the declared flow DAG (0 mismatches) | the numbers are a pinned rank function. Any DAG has a longest-path rank, so the claim gets its teeth from the *pinned* values: a new edge that would raise a node's rank is a violation until someone edits the number |
| L3 | all 201 flows carry data strictly from a lower layer to a higher one, so every dependent sits on a strictly higher layer than what it depends on. The skips are 1 layer (39 flows), 2 (28), 3 (29), 4 (44), 5 (18), 6 (20), 7 (14) and 8 (9) | the layering is **relaxed**: any lower layer is allowed (D4) |
| L4 | the 143 claims are exactly the "minimal" pairs. For each Y, take the candidates K = {A ≠ Y : layer(A) ≥ layer(Y)} and keep each A that no other member of K reaches over declared flows. That gives 122 same-layer pairs and 21 next-layer pairs. The full set of pairs with layer(A) ≥ layer(Y) has 557 | the generator prunes pairs it considers implied *through the declared flows of the day* |
| L5 | the pruning is not stable. Remove flow `regolith.obligation -> cuprite.cuprite` and add a dependency of `feldspar.stats` (layer 7) on `cuprite.cuprite` (layer 8). The graph stays acyclic, all 143 claims still hold, and the fence is broken. Against today's graph, all 311 acyclic single-edge violations are caught by the 143 as well; the hole opens only when a flow is removed and another added, which is the typical hand edit that `// edit this model by hand after a spec or crate change` invites | the compact claim must mean the **full** pair set, whose membership depends on the attributes only and never on flows (4.2) |
| L6 | under LV2 every arrow form is refused: `noflow A -> B` is MDL000 naming `never A flows to B`, and `producer`, `consumer`, `label` and an arrow in a flow head are MDL000 too | lithos needs a migration whatever this page decides (section 8) |
| L7 | lithos's flows are written "data direction (from the dependency to its dependent)", and its claims are data claims (`noflow A -> Y`, layer(A) ≥ layer(Y)). The intent, R-a of its spec fence, is a **dependency** rule: "a crate never depends on a crate of the same or a higher layer" | the faithful LV2 reading is a dependency claim. It also survives a later change of a flow's verb from `reads` to `calls`, which would make every data form refute (FV W3) |
| L8 | a single added upward edge that keeps the graph acyclic refutes a median of 4 and at most 34 of the 557 pair claims (at most 12 of the 143) | one root cause fans out into many findings, so the renderer must fold them (D2) |

### 1.2 Every repeated pattern, and what covers it

| Pattern | Lines today | Covered by | Lines after |
|---|---|---|---|
| layer claims `claim layer_X__Y { noflow X -> Y; }` + blank | 572 | **this page** (4) | 2 |
| flow doc comment restating the head (`/// lithos-io -> cuprite (14.2.2: cuprite depends on lithos-io).`) | 201 | FV 3.1: the verb head says it. The generator stops emitting it | 0 |
| `producer`, `consumer`, `label Internal` | 603 | FV 3.1 (deleted; the crossing is derived) | 0 (`returns Internal` moves into the one-line head) |
| flow head, brace, blank | 603 | FV one-line flows: `flow cli_on_io : lithos.cli reads lithos.io { returns Internal contract ic_io; }` | 229 (201 flows, blank lines between subject groups) |
| `contract ic_x;` on 149 flows | 149 | kept explicit (D7). It costs no line because it sits in the one-line head | 0 extra |
| `kind component;` on 33 nodes | 33 | already the default (GI 4: "default `component`"). The generator drops it | 0 |
| `: trusted`, `clearance Internal;` on 33 nodes | 33 + 33 | **kept**: grimble has "no security defaults" (GI 4, trust row). Not debated, because it is a security rule | 66 |
| `attr crate`, `layer`, `ic`, `ships`, `task` (183 attrs with the 32 contract attrs) | 183 | lithos's own data. `layer` is now read by the claim. The others are inert attributes, which is lithos's choice | 183 |
| `surface` owed by FV's FLOW009 | 0 | FV: one `surface attr(vis = "pub");` per crate node | +32 |
| contract doc comment template (`/// IC-X: the frozen public shape of ...`) | 16 | generator drops it | 0 |
| explanatory header comment | 28 | kept and rewritten (section 8) | ~28 |

A throwaway rewrite of the whole model under FV plus this page comes to **761 lines** (679 non-blank), from 2672. Nothing left is a restatement. What remains is 201 flows (one per fence edge, each an approved permission), 33 nodes, 16 contracts, one claim and the header. For comparison, FV alone with the 143 claims as one-liners gives about 902 lines, and about 1331 if they keep their 4-line blocks.

## 2. Prior art

Each row was fetched and read by a research subagent on 2027-01-01. A row says *unverified* where no fetched page showed the fact. Star counts are the ones GitHub displayed that day.

| Tool | Author / org (as stated on a fetched page) | Real, used | Layer / boundary rule as written | Violations reported | Exceptions | What it teaches |
|---|---|---|---|---|---|---|
| ArchUnit | TNG Technology Consulting org; creator Peter Gafert (search summary only, *unverified*) | 4.0k stars; Thoughtworks Radar "Trial" (Nov 2018) | `layeredArchitecture().consideringAllDependencies().layer("Service").definedBy("..service..")...whereLayer("Service").mayOnlyBeAccessedByLayers("Controller")` | one failure per rule listing each violating access: `"Architecture Violation [Priority: %s] - Rule '%s' was violated (%s):%n%s"` | `ignoreDependency(..)`, `FreezingArchRule` baseline | named layers, but the legality is still one allow-list per layer, so a relaxed stack means listing every higher layer |
| Deptrac | `deptrac` org (formerly `qossmic`); sensiolabs origin *unverified* | 3.1k stars | `layers: - name: Controller collectors: [...]` and `ruleset: Controllers: [Services]`; `+Layer` adds that layer's allowances transitively | one row per offending class pair with file:line (`... must not depend on ...`); an "Uncovered" count | `skip_violations:` map | strict by default; `+` turns a chain of allow-lists into a relaxed stack |
| import-linter | David Seddon (PyPI author) | 1.3k stars; Kraken Technologies' 27,637-module monolith with about 400 developers (EuroPython post) | `type = layers` with an **ordered list, top first**; siblings `a \| b` (independent) or `a : b` (may import each other); `containers`, `exhaustive` | per contract, listing illegal import chains (exact line format *unverified*) | `ignored_imports` (wildcards); **an unmatched ignore is an error by default** | one ordered list states the whole DAG; a stale exception fails closed; independence of siblings is its own switch |
| dependency-cruiser | Sander Verweij | 7.6k stars | pairwise `forbidden` rules with `from`/`to` path regexes; `$1` back-references make one rule cover every sibling pair | one line per violating dependency (`error not-to-core-http: src/secure/index.ts → http`) | `allowed` + `allowedSeverity`; known-violations baseline | **one quantified rule instead of O(n²) pairwise rules** |
| Nx enforce-module-boundaries | `nrwl` org | 29.5k stars | per-project `tags` + `depConstraints: { sourceTag, onlyDependOnLibsWithTags / notDependOnLibsWithTags }` | per import: `A project tagged with "scope:admin" can only depend on projects tagged with ...` | `"*"` tag | a layer is a **tag on each node**, and the ordering is spelled out rule by rule |
| Bazel visibility | Google | 26.3k stars | `visibility = ["//friend:__pkg__"]`, `package_group(...)` on the depended-on target | analysis-phase build failure | package groups | the rule sits on the target being depended on and is private by default. Direct edges only; transitive visibility is a separate mechanism |
| JPMS, Go `internal/` | JSR 376 (Java 9); Go team (Go 1.4 notes) | language-level | `module m { requires x; exports p; }`; a path containing `internal/` | compile error | qualified exports (*unverified*) | the boundary as a property of the depended-on side |
| cargo-deny, cargo-modules, cargo-pup | Embark Studios; regexident; DataDog | 2.5k / 1.3k / 72 stars | bans with `wrappers`; `dependencies --acyclic`; regex `restrict_imports` | varies | `wrappers` | **no Rust tool researched has an ordered-layer rule**; archaven (docs.rs, ArchUnit-like, adoption *unverified*) is pairwise |
| Structurizr / C4 | Simon Brown (creator of C4) | 641 stars (structurizr repo) | no constraint feature; `!impliedRelationships` lifts relationships up containment for display | - | - | lifting relationships up containment is a separate operation from checking constraints |
| Sonargraph | hello2morrow | *unverified* | the artifact **declaration order** is the rank; `strict` (only the next sibling) or `relaxed` (anything beneath) | per dependency | hidden / exposed, `connect` | the closest prior art: order plus one word. **"strict" means "no skipping"** there |
| Lattix DSM | Lattix Inc.; Sangal, Jordan (Lattix), Sinha, Jackson (MIT), OOPSLA 2005 (PDF fetched, unreadable) | commercial | `can-use` / `cannot-use` / `must-use` rules inherited down the subsystem tree | marked matrix cells, update report | override lower in the tree | hierarchical default rules keep the rule count near the number of layers |
| NDepend CQLinq | NDepend (author Patrick Smacchia *unverified*) | 393 default rules | `warnif count > 0 from t in Types where ... select t`; default rules use a graph-derived `Level` | one rule, count of matches | - | a **derived** rank can drive rules |
| CodeQL | Semmle (Oege de Moor), GitHub since 2019 | - | `from ... where ... select ...`; QL's "semantics are based on Datalog" | one alert per result row | - | quantified relational queries; no architecture example found |
| Alloy / TLA+ | Daniel Jackson's MIT team / Leslie Lamport | - | first-order relational logic (`all a, b: X \| ...` syntax *unverified*) | - | - | a layer rule is one universally quantified formula over the dependency relation |
| R. C. Martin | ADP "defined by Robert C. Martin" (Wikipedia); SDP wording *unverified* | - | "the dependency graph of packages or components should have no cycles" | - | - | FLOW007 already enforces the ADP. A rank function is a stronger, pinned witness of it |
| Fitness functions | Ford, Parsons, Kua (search summary, *unverified*) | - | "an objective integrity assessment of some architectural characteristic(s)" | - | - | checked architecture rules as tests |

Sources fetched: archunit.org/userguide/html/000_Index.html; github.com/TNG/ArchUnit (and `Architectures.java`); thoughtworks.com/radar/tools/archunit; github.com/qossmic/deptrac; github.com/deptrac/deptrac (and `docs/configuration.md`, `docs/index.md`); import-linter.readthedocs.io/en/stable/contract_types/layers/ and /contract_types/; github.com/seddonym/import-linter; pypi.org/project/import-linter/; blog.europython.eu/kraken-technologies-how-we-organize-our-very-large-pythonmonolith/; github.com/sverweij/dependency-cruiser (and `doc/rules-reference.md`, `doc/rules-tutorial.md`, `doc/cli.md`); nx.dev/docs/features/enforce-module-boundaries; nx.dev/docs/guides/enforce-module-boundaries/tag-multiple-dimensions; github.com/nrwl/nx; bazel.build/concepts/visibility; bazel.build/about/faq; github.com/bazelbuild/bazel; en.wikipedia.org/wiki/Java_Platform_Module_System; go.dev/doc/go1.4#internalpackages; github.com/EmbarkStudios/cargo-deny; embarkstudios.github.io/cargo-deny/checks/bans/cfg.html; github.com/regexident/cargo-modules; github.com/DataDog/cargo-pup; docs.rs/crate/archaven/1.1.0/source/README.md; c4model.com; docs.structurizr.com/dsl/implied-relationships; docs.structurizr.com/dsl/language; blog.hello2morrow.com/2017/03/evolving-sonargraph/; eclipse.hello2morrow.com/doc/standalone/content/architecture_interface_connectors.html; blog.hello2morrow.com/2026/12/say-what-you-mean/; docs.lattix.com/lattix/userGuide/Monitoring_and_Enforcing_Architecture.html; docs.lattix.com/lattix/userGuide/Working_with_the_Dependency_Structure_Matrix_DSM.html; groups.csail.mit.edu/sdg/pubs/2005/oopsla05-dsm.pdf; ndepend.com/docs/cqlinq-syntax; ndepend.com/docs/improve-code-architecture; codeql.github.com/docs/writing-codeql-queries/about-codeql-queries/; codeql.github.com/docs/ql-language-reference/about-the-ql-language/; en.wikipedia.org/wiki/CodeQL; en.wikipedia.org/wiki/Alloy_(specification_language); alloytools.org; lamport.azurewebsites.net/tla/tla.html; en.wikipedia.org/wiki/Acyclic_dependencies_principle; en.wikipedia.org/wiki/Package_principles; en.wikipedia.org/wiki/Transitive_reduction; en.wikipedia.org/wiki/Graded_poset; en.wikipedia.org/wiki/Hasse_diagram; en.wikipedia.org/wiki/Partially_ordered_set.

**How the rule is carried:**

| Carrier | Tools |
|---|---|
| one ordered list | import-linter, Sonargraph, Lattix partitions |
| a per-node tag or attribute | Nx, Deptrac collectors, Bazel, JPMS, Go |
| pairwise or per-layer allow/deny | dependency-cruiser, ArchUnit, Deptrac rulesets, Nx depConstraints, Lattix |
| general queries | NDepend, CodeQL |

**How violations are reported:** per offending edge in Deptrac, dependency-cruiser, Sonargraph, Nx, CodeQL and archaven; per rule with the edges inside in ArchUnit and NDepend.

**Nobody derives the layer pairs from a quantified condition over per-node ranks.** The nearest are dependency-cruiser's `$1` back-reference, the quantified idea, and Nx's tags, the per-node carrier.

## 3. The mathematics

Let G = (V, E) be the declared dependency graph (FV 2: `X => Y` when a flow has subject X and object Y), and let ρ : R → ℕ be the partial map `attr layer`, defined on the ranked nodes R ⊆ V. Let →⁺ be the transitive closure.

- **Rank function.** ρ is a *strict* rank for G on R when every edge X ⇒ Y with X, Y ∈ R has ρ(X) > ρ(Y). This is the graded-poset condition "x < y implies ρ(x) < ρ(y)" applied to the reachability order, and it is weaker than grading, because a cover need not step by exactly 1 (relaxed layering; a strict ρ(X) = ρ(Y) + 1 on every edge is Sonargraph's `strict`).
- **The member set.** M = {(X, Y) ∈ R × R : X ≠ Y, ρ(X) ≤ ρ(Y)}. The expansion is the conjunction of `never X depends on Y` over M: no (X, Y) ∈ M has X →⁺ Y.
- **Theorem (edge-locality).** Suppose every node on every path between ranked nodes is ranked. Then "no member is refuted" holds if and only if ρ is a strict rank on G restricted to R. *Proof.* (⇐) Along a path each step lowers ρ, so X →⁺ Y gives ρ(X) > ρ(Y), and (X, Y) ∉ M. (⇒) A violating edge X ⇒ Y with ρ(X) ≤ ρ(Y) is itself a member with a one-step path. ∎ With unranked intermediates the pairwise reading is *stronger*. `never X depends on Y` is read over all of G, so an unranked node cannot hide a path between two ranked ones. The compact claim therefore keeps the pairwise meaning, and the edge form is used only to find root causes (4.5).
- **Why the minimal basis fails (L5).** The generator keeps (A, Y) only when A is not reachable from another candidate. That is a basis of M modulo the closure of **today's** G, the same construction as a transitive reduction (Aho, Garey and Ullman 1972; lithos's G has 66 reduction edges out of 201). A basis relative to a graph holds only while that graph's paths exist, so deleting a flow can silently drop coverage. The full M depends on ρ alone. **Adding or removing a flow never adds or removes a member**, so member names, baseline keys and `accept` lines are stable under every flow edit.
- **Size.** |M| ≤ n(n−1) (557 for lithos; 122 of them same-layer in each direction). Deciding all members needs one BFS per ranked subject, O(|R|·(|V|+|E|)): 32 walks over 201 edges here.

## 4. The proposal

### 4.1 Grammar

An addition to LV2 3's `what`. `where` is contextual, like `uses` and `depends`. Every other word already exists (`attr` and `of` are reserved).

```
what      += "never" var rel var "where" term cmp term ";" ;
rel        = "depends" "on" | "flows" "to" ;
var        = UPPER ;                        (* one capital letter A..Z; a variable, never a node *)
term       = "attr" key "of" var ;
cmp        = "<" | "<=" | "=" | "!=" ;
```

- **Exactly one comparison**, of **one key**, between the **two variables**: `attr K of V1 cmp attr K of V2`, where {V1, V2} are the subject and object variables in either order. No `and`/`or`, no constants, no second key, no nesting. Anything else is MDL009 `where-shape` with the reason. A wider predicate language is deferred to GRL, or to a later page with its own polls (D1).
- **Two spellings of one set.** `>` and `>=` were refused here with a fix line that swapped the operands; comptime.md 11.8 (CT8a) builds them as the expression form, written back as written. `A.layer` and `layer(A)` are MDL000 naming `attr layer of A` (the dot is the namespace separator: poll R2).
- The claim carries every clause a claim may carry (`verified_by`, `critical`, `satisfies`, `///` doc). `accept` lines name members (4.4).
- **Built in CT3** ([comptime.md](comptime.md) D16, ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5): a variable is bound to an interface, `never A: crate_node depends on B: crate_node where ...;`, and the domain is the implementers. A node that implements it but sets no `attr K` is an undecided member (CLAIM003), never dropped. A variable not bound to an interface, or bound to one that does not declare the key, is DECL015 with the rewritten claim as its fix line. The grammar above without `: I` is the unbound form the check still lowers so a migration can be read, but it is an error.

### 4.2 Meaning

For a claim `C { never V1 rel V2 where attr K of Va cmp attr K of Vb; }`:

- **Domain.** (Planned, not built: for a variable bound to an interface the domain is the nodes that implement it, a declaration and no longer "whoever carries the key", per comptime.md D16; a node that sets the key without implementing the interface is DECL013.) D = the nodes of the loaded model (after `use`, across namespaces) that carry `attr K`. `kind external` nodes are in D when they carry the key. A `kind test` node carrying the key is MDL009 `where-test-node`: its outgoing edges need no flow (LV2 3.3), so no declared path could ever refute a member with it as subject, and keeping it in D would be an unknown passing as a pass.
- **Members.** M(C) = {(X, Y) ∈ D × D : X ≠ Y, cmp(val(X bound to Va), val(Y bound to Vb)) holds}, with V1 bound to X and V2 bound to Y. Member (X, Y) is the claim `never X rel Y`.
- **Values.** `<` and `<=` need a number on every node in D. A node whose value is not a number is MDL009 `where-not-number` on that node's `attr` line, and every member involving it is CLAIM003 `attr-undecided` (required: fail closed). `=`, `!=`, `<` and `<=` compare numbers and quantities exactly after scaling, so `1000 ms = 1 s`; values of different dimension or kind leave their members undecided (CLAIM003 `attr-undecided`), and a value is never rounded, so `99.9%` and `99.90%` are equal and print as written. `=` and `!=` compare every other value (string, ident, date; a list as a whole) by its printed text.
- **Vacuity.** |M(C)| = 0 is MDL009 `where-vacuous` ("no two nodes carry `attr layer`: the claim says nothing"). A claim that says nothing is a mistake, not a pass.
- **The relation.** `depends on` members are LV2 3.4 row 1: refuted by a declared dependency path, Unresolved on a possible edge (premise E1 in `grimble-bind` `dep_claims.rs`). `flows to` members are row 3: the data graph plus the automatic code item. Use `depends on` for fences and `flows to` for data confinement (`Pii` never reaches a tier).

### 4.3 Lowering, and the equivalence the tests pin

The lowering is in `grimble-model` fold. After name resolution, C is replaced by |M(C)| synthetic claim entities:

```
claim C[X, Y] { never X rel Y; <every other clause of C, copied> }      // span = C's span; X, Y as full paths
```

in sorted order of (X, Y). Nothing downstream changes: `claim.rs` `flow_verdict`, `dep_claims.rs` (E1), `noflow.rs` (the automatic item), tiers, evidence and baselines all see ordinary claims. The bracket form `C[X, Y]` is legal only as a generated name and in a reference (4.4). Writing it in a claim head is MDL009 `member-name-reserved`.

**Equivalence (the acceptance property).** For every model M and `where` claim C in M, let M′ be M with C replaced by the hand-written claims `claim C__X__Y { never X rel Y; <C's clauses> }` for (X, Y) ∈ M(C). Then:

| # | Property | Detail |
|---|---|---|
| Q1 | same findings | the findings of M equal those of M′ one for one: rule id (CLAIM001, CLAIM003), severity, required flag, witness text and path, reason. The only differences are the anchor (C's span; M′ uses each claim's own span), the printed name (`C[X, Y]` for `C__X__Y`), and two added JSON fields, `parent = C` and `root` (4.5) |
| Q2 | same verdicts | each member's verdict is the verdict of its M′ twin. C's own verdict, used by `satisfies` and VMOD004, is the conjunction: Satisfied iff all members are, Refuted iff any is, else Unresolved. An Unresolved member never lets C lift a requirement |
| Q3 | same evidence | each member is derived critical exactly as its twin is (LV2 3.4: a sentence beginning `never` is derived critical unless proven by certificate). It owes class C evidence exactly as its twin does. A `verified_by` on C counts as one item, of its detected kind, **for each member**, as if written on each twin. Certificate state (E1) is computed per member over that member's read part (`dep_claims.rs` `read_part`) |
| Q4 | same automatic item | for `flows to` members, the `static` item of ES 4 / `noflow.rs` is computed per pair: Issued (no code edge either way), Withdrawn (a declared flow joins the pair), Refuted (an edge either way, with example edges) or Unresolved, exactly as for the twin. `depends on` members have no such item, as their twins have none (their code side is SYS013 exactness plus E1) |
| Q5 | same keys | baseline and `accept` keys are those of the twin with the name printed `C[X, Y]`. Members depend only on attributes (section 3), so no flow edit renames a key |
| Q6 | same approvals | a member **removed** by an edit (an attr changed or deleted, the operator or key changed, the claim deleted) is a weakening. Under the owner's tier rule (removing or widening needs `review`), and on the existing path for claims (`grimble-bind` `claim_approval.rs`, which today covers `survives`), an unapproved removal is judged with the base member set, so the removed member stays in force. Adding members needs nothing |

Q1 to Q5 are one property test: random models (ranks, flows, possible edges, degraded files) with M and M′ compared after the name and anchor mapping. Q6 is a test in `claim_approval` style.

### 4.4 Referring to a member

```
accept CLAIM001 on crate_fence[feldspar.stats, cuprite.cuprite]
  owner="core" until=2027-03-01 because="stats reads cuprite's report type until the split lands";
```

`on C[X, Y]` names one member. `accept ... on C` without a member is MDL009 `accept-names-member`, whose fix line lists the currently refuted members. An accept on the parent would silence pairs that break later, which is a widening with no review. `accept` never makes a member hold (LV2 3.6), and an unmatched member reference is MDL006, the existing unknown-reference rule. Poll R2 (5/5 readers) took `crate_fence[stats, cuprite]` to be the claim instantiated for A = stats, B = cuprite.

### 4.5 Messages

Each member finding is the twin's message with the member name and the two values in front:

```
CLAIM001 Error  design/model.grmb:2101  crate_fence[feldspar.stats, cuprite.cuprite]
  `never feldspar.stats depends on cuprite.cuprite` (attr layer 7 <= 8) is refuted by the declared flow path stats_on_cuprite
```

The **root** of a refuted member is the first edge on its witness path not known to go strictly down on K: an edge X ⇒ Y with cmp(X, Y) true for `<`/`<=`, or one end not in D. By the theorem of section 3, a path between ranked nodes always has one. The text renderer folds the members of one claim that share a root; JSON keeps every member (Q1):

```
CLAIM001 Error  design/model.grmb:2101  claim crate_fence: 34 members refuted by 1 edge
  root    flow time_on_stats : regolith.time reads feldspar.stats   (attr layer 3 -> 7: not downward)
  breaks  crate_fence[regolith.time, feldspar.stats], crate_fence[regolith.sched, feldspar.stats], ... (34; --json lists all)
  fix     depend on a lower layer instead: the flow reaches up 4 layers
  or      if the layers are wrong, raise regolith.time: `attr layer = 8;` (removes members: needs review)
  or      accept one member: accept CLAIM001 on crate_fence[regolith.time, feldspar.stats] owner= until= because=
  see     grimble explain claim crate_fence
```

(The numbers are real: on lithos this edge refutes 34 members, the maximum over the 311 acyclic single bad edges.) Unresolved members fold by reason in the same way (`CLAIM003 ... 57 members undecided: regolith.syntax has a May edge (crates/regolith/regolith-syntax/src/parser.rs:88)`).

### 4.6 Failing closed

| Situation | Verdict |
|---|---|
| a node in D with a non-numeric value under `<`/`<=` | MDL009 on the attr; members involving it CLAIM003 `attr-undecided` |
| no members | MDL009 `where-vacuous` |
| a `kind test` node carries the key | MDL009 `where-test-node` (its edges need no flow, so no member with it as subject could be refuted) |
| a degraded model, or a possible edge in a member's read part | that member is CLAIM003, as its twin would be |
| a node outside D on a path between two nodes in D | no hole: members are read over all of G (section 3). `grimble explain claim C` lists the unranked nodes that are flow neighbours of ranked ones (open question 1) |
| an `accept` on the parent | MDL009 `accept-names-member` |
| an edit that removes members, unapproved | judged with the base member set (Q6) |
| `where` in any other claim form (`only via`, `survives`, `bound`, `uses`) | MDL000 `not-built`, pointing at this page |

### 4.7 Discoverability

- `grimble explain where` is a new page covering the grammar of 4.1, the meaning of 4.2 and the lithos example. Its "next" line reads `grimble explain claim NAME` prints the members.
- `grimble explain claim crate_fence` prints the domain table (node, value, rank derived from G, with a marker where the pinned value is above the derived rank, as room left on purpose), |M|, the refuted members folded by root, the Unresolved members folded by reason, and the approval state. This is the "one place to read the whole layering" that D1's ordered-list advocate asked for, produced as output.
- **MDL000 near misses**, each with a fix line naming the 4.1 form. The parser knows these words only to print that line:

| Written | Fix line |
|---|---|
| `layered by layer`, `layered by K` | `never A depends on B where attr K of A <= attr K of B;` (and "use `<` to let same-layer nodes depend on each other") |
| `layers a > b > c`, `tiers ...` | "give each node `attr layer = N;` and write the `where` claim; `grimble explain layers` prints the ranks to start from" |
| `depends only on lower layer`, `depends downward by layer`, `no upward dependencies`, `strictly downward` | as the first row |
| `forall`, `for all`, `for each`, `every node` | "a `where` claim quantifies over the nodes that carry the attr: `never A depends on B where ...`" |
| `A.layer`, `layer(A)`, `attr(A, layer)` | `attr layer of A` |
| `>`, `>=` in a `where` | built in CT8a (comptime.md 11.8); formerly: swap the operands |
| `except`, `ignore`, `skip`, `allow` after a `where` claim | "a `where` claim has no exceptions: change the node's attr, or `accept CLAIM001 on C[X, Y] ...` (D3)" |

- The existing CLAIM001 rule page gains a section "members of a `where` claim". LANGUAGE.md gains the `where` row.

### 4.8 GRL parity

The check a `where` claim runs is the CLAIM001/CLAIM003 check of its members. No new rule id exists, so the parity obligation is the one hand-written `never ... depends on` claims already carry, plus one test: the GRL binding set equals M(C). GRL sees only `model.nodes` and `model.selectors` today (grl-expressivity audit, section 4; the side-relation gap is ticket 01MADYTK8PXCMRECGB0WGDSH79), so the twin is written now and its parity test lands with the `model.flows` side relation:

```
rule GRIMWHERE001 "where-claim-member-refuted" {
  lang -
  severity error
  reads model
  find a: model.nodes, b: model.nodes
    where a != b and a.attr.layer <= b.attr.layer and reaches a b via model.dependency
  report a "never {a.name} depends on {b.name}: attr layer {a.attr.layer} <= {b.attr.layer} and a declared path joins them"
  unresolved when possibly reaches a b via model.dependency
  ...
}
```

This is a sketch: multi-variable `find`, `attr` field access and `model.dependency` are assumptions about the side-relation slice, not current GRL. The `model.flows` rows now exist for examples (ticket 01MADYTK8PXCMRECGB0WGDSH79: `read_example_flows`, with a test that the rows equal the kernel's examined flows); the reachability the twin needs is the derived side relation `model.flow_paths(from, to)` (the transitive closure of `model.flows`, distinct ends only, a parity test against the refuted `never A depends on B` claims); the attribute side is `model.attrs(node, key, value)` (one row per `attr` clause of a node, values as text; a parity test against the model's own `attr` clauses), so the twin's rule and random-model parity test are the remaining work. Until those land, parity is **held**, the same state as every SYS/CLAIM/FLOW rule family. The parity test (the same random models as Q1, with the GRL rule's rows equal to the refuted members) is part of that slice's acceptance.

## 5. Decisions

Each decision was argued by two (D1: three) separate subagents, each told to make the strongest case for one side only. They were given the same context file (the facts of sections 1 to 3) and the poll results then available. The verdicts and reasons below are this page's own.

### D1. What carries the rule: a quantified `where` claim, a dedicated sentence, or an ordered list?

- **(A) quantified `never A depends on B where ...`.** Argument: the `where` condition *is* the member selector, word for word, so the lowering is exact by construction. The comparison settles same-layer behaviour in the text; only this form was read confidently on it (5/5). It was ranked best 4/5. It is one grammar shape that later states import-linter's independence (`!=`) and Nx-style tag rules without new keywords. A quantified rule is what GRL has to say anyway. *Best point against (its own):* a predicate sublanguage whose growth must be policed, and bound names that could clash with nodes.
- **(B) dedicated sentence `depends only on strictly lower layer`.** Argument: one fixed meaning, no binders, no typing rules, no operator to mistype (`<` for `<=` would silently allow 122 of lithos's 143 same-layer claims). A claim is one proposition, and general quantification belongs in GRL. ArchUnit ships `layeredArchitecture()` on top of its general API because that is what people write. *Best point against:* the next rule (`group(A) != group(B)`) needs a new keyword, and same-layer behaviour read confidently only in A.
- **(C) ordered list `tiers top to bottom { cli, quartzite, cuprite; ...; protocol, diag, num; }`.** Argument: one place to read the whole layering. An explicit domain, where every name is resolved and none silently drops out. A change to the rule is a line moving inside the claim, while under A and B **editing `attr layer = 7` to `8` weakens the claim from inside a node block** and the claim text is unchanged. Matches import-linter. *Best point against:* direction rides on a positional convention; readers preferred A 4/5; every node is named twice.

**Decision: A**, spelled `attr layer of A` (poll R2: best 5/5). It wins on the evidence the owner asked for. Readers got it right with no doubt left (R3: 5/5 on direction, same-layer and skipping), and the two readings that differ by one character, `<` and `<=`, were read correctly (R2: 5/5 saw that `<` allows same-layer dependencies, and all five noticed that it admits a same-layer cycle). B's strongest point, the mistyped operator, is answered by that reading result, by review (Q6 makes a `<=` to `<` edit a member removal that needs approval), and by FLOW007, which still refuses any same-layer cycle. The scope-creep risk is answered by the grammar itself: one comparison, one key, two variables, with everything wider refused (4.1). C's strongest point, that a rank edit silently weakens the claim, is **adopted rather than lost**: Q6 makes any member-removing attr edit a reviewed weakening, and `grimble explain claim` prints the single table C wanted. C's ordered list is kept as output (`explain layers`, FV 7), not as input, because lithos's generator already emits the per-node attr and a second copy of the order would drift from it (A's point). **Losing side's best point, recorded:** B is simpler to implement and to explain. If the polls had been even, B would have won.

### D2. How does one compact claim report violations?

- **(A) exact member findings, folded only in text.** Argument: it is the owner rule itself. It reuses the tested CLAIM001/CLAIM003 paths, so no new trusted code. Unresolved is a per-pair question: an unplaced edge can hide stats→cuprite and not stats→obligation. E1 certificates are per member. `accept` stays narrow: a member key silences one pair, where an edge key would silence pairs the same edge breaks later. *Best point against:* one bad edge emits up to 34 member findings on lithos, all fixed by one edit.
- **(B) one finding per violating declared edge.** Argument: prior art points at the thing you change (Deptrac, dependency-cruiser, Nx per edge). A single unparsed file could make hundreds of members Unresolved. Edge keys are stable while pair sets follow reachability. It is one line of GRL. *Best point against (its own):* it breaks the letter of the exactness rule.

**Decision: A.** Three reasons. (1) The owner's requirement is literal, and B meets it only at verdict level. (2) B's stability claim fails for this form: members are a function of attributes only (section 3), so member keys are *more* stable than edge keys, which change when a violation reroutes. (3) B's real benefit, one line per root cause, is kept by the fold and the `root` JSON field (4.5), which agents can group on. **Losing side's best point, recorded:** per-member Unresolved can be very noisy on a degraded model. The fold by reason is required for the slice to land, and a snapshot test of the fold is part of S4's acceptance.

### D3. Exceptions inside the claim?

- **(A) yes, `except X depends on Y because=...`.** Argument: every prior-art tool has one. Renumbering a node away from the spec, splitting a real component or dropping a node's coverage are all worse than removing exactly one member. An `accept` expires, so a permanent, deliberate exception would live as eternal renewed debt. *Best point against (its own):* if conformance really depends on cli, its honest rank is above cli, and an `except` stops `layer` from meaning rank.
- **(B) no.** Argument: the motivating case is not an edge (lithos-conformance runs `lithos` as a subprocess, so a flow for it would be FLOW006). An excepted upward edge means the numbers are no longer a rank. **Dropping one member is not enough**: every `never conformance depends on X` with X below cli and reachable from it is then refuted through the excepted edge, so `except` would have to drop a graph-derived set of members, which is the silent coverage loss of L5 again. There is one debt vocabulary (`accept`), and prior art needs exceptions because it retrofits unchecked legacy code with no debt ledger.

**Decision: B.** The transitivity argument is decisive: an exception to a transitive claim cannot be one member, and a graph-derived exception set reintroduces the L5 defect this page exists to remove. The honest forms are a model fact (the rank, a split, a second key with its own claim) or dated debt. **Losing side's best point, recorded:** `accept` expires after two renewals, so a permanent reviewed structural exception has nowhere to live. If a real case appears, the design answer is a claim over a narrower key (`attr core_layer`), and open question 3 keeps it visible.

### D4. Strict or relaxed layering?

- **(A) relaxed only.** Argument: all 201 lithos flows skip 1 to 8 layers, so strict would be refuted on first use. import-linter and ArchUnit default to skipping. Strict is not a set of `never depends on` pairs at all: it constrains *direct* edges, because 3→2→1 is a path from 3 to 1 that strict allows. It would need a new direct-edge proposition kind with its own evidence rules, built for no user.
- **(B) add a strict / closed variant.** Argument: skip edges are how layering erodes (POSA's closed layers, OSI, Sonargraph's `strict`). It lowers soundly to direct-edge propositions, which SYS013 exactness makes checkable.

**Decision: A.** No user needs strict layering, and it needs a new proposition kind (B concedes both). The poll adds a reason not to reserve the word: backward-poll readers used "strict" to mean "same layer excluded" (2/5 proposed `strict_layering` for the relaxed rule), which is the opposite of Sonargraph's "no skipping". `strict` would be misread. The sibling question that import-linter splits into `|` and `:` is already answered by the operator: `<=` makes same-layer nodes independent, `<` lets them depend on each other. **Losing side's best point, recorded:** deferring strict only postpones the direct-edge proposition kind. When a closed layer is needed, it is designed then, as a `bound`-style edge claim, with polls, and without the word `strict`.

### D5. A general macro / for-each facility for generated models?

- **(A) yes, a bounded comprehension or parameterised `template`.** Argument: every new generated shape otherwise needs its own keyword, explain page and parity test. The L5 bug lived in the generator, where nobody reviews it. Terraform `for_each`, Bazel macros, CUE, Jsonnet and Dhall show the idea works, and that it can terminate. *Best point against (its own):* a one-line attr edit could create or delete dozens of flows, with findings pointing at items nobody wrote.
- **(B) no, only compact forms with a mathematical meaning and a small exact lowering.** Argument: each flow is an approved permission, and a reviewer approves a fact, not a loop. Findings need a source line. Bazel spent years recovering identity from legacy macros (symbolic macros in Bazel 8), and Terraform `count` re-keys resources on a small edit. A macro would import the generator's pruning bug into the language. Meta-code sits outside GRL parity.

**Decision: B.** After FV and this page, section 1.2 shows no boilerplate left for a macro to remove. Every remaining line is a distinct fact (201 approved flows, 33 nodes, 16 contracts), and `for_each` over permissions would hide exactly what review must see. The `where` claim is not a macro. It has a meaning (a set of propositions decided by the checker), and its members cannot create permissions. **Losing side's best point, recorded:** the next generated repository may bring a shape no compact form covers. That case is handled when it appears, by a form with its own page and polls, and the rule of section 7 (no textual stamping) stands.

### D6. A multi-object flow head (a per-node dependency list)?

- **(A) yes, `flow lithos.cli reads lithos.io, lithos.magnetite, ... { ... }` with derived names.** Argument: 32 lines instead of 201, the same shape as `Cargo.toml`, and the whole fan-out visible to the approver. Derived names cannot go stale. *Best point against (its own):* a second spelling of one fact, and derived names that include the verb rename a flow, orphaning `accept` and `via` references, when `reads` becomes `calls`.
- **(B) no, one flow per dependency.** Argument: each flow is a separately approved permission with its own `contract`, `only` and rates, so lists force per-object clauses. A derived name cannot be found by grep. Cargo itself writes one line per dependency. FV already reduced each flow to one line.

**Decision: B.** The per-object clauses settle it: 149 of lithos's 201 flows carry a contract that varies by object, so a list form needs per-element clauses and stops being a list. **Losing side's best point, recorded:** 201 near-identical lines hide the few flows that differ. `grimble explain node N` printing the node's fan-out, with the flows that carry an `only` or a non-default contract marked, is added to S6 to answer it.

### D7. Derive a flow's `contract` from its crossing?

- **(A) derive it** (a direction carries every contract whose `shape` unit its crossing targets). Argument: it is the FV move that deleted `producer`/`consumer`. Explicit contracts go unchecked both ways: a new consumer of `Carry` without the line raises nothing. Seam drift (FV 5.5) needs exact consumer sets.
- **(B) keep it explicit.** Argument: a contract is a commitment with skew and compat obligations (FLOW014, FLOW015) and approvals. Deriving it lets one new edge sign a crate up for obligations nobody reviewed. The spec, not the code, says which IC a consumer relies on (regolith-syntax serves `ic_ast` to one consumer and `ic_frontend` to two). Obligations would spread Unresolved whenever a signature does not resolve. A middle ground: the checker *detects*, the author *decides*.

**Decision: B, with A's check.** Obligations must not appear by observation ("no default", FLOW009's principle). After FV the explicit contract costs no line, because it sits in the one-line head. A's strongest point, that the explicit line is unchecked, is taken as a follow-up rule outside this page: FLOW011 case (d) `contract-unnamed` (a crossing targets a contract's `shape` and the direction names no contract and no `contract none because=...`), and FLOW008 `contract` slack (a written contract whose shape no crossing targets). Both are Error by the burn-down, and open question 5 carries them.

### Not debated

- **Full member set, not a minimal basis.** This is forced by L5 and section 3: a basis relative to today's graph is unsound under flow edits.
- **`depends on` as the recommended relation for fences.** This is forced by FV W3 and L7. Layering is a dependency notion, and a data-form fence breaks on the first `calls` flow, which moves data both ways.
- **No default for trust or clearance.** This is an existing security rule (GI 4).

## 6. Readability polls

Every poll question went to 5 separate Haiku agents (55 in total). Each agent was fresh, with no repository context and no hint of the expected answer, and used no tools. The prompts are in section 6.5. Answers are condensed to one line each; the full answers were read in full.

### 6.1 Forward, round 1 (25 readers): a 4-node snippet (`protocol` 0, `hash` 1, `io` 4, `cli` 8), "guess what the claim means; which dependencies are allowed and forbidden"

| Form | Direction right | Same-layer behaviour | Other doubts voiced |
|---|---|---|---|
| F1 `layered by layer;` | 5/5 | 0 confident. 3 guessed "probably forbidden", 2 "can't tell" | 1 "unsure whether the direction is reversed, with higher numbers more foundational" |
| F2 `depends only on lower layer;` | 5/5 | 2 "forbidden (lower is strict)", 3 "unclear whether lower is strict" | 1 "doesn't confirm that skipping layers is allowed" |
| F3 `never A depends on B where layer(A) <= layer(B);` | 5/5 | **5/5 forbidden, confidently** ("`<=` also bans same-layer edges") | 1 "I may have the layer ordering backwards" |
| F4 `layers cli > io > hash > protocol;` (no attrs) | 5/5 | n/a | **4/5 unsure whether skipping a layer is allowed** |
| F5 `depends downward by layer;` | 5/5 | 0 confident, 4 "not shown" | 2 "'downward' could be read with the numbers reversed"; 2 unsure about skipping |

### 6.2 Backward (5 readers): meaning only, "suggest 3 spellings"

| Reader | 1st | 2nd | 3rd |
|---|---|---|---|
| 1 | `strictly_downward` | `strict_layering` | `layer_order` |
| 2 | `only-lower-layers` | `strict-layering` | `no-upward-deps` |
| 3 | `downward-only` | `layering` | `no-upward` |
| 4 | `only-downward` | `strictly-lower` | `layer-order` |
| 5 | `strictly-downward` | `layer-fence` | `downward-only` |

Tally: the "downward" family came first 4/5, "only lower" 1/5. Nobody proposed `layered by`. Two readers proposed "strict layering" for the **relaxed** rule (the D4 hazard). The backward favourite did not read well forward: F5, `downward`, drew 2/5 direction doubts and 4/5 same-layer doubts.

### 6.3 Head to head, round 1 (5 readers; the order of the four candidates rotated per reader)

| Reader | Best | 2nd | 3rd | Worst | Easiest to invert direction | Easiest to misread on same-layer |
|---|---|---|---|---|---|---|
| 1 | `depends only on lower layer` | `never ... where <=` | `layers >` | `layered by layer` | `layers >` | `layered by layer` |
| 2 | `never ... where <=` | `depends only on lower layer` | `layers >` | `layered by layer` | `layered by layer` (`>` a close second) | `depends only on lower layer` |
| 3 | `never ... where <=` | `depends only on lower layer` | `layers >` | `layered by layer` | `layers >` | `depends only on lower layer` |
| 4 | `never ... where <=` | `depends only on lower layer` | `layered by layer` | `layers >` | `layers >` | `layered by layer` |
| 5 | `never ... where <=` | `depends only on lower layer` | `layers >` | `layered by layer` | `layers >` | `depends only on lower layer` |

Tally: `where` form best 4/5; `depends only on lower layer` best 1/5 and second 4/5; `layered by layer` worst 4/5; the `>` chain easiest to invert 4/5.

### 6.4 Round 2 and 3 (after the D1 debate)

| Poll | Question | Result |
|---|---|---|
| R2 accessor, head to head (5, order rotated) | `layer(A) <= layer(B)` vs `A.layer <= B.layer` vs `attr layer of A <= attr layer of B`, with the namespace dot shown (`lithos.io`) | `attr layer of A` best **5/5** ("mirrors the `attr layer = 4` declaration"); `layer(A)` second 5/5 ("is `layer` a built-in?"); `A.layer` worst and most misread **5/5** ("reads as node `layer` in namespace `A`") |
| R2 `<` forward (5) | `never A depends on B where layer(A) < layer(B);` with two layer-1 nodes: "may `hash` and `units` depend on each other?" | **5/5 "yes, equal layers are not fenced"**, and all five added unprompted that it admits a same-layer cycle |
| R2 member reference forward (5) | `accept CLAIM001 on crate_fence[stats, cuprite] owner= until= because=` | 5/5 "the claim instantiated for A = stats, B = cuprite; a dated waiver of that one pair". 1 unsure whether `CLAIM001` is the accept's id or the rule's (a rule-id question, not a member one) |
| R3 final form forward (5) | `never A depends on B where attr layer of A <= attr layer of B;` with namespaced nodes, two at layer 1 | **5/5** direction right, same-layer forbidden, skipping allowed (`cli` → `num`). 1 asked "direct or transitive?" (answered by `explain where`: transitive, like every `never ... depends on`) |

### 6.5 Prompts

- **Forward:** "Below is a snippet in a small architecture-modelling language you have not seen before. There is no documentation. Read it and guess what the line inside `claim fence { ... }` means. Be concrete: for the four nodes shown, say which dependencies between them ("X depends on Y" = X's code uses Y's code) you think the claim allows and which it forbids, and why. At most 120 words. Do not use any tools." Then the snippet.
- **Backward:** "... Each component carries a number attribute `layer` (0 = foundation, bigger = higher level). The statement is written once in the model and means: 'no node may depend on (use the code of) a node whose layer number is the same as or higher than its own; depending on any node with a lower layer number is fine, even several layers down.' Suggest 3 spellings ... best first, one line each with a reason of at most 8 words."
- **Head to head:** "Four candidate spellings for the same rule ... Rank all four from best to worst for a reader who has never seen the language ... Then say which one is easiest to misread, in particular to mistake for the opposite direction, and which is easiest to misread about same-layer dependencies."

## 7. Worked examples

### 7.1 lithos, rewritten (FV plus this page)

```
grimble = "2";
module lithos;
use "caps/*.grmb";
...
// Nodes: one per `crate` record and one per `group` record of 14.2.2 whose directory exists; `attr layer`
// is the 14.2.1 derivation (the longest-path rank of the fence). Flows: one per fence edge; the subject
// is the dependent crate. Claim: R-a, a crate never depends on a crate of the same or a higher layer.

namespace regolith {
  /// regolith-carry: the `.lart` file (header, sections, canonical print), ...
  node carry : trusted {
    clearance Internal;
    owns "crates/regolith/regolith-carry/**";
    surface attr(vis = "pub");
    attr crate = "regolith-carry";
    attr ic = ["IC-CARRY"];
    attr layer = 3;
    attr ships = "0.1";
    attr task = "T05";
  }
  ...
}

flow cuprite_on_io       : cuprite.cuprite reads lithos.io        { returns Internal; }
flow cuprite_on_protocol : cuprite.cuprite reads lithos.protocol  { returns Internal contract ic_records; }
flow cuprite_on_carry    : cuprite.cuprite reads regolith.carry   { returns Internal contract ic_carry; }
...
flow hash_on_num         : regolith.hash reads regolith.num       { returns Internal contract ic_num; }

contract ic_carry {
  shape "crates/regolith/regolith-carry/src/carry.rs::Carry";
  attr owner_task = "T05";
  attr spec = "docs/spec/lithos/04_regolith/4_10_module_inventory.md#ic-carry-regolith-carry";
}

/// R-a of the 14.2.2 fence.
claim crate_fence { never A depends on B where attr layer of A <= attr layer of B; }
```

| | Today | After FV + this page |
|---|---|---|
| lines | 2672 | **761** (679 non-blank; measured by a throwaway rewrite) |
| layer propositions | 143 claims (a graph-dependent basis) | 1 claim, **557 members** (the full set; L5 closed) |
| findings for the L5 edit | 0 | 1: `crate_fence[feldspar.stats, cuprite.cuprite]` |
| findings for the worst single bad edge | ≤ 12 | 34 members, **folded to one root line** |

### 7.2 Ports and adapters: independence with `!=`

```
node domain   { owns "src/domain/**";   attr ring = 0; }
node app      { owns "src/app/**";      attr ring = 1; }
node web      { owns "src/adapters/web/**"; attr ring = 2; attr adapter = "web"; }
node cli      { owns "src/adapters/cli/**"; attr ring = 2; attr adapter = "cli"; }
node postgres { owns "src/adapters/pg/**";  attr ring = 2; attr adapter = "pg"; }

claim onion      { never A depends on B where attr ring of A < attr ring of B; }
claim adapters   { never A depends on B where attr adapter of A != attr adapter of B; }
```

`onion` uses `<`: adapters (all ring 2) may depend on each other as far as it goes, and `adapters` then forbids exactly that. Together they are ArchUnit's `onionArchitecture()` rule, "no adapter may depend on another adapter; the domain may not depend on the application", in two lines. `onion` has 7 members (domain on app and on each adapter, app on each adapter) and `adapters` has 6 (the ordered pairs of distinct adapters). Splitting the two concerns means each finding's member name says which rule broke.

### 7.3 This repository

With FV 3.2's graph (`frob` calls `gob`, `crunk` and `grimble`; `crunk`, `grimble` and `std_rules` call `gob`) and the `gob_tools` split of FV W7 (it calls the products):

```
node gob       { ...; attr tier = 0; }
node std_rules { ...; attr tier = 1; }
node crunk     { ...; attr tier = 1; }
node grimble   { ...; attr tier = 1; }
node frob      { ...; attr tier = 2; }
node gob_tools { ...; attr tier = 2; }

claim product_fence { never A depends on B where attr tier of A <= attr tier of B; }
```

This replaces `grimble_does_not_need_frob` and `crunk_does_not_need_frob` (FV 3.2) and adds what they never said: crunk, grimble and std_rules are independent of one another, frob and gob_tools are independent, and nothing depends on gob_tools. The `verified_by` of the two old claims moves onto `product_fence` (Q3: one cited test counts for every member). Members: 19 of the 30 ordered pairs of the 6 nodes. That is the 30 minus the 11 strictly downward pairs (3 from tier 1 to tier 0, 8 from tier 2 to tiers 0 and 1): 8 same-tier pairs and 11 upward ones. The FV W7 expectations still apply: on the first run, `gob-dev`'s edges into the products are SYS013 until the `gob_tools` split lands. After the split they are legal downward edges.

## 8. Migration of lithos

No compatibility machinery. The old forms are MDL000 with fix lines (LV2 3.7), so the migration is one commit in lithos plus a generator change.

1. **Generator (`tools/arch_to_grmb.py`)**: emit FV one-line flows (`flow <dependent>_on_<dependency> : <dependent> reads <dependency> { returns Internal[ contract ic_x]; }`) with no doc comment, no `kind component;`, one `surface attr(vis = "pub");` per crate node, no contract doc template, and the single `crate_fence` claim instead of the minimal-pair loop. This deletes the pruning code, which is the L5 defect.
2. **Header comment**: rewrite the `Claims:` sentence (the 7.1 text).
3. **Verb choice**: `reads` keeps lithos's data direction ("from the dependency to its dependent"). A crate that passes non-public arguments should become `calls` later. The `depends on` claim is unaffected by that change (L7).
4. **Evidence delta, stated honestly.** The old `noflow` claims had, per pair, the automatic `static` item of ES 4 (`noflow.rs`). The new `depends on` members have none (Q4): their code side is SYS013 exactness plus E1 (`dep_claims.rs`; the `proven` shortcut is not built, so every member still owes class C evidence as its twin does). lithos's `layer_lint.py` gate is the natural `verified_by` on `crate_fence`. It counts once per member, as one kind, so the second kind that derived-critical members need is open question 4. A lithos that wants the automatic item back can write the faithful data form of its old claims, `never A flows to B where attr layer of B <= attr layer of A;` (no data from a node to one of the same or a lower layer). Those members carry the per-pair item (Q4), but the form is equivalent to the dependency fence only while every flow is `reads` (L7). That is why it is not recommended.
5. **Check**: `grimble check` on lithos reports exactly the findings of the pre-migration model, minus MDL000s, plus whatever FV's held rules release (FLOW009 is answered by the `surface` lines). On today's graph every `crate_fence` member holds, because all 201 flows descend (L3).

## 9. Implementation plan

File-level scope, in ticket-sized slices. Each slice lands with its tests and doc rows. Held rules follow LV2 6 (nothing computes and stays silent).

| # | Slice | Files | Size | Acceptance |
|---|---|---|---|---|
| S1 | **Parse and fold.** `What::Where { rel, subj, obj, key, cmp, a_var, b_var }`; parse `where`, `attr K of V` and the four operators; reserved member names; fmt (one line, canonical operand order as written) | `grimble-model/src/ast.rs`, `parse.rs` (the `never` branch near the `flows`/`depends` match), `fmt.rs`, `keywords.rs` (contextual `where`) | S | corpus loads; fmt round-trip; every 4.1 refusal and 4.7 near miss gives its MDL line (snapshot) |
| S2 | **Lowering.** Expand members after name resolution into synthetic claim entities (`full = C[X, Y]`, span = C's, absolute refs); MDL009 `where-shape`, `where-not-number`, `where-vacuous`, `member-name-reserved`; members read the existing `flow_verdict` | `grimble-model/src/fold.rs` (or `fold/`), `check.rs` (the claim arm near `Graph::Dependency`), `model.rs` (Index accepts generated records) | M | the Q1 to Q5 property test over random models (M vs M′); lithos members = 557; the L5 edit gives exactly one CLAIM001 |
| S3 | **Bind.** Members flow through `dep_claims.rs` (E1 per member) and `noflow.rs` (per-pair item for `flows to`) unchanged; findings carry `parent` and `root` | `grimble-bind/src/eval.rs`, `dep_claims.rs` (name only), `noflow.rs` (name only), `grimble-model/src/text.rs` (finding fields) | S | Q3 and Q4 cases: a possible edge makes exactly the members whose read part holds it Unresolved; a `flows to` member's item is Withdrawn by a joining flow |
| S4 | **Fold in text output.** Group refused members by (parent, root) and Unresolved members by (parent, reason); `--json` unchanged apart from the two fields | the check renderer (`grimble-verdict` / `grimble/src/status_cmd.rs`, wherever CLAIM findings are printed) | S | 4.5 snapshot on lithos's worst edge (34 members → one block); JSON lists all 34 |
| S5 | **Member references and approvals.** `accept ... on C[X, Y]`; MDL009 `accept-names-member`; extend `claim_approval.rs` from `survives` to member removal (fingerprint = sorted member set; unapproved removal judged with the base set) | `grimble-model/src/parse.rs` (debt `on` ref), `grimble-bind/src/claim_approval.rs`, `ack.rs` | S | an attr edit that removes members is inert until approved; adding members needs nothing; an accept on the parent is refused |
| S6 | **Explain.** `grimble explain where`; `grimble explain claim NAME` (domain table with derived rank, members, folds, approval); `explain node N` fan-out with differing flows marked (D6) | `grimble/src/explain_cmd.rs`, `grimble-model/src/explain_view.rs`, the explain page source | S | pages render; every MDL line for `where` ends in a `see grimble explain where` breadcrumb |
| S7 | **Docs.** LANGUAGE.md rows (`where`, `attr K of V`, member names), GI 4.4 `what`, LV2 3 `what` and 3.4 table row, 3.7 near misses, the CLAIM001 rule page section, grl-expressivity 4 (the held twin) | docs only | S | the LANGUAGE.md drift check passes |
| S8 | **GRL twin** (held on the `model.flows` side relation, ticket 01MADYTK8PXCMRECGB0WGDSH79) | `gob-packs/embedded/packs/grimble-sysdesign/rules/` | S | parity test: GRL rows = refuted members on the S2 random models |
| S9 | **lithos migration** (section 8), in the lithos repository | `tools/arch_to_grmb.py`, `design/model.grmb` | S | section 8 step 5 |

Order: S1 and S2 together (no parsed word without its meaning, LV2 A13), then S3 and S4 (S4 must land before lithos migrates, D2's condition), then S5, S6 and S7; S8 waits on the side relation. D7's follow-up rules (open question 5) are a separate FLOW011/FLOW008 ticket.

## 10. What this page does not change

- No new rule id for violations (members use CLAIM001/CLAIM003), no new evidence kind, no new debt form.
- `never A depends on B`, `never A flows to B`, `only via`, `bound`, `survives` are unchanged. `where` exists only on the two `never` sentences.
- Flows are still one per dependency, with names written (D6). Contracts are still explicit (D7).
- No macro, template stamping or for-each (D5). The existing `template` item (GS 4.7) keeps its one job, matrix-build exemptions. comptime.md (planned) adds `fn` and `interface` but no macro either (its D7: no parametric claims), so this stands.

## 11. Open questions

1. **Unranked neighbours.** (Planned answer, comptime.md 14: with a variable bound to an interface, a node that carries the key but does not implement the interface is DECL013, so the silent case this question names becomes an error; not built.) Should a node outside D that owns code and is joined by a declared flow to a node in D be a finding (a Warn, then Error by the warnings-to-errors burn-down: "this node has no `attr layer`; the fence says nothing about it")? Recommended: yes, Warn, with a fix line printing the derived rank. lithos has none today (`repo_support` has no flows). Against: a claim over a deliberately narrower domain (7.2's `adapter`) would flag every non-adapter neighbour, so the finding needs to be limited to keys whose domain is "all code-owning nodes but a few".
2. **Pinned rank above the derived rank.** lithos's values equal the longest-path ranks exactly (L2). Should `explain` only *mark* a node whose pinned value sits above its derived rank (room left on purpose), or should FLOW008-style slack fire? Recommended: mark only. A fence is a design ceiling, not a measurement.
3. **A permanent structural exception** (D3's losing point). If a real case appears, is a second key with its own claim enough, or is an exception form needed after all? Recommended: wait for a case.
4. **Second evidence kind for `depends on` members.** Members are derived critical and owe two kinds without the E1 `proven` shortcut, which is not built (`dep_claims.rs`). Should building the `proven` shortcut be a prerequisite of S9, so lithos's 557 members owe nothing once E1 holds? Recommended: yes. Otherwise VMOD021 folds to one block per claim when slice 6b lands.
5. **D7 follow-ups**: FLOW011(d) `contract-unnamed` and FLOW008 `contract` slack. This needs an owner ticket. They touch FLOW014/FLOW015 obligations and need their own polls for `contract none because=`.
6. **Other relations.** Should `where` later accept `only via` (`A depends on B only via C where ...`) or `bound fan_out`? Recommended: no, until a model needs it. Each new use needs its own poll round and its own equivalence property.
7. **`=`/`!=` on lists.** 4.2 compares a list value as a whole. Is "shares an element" wanted (Nx tags are lists)? Recommended: not without a case and a poll. A list-valued `attr` in a `where` claim is MDL009 until decided.
