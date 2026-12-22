# 05a. Standard-check mapping: every rule to its GRL form

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Inventory of all 430 rules in `docs/reference/rules/README.md`, classified by three delegated reviewers (one per third of the alphabet) from the Rust source locations and the GRL spec. **Nothing was executed.** Many rows are informed by the family shape and rule summary rather than a line-by-line read of the Rust; treat `class` as a triage, and confirm per rule when its parity slice is picked up (chapter 07). The reviewers listed their unsure families, repeated at the end.

Classes: **expressible-today** = writable in v1 or v2 GRL with catalog relations that already exist or are listed as planned in the audit; **needs-primitive** = needs the named primitive from chapter 05 section 3; **inherently-procedural** = keeps only a native form (the parity ledger records it as `native-only` with a reason, chapter 06).

## Totals

| class | count |
|---|---|
| expressible-today | 236 |
| needs-primitive | 132 |
| inherently-procedural | 62 |
| total | 430 |

## Host relations (S14)

The host primitives of chapter 05 section 3 as fixed side relations, one `reads` root each. A relation whose source
cannot be read (no tool on the machine, an unreadable tree, a stage that did not run) is supplied as **unavailable**:
one row whose every cell is Unknown, so a rule that ranges over it is Unresolved and never Clean, and `x in rel.col`
is Unknown. Supply it with `SideData::insert_unavailable`.

| primitive | root | relations (columns) | status |
|---|---|---|---|
| STAGE | `stage` | `stage.facts` (stage, key, value) | relation and Unknown row landed; no stage emits rows yet |
| FS | `fs` | `fs.files` (path, size, mtime) | relation landed; the walker feed is not wired |
| DIGEST | `digest` | `digest.files` (path, sha256) | relation landed; the hasher feed is not wired |
| TEXT | none | `slug(s)` is the existing host function | edit distance and normalization are deferred (need new `Operand` forms) |
| DIFF | `diff` | `diff.changed`, `diff.added` (existing), `diff.removed` (path, line, text), `diff.renamed` (from, to) | relations landed; the base-versus-head ledger feed is not wired |
| TOOL | `tool` | `tool.results` (tool, key, value) | relation and Unknown row landed; no tool is bound yet |

## Primitive demand (a rule may list several)

| primitive | rules |
|---|---|
| TABLE | 194 |
| NUM | 36 |
| AGG | 30 |
| STAGE | 27 |
| FS | 24 |
| TEXT | 23 |
| DIGEST | 23 |
| DERIVE | 19 |
| DIFF | 16 |
| TOOL | 15 |
| PATHRE | 15 |
| SOLVE | 13 |
| TIME | 8 |
| GRAPHCYCLE | 6 |
| NEW:DATAFLOW | 6 |
| NEW:CLONE | 5 |
| NEW:FINDINGS_META | 4 |
| NEW:DOCKERFILE | 4 |
| NEW:CLUSTER | 2 |
| NEW:FRAMEWORK_ROUTES | 1 |
| NEW:EXPR_PARSE | 1 |
| NEW:SIGNATURE | 1 |
| NEW:GLOBALG | 1 |
| NEW:EDITDIST | 1 |

## By family

| family | expressible | needs-primitive | procedural | total |
|---|---|---|---|---|
| A11Y | 2 | 0 | 1 | 3 |
| ADOPT | 4 | 0 | 1 | 5 |
| AFFECT | 0 | 1 | 0 | 1 |
| AMB | 7 | 0 | 0 | 7 |
| BASE | 1 | 1 | 0 | 2 |
| BP | 1 | 2 | 0 | 3 |
| CAP | 4 | 3 | 0 | 7 |
| CFG | 1 | 0 | 0 | 1 |
| CI | 12 | 4 | 1 | 17 |
| CLAIM | 1 | 3 | 1 | 5 |
| COH | 1 | 1 | 2 | 4 |
| COLOR | 1 | 1 | 0 | 2 |
| COMP | 4 | 5 | 0 | 9 |
| CONTENT | 4 | 3 | 0 | 7 |
| CONTRAST | 0 | 2 | 0 | 2 |
| COV | 3 | 0 | 1 | 4 |
| CRAFT | 10 | 3 | 0 | 13 |
| CYCLE | 0 | 1 | 0 | 1 |
| DEAD | 1 | 0 | 0 | 1 |
| DK | 0 | 4 | 0 | 4 |
| DOC | 4 | 1 | 0 | 5 |
| DRIFT | 4 | 2 | 0 | 6 |
| DSL | 3 | 0 | 0 | 3 |
| DUP | 0 | 0 | 6 | 6 |
| ERR | 3 | 0 | 0 | 3 |
| EXC | 3 | 4 | 0 | 7 |
| EXPORT | 1 | 1 | 1 | 3 |
| FLOW | 9 | 10 | 0 | 19 |
| GATE | 0 | 1 | 0 | 1 |
| GRL | 0 | 0 | 1 | 1 |
| GUAR | 0 | 0 | 1 | 1 |
| GX | 8 | 1 | 4 | 13 |
| HUMAN | 1 | 1 | 0 | 2 |
| I18N | 1 | 1 | 0 | 2 |
| INV | 2 | 0 | 0 | 2 |
| LADDER | 0 | 0 | 1 | 1 |
| LARGE | 0 | 1 | 0 | 1 |
| LAYER | 1 | 0 | 0 | 1 |
| LAYOUT | 0 | 0 | 5 | 5 |
| LOG | 1 | 1 | 0 | 2 |
| MDL | 18 | 11 | 6 | 35 |
| ORG | 5 | 0 | 1 | 6 |
| PACK | 4 | 1 | 3 | 8 |
| PAIR | 0 | 1 | 0 | 1 |
| PARSE | 0 | 0 | 2 | 2 |
| PATH | 1 | 2 | 0 | 3 |
| PERF | 0 | 0 | 1 | 1 |
| PLAN | 19 | 6 | 0 | 25 |
| PM | 8 | 13 | 0 | 21 |
| PROC | 2 | 0 | 0 | 2 |
| RADIUS | 0 | 1 | 0 | 1 |
| READ | 0 | 0 | 1 | 1 |
| REF | 1 | 0 | 0 | 1 |
| REL | 4 | 0 | 0 | 4 |
| RES | 1 | 0 | 0 | 1 |
| RESP | 0 | 0 | 1 | 1 |
| SCENE | 5 | 0 | 1 | 6 |
| SCOPE | 1 | 0 | 0 | 1 |
| SIB | 0 | 0 | 1 | 1 |
| SIZE | 0 | 1 | 0 | 1 |
| SLOP | 5 | 7 | 3 | 15 |
| SPACE | 0 | 1 | 0 | 1 |
| SPEC | 0 | 0 | 1 | 1 |
| STATE | 5 | 2 | 0 | 7 |
| SYS | 11 | 3 | 1 | 15 |
| TEST | 1 | 0 | 1 | 2 |
| TESTQ | 3 | 0 | 0 | 3 |
| TICK | 6 | 2 | 3 | 11 |
| TIME | 0 | 2 | 0 | 2 |
| TODO | 2 | 0 | 0 | 2 |
| TOKEN | 4 | 4 | 1 | 9 |
| TOKENS | 0 | 0 | 1 | 1 |
| TOOL | 0 | 0 | 2 | 2 |
| TW | 0 | 1 | 4 | 5 |
| TYPE | 2 | 1 | 0 | 3 |
| TYPING | 0 | 1 | 0 | 1 |
| UNIT | 4 | 2 | 2 | 8 |
| UNITY | 6 | 2 | 0 | 8 |
| UX | 8 | 4 | 0 | 12 |
| VET | 3 | 5 | 0 | 8 |
| VIS | 1 | 0 | 0 | 1 |
| VMOD | 4 | 1 | 0 | 5 |
| WAIVE | 1 | 0 | 0 | 1 |
| WORK | 3 | 0 | 0 | 3 |

## Table

| code | family | class | primitives | reads | native source | GRL form or gap |
|---|---|---|---|---|---|---|
| A11Y001 | A11Y | expressible-today | TABLE | design scene files (also axe tool stage) | `crates/crunk-rules/src/rules/a11y001.rs` | find e: element where e is interactive and no accessible name from text, aria-label or labelledby |
| A11Y002 | A11Y | expressible-today | TABLE | design scene files | `crates/crunk-rules/src/rules/a11y002.rs` | find h: heading where h.level > prev heading in same scene .level + 1 (prev via before and no heading between) |
| A11Y104 | A11Y | inherently-procedural | NEW:FRAMEWORK_ROUTES | framework route analysis | `crates/crunk-check/src/route_a11y.rs` | routes come from gob-frameworks analyzer (route_gaps); not a declarative query over the model |
| ADOPT000 | ADOPT | inherently-procedural | FS,TABLE | git state and frob.toml | `crates/frob-check/src/adoption.rs` | probes git repo, commit identity and HEAD (process/I-O) |
| ADOPT001 | ADOPT | expressible-today | FS,TABLE | repo file tree | `crates/frob-check/src/adoption.rs` | no f: file where f.path glob "**/*.grmb" or "grimble.toml", and some code file exists |
| ADOPT003 | ADOPT | expressible-today | FS,TABLE | repo files and vetting config | `crates/frob-check/src/adoption.rs` | some lockfile exists and no config.vet request or recorded vetting row |
| ADOPT004 | ADOPT | expressible-today | FS,TABLE | CI yaml | `crates/frob-check/src/adoption.rs` | some workflow file and no key run whose value matches /frob check/ |
| ADOPT007 | ADOPT | expressible-today | FS | repo file tree | `crates/frob-check/src/adoption.rs` | some design file exists and no file crunk.toml |
| AFFECT001 | AFFECT | needs-primitive | DIFF,TABLE,DERIVE | signature diff plus ack ledger | `crates/frob-ack/src/rules/affect001.rs` | public symbol signature changed vs base and each dependent (calls) has no fresh ack row |
| AMB001 | AMB | expressible-today | TABLE | grimble model | `crates/grimble-model/src/rules/amb001.rs` | find s: system where no p: on_fault policy of s |
| AMB003 | AMB | expressible-today | TABLE | grimble model | `crates/grimble-model/src/rules/amb003.rs` | find p: on_fault where p.action in retry,restart and (p.max missing or p.else missing) |
| AMB004 | AMB | expressible-today | TABLE | grimble model | `crates/grimble-model/src/rules/amb004.rs` | find a: arm retry of step st, p: on_fault retry applies to st (join on step) |
| AMB005 | AMB | expressible-today | TABLE | grimble model | `crates/grimble-model/src/rules/amb005.rs` | find o: outcome_map source where source is ambient class or root catch-all |
| AMB007 | AMB | expressible-today | TABLE | grimble model plus bound unit source | `crates/grimble-model/src/rules/amb007.rs` | mapped domain error whose bound unit contains a panic call |
| AMB008 | AMB | expressible-today | TABLE | grimble model | `crates/grimble-model/src/rules/amb008.rs` | find p: on_fault where no t: test where t verifies p |
| AMB009 | AMB | expressible-today | TABLE | grimble model | `crates/grimble-model/src/rules/amb009.rs` | find i: impl covered by restart, node stateful, no flow from i to a store node |
| BASE001 | BASE | needs-primitive | DIFF,TABLE | frob-baseline.toml at base tip vs head | `crates/gob-rules/src/rules/base001.rs` | find k: baseline key where k not in base-tip baseline or k.ticket differs |
| BASE002 | BASE | expressible-today | TABLE | baseline toml plus ticket ledger | `crates/gob-rules/src/rules/base002.rs` | find b: baseline table where b.ticket status in done,dropped and no successor |
| BP001 | BP | needs-primitive | NUM,TABLE | css source files plus crunk.toml breakpoints | `crates/crunk-rules/src/rules/bp001.rs` | find a: at_rule(name=media) where width value in prelude not in config.breakpoints (needs unit parse) |
| BP002 | BP | expressible-today | TEXT | source class lists | `crates/crunk-rules/src/rules/bp002.rs` | find a: attribute class where a.tokens has md:x and no unprefixed x |
| BP003 | BP | needs-primitive | NUM,TABLE | css/class lists plus breakpoints | `crates/crunk-rules/src/rules/bp003.rs` | fixed width value (px) > smallest breakpoint; needs unit arithmetic |
| CAP001 | CAP | expressible-today | TABLE | source AST plus grimble model | `crates/grimble-bind/src/caps.rs` | spec 12: find u: effect_use where no g: grant of owner(u) covers u.atom |
| CAP002 | CAP | expressible-today | TABLE | grimble model plus source AST | `crates/grimble-bind/src/caps.rs` | find g: grant where no u: effect_use owned by g.node with u.atom == g.atom |
| CAP004 | CAP | expressible-today | TABLE | grimble model plus source AST | `crates/grimble-bind/src/caps.rs` | find x: excuse where some u: effect_use covered by x with u.atom == x.atom |
| CAP005 | CAP | needs-primitive | DIFF,TABLE | grant vs lock ack rows | `crates/grimble-bind/src/rules/cap005.rs` | find g: grant new or widened vs base where no human ack row |
| CAP006 | CAP | expressible-today | TABLE | grimble model plus trust ceiling table | `crates/grimble-bind/src/rules/cap006.rs` | find g: grant where g.atom not in ceiling(g.node.trust) |
| CAP007 | CAP | needs-primitive | TIME | grimble model dates | `crates/grimble-bind/src/rules/cap007.rs` | find g: grant where g.until < today (needs date compare and a clock) |
| CAP009 | CAP | needs-primitive | NEW:FINDINGS_META | accept directives vs emitted findings | `crates/grimble-bind/src/rules/cap009.rs` | an accept that silenced no finding: needs the set of findings of other rules |
| CFG001 | CFG | expressible-today | TABLE,AGG | config toml | `crates/gob-config/src/rules/cfg001.rs` | find k: materialized knob where k not in product config keys (set difference) |
| CI001 | CI | expressible-today | - | CI yaml | `crates/grimble-ci/src/rules/ci001.rs` | find k: key(path=/jobs/*/steps/*/uses) where external and k.value !~ /@[0-9a-f]{40}$/ |
| CI002 | CI | expressible-today | - | CI yaml | `crates/grimble-ci/src/rules/ci002.rs` | spec 12 CI002: no top-level permissions key and some job without permissions |
| CI003 | CI | expressible-today | - | CI yaml | `crates/grimble-ci/src/rules/ci003.rs` | find k: key(/permissions) where k.value == write-all |
| CI004 | CI | expressible-today | - | CI yaml | `crates/grimble-ci/src/rules/ci004.rs` | workflow with on push or pull_request and no key /concurrency |
| CI005 | CI | expressible-today | - | CI yaml plus config | `crates/grimble-ci/src/rules/ci005.rs` | find j: job where no key timeout-minutes or value > config.ci.max_timeout |
| CI006 | CI | expressible-today | - | CI yaml | `crates/grimble-ci/src/rules/ci006.rs` | trigger pull_request_target and a checkout step whose ref expression names pull_request.head |
| CI007 | CI | expressible-today | TEXT | CI yaml | `crates/grimble-ci/src/rules/ci007.rs` | find k: key(/jobs/*/steps/*/run) where k.value ~ /github.event title, body or head_ref/ |
| CI008 | CI | expressible-today | - | CI yaml | `crates/grimble-ci/src/rules/ci008.rs` | publish step in a workflow whose on.push has no tags filter |
| CI009 | CI | expressible-today | TEXT | CI yaml | `crates/grimble-ci/src/rules/ci009.rs` | publish step with env secret token where trusted publishing exists (needs registry table) |
| CI010 | CI | expressible-today | - | CI yaml | `crates/grimble-ci/src/rules/ci010.rs` | checkout step with no with.persist-credentials: false |
| CI011 | CI | expressible-today | - | CI yaml | `crates/grimble-ci/src/rules/ci011.rs` | trigger pull_request_target and no permissions with read-only value |
| CI012 | CI | needs-primitive | TABLE,AGG | CI yaml vs manifests and CODEOWNERS | `crates/grimble-ci/src/consistency.rs` | compare CI settings with manifest and ownership files: set differences (unverified detail) |
| CI013 | CI | expressible-today | - | CI yaml | `crates/grimble-ci/src/gha.rs` | find k: key(/jobs/*/secrets) where k.value == inherit and uses external reusable workflow |
| CI014 | CI | inherently-procedural | TOOL,STAGE | actionlint output / yaml schema | `crates/grimble-ci/src/gha.rs` | structural errors actionlint reports; schema/syntax validation, tool-stage emitted |
| CI015 | CI | needs-primitive | NUM,TABLE | CI yaml plus archived/EOL action table | `crates/grimble-ci/src/gha.rs` | uses name in archived table, or major version <= EOL cutoff in table (numeric major compare) |
| CI016 | CI | needs-primitive | NEW:EXPR_PARSE | CI yaml run steps and ${{ }} expressions | `crates/grimble-ci/src/trust.rs` | judge trust argument of frob/grimble/crunk calls via shell parse and guard analysis of expressions |
| CI017 | CI | needs-primitive | AGG,TEXT | CI yaml trailing comments | `crates/grimble-ci/src/pincomment.rs` | SHA-pinned uses: comment missing/no version/disagrees with another pin of same action (group by action) |
| CLAIM001 | CLAIM | needs-primitive | PATHRE,DERIVE | grimble model flows | `crates/grimble-bind/src/outage.rs` | claim proposition refuted by flows: path query with witness over flow graph |
| CLAIM003 | CLAIM | inherently-procedural | STAGE | claim evaluator | `crates/grimble-bind/src/lib.rs` | unresolved verdict emitted by the claim evaluator when it cannot decide, not a check |
| CLAIM004 | CLAIM | expressible-today | TABLE | grimble model plus source AST | `crates/grimble-bind/src/rules/claim004.rs` | claim never N uses A: some u: effect_use owned by N with atom A not in except-via |
| CLAIM005 | CLAIM | needs-primitive | PATHRE,DERIVE | source AST dataflow | `crates/grimble-bind/src/caps/taint.rs` | taint: secret env source reaches print/log/http sink without declassify (dataflow path) |
| CLAIM006 | CLAIM | needs-primitive | NEW:FINDINGS_META | claims vs capability use | `crates/grimble-bind/src/rules/claim006.rs` | except-via carve no use needs: needs use-set per carve (uses relation over claim1 evaluation) |
| COH001 | COH | inherently-procedural | NEW:CLUSTER | source AST dependence graph | `crates/grimble-check/src/coh_pass.rs` | connected components of statement dependence inside a unit; algorithmic |
| COH002 | COH | expressible-today | - | source AST | `crates/grimble-check/src/rules/coh002.rs` | find b: branch on computed data where some e: effect_use inside b (data-computed test unverified) |
| COH003 | COH | needs-primitive | NUM,AGG | source AST plus layer vocabulary | `crates/grimble-check/src/coh_pass.rs` | max minus min layer of callees of u > config spread (aggregate) |
| COH004 | COH | inherently-procedural | NEW:CLUSTER | source AST identifiers | `crates/grimble-check/src/rules/coh004.rs` | vocabulary clustering of identifiers into disjoint sets; algorithmic |
| COLOR001 | COLOR | needs-primitive | NUM,TABLE | css/jsx colour literals plus palette | `crates/crunk-rules/src/rules/color001.rs` | colour literal normalised (hex/rgb/hsl) not in palette; needs colour parsing |
| COLOR002 | COLOR | expressible-today | TABLE | css custom properties | `crates/crunk-rules/src/rules/color002.rs` | find u: var reference --color-x where no custom_property named x |
| COMP001 | COMP | needs-primitive | AGG | design component files | `crates/crunk-rules/src/rules/comp001.rs` | duplicate prop names (group count>1), enum default not in values, slot min>max |
| COMP002 | COMP | needs-primitive | AGG | design component files | `crates/crunk-rules/src/rules/comp002.rs` | variant matrix equals cartesian product of axis values exactly once (set equality) |
| COMP003 | COMP | needs-primitive | AGG | design component files | `crates/crunk-rules/src/rules/comp003.rs` | component has at least one state, state ids distinct (group count) |
| COMP004 | COMP | expressible-today | TABLE | design component files | `crates/crunk-rules/src/rules/comp004.rs` | find b: binding where b.target is literal not token ref |
| COMP005 | COMP | expressible-today | TABLE | design component files plus tokens | `crates/crunk-rules/src/rules/comp005.rs` | find b: binding where b.node, b.state or b.token does not resolve |
| COMP006 | COMP | expressible-today | TABLE | design component files | `crates/crunk-rules/src/rules/comp006.rs` | interactive component lacking role, name source, keyboard map or target width >= 24 |
| COMP007 | COMP | expressible-today | TABLE | design component files | `crates/crunk-rules/src/rules/comp007.rs` | component status in ready,completed and no code mapping |
| COMP008 | COMP | needs-primitive | AGG | design component files | `crates/crunk-rules/src/rules/comp008.rs` | code mapping props set differs from component props set (set equality) |
| COMP009 | COMP | needs-primitive | DIGEST,TABLE | design component files plus token values | `crates/crunk-rules/src/rules/comp009.rs` | recorded hash != fingerprint(content + bound token values) |
| CONTENT001 | CONTENT | expressible-today | TEXT | design scene markup | `crates/crunk-rules/src/rules/content001.rs` | find t: literal text in scene element not a content key reference |
| CONTENT002 | CONTENT | needs-primitive | NUM | content files | `crates/crunk-rules/src/rules/content002.rs` | key text length (chars) > budget; needs length function |
| CONTENT003 | CONTENT | expressible-today | TABLE | scene files plus content files | `crates/crunk-rules/src/rules/content003.rs` | find r: key reference where no content key r.name defined |
| CONTENT004 | CONTENT | needs-primitive | AGG | content files | `crates/crunk-rules/src/rules/content004.rs` | content key defined in more than one file (group count>1) |
| CONTENT005 | CONTENT | expressible-today | TEXT,TABLE | content text plus glossary | `crates/crunk-rules/src/rules/content005.rs` | find t: content text where t.text ~ any avoided term in glossary |
| CONTENT006 | CONTENT | expressible-today | TEXT,TABLE | content text plus voice file | `crates/crunk-rules/src/rules/content006.rs` | find t: content text where t.text ~ any banned word in voice |
| CONTENT007 | CONTENT | needs-primitive | AGG | content files per locale | `crates/crunk-rules/src/rules/content007.rs` | key defined in some locale but not in every locale (set difference) |
| CONTRAST001 | CONTRAST | needs-primitive | NUM | crunk.toml palette roles | `crates/crunk-rules/src/rules/contrast001.rs` | contrast ratio of each role pair < floor; WCAG luminance arithmetic |
| CONTRAST002 | CONTRAST | needs-primitive | NUM | design scene files | `crates/crunk-rules/src/rules/contrast002.rs` | text colour vs resolved background contrast ratio < floor |
| COV001 | COV | expressible-today | - | source AST | `crates/frob-obligations/src/rules/cov001.rs` | spec 12: find f: function where f is public and no t: test where t reaches f |
| COV003 | COV | expressible-today | - | none | `crates/frob-obligations/src/rules/cov003.rs` | alias of TEST001, never emitted; a GRL alias header |
| COV004 | COV | inherently-procedural | TOOL,TABLE | coverage tool output plus config | `crates/frob-obligations/src/rules/cov004.rs` | measured coverage from a tool run compared to config.coverage minimum |
| COV005 | COV | expressible-today | - | source AST plus config | `crates/frob-obligations/src/rules/cov005.rs` | count(t: test under scope) < config.testing.min_unit_cases |
| CRAFT001 | CRAFT | expressible-today | - | stylesheets | `crates/crunk-rules/src/rules/craft001.rs` | project has style_rule and no style_rule with selector containing :focus-visible |
| CRAFT002 | CRAFT | expressible-today | TABLE | design component files | `crates/crunk-rules/src/rules/craft002.rs` | component states lack any of the required reachable states (membership in config set) |
| CRAFT003 | CRAFT | expressible-today | - | scene markup | `crates/crunk-rules/src/rules/craft003.rs` | find s: scene where count(e: element with attribute data-moment) != 1 |
| CRAFT004 | CRAFT | expressible-today | - | stylesheets | `crates/crunk-rules/src/rules/craft004.rs` | custom font used and no at_rule font-face, or font-face lacks size-adjust/fallback |
| CRAFT005 | CRAFT | expressible-today | - | stylesheets | `crates/crunk-rules/src/rules/craft005.rs` | control has no style_rule selector :active |
| CRAFT006 | CRAFT | expressible-today | TABLE | crunk.toml | `crates/crunk-rules/src/rules/craft006.rs` | config preset default and spacing, font-size or radii scale missing |
| CRAFT007 | CRAFT | needs-primitive | NUM | stylesheet shadow values | `crates/crunk-rules/src/rules/craft007.rs` | shadow offset vectors must share one light direction; vector arithmetic |
| CRAFT008 | CRAFT | expressible-today | TABLE | crunk.toml | `crates/crunk-rules/src/rules/craft008.rs` | default preset lacks danger, warning or success role |
| CRAFT009 | CRAFT | expressible-today | TEXT | design scene files | `crates/crunk-rules/src/rules/craft009.rs` | scene text ~ placeholder pattern (lorem, TODO, foo) |
| CRAFT010 | CRAFT | expressible-today | - | stylesheets and class lists | `crates/crunk-rules/src/rules/craft010.rs` | repo has no declaration transition/animation, no @keyframes, no transition/animate- utility |
| CRAFT011 | CRAFT | needs-primitive | NUM | design scene geometry | `crates/crunk-rules/src/rules/craft011.rs` | icon centre y equals label centre y within tolerance; geometry arithmetic |
| CRAFT012 | CRAFT | needs-primitive | AGG,NUM | stylesheets | `crates/crunk-rules/src/rules/craft012.rs` | share of styling values that are token refs < threshold (ratio) |
| CRAFT013 | CRAFT | expressible-today | FS | scene files plus voice file | `crates/crunk-rules/src/rules/craft013.rs` | scene references copy key and no voice file exists |
| CYCLE001 | CYCLE | needs-primitive | GRAPHCYCLE | import graph (crates/files) | `crates/grimble-arch/src/rules/cycle001.rs` | find a: module where a reaches a via imports; SCC reporting needs cycle primitive |
| DEAD001 | DEAD | expressible-today | - | source AST (also tool stage) | `crates/gob-check/src/tool_parse.rs` | find f: function where f is private and no x references f |
| DK001 | DK | needs-primitive | NEW:DOCKERFILE | Dockerfile | `crates/grimble-ci/src/rules/dk001.rs` | last FROM stage has no USER or USER root (needs Dockerfile structure kinds) |
| DK002 | DK | needs-primitive | NEW:DOCKERFILE | Dockerfile | `crates/grimble-ci/src/rules/dk002.rs` | FROM image ref lacks @sha256 digest when config.require_digest |
| DK003 | DK | needs-primitive | NEW:DOCKERFILE | Dockerfile | `crates/grimble-ci/src/rules/dk003.rs` | FROM image has no tag or tag latest |
| DK004 | DK | needs-primitive | NEW:DOCKERFILE,TEXT | Dockerfile | `crates/grimble-ci/src/rules/dk004.rs` | RUN command matches curl or wget piped to sh |
| DOC001 | DOC | expressible-today | - | source AST | `crates/frob-check/src/hints.rs` | find i: item where i is public and i.doc is empty |
| DOC002 | DOC | expressible-today | TEXT,FS | markdown docs | `crates/frob-check/src/filecheck.rs` | spec 12: find l: link where target path missing or anchor not a heading slug |
| DOC003 | DOC | expressible-today | TEXT,TABLE | markdown docs | `crates/frob-obligations/src/rules/doc003.rs` | doc under docs/ with no status header or status not in vocab or superseded-by to missing file |
| DOC006 | DOC | expressible-today | TEXT,FS | markdown docs | `crates/frob-obligations/src/rules/doc006.rs` | prose text ~ citation regex whose file, section or anchor does not resolve |
| DOC007 | DOC | needs-primitive | PATHRE,TEXT | markdown link graph | `crates/frob-obligations/src/rules/doc007.rs` | find d: doc where no root reaches d via links (reachability over links) |
| DRIFT001 | DRIFT | needs-primitive | DIGEST,TABLE | frob:doc bindings plus lock | `crates/frob-ack/src/rules/drift001.rs` | binding recorded digest != digest of code or doc section |
| DRIFT002 | DRIFT | expressible-today | TEXT | directives plus markdown | `crates/frob-ack/src/rules/drift002.rs` | find d: directive frob:doc where target heading slug not found |
| DRIFT003 | DRIFT | needs-primitive | DIGEST,TABLE | frob.lock rows plus signatures | `crates/frob-ack/src/rules/drift003.rs` | acked symbol signature digest changed and no frob:doc directive covers it |
| DRIFT004 | DRIFT | expressible-today | TABLE | frob.lock | `crates/frob-ack/src/rules/drift004.rs` | find r: lock row where r.file_version or r.digest_scheme != current |
| DRIFT005 | DRIFT | expressible-today | TABLE,AGG | tutorial topics plus frob.lock | `crates/frob-ack/src/rules/drift005.rs` | find t: topic where no lock row for t (set difference) |
| DRIFT006 | DRIFT | expressible-today | TABLE | frob.lock plus config | `crates/frob-ack/src/rules/drift006.rs` | find r: lock row where r.tier < config tier for r.drift_class |
| DSL001 | DSL | expressible-today | TABLE | source directives | `crates/gob-directives/src/rules.rs` | find d: directive where d.verb not in namespace verb table |
| DSL002 | DSL | expressible-today | TEXT | source directives | `crates/gob-directives/src/rules.rs` | find d: directive ticket arg where arg !~ /^[0-9A-HJKMNP-TV-Z]{26}$/ |
| DSL003 | DSL | expressible-today | TABLE | source directives | `crates/gob-directives/src/rules.rs` | find d: directive where d.spelling in deprecated spelling table |
| DUP001 | DUP | inherently-procedural | NEW:CLONE,DIGEST | source token windows | `crates/gob-rules/src/exception.rs` | exact clone detection by hashing token windows, index-based |
| DUP002 | DUP | inherently-procedural | NEW:CLONE,DIGEST | source token windows | `crates/grimble-arch/src/rules/dup002.rs` | renamed-clone detection via normalised token hash |
| DUP003 | DUP | inherently-procedural | FS,DIGEST | clone index file | `crates/grimble-arch/src/rules/dup003.rs` | validates the clone index file written by the DUP001 pass |
| DUP004 | DUP | inherently-procedural | NEW:CLONE,DIGEST | source AST statement shapes | `crates/grimble-arch/src/rules/dup004.rs` | structural fingerprint of statement shapes, order-insensitive, changed files |
| DUP005 | DUP | inherently-procedural | NEW:CLONE,DIGEST | source AST statement shapes | `crates/grimble-arch/src/rules/dup005.rs` | same as DUP004 over the whole repo |
| DUP006 | DUP | inherently-procedural | NEW:CLONE,DIGEST | source AST statement shapes | `crates/grimble-arch/src/rules/dup006.rs` | structural clone against public functions of an owner crate |
| ERR001 | ERR | expressible-today | - | source AST | `crates/grimble-lints/src/err.rs` | find h: handler where h has no stmt in body |
| ERR002 | ERR | expressible-today | - | source AST | `crates/grimble-lints/src/err.rs` | find a: assignment where a.target is _ and a.value is fallible call |
| ERR003 | ERR | expressible-today | - | source AST | `crates/grimble-lints/src/err.rs` | find h: catch-all handler where no rethrow and no log call inside h |
| EXC001 | EXC | expressible-today | TEXT,TABLE | source directives | `crates/frob-obligations/src/rules/exc001.rs` | find d: directive accept or defer where d.reason fails reason checks (length, vague-word regex) |
| EXC003 | EXC | expressible-today | TABLE | directives plus ticket ledger | `crates/frob-obligations/src/rules/exc003.rs` | find d: defer where ticket(d).status in done,dropped |
| EXC005 | EXC | needs-primitive | DIGEST,TABLE | directives plus attestation rows | `crates/frob-obligations/src/rules/exc005.rs` | accept's bound symbol digest != attested digest |
| EXC007 | EXC | expressible-today | TABLE | directives plus ticket ledger | `crates/frob-obligations/src/rules/exc007.rs` | find d: defer where no ticket row with d.ticket |
| EXC014 | EXC | needs-primitive | TIME | directives | `crates/frob-obligations/src/exc.rs` | find d: defer where d.until < today |
| EXC016 | EXC | needs-primitive | NEW:FINDINGS_META | directives vs finding states | `crates/frob-obligations/src/exc.rs` | accept names a rule at a site whose finding is Unresolved; needs findings relation |
| EXC017 | EXC | needs-primitive | NEW:FINDINGS_META,TOOL | native suppressions vs tool bindings | `crates/frob-obligations/src/legacy.rs` | native suppression of tool-bound rule with no frob exception directive |
| EXPORT001 | EXPORT | inherently-procedural | DIFF,DIGEST | source exports vs regenerated spec | `crates/crunk-rules/src/rules/export001.rs` | regenerates exports from spec and compares bytes |
| EXPORT002 | EXPORT | needs-primitive | AGG,TOOL | export files | `crates/crunk-rules/src/rules/export002.rs` | token value same across every export format (parse each export, group by token) |
| EXPORT003 | EXPORT | expressible-today | TABLE,AGG | figma export plus [figma] config | `crates/crunk-rules/src/rules/export003.rs` | count(variables in export) > config.figma plan limit (unverified) |
| FLOW001 | FLOW | needs-primitive | DERIVE,PATHRE | grimble model flows | `crates/grimble-model/src/rules/flow001.rs` | label propagation lattice: label exceeds clearance with no declassify on path |
| FLOW002 | FLOW | needs-primitive | DERIVE,PATHRE | grimble model flows | `crates/grimble-model/src/rules/flow002.rs` | flow into higher trust with no endorse boundary reaching that trust (path/closure) |
| FLOW003 | FLOW | expressible-today | TABLE | grimble model | `crates/grimble-model/src/rules/flow003.rs` | find f: flow where f.from is foreign node and f.rate missing |
| FLOW006 | FLOW | expressible-today | TABLE | grimble model plus import/call edges | `crates/grimble-bind/src/crossing.rs` | flow between nodes that own code and no imports or calls edge between their units |
| FLOW007 | FLOW | needs-primitive | GRAPHCYCLE | grimble model dependency graph | `crates/grimble-bind/src/crossing.rs` | find n: node where n reaches n via flow dependency |
| FLOW008 | FLOW | needs-primitive | AGG | flow object vs code touches | `crates/grimble-bind/src/budget.rs` | flow object members minus members code touches non-empty (set difference) |
| FLOW009 | FLOW | expressible-today | TABLE | grimble model | `crates/grimble-bind/src/rules/flow009.rs` | find f: flow where f.object owns code and f.surface missing |
| FLOW010 | FLOW | expressible-today | TABLE | grimble model plus source types | `crates/grimble-bind/src/flow_sig.rs` | mediator surface unit signature names a type owned by mediated node |
| FLOW011 | FLOW | expressible-today | TABLE | grimble model plus verb/op compat table | `crates/grimble-bind/src/flow_grants.rs` | grant on flow where op class not in compat table for flow verb |
| FLOW012 | FLOW | expressible-today | TABLE | grimble model | `crates/grimble-bind/src/outage.rs` | find g: goal critical where no survives-all-but claim |
| FLOW013 | FLOW | needs-primitive | DERIVE,PATHRE | grimble model flows | `crates/grimble-bind/src/rest.rs` | label rests at node and no outgoing flow or answer for how it leaves (flow reachability) |
| FLOW014 | FLOW | expressible-today | TABLE | grimble model | `crates/grimble-bind/src/rules/flow014.rs` | wire flow direction with no versioned contract, or persisted contract forward-only |
| FLOW015 | FLOW | needs-primitive | DIFF,TABLE | contract shapes vs base/lock | `crates/grimble-bind/src/rules/flow015.rs` | contract shape diff vs previous version incompatible with declared compat or no version bump |
| FLOW016 | FLOW | needs-primitive | FS,TABLE | model graph + Dockerfile config | `crates/grimble-bind/src/wire.rs` | find s: ships_with where no img where s.a and s.b both named by config Dockerfile; needs config-reader side relation |
| FLOW017 | FLOW | needs-primitive | NEW:SIGNATURE,DIFF | model graph + code signatures | `crates/grimble-bind/src/flow_double.rs` | compare double fn param/return types and raised-error sets to real callee; needs signature and error-set relations |
| FLOW018 | FLOW | expressible-today | TABLE,FS | model graph + source types | `crates/grimble-bind/src/flow_ends.rs` | find c: contract_shape where no t: type where t.file.path == c.path and t.name == c.type |
| FLOW019 | FLOW | expressible-today | TABLE | model graph | `crates/grimble-bind/src/flow_grants.rs` | find g: model.grants where g.slot_value in model.nodes.name and g is on node; glob case via unresolved when |
| FLOW020 | FLOW | needs-primitive | FS,TABLE | model graph + file walk | `crates/grimble-bind/src/flow_grants.rs` | find p: model.providers where some u in selection(p.via) where not u under node.surface; needs selector expansion over file walk |
| FLOW021 | FLOW | needs-primitive | DIGEST,TABLE | grimble.lock seam_pin + code signatures | `crates/grimble-bind/src/seam_pin.rs` | find f: flow where f.pin.digest != digest(signatures of crossing units); needs signature digest and lock table |
| GATE001 | GATE | needs-primitive | DIFF,TABLE | effective policy at base vs head | `crates/gob-check/src/gate001.rs` | find k: policy.changed where rank(k.head) weaker than rank(k.base) and not cleared; needs policy base/head relation |
| GRL016 | GRL | inherently-procedural | STAGE,TOOL | repo .grl files + example runner | `crates/frob-check/src/grl.rs` | compiles GRL and runs its examples against engine; meta-rule over the engine itself |
| GUAR005 | GUAR | inherently-procedural | TOOL,FS | SQL GRANT files + model graph | `crates/grimble-bind/src/infra.rs` | parses SQL GRANT rows (infra_sql) then diffs permitted vs declared; external format reader |
| GX001 | GX | expressible-today | TABLE | config toml [game] | `crates/crunk-rules/src/rules/gx001.rs` | find g: config.game where some k in vocab(game_coverage_keys) where not g has key k |
| GX002 | GX | inherently-procedural | SOLVE,PATHRE | solved scene layout focus graph | `crates/crunk-layout/src/focus.rs` | focus edges come from solved geometry nearest-neighbour; then reachability from default; layout algorithm |
| GX003 | GX | inherently-procedural | SOLVE,PATHRE | solved scene layout focus graph | `crates/crunk-layout/src/focus.rs` | focus graph from layout; a node reachable but with no path back to default |
| GX004 | GX | expressible-today | - | design scene html | `crates/crunk-rules/src/rules/gx004.rs` | find s: scene where count(e: element where e has attribute data-focus-default) != 1; plus default on disabled element |
| GX005 | GX | expressible-today | - | design scene html | `crates/crunk-rules/src/rules/gx005.rs` | find a: attribute where a.name startswith data-nav and no e: element where e.id == a.value and e is focusable |
| GX014 | GX | expressible-today | - | C# source AST | `crates/crunk-check/src/ugui.rs` | find c: call where c.callee in vocab(ugui_color_ctors) and any arg is literal; also font-size literal assignment |
| GX015 | GX | inherently-procedural | SOLVE,NUM | solved scene layout + config game profile | `crates/crunk-check/src/gx_pack.rs` | node rect scaled to profile resolution compared with safe-area inset; needs layout solver |
| GX016 | GX | inherently-procedural | SOLVE,NUM | solved scene layout + config game profile | `crates/crunk-check/src/gx_pack.rs` | glyph height at reference scale versus distance minimum; layout measurement |
| GX017 | GX | expressible-today | TABLE | config toml [game] | `crates/crunk-check/src/gx_pack.rs` | find a: config.game.actions where some d in config.game.devices where no glyph row for (a,d) |
| GX018 | GX | expressible-today | TABLE | config toml [game] | `crates/crunk-check/src/gx_pack.rs` | find a: config.game.actions where a.remappable is not true |
| GX019 | GX | expressible-today | TABLE | config toml [game] + palette | `crates/crunk-check/src/gx_pack.rs` | find m: config.game.colour_blind_modes where not m in config.palette.modes |
| GX020 | GX | needs-primitive | NUM | config toml [game] | `crates/crunk-check/src/gx_pack.rs` | find s: config.game.subtitles where s.size_at_reference < min or not s.background or not s.speaker_labels; numeric scaling |
| GX021 | GX | expressible-today | TABLE | config toml [game] | `crates/crunk-check/src/gx_pack.rs` | find a: config.game.actions where a.hold and no b: action where b.alternative_of == a |
| HUMAN001 | HUMAN | needs-primitive | DIGEST,TABLE | crunk.lock acks + screen sources | `crates/crunk-rules/src/rules/human001.rs` | find s: screen where s.needs_review and not (ack exists and ack.digest == digest(s) and trusted); staleness by digest |
| HUMAN002 | HUMAN | expressible-today | TABLE | crunk.lock review records | `crates/crunk-rules/src/rules/human002.rs` | find r: reviews where r.status == rejected and r.standing |
| I18N001 | I18N | needs-primitive | NUM,TEXT | copy content files (keys + max_chars) | `crates/crunk-rules/src/rules/i18n001.rs` | find k: copy_key where len(k.text) <= k.max_chars and ceil(len(k.text)*1.x) > k.max_chars; needs string length and arithmetic |
| I18N002 | I18N | expressible-today | TABLE | stylesheets + content locale | `crates/crunk-rules/src/rules/i18n002.rs` | find d: declaration where d.property in vocab(physical_dirs) and some l: content.locale where l is rtl |
| INV001 | INV | expressible-today | - | invariants dir + directives | `crates/frob-obligations/src/inv.rs` | find f: file where f.path matches invariants/*.md and no d: directive frob:invariant where d.arg0 == slug(f) |
| INV002 | INV | expressible-today | - | source import edges + config toml | `crates/frob-obligations/src/inv.rs` | already written in GRL spec section 12; find row: config.invariants.forbid_imports; find i: import where ... |
| LADDER001 | LADDER | inherently-procedural | STAGE,DIFF | adoption config + base ref + runs grimble check | `crates/frob-check/src/ladder.rs` | re-evaluates level predicates by running other pipelines and compares base ref level |
| LARGE001 | LARGE | needs-primitive | NUM | source AST spans | `crates/grimble-arch/src/large.rs` | find f: function where f.end_line - f.line > knob large_lines; needs span line-length field |
| LAYER001 | LAYER | expressible-today | - | css declarations + config toml | `crates/crunk-rules/src/rules/layer001.rs` | already GRL at packs/crunk-core/rules/LAYER001.grl |
| LAYOUT001 | LAYOUT | inherently-procedural | SOLVE | solved scene rects | `crates/crunk-rules/src/rules/layout001.rs` | child rect within parent rect after crunk-layout solve; layout solver |
| LAYOUT002 | LAYOUT | inherently-procedural | SOLVE | solved scene rects | `crates/crunk-rules/src/rules/layout002.rs` | pairwise sibling rect overlap after solve; layout solver |
| LAYOUT003 | LAYOUT | inherently-procedural | SOLVE | solved scene rects | `crates/crunk-rules/src/rules/layout003.rs` | node rect past 1280x800 viewport after solve; layout solver |
| LAYOUT004 | LAYOUT | inherently-procedural | SOLVE | solved scene rects | `crates/crunk-rules/src/rules/layout004.rs` | text and targets inside safe_area inset after solve; layout solver |
| LAYOUT005 | LAYOUT | inherently-procedural | SOLVE,NUM | solved scene rects | `crates/crunk-rules/src/rules/layout005.rs` | interactive target rect smaller than minimum after solve; layout solver |
| LOG001 | LOG | expressible-today | - | source AST | `crates/grimble-check/src/log/mod.rs` | find c: call where c.callee resolves to vocab(output_atoms) and not c in unit under config logging layer |
| LOG002 | LOG | needs-primitive | TABLE | source AST + manifests | `crates/grimble-check/src/log/mod.rs` | some direct output exists and no d in manifest.dependencies where d.name in vocab(logging_crates); needs manifest dependency relation |
| MDL000 | MDL | inherently-procedural | STAGE | grmb source text | `crates/grimble-model/src/lex.rs` | lexical and syntax errors stamped by the model parser |
| MDL001 | MDL | expressible-today | TABLE | grmb model entities | `crates/grimble-model/src/check.rs` | find e: model.entities where count(o: model.entities where o.full == e.full) > 1 |
| MDL002 | MDL | needs-primitive | FS | grmb includes + file walk | `crates/grimble-model/src/model.rs` | find i: include where no f: file matches glob(i.path) resolved from including file or escapes repo |
| MDL003 | MDL | needs-primitive | GRAPHCYCLE | grmb include graph | `crates/grimble-model/src/model.rs` | find f: model.file where f reaches f via includes (cycle detection) |
| MDL004 | MDL | needs-primitive | DIGEST,TABLE | grmb pack pins + packs dir + lock | `crates/grimble-model/src/check.rs` | find p: model.pack_refs where not enabled or p.version/digest != packs lock entry |
| MDL005 | MDL | needs-primitive | FS | grmb selectors + file walk | `crates/grimble-model/src/check.rs` | find s: model.selectors where no f: file where f.path matches s.globs |
| MDL006 | MDL | expressible-today | TABLE | grmb model references | `crates/grimble-model/src/check.rs` | find r: model.refs where no e: model.entities where r resolves to e and e.kind ok |
| MDL007 | MDL | inherently-procedural | STAGE | grmb version header | `crates/grimble-model/src/parse.rs` | version header/major compatibility judged while parsing; stamped by parse stage |
| MDL008 | MDL | expressible-today | TABLE | grmb model entities | `crates/grimble-model/src/check.rs` | find e: model.entities where required field absent or scalar clause count > 1 (unverified: may be parse-time) |
| MDL009 | MDL | inherently-procedural | STAGE,NUM | grmb source values | `crates/grimble-model/src/parse.rs` | typed value parsing (units, quantities) fails in parser |
| MDL010 | MDL | needs-primitive | NEW:GLOBALG | grmb selectors | `crates/grimble-model/src/check.rs` | find s: model.selectors where not satisfiable(s.expr); needs selector satisfiability decision |
| MDL011 | MDL | expressible-today | TABLE | grmb module/part-of decls | `crates/grimble-model/src/check.rs` | find p: part_of where p.name != root.module; or count of roots per module name > 1 |
| MDL012 | MDL | inherently-procedural | STAGE | grmb source spellings | `crates/grimble-model/src/parse.rs` | deprecated spelling accepted by parser and stamped as warning there; renamed_from refs partly a table join |
| MDL013 | MDL | inherently-procedural | STAGE | grmb exception clause | `crates/grimble-model/src/directive.rs` | malformed exception clause is a parse error |
| MDL014 | MDL | inherently-procedural | STAGE | grmb V-model build | `crates/grimble-model/src/check.rs` | V-model construction error raised while building the model |
| MDL015 | MDL | needs-primitive | DERIVE | grmb scopes + references | `crates/grimble-model/src/check.rs` | find r: model.refs where resolves_inner(r) and also resolves_outer(r) at outer level; scope-chain resolution |
| MDL016 | MDL | expressible-today | TABLE | grmb atoms + registry + packs | `crates/grimble-model/src/check.rs` | find a: model.atoms where not a.name in vocab(atoms) and not in enabled pack atoms |
| MDL017 | MDL | expressible-today | TABLE | grmb list clauses | `crates/grimble-model/src/check.rs` | find c: clause where count(d: clause where d.entity==c.entity and d.content==c.content) > 1 |
| MDL019 | MDL | needs-primitive | PATHRE,FS | grmb include graph + file walk | `crates/grimble-model/src/check.rs` | find f: grmb file where no root reaches f via includes |
| MDL020 | MDL | expressible-today | FS | grmb includes | `crates/grimble-model/src/model.rs` | find i: include where resolve(i.path, i.file) is above i.file dir and not i.outside |
| MDL021 | MDL | expressible-today | FS,TABLE | grmb roots + file walk | `crates/grimble-model/src/check.rs` | no r: model.roots, or find r: model.roots where not r is a .grmb file of the walk |
| MDL022 | MDL | expressible-today | TABLE | grmb plan outcomes + match arms | `crates/grimble-model/src/plan_check.rs` | find m: match where some v: variant of m.element where no arm covers v |
| MDL023 | MDL | expressible-today | TABLE | grmb plan outcomes | `crates/grimble-model/src/plan_check.rs` | find v: error variant collected by -!> where not handled and not in fails_with |
| MDL024 | MDL | expressible-today | TABLE | grmb plan chains | `crates/grimble-model/src/plan_check.rs` | find h: hop where h.kind == ok_hop and h.prev can fail, or err_hop and prev cannot succeed |
| MDL025 | MDL | expressible-today | TABLE | grmb plan arms | `crates/grimble-model/src/plan_check.rs` | find a: arm where no outcome matched, or other arm b with equal specificity matching same outcome |
| MDL026 | MDL | needs-primitive | GRAPHCYCLE,PATHRE | grmb scenario chains + includes | `crates/grimble-model/src/plan_check.rs` | chain reaches no end terminal; include cycle; scenario without main chain |
| MDL027 | MDL | needs-primitive | PATHRE | grmb scenario chains | `crates/grimble-model/src/plan_check.rs` | find r: retry where max invalid or target not a step on r path; path-position relation |
| MDL028 | MDL | expressible-today | TABLE | grmb plan arms | `crates/grimble-model/src/plan_check.rs` | find a: arm where a is wildcard and match element outcome set is closed |
| MDL029 | MDL | expressible-today | TABLE | grmb scenario chains | `crates/grimble-model/src/plan_check.rs` | find s: scenario where s.first_step.owner is system |
| MDL030 | MDL | needs-primitive | GRAPHCYCLE | grmb goal variants | `crates/grimble-model/src/plan_check.rs` | find v: goal_variant where v reaches v via requires |
| MDL031 | MDL | expressible-today | TABLE | grmb planning items | `crates/grimble-model/src/plan_check.rs` | find i: planning_item where outside system or reserved name or unknown kind or dangling reference |
| MDL032 | MDL | expressible-today | TABLE | grmb plan arms | `crates/grimble-model/src/plan_check.rs` | find m: match where unknown arm is the only arm, or some known variant has no arm |
| MDL033 | MDL | expressible-today | TABLE | grmb plan arms | `crates/grimble-model/src/plan_check.rs` | find m: match over open set where no arm is unknown or wildcard |
| MDL034 | MDL | expressible-today | TABLE | grmb one_of groups | `crates/grimble-model/src/plan_check.rs` | find g: one_of exclusive where count(v: alt in g where v.name == w.name) > 1 (duplicate alternative) |
| MDL035 | MDL | needs-primitive | FS | grmb verified_by planned + file walk | `crates/grimble-model/src/check.rs` | find s: planned_selector where some f: file matches s; needs selector expansion over walk |
| ORG001 | ORG | expressible-today | TABLE | css files + config toml [org] | `crates/crunk-rules/src/rules/org001.rs` | find f: file where f is css and not f.bucket in config.org.buckets (uses .bucket field) |
| ORG002 | ORG | expressible-today | - | css + config toml | `crates/crunk-rules/src/rules/org002.rs` | already GRL at packs/crunk-core/rules/ORG002.grl |
| ORG003 | ORG | expressible-today | - | css + config toml | `crates/crunk-rules/src/rules/org003.rs` | find c: class_selector where c.file.bucket == components and not c.name startswith c.file.component |
| ORG004 | ORG | expressible-today | - | css + config toml | `crates/crunk-rules/src/rules/org004.rs` | find p: custom_property where p.file.path != config.tokens.file |
| ORG005 | ORG | expressible-today | - | css files | `crates/crunk-rules/src/rules/org005.rs` | find f: file where f is css and f has attr file.outside_css_root |
| ORG006 | ORG | inherently-procedural | STAGE | crunk ingest read/parse results | `crates/crunk-rules/src/rules/org006.rs` | finding stamped by ingest stage when a source file fails to read or parse |
| PACK001 | PACK | needs-primitive | DIGEST,TABLE | packs dir + lock file | `crates/grimble-capabilities/src/pack_rules/mod.rs` | find p: enabled_pack where p.digest != lock[p.name].digest |
| PACK002 | PACK | expressible-today | TABLE | pack manifests + atom registry | `crates/grimble-capabilities/src/pack_rules/mod.rs` | find a: pack.atoms where not a.name in vocab(atoms) |
| PACK003 | PACK | inherently-procedural | TOOL,STAGE | pack detector probe | `crates/grimble-capabilities/src/pack_rules/mod.rs` | detector availability probed at load time by the pack loader |
| PACK004 | PACK | expressible-today | TABLE | pack manifests | `crates/gob-packs/src/error.rs` | find p: pack where count(q: pack where q.name == p.name) > 1; family owner likewise |
| PACK005 | PACK | inherently-procedural | STAGE | pack manifest files | `crates/gob-packs/src/error.rs` | manifest parse error raised by pack loader |
| PACK006 | PACK | inherently-procedural | STAGE,FS | enabled packs on disk | `crates/grimble-capabilities/src/pack_rules/mod.rs` | pack load failure raised by loader (IO, version) |
| PACK007 | PACK | expressible-today | TABLE | pack manifests + infer rule registry | `crates/grimble-capabilities/src/pack_rules/mod.rs` | find r: pack.infer_rules where not r.name in vocab(infer_rules) |
| PACK008 | PACK | expressible-today | TABLE | pack manifests + config overrides | `crates/grimble-capabilities/src/pack_rules/mod.rs` | find o: config.override where o.value == pack row value |
| PAIR001 | PAIR | needs-primitive | NEW:DATAFLOW | React effect and Unity lifecycle ASTs | `crates/grimble-lints/src/pair_pass.rs` | find a: acquire where no r: release on teardown path of a.owner; needs teardown-path and handle-flow relation |
| PARSE001 | PARSE | inherently-procedural | STAGE | directive comments | `crates/gob-directives/src/rules.rs` | directive lexer/parser error stamped by directive parser |
| PARSE002 | PARSE | inherently-procedural | STAGE | directive scan mode | `crates/gob-directives/src/rules.rs` | stamped when a directive was found by fallback text scan; a property of the scanner not the source |
| PATH001 | PATH | expressible-today | - | source AST literals | `crates/grimble-lints/src/path/literal.rs` | find l: literal where l.value ~ absolute-path regex and not l inside test |
| PATH002 | PATH | needs-primitive | NEW:DATAFLOW | source AST + flow | `crates/grimble-lints/src/path/flow.rs` | path value converted to string then split/joined with literal separator; needs value-flow relation |
| PATH003 | PATH | needs-primitive | NEW:DATAFLOW | source AST + flow | `crates/grimble-lints/src/path/flow.rs` | path value interpolated into one command-line string; needs value-flow to a spawn call |
| PERF001 | PERF | inherently-procedural | STAGE,TIME | check run timings | `crates/gob-check/src/pipeline.rs` | measures wall time of the check run itself against [perf] budget |
| PLAN001 | PLAN | expressible-today | TABLE | grmb plan graph | `crates/grimble-bind/src/plan.rs` | find g: goal where g is leaf and no s: scenario where s realizes g |
| PLAN002 | PLAN | expressible-today | TABLE | grmb plan graph | `crates/grimble-bind/src/plan.rs` | find s: scenario, g: goal where s realizes g and some c: goal where c child of g |
| PLAN003 | PLAN | expressible-today | TABLE | grmb plan graph | `crates/grimble-bind/src/plan.rs` | find st: step where some s: scenario uses st and no i: impl where i.step == st |
| PLAN004 | PLAN | expressible-today | TABLE | grmb plan graph | `crates/grimble-bind/src/plan.rs` | find i: impl or page where not i has realization clause |
| PLAN005 | PLAN | needs-primitive | DERIVE,TABLE | grmb plan graph + evidence results | `crates/grimble-bind/src/plan.rs` | find n: plan_node where not some e: evidence where e counts and resolves; needs evidence-counting relation |
| PLAN006 | PLAN | needs-primitive | DERIVE,TABLE | grmb plan graph + collected error facts | `crates/grimble-bind/src/plan.rs` | find p: collected_error_pair where no verified_by covers p; pairs derived from code error facts |
| PLAN007 | PLAN | needs-primitive | DERIVE,TABLE | grmb plan graph + channel table + triggers | `crates/grimble-bind/src/plan.rs` | find i: impl where realization kinds not in channels(owner kind); system triggers derived recursively |
| PLAN008 | PLAN | needs-primitive | PATHRE,TABLE | grmb page graph | `crates/grimble-bind/src/plan.rs` | find p: page where not some e: entry_page where e reaches p via navigates |
| PLAN009 | PLAN | expressible-today | TABLE | grmb plan + ownership | `crates/grimble-bind/src/plan.rs` | find i: impl, u: unit where i realized by u and u owned by node != i.node |
| PLAN010 | PLAN | expressible-today | TABLE | grmb plan graph | `crates/grimble-bind/src/plan.rs` | find s: scenario where no g realized by s and no t: scenario includes s |
| PLAN012 | PLAN | expressible-today | TABLE | grmb plan arms | `crates/grimble-model/src/plan_check.rs` | find a: arm where a.outcome != ok and a body is only end ok |
| PLAN013 | PLAN | expressible-today | TABLE | grmb plan graph | `crates/grimble-model/src/plan_check.rs` | find i: impl for * where no s: scenario uses i.step |
| PLAN014 | PLAN | expressible-today | TABLE | grmb plan graph | `crates/grimble-model/src/plan_check.rs` | find st: step where no scenario uses st; or refinement/one_of with count(alt) == 1 |
| PLAN015 | PLAN | expressible-today | TABLE | grmb scenario tails | `crates/grimble-model/src/plan_check.rs` | find s: scenario tail where s is sorry hole |
| PLAN016 | PLAN | expressible-today | TABLE | grmb retry + steps | `crates/grimble-model/src/plan_check.rs` | find r: retry, st: step where r.target == st and not st is idempotent |
| PLAN018 | PLAN | expressible-today | TABLE | grmb one_of + scenarios | `crates/grimble-model/src/plan_check.rs` | find o: one_of where no alt a in o with some scenario realizing a |
| PLAN020 | PLAN | expressible-today | TABLE | grmb scenario arms + goal variants | `crates/grimble-model/src/plan_check.rs` | find a: arm where a.name is sibling variant of the goal variant its scenario realizes |
| PLAN027 | PLAN | expressible-today | TABLE | grmb plan graph | `crates/grimble-model/src/plan_check.rs` | find s: scenario where s realizes some n: non_goal of its system |
| PLAN041 | PLAN | expressible-today | TABLE | grmb outcome maps | `crates/grimble-model/src/plan_check.rs` | find v: failure variant of step where no map source reaches v |
| PLAN042 | PLAN | expressible-today | TABLE | grmb outcome maps | `crates/grimble-model/src/plan_check.rs` | find m: outcome_map where m.target not in step.declared_variants |
| PLAN044 | PLAN | expressible-today | TABLE | grmb outcome maps | `crates/grimble-model/src/plan_check.rs` | find m: outcome_map where m.set is open and no source is wildcard |
| PLAN071 | PLAN | needs-primitive | PATHRE,TABLE | grmb plan graph | `crates/grimble-bind/src/plan/v3.rs` | find a: actor, s: step where a triggers scenario that reaches s via includes and a never uses s |
| PLAN072 | PLAN | needs-primitive | PATHRE,DERIVE | grmb scenario paths + evidence | `crates/grimble-bind/src/plan/v3.rs` | enumerate scenario paths that write terminal evidence and check each has own evidence |
| PLAN073 | PLAN | expressible-today | TABLE | grmb never/survives refs | `crates/grimble-bind/src/plan/v3.rs` | find r: never_uses_ref where no e: entity where r resolves to e |
| PLAN074 | PLAN | expressible-today | TABLE | grmb impl + actor channels | `crates/grimble-bind/src/plan/v3.rs` | find i: impl where i.kind not in channels of owner actor of i.step |
| PM001 | PM | expressible-today | TABLE | ticket ledger milestones | `crates/frob-pm/src/eval/milestone.rs` | find m: milestone where m.goal is empty or m.exit_criteria is empty |
| PM002 | PM | needs-primitive | DERIVE,TABLE | ticket ledger | `crates/frob-pm/src/eval/milestone.rs` | milestone with no epics, or done member epic with open descendant (transitive parent closure) |
| PM003 | PM | needs-primitive | TEXT,TABLE | ticket ledger story fields | `crates/frob-pm/src/legacy/story.rs` | find t: story where as_a/i_want/so_that missing or word_count < 3; needs word count |
| PM004 | PM | needs-primitive | TEXT,TABLE | ticket ledger story fields | `crates/frob-pm/src/legacy/story.rs` | find t: story where normalize(so_that) restates i_want; text similarity |
| PM005 | PM | expressible-today | TABLE | ticket ledger acceptance criteria | `crates/frob-pm/src/legacy/story.rs` | find t: story where no criteria or some c where not c ~ /Given.*When.*Then/ and not explicit free-form |
| PM006 | PM | expressible-today | TABLE | ticket ledger + config toml [pm] | `crates/frob-pm/src/legacy/story.rs` | find t: story where t.points > config.pm.max_story_points |
| PM007 | PM | expressible-today | TABLE | ticket ledger | `crates/frob-pm/src/legacy/story.rs` | find t: task where t.user_visible and no t.parent story and no t.no_story_reason |
| PM008 | PM | needs-primitive | TIME,TABLE | ticket ledger events | `crates/frob-pm/src/legacy/aging.rs` | find t: ticket where today - t.entered_category_at > config.pm.max_age_days[t.category] |
| PM009 | PM | expressible-today | TABLE | ticket ledger | `crates/frob-pm/src/legacy/aging.rs` | find t: ticket where t.category == todo and not t is epic and t.points is empty |
| PM010 | PM | needs-primitive | AGG,NUM,TABLE | ticket ledger cycles + delivery history | `crates/frob-pm/src/legacy/cycle_plan.rs` | find c: cycle where sum(t.points for t in c.members) > capacity(c); needs sum and capacity derivation |
| PM011 | PM | expressible-today | TABLE | ticket ledger cycles | `crates/frob-pm/src/legacy/cycle_plan.rs` | find c: cycle where c.state in (open, planned) and c.goal is empty |
| PM012 | PM | needs-primitive | DERIVE,TABLE | ticket ledger | `crates/frob-pm/src/legacy/cycle_plan.rs` | find t: member of active cycle where not_started and ready_failures(t) non-empty; needs shared ready predicate (def) |
| PM013 | PM | needs-primitive | AGG,TABLE | ticket ledger + lease store | `crates/frob-pm/src/eval/wip.rs` | count in-progress tickets with live lease excluding expedite lane versus limit; grouped counts |
| PM031 | PM | needs-primitive | TEXT,TABLE | ticket ledger + ticket body markdown | `crates/frob-pm/src/legacy/good_first.rs` | find t: ticket labelled good-first where points too high or no scope or no G/W/T or no Start here heading |
| PM032 | PM | needs-primitive | AGG,DERIVE,TABLE | ticket ledger | `crates/frob-pm/src/legacy/pm032.rs` | count(t: doable ticket labelled good-first) < config.tickets.good_first_min; doable is a derived predicate |
| PM033 | PM | needs-primitive | AGG,DERIVE,TABLE | ticket ledger + lease | `crates/frob-pm/src/eval/replenish.rs` | count(t: doable ticket) < config.pm.ready_min; doable is a derived predicate |
| PM034 | PM | needs-primitive | PATHRE,TABLE | ticket ledger epic tree + milestones | `crates/frob-pm/src/eval/membership.rs` | find t: ticket where claims milestone m and not t reaches a member epic of m via parent |
| PM036 | PM | needs-primitive | TIME,TABLE | ticket ledger cycles | `crates/frob-pm/src/eval/cycle.rs` | find c: cycle where c.state == active and c.end_date < today and not closed |
| PM037 | PM | expressible-today | TABLE | ledger implements links + model obligations | `crates/frob-pm/src/eval/design.rs` | find o: model.obligations where no t: ticket live where t implements o |
| PM038 | PM | expressible-today | TABLE | ledger implements links + model status | `crates/frob-pm/src/rules/pm038.rs` | find t: ticket done, e: entity where t implements e and e.status == status_hi |
| PM039 | PM | needs-primitive | DIFF,TABLE | ticket ledger + landed git diff + design bindings | `crates/frob-pm/src/rules/pm039.rs` | find t: done ticket where no p in diff.changed(t) matches identities bound to what t implements |
| PROC001 | PROC | expressible-today | - | source AST | `crates/gob-check/src/repo.rs` | find c: call where c.callee in vocab(spawn_apis) and not c.file.path matches config.spawners |
| PROC002 | PROC | expressible-today | - | source AST | `crates/gob-check/src/repo.rs` | find c: call where c.callee in vocab(print_macros) and not c.file.path matches config.presenters |
| RADIUS001 | RADIUS | needs-primitive | NUM | css declarations + config scales | `crates/crunk-rules/src/rules/radius001.rs` | find d: declaration where d.property in vocab(radius_props) and normalize(d.value) not in config.scales.radii; unit conversion |
| READ001 | READ | inherently-procedural | STAGE,FS | walk read errors | `crates/gob-check/src/pipeline.rs` | stamped by the pipeline when a walked file could not be read |
| REF001 | REF | expressible-today | TABLE | ticket ledger + source directives | `crates/frob-check/src/filecheck.rs` | find d: directive "ticket" where no t: ledger.tickets where t.id == d.arg |
| REL001 | REL | expressible-today | TABLE | git tags + release cut records | `crates/frob-release/src/rules/rel001.rs` | find t: git.tags where t matches "v*" and no c: release.cuts where c.tag == t.name and c.sha == t.sha |
| REL002 | REL | expressible-today | TABLE | Cargo.toml / pyproject versions | `crates/frob-release/src/rules/rel002.rs` | find k: key(path="/package/version") where k.value != release.workspace_version |
| REL003 | REL | expressible-today | TABLE,FS | changelog fragment files + ticket ledger | `crates/frob-release/src/rules/rel003.rs` | find t: checked.tickets where no f: file where f.path matches "changelog.d/**" and f.name == t.id (validation part unverified) |
| REL004 | REL | expressible-today | TABLE | hand-written docs text | `crates/frob-release/src/rel004.rs` | find l: file where l is markdown and l.text ~ /frob \d+\.\d+\.\d+(?! <!-- version: (current |
| RES001 | RES | expressible-today | TABLE | source AST | `crates/grimble-lints/src/res.rs` | find a: call where a.callee in vocab(acquire) and no r: call in unit a.unit where r.callee == res.pairs.release(a.callee) |
| RESP001 | RESP | inherently-procedural | SOLVE | design scene files + layout solve | `crates/crunk-layout/src/findings.rs` | find s: scene where s.root.width > breakpoint width: needs the crunk-layout solver output at every breakpoint |
| SCENE001 | SCENE | expressible-today | - | design scene files (HTML dialect) | `crates/crunk-scene/src/scene001.rs` | find d: declaration in scene where d.property not in config.scene.supported_props |
| SCENE002 | SCENE | expressible-today | - | design scene files | `crates/crunk-scene/src/lib.rs` | find e: element in scene where not e has attribute(name="data-id") or some o: element where o before e and o.data_id == e.data_id |
| SCENE003 | SCENE | expressible-today | - | design scene files | `crates/crunk-rules/src/rules/scene003.rs` | find e: element in scene where not e.tag in config.scene.tags and not e.tag ~ /^[A-Z]/ |
| SCENE004 | SCENE | expressible-today | - | design scene stylesheets | `crates/crunk-rules/src/rules/scene004.rs` | find a: at_rule in scene where a.name != "media" |
| SCENE005 | SCENE | inherently-procedural | STAGE,AGG | design scene files (loader) | `crates/crunk-ingest/src/scene/docs.rs` | unloadable document is a parse/load failure stamped by the ingest stage; duplicate scene names alone would be a group-by |
| SCENE006 | SCENE | expressible-today | - | design scene files | `crates/crunk-rules/src/rules/scene006.rs` | find e: element in scene where e has attribute(name="data-copy") and e.text == "" |
| SCOPE001 | SCOPE | expressible-today | - | diff + lease + config | `crates/frob-lease/src/rules/scope001.rs` | find p: diff.changed where not p matches lease.globs and not p matches config.lease.shared_files (spec 12) |
| SIB001 | SIB | inherently-procedural | STAGE,TOOL | sibling process output (check --json) | `crates/frob-check/src/sibling/mod.rs` | spawns grimble/crunk as a process and judges exit, timeout and JSON validity: not a query |
| SIZE001 | SIZE | needs-primitive | NUM | CSS declarations + config scales | `crates/crunk-rules/src/rules/size001.rs` | find d: declaration where d.property in size props and not d.value.px in config.scales.sizes (needs rem/em to px conversion) |
| SLOP001 | SLOP | needs-primitive | NUM | CSS palette + colour literals | `crates/crunk-rules/src/rules/slop001.rs` | find c: literal where deltaE_ok(c, tailwind purple stops) < 2 (needs OKLab distance) |
| SLOP003 | SLOP | expressible-today | - | CSS declarations + config decisions | `crates/crunk-rules/src/rules/slop003.rs` | find d: declaration where d.value ~ /gradient/ and count(g: declaration where g.value ~ /gradient/ and g before d) >= 3 and not config.decisions.gradients |
| SLOP004 | SLOP | needs-primitive | NUM | CSS box-shadow declarations | `crates/crunk-rules/src/rules/slop004.rs` | find d: declaration(property="box-shadow") with 2+ layers of saturated colour and blur >= 15px (colour saturation and length parse) |
| SLOP010 | SLOP | expressible-today | - | CSS/JSX font-family literals + config decisions | `crates/crunk-rules/src/rules/slop010.rs` | find d: declaration(property="font-family") where d.value ~ /^\s*(Inter |
| SLOP011 | SLOP | expressible-today | - | CSS declarations + @font-face | `crates/crunk-rules/src/rules/slop011.rs` | find d: declaration(property="font-family") where no a: at_rule(name="font-face") where a has declaration(font-family == d.first_family) |
| SLOP014 | SLOP | needs-primitive | TEXT | JSX/HTML elements | `crates/crunk-rules/src/rules/slop014.rs` | count(e: element where e marked uppercase/eyebrow and words(e.text) <= 4 and e before h1/h2 adjoining) >= 3 (needs word count) |
| SLOP020 | SLOP | inherently-procedural | SOLVE,DIGEST | design scene files + layout solve | `crates/crunk-rules/src/slop_layout.rs` | sibling cards compared by structure fingerprint and solved size from the layout solver |
| SLOP021 | SLOP | expressible-today | - | design scene files (T1 view) | `crates/crunk-rules/src/slop_layout.rs` | find c: element is card where c inside card inside card; or count(cards) * 2 > count(children of section) (card heuristic unverified) |
| SLOP022 | SLOP | needs-primitive | AGG,NUM | CSS declarations (border-radius) | `crates/crunk-rules/src/rules/slop022.rs` | group radius literals by value, count >= 3 of one value or share >= 16px over 60 percent |
| SLOP026 | SLOP | inherently-procedural | SOLVE | scene files + text layout solve | `crates/crunk-rules/src/slop_layout.rs` | line count of running text comes from the layout solve (160 char fallback only) |
| SLOP027 | SLOP | needs-primitive | DIGEST,AGG | design scene files | `crates/crunk-rules/src/slop_layout.rs` | four consecutive sections with equal layout fingerprint: fingerprint equality over a run of siblings |
| SLOP028 | SLOP | needs-primitive | AGG,NUM | scene files + CSS spacing declarations | `crates/crunk-rules/src/slop_layout.rs` | four consecutive sections with equal padding, or one value on over 80 percent of spacing declarations (share of a group) |
| SLOP029 | SLOP | inherently-procedural | SOLVE | scene files + layout solve | `crates/crunk-rules/src/slop_layout.rs` | ratio of solved section heights over four consecutive sections |
| SLOP040 | SLOP | expressible-today | - | JSX text + CSS content strings | `crates/crunk-rules/src/rules/slop040.rs` | find e: element(li |
| SLOP060 | SLOP | needs-primitive | TEXT,NUM | JSX literal text + SLOP060.toml lexicon | `crates/crunk-rules/src/rules/slop060.rs` | hits of lexicon words >= 3 and hits per 100 words >= 3 (needs word count and ratio) |
| SPACE001 | SPACE | needs-primitive | NUM | CSS declarations + config scales | `crates/crunk-rules/src/rules/space001.rs` | find d: declaration where d.property in spacing props and not d.value.px in config.scales.spacing (unit conversion) |
| SPEC001 | SPEC | inherently-procedural | STAGE | component/screen/flow/content toml files | `crates/crunk-rules/src/rules/spec001.rs` | a design file that fails to read or parse is a loader failure, not a query |
| STATE001 | STATE | expressible-today | - | design/screens toml files | `crates/crunk-rules/src/rules/state001.rs` | find s: key(path="/screen") where s.kind == "interactive" and some st in required states where no key states/st |
| STATE002 | STATE | expressible-today | - | design/screens toml files | `crates/crunk-rules/src/rules/state002.rs` | same shape as STATE001 with kind data_bound and states loading, empty, error, partial |
| STATE003 | STATE | expressible-today | - | design/screens toml files | `crates/crunk-rules/src/rules/state003.rs` | same shape as STATE001 with kind form and states error, success, validation |
| STATE004 | STATE | expressible-today | TABLE | screen spec + render ledger (gallery manifest) | `crates/crunk-rules/src/render_ledger.rs` | find c: screen.state_platform_cells where no r: render_ledger where r.cell == c |
| STATE005 | STATE | needs-primitive | TABLE,NUM | render ledger pixel-diff ppm | `crates/crunk-rules/src/render_ledger.rs` | find d: render_ledger.diffs where d.diff_ppm < config.state.min_ppm (diff is pre-measured side data; unverified threshold source) |
| STATE006 | STATE | expressible-today | - | design/screens toml files | `crates/crunk-rules/src/rules/state006.rs` | same shape as STATE001 with kind game and states menu-default, pause, disconnect, low-hull, death |
| STATE007 | STATE | needs-primitive | DIGEST,TABLE | screen toml files | `crates/crunk-rules/src/rules/state007.rs` | find s: screen where s.status in (ready, completed) and s.content_hash != hash(s.content) |
| SYS001 | SYS | expressible-today | - | model graph + walk | `crates/grimble-bind/src/eval.rs` | find a: artifact where not (some u: unit inside a and some n: node where u owned by n) (spec 12; emitted by bind stage today) |
| SYS002 | SYS | needs-primitive | AGG,DERIVE | model graph (owns selectors, specificity) | `crates/grimble-bind/src/eval.rs` | count of owners tied at the maximal specificity vector > 1 (needs specificity ordering and per-identity argmax) |
| SYS003 | SYS | inherently-procedural | STAGE | model bindings (resolution + conflict) | `crates/grimble-bind/src/eval.rs` | several heterogeneous conflict and unresolved-operand kinds emitted by the bind resolver |
| SYS004 | SYS | expressible-today | - | model selectors + walk | `crates/grimble-bind/src/eval.rs` | find s: model.selectors where no a: artifact where a.path matches s.selector |
| SYS005 | SYS | expressible-today | - | model graph + symbols | `crates/grimble-bind/src/eval.rs` | find u: unit where u is public and u.path matches model.selectors and no n: node where u owned by n |
| SYS007 | SYS | needs-primitive | DIGEST,TABLE | grimble.lock acks + body hashes | `crates/grimble-bind/src/drift.rs` | find a: lock.acks where a.body_hash != hash(identity a body) |
| SYS008 | SYS | needs-primitive | DIGEST,TABLE,AGG | grimble.lock acks + body hashes | `crates/grimble-bind/src/drift.rs` | ack whose identity is gone and some unit has the same body hash under a new name |
| SYS010 | SYS | expressible-today | TABLE | model claims + test index | `crates/grimble-bind/src/eval.rs` | find c: model.claims where some e: c.evidence where not e is test |
| SYS011 | SYS | expressible-today | TABLE | model artifact refs | `crates/grimble-bind/src/eval.rs` | find r: model.refs where no a: artifact where a resolves r.target |
| SYS012 | SYS | expressible-today | - | model excuse and grant cells | `crates/grimble-bind/src/caps.rs` | find e: excuse where some g: grant where g is may and overlaps(e, g) |
| SYS013 | SYS | expressible-today | TABLE | import/call edges + model flows | `crates/grimble-bind/src/edges.rs` | find c: call/import where c owned by n1 and target owned by n2 and n1 != n2 and no f: model.flows where f.from == n1 and f.to == n2 |
| SYS014 | SYS | expressible-today | TABLE | crossing edges + flow surfaces | `crates/grimble-bind/src/eval.rs` | find c: crossing edge where target not in surface of its flow (model.flows.surface) |
| SYS015 | SYS | expressible-today | TABLE | plan steps (model) + flows | `crates/grimble-model/src/plan_check.rs` | find s: model.steps where s.next.node != s.node and no flow between them (needs ordered next column) |
| SYS016 | SYS | expressible-today | TABLE | model flows + step uses/hops | `crates/grimble-model/src/plan_check.rs` | find f: model.flows where no h: model.hops where h.flow == f.name |
| SYS017 | SYS | expressible-today | - | model hops + flows | `crates/grimble-model/src/plan_check.rs` | find h: model.hops where h.flow == "" and count(f: model.flows where f carries h.data) > 1 |
| TEST001 | TEST | expressible-today | - | frob:tests directives + symbol graph | `crates/frob-tests/src/rules/test001.rs` | find d: directive "tests" where no u: unit where u.name == d.arg |
| TEST002 | TEST | inherently-procedural | DIFF,DIGEST | heavy-profile.toml + .frob/telemetry.jsonl | `crates/frob-tests/src/heavy.rs` | committed profile compared with the deterministic fold (max per command key) of telemetry rows |
| TESTQ001 | TESTQ | expressible-today | - | source AST (tests) | `crates/grimble-lints/src/testq.rs` | find t: test where no a: call where a inside t or t reaches a via calls within 2 and a.callee in vocab(assert) |
| TESTQ002 | TESTQ | expressible-today | - | source AST (tests) | `crates/grimble-lints/src/testq.rs` | find c: call inside test where c.callee in vocab(sleep, clock, random) and no pin in test or hook |
| TESTQ003 | TESTQ | expressible-today | - | source AST (tests) | `crates/grimble-lints/src/testq.rs` | find b: (branch or loop) inside test; off unless knob enable |
| TICK001 | TICK | inherently-procedural | DIFF,DERIVE | ticket ledger events + ticket.md | `crates/frob-ledger/src/rules/tick001.rs` | fold of the event log compared with the frontmatter: replay algorithm |
| TICK002 | TICK | expressible-today | TABLE | ledger at base ref + directives + commit trailers | `crates/frob-ledger/src/rules/tick002.rs` | find d: directive/trailer "ticket" where no t: ledger.base.tickets where t.id == d.arg |
| TICK003 | TICK | expressible-today | TABLE | ticket ledger links | `crates/frob-ledger/src/rules/tick003.rs` | find l: ledger.links where no t: ledger.tickets where t.id == l.target |
| TICK004 | TICK | expressible-today | - | ledger files text | `crates/frob-ledger/src/rules/tick004.rs` | find f: ledger.files where f.text ~ /(\/home\/\w+\/ |
| TICK005 | TICK | expressible-today | - | ledger files + changelog fragments + privacy config | `crates/frob-ledger/src/rules/tick005.rs` | find f: ledger.files where f.text ~ config.privacy.forbidden_terms |
| TICK006 | TICK | expressible-today | TABLE,TEXT | hand-written md text + ledger tip paths | `crates/frob-obligations/src/tick_paths.rs` | find l: link where l.target.path in ledger.branch_paths |
| TICK007 | TICK | inherently-procedural | DIFF | git history of ledger branch | `crates/frob-ledger/src/legacy.rs` | re-run the pure reindex of the parent tree and compare to the commit tree |
| TICK008 | TICK | needs-primitive | DIFF,TABLE | git history of ledger branch (renames, trailers) | `crates/frob-ledger/src/legacy.rs` | find c: ledger.commits where not c.trailer.reindex and some change in c.changes where change.kind in (rename, delete, modify-event) |
| TICK009 | TICK | expressible-today | TABLE | ledger tip file tree | `crates/frob-ledger/src/legacy.rs` | find t: ledger.tickets where t.path != t.expected_path (expected path is host-computed data) |
| TICK010 | TICK | needs-primitive | DIGEST,TABLE | ticket branch .github tree | `crates/frob-check/src/product.rs` | find f: ledger.tree(".github/**") where f.hash != hash(generated nudge workflow) |
| TICK011 | TICK | inherently-procedural | TOOL | GitHub hosting API | `crates/frob-check/src/ledger_protection.rs` | network call to branch-protection API with token; result mapped to finding |
| TIME001 | TIME | needs-primitive | NEW:DATAFLOW | source AST + clock vocab | `crates/grimble-lints/src/time.rs` | find c: call where c.callee in vocab(local_now) and value of c flows to store/send (needs value flow) |
| TIME002 | TIME | needs-primitive | NEW:DATAFLOW | source AST + clock vocab | `crates/grimble-lints/src/time.rs` | binary op or compare whose operands have naive vs aware datetime type (needs expression typing/flow) |
| TODO001 | todo | expressible-today | - | source comments | `crates/frob-obligations/src/legacy.rs` | find c: comment where c.text matches the bare to-do marker words and no frob todo directive owns the line |
| TODO002 | todo | expressible-today | TABLE | frob:todo directives + ticket ledger | `crates/frob-obligations/src/rules/todo002.rs` | find d: directive "todo" where some t: ledger.tickets where t.id == d.arg and t.status in (done, dropped) |
| TOKEN002 | TOKEN | inherently-procedural | STAGE | design/tokens toml files | `crates/crunk-rules/src/token_files.rs` | compile failure of the token dialect (bad TOML, malformed path/value, duplicate name) is a parser error |
| TOKEN003 | TOKEN | needs-primitive | DERIVE,GRAPHCYCLE | design/tokens toml files | `crates/crunk-rules/src/rules/token003.rs` | alias target missing, or alias chain loops back (cycle over alias edges) |
| TOKEN004 | TOKEN | expressible-today | TABLE,AGG | token files + stylesheets var() uses + scene docs | `crates/crunk-rules/src/rules/token004.rs` | find t: tokens where no u: declaration where u.value ~ var(--t.name) and no a: tokens where a.alias == t.name |
| TOKEN005 | TOKEN | expressible-today | TABLE | token files | `crates/crunk-rules/src/rules/token005.rs` | find t: tokens where not t.path is kebab or t.prefix != tier(t) or (t.tier == component and t.alias.tier == primitive) |
| TOKEN006 | TOKEN | needs-primitive | AGG | token files (modes) | `crates/crunk-rules/src/rules/token006.rs` | find t: tokens where modes(t) is a strict subset of modes(file): set difference per token |
| TOKEN007 | TOKEN | expressible-today | TABLE | token files + stylesheets | `crates/crunk-rules/src/rules/token007.rs` | find d: declaration where d.value uses var(--t) and t.scopes nonempty and d.property.scope not in t.scopes |
| TOKEN008 | TOKEN | needs-primitive | NUM,AGG | token files + config lint tolerance | `crates/crunk-rules/src/rules/token008.rs` | pair of tokens with colour distance <= config.lint.color_tolerance or identical dimension/duration (pairwise, aliases skipped) |
| TOKEN009 | TOKEN | expressible-today | TABLE | token files + stylesheets | `crates/crunk-rules/src/rules/token009.rs` | find u: var use or alias where u.target.deprecated |
| TOKEN010 | TOKEN | needs-primitive | NUM | token files + config tokens | `crates/crunk-rules/src/rules/token010.rs` | find t: tokens(kind=duration) where ms(t.value) > config.tokens.max_duration_ms (unit conversion) |
| TOKENS001 | TOKENS | inherently-procedural | DIFF,DIGEST | generated token files vs spec render | `crates/crunk-rules/src/rules/tokens001.rs` | re-render CSS/Tailwind/JSON from the spec and compare bytes or parsed form with disk |
| TOOL001 | TOOL | inherently-procedural | STAGE,TOOL | configured [[check.tool]] process runs | `crates/gob-check/src/rules.rs` | process exit code, timeout or spawn failure of an external tool stage |
| TOOL002 | TOOL | inherently-procedural | STAGE,TOOL | external tool findings + rule-id map | `crates/gob-check/src/tool_parse.rs` | a bound tool's parsed output with no mapped frob rule id |
| TW001 | TW | inherently-procedural | TOOL,NUM | source class names + Tailwind runtime compile | `crates/crunk-rules/src/rules/tw001.rs` | judged on CSS that the project's Tailwind (node runtime) compiles per utility |
| TW002 | TW | needs-primitive | TABLE | Tailwind theme + token export + sheets | `crates/crunk-rules/src/rules/tw002.rs` | find e: tailwind.theme where e.value ~ var(--x) and no t: tokens where t.name == x (theme read by tool/static reader; unverified) |
| TW003 | TW | inherently-procedural | TOOL | source class names + Tailwind runtime compile | `crates/crunk-rules/src/rules/tw003.rs` | needs the compiled CSS facts to know whether a theme colour can take alpha |
| TW004 | TW | inherently-procedural | TOOL | source class names + Tailwind runtime compile | `crates/crunk-rules/src/rules/tw004.rs` | needs Tailwind's resolved theme to tell a default colour from a project colour |
| TW005 | TW | inherently-procedural | TOOL | source class names + Tailwind runtime compile | `crates/crunk-rules/src/rules/tw005.rs` | needs Tailwind's resolved theme to tell a default scale from a declared scale |
| TYPE001 | TYPE | needs-primitive | NUM | CSS declarations + config type ramp | `crates/crunk-rules/src/rules/type001.rs` | find d: declaration(property="font-size") where not d.value.px in config.scales.type_ramp (unit conversion) |
| TYPE002 | TYPE | expressible-today | - | CSS declarations + config stacks | `crates/crunk-rules/src/rules/type002.rs` | find d: declaration(property="font-family") where not d.value in config.typography.stacks (prefix match, case-folded) |
| TYPE003 | TYPE | expressible-today | - | CSS declarations + config weights | `crates/crunk-rules/src/rules/type003.rs` | find d: declaration(property="font-weight") where not d.value in config.typography.weights |
| TYPING004 | TYPING | needs-primitive | NEW:DATAFLOW | TS/TSX source AST | `crates/grimble-lints/src/cast.rs` | find a: as-expr where a.operand is json()/JSON.parse or bound name from one that no validator call receives (needs binding flow) |
| UNIT001 | UNIT | expressible-today | TABLE | model quantities + closed unit table | `crates/grimble-model/src/quantity_check.rs` | find q: model.quantities where q.unit not in units.symbols |
| UNIT002 | UNIT | needs-primitive | NUM | model quantities + clause/metric dimensions | `crates/grimble-model/src/quantity_check.rs` | find q: model.quantities where dim(q.unit) != required dim of its clause (needs dimension algebra) |
| UNIT003 | UNIT | expressible-today | TABLE | model clause values | `crates/grimble-model/src/quantity_check.rs` | find v: model.values where v.expects == quantity and v is number |
| UNIT004 | UNIT | inherently-procedural | NUM,STAGE | model quantity literals | `crates/grimble-model/src/check.rs` | exact rational arithmetic overflow check emitted by the model checker |
| UNIT005 | UNIT | inherently-procedural | STAGE | model quantity syntax | `crates/grimble-model/src/check.rs` | surface-syntax check on how a compound unit is written (bracket form), checker stage |
| UNIT006 | UNIT | expressible-today | TABLE | model values (date vs duration positions) | `crates/grimble-model/src/check.rs` | find v: model.values where v.kind == date and v.expects == duration or the reverse |
| UNIT007 | UNIT | expressible-today | TABLE | model bounds + metric registry | `crates/grimble-model/src/plan_check/goal_bound.rs` | find b: model.bounds where no m: model.metrics where m.name == b.metric |
| UNIT008 | UNIT | needs-primitive | AGG | model unit alias declarations | `crates/grimble-model/src/unit_alias.rs` | find a: model.aliases where a.name in units.symbols or declared twice or never resolves (duplicate detection by group) |
| UNITY001 | UNITY | needs-primitive | FS | tracked files and folders under Assets/ and Packages/ | `crates/frob-obligations/src/rules/unity001.rs` | find p: tracked path (file or dir) under Assets/ where no m: file where m.path == p + ".meta" (folders need a directory kind) |
| UNITY002 | UNITY | needs-primitive | FS | tracked .meta files | `crates/frob-obligations/src/rules/unity002.rs` | find m: file matches "**/*.meta" where the stem path (file or dir) is not tracked |
| UNITY003 | UNITY | expressible-today | - | tracked .meta yaml files | `crates/frob-obligations/src/rules/unity003.rs` | find m: key(path="/guid") where some o: key(path="/guid") where o.value == m.value and o.file != m.file |
| UNITY004 | UNITY | expressible-today | - | C# source + unity vocab | `crates/frob-obligations/src/rules/unity004.rs` | find f: field where no a: assignment references f and not f has attr "SerializeField" and not engine-serialized |
| UNITY201 | UNITY | expressible-today | - | C# source AST | `crates/grimble-lints/src/unity_hot.rs` | find c: call where c.callee in vocab(lookup) and some m: method where m.name in vocab(hot) and m reaches c.unit via calls |
| UNITY202 | UNITY | expressible-today | - | C# source AST | `crates/grimble-lints/src/unity_hot.rs` | find c: (instantiates) where type in vocab(alloc) and a hot method reaches c.unit via calls |
| UNITY301 | UNITY | expressible-today | - | C# source + ProjectSettings.asset | `crates/grimble-lints/src/unity_input.rs` | find c: reference to Input where key(/activeInputHandler) == InputSystem and c not under dead #if (preprocessor skipping unverified) |
| UNITY302 | UNITY | expressible-today | - | C# source AST | `crates/grimble-lints/src/unity_physics.rs` | find c: call where c.callee in vocab(force) and some m: method where m.name in (Update, LateUpdate) and m reaches c.unit via calls |
| UX001 | UX | expressible-today | TABLE | design/ia/sitemap.toml + screens | `crates/crunk-check/src/design_cycle.rs` | find r: key in sitemap routes where no s: screen where s.route == r.name |
| UX002 | UX | expressible-today | - | design/flows/*.flow.toml | `crates/crunk-check/src/design_cycle.rs` | find s: flow.states where s.name not in (done, end, ...) and no e: flow.edges where e.from == s.name |
| UX003 | UX | needs-primitive | DERIVE | design/flows/*.flow.toml | `crates/crunk-check/src/design_cycle.rs` | find s: flow.states where first_state does not reach s over flow.edges (closure over user edge relation, not a code verb) |
| UX004 | UX | needs-primitive | NUM,TABLE | flow files + duration tokens + config | `crates/crunk-check/src/design_cycle.rs` | find m: flow.motions where m is literal or ms(token) > bound or no reduced-motion twin (needs duration conversion) |
| UX005 | UX | expressible-today | - | QA artifact files + screens | `crates/crunk-check/src/design_cycle.rs` | find q: qa.records where q.result == fail or q.owner == "" or q.evidence == "" ; no q for a screen via no |
| UX006 | UX | expressible-today | - | flow files | `crates/crunk-check/src/design_cycle.rs` | find s: flow.states where s.fallible and no e: flow.edges where e.from == s and e.to.kind == error |
| UX007 | UX | expressible-today | - | flow files | `crates/crunk-check/src/design_cycle.rs` | find s: flow.states where s.kind == decision and some b: s.branches where no e: flow.edges where e.from == s and e.branch == b |
| UX008 | UX | expressible-today | - | research notes + persona/journey files | `crates/crunk-check/src/research_pack.rs` | find p: persona where p.research == [] or some r: p.research where no n: research.notes where n.id == r |
| UX009 | UX | needs-primitive | TIME | research notes dates + run clock | `crates/crunk-check/src/research_pack.rs` | find n: research.notes where today - n.date > STALE_DAYS (needs a date type and clock) |
| UX010 | UX | expressible-today | - | flow steps + metrics + config phase | `crates/crunk-check/src/research_pack.rs` | find s: flow.steps where config.phase == live and no m: metrics where m.step == s.id and m.event != "" |
| UX011 | UX | expressible-today | - | experiment files + metrics + config phase | `crates/crunk-check/src/research_pack.rs` | find x: experiments where config.phase == live and no m: metrics where m.id == x.guardrail |
| UX012 | UX | needs-primitive | TIME | experiment files + run clock | `crates/crunk-check/src/research_pack.rs` | find x: experiments where today - x.started > config.max_age_days (date arithmetic) |
| VET001 | VET | needs-primitive | DIFF,TABLE | Cargo.lock base vs head + vet allowlist | `crates/grimble-vet/src/rules/vet001.rs` | find p: lock.added where p.direct and no a: config.vet.allow where a.name == p.name (needs lock delta) |
| VET002 | VET | needs-primitive | TABLE,NUM | Cargo.lock + RustSec advisory snapshot | `crates/grimble-vet/src/rules/vet002.rs` | find p: lock.packages where some a: advisories where a.name == p.name and semver(p.version) in a.affected (semver ranges) |
| VET003 | VET | needs-primitive | DIFF,TABLE | Cargo.lock base vs head + vet allowlist | `crates/grimble-vet/src/rules/vet003.rs` | find p: lock.added where not p.direct and no a: config.vet.allow where a.name == p.name |
| VET004 | VET | expressible-today | TABLE | Cargo.lock | `crates/grimble-vet/src/rules/vet004.rs` | find p: lock.packages where some o: lock.packages where o.name == p.name and o.version != p.version |
| VET005 | VET | expressible-today | TABLE | Cargo.lock + registry metadata + config policy | `crates/grimble-vet/src/rules/vet005.rs` | find p: lock.packages where meta(p).licence == "" or meta(p).licence not in config.vet.licences |
| VET006 | VET | expressible-today | TABLE | Cargo.lock + registry metadata file | `crates/grimble-vet/src/rules/vet006.rs` | find p: lock.packages where meta(p).yanked |
| VET007 | VET | needs-primitive | TIME,TABLE | Cargo.lock + registry metadata + clock | `crates/grimble-vet/src/rules/vet007.rs` | find p: lock.packages where today - meta(p).last_release > config.vet.horizon |
| VET008 | VET | needs-primitive | NEW:EDITDIST | Cargo.lock names + built-in popular list | `crates/grimble-vet/src/typosquat.rs` | find p: lock.packages where some n: popular where edit_distance(p.name, n) == 1 and p.name != n |
| VIS001 | VIS | expressible-today | - | symbol graph + calls | `crates/grimble-arch/src/rules/vis001.rs` | find f: function where f is public and no c: call where c resolves to f and c.package != f.package |
| VMOD001 | VMOD | expressible-today | TABLE | vmodel requirement/design artifact links | `crates/grimble-bind/src/vmodel_status.rs` | find r: model.requirements where no a: model.designs where a satisfies r |
| VMOD002 | VMOD | expressible-today | TABLE | vmodel design artifacts | `crates/grimble-model/src/kernel.rs` | find a: model.designs where no r: model.requirements where a satisfies r |
| VMOD014 | VMOD | expressible-today | TABLE | model verified_by clauses + test index | `crates/grimble-bind/src/plan.rs` | find v: model.verified_by where not v.unit is test |
| VMOD018 | VMOD | expressible-today | - | model verified_by clauses + call graph | `crates/grimble-bind/src/plan.rs` | find v: model.verified_by where no u: v.impl.units where v.test reaches u via calls |
| VMOD021 | VMOD | needs-primitive | AGG | model obligations + evidence kinds | `crates/grimble-bind/src/double_outage.rs` | find o: model.obligations where o.critical and count_distinct(e.kind for e in o.evidence) < 2 |
| WAIVE001 | WAIVE | expressible-today | - | source comments | `crates/crunk-rules/src/rules/waive001.rs` | find c: comment where c.text ~ /crunk:waive \w+/ and not c.text ~ /reason="[^"]+"/ |
| WORK001 | WORK | expressible-today | TABLE | markdown work-plan pages + tracked files | `crates/grimble-model/src/check.rs` | find p: plan.items where p.status == built and some d: p.deliverables where no a: artifact where a.path matches d |
| WORK002 | WORK | expressible-today | TABLE | markdown work-plan pages + tracked files | `crates/grimble-model/src/check.rs` | find p: plan.items where p.status == planned and no d: p.deliverables where no a: artifact where a.path matches d |
| WORK004 | WORK | expressible-today | TABLE | work-plan pages | `crates/grimble-model/src/work_plan.rs` | find i: plan.items where some o: plan.items where o != i and o.delivers == i.delivers |

## Unsure families reported by the classifiers

- COMP, CONTENT, CRAFT, EXPORT, A11Y001/002 (crunk design rules), FLOW/CLAIM, CI012, CI016, EXPORT002/003, COH002, BP001.
- PLAN005-007, PLAN071-072 (evidence derivation, trigger analysis); GX014 (constant tracing); LOG/PATH/PAIR (language-adapter dataflow, `NEW:DATAFLOW` is a guess); MDL008/012/014 (parse-time versus model-check time); PM004; HUMAN001; FLOW016; GX002/003.
- TW (Tailwind node runtime); SLOP020/021/026-029 (layout solve); STATE005; SYS002/003/010-014 (stage-emitted); SYS015-017, UNIT001-008, VMOD, WORK (classified from checker layout); TICK007-010; UX state-graph rules; SCENE rules; UNITY301.
