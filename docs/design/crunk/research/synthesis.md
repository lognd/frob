# crunk synthesis: vision, rule catalogue, architecture, work breakdown, risks

> **Status:** draft | **Owner:** crunk | **Decisions:** none | **Audience:** contributor

Research synthesis (2026-12-22; reconciled against run files, see section 6). Thresholds and statistics are proposals; verify each at its primary source before it ships in a rule. Raw run notes live in the same folder.

Inputs: crunk-run1.md (AI tells, vetted designers), crunk-run2.md (thin territory), crunk-run3.md (structure, a11y, charm), crunk-tools.md (tooling), docs/design/crunk/crunk.md, existing crunk-rules pages, pm-and-releases.md. Source ids are written `r1:`, `r2:`, `r3:` plus the run's own proposed id. Repo untouched.

---

## 1. VISION

**Thesis.** A design tool for agents must make the sound thing cheap and the generic thing visible, and must never pretend taste is a theorem. crunk therefore has four layers, each with a different contract.

1. **Floor** (gated, never relaxed by any profile). Objective, standard-backed harm: accessibility (WCAG 2.2 AA, including vestibular and cognitive criteria), contrast, state coverage, broken links, security/consent/trust/legal facts, asset integrity. Evidence grade A or B only. A floor rule that cannot run at the current tier reports `not_run`, never clean.
2. **Craft** (default-on; error in beta/live; waivable inline with a reason, waivers are reportable events). Mechanism-backed practice: token coverage, motion tokens, form labelling, tabular numerals, state slots, drift budgets.
3. **Positive requirements** (presence checks only). A profile may declare a signature, a charm moment, an illustration system, a voice; crunk checks that the declaration exists and is referenced, never that it is good.
4. **Taste prompts** (advisory, T4, never a gate). Slop signatures, sameness, ornament, rhythm. Output is a review packet an agent or human reads.

**Gated vs advised.** Gate = layer 1, plus craft errors in beta/live. Advise = taste, carbon, perf-lab numbers, Lighthouse, APCA (advisory `contrast_model`). Promotion is earned, not asserted: taste -> advisory -> craft error -> floor, each step requires an eval-corpus result (seeded-defect recall, known-good false-positive rate) and evidence grade >= B for anything that can fail a build (META001).

**Charm and uniqueness are produced, not merely permitted.** Banning tells only moves probability mass to the next default (r1 F1.17), so crunk does three constructive things: (a) positive requirements in `profiles.toml` (signature, charm moment, illustration system, voice) that make absence visible; (b) tone tags on copy keys so voice is a structured input the agent must populate; (c) a generator-side supply: `crunk guidelines`, `crunk next` and the MCP `guidelines` resource hand the agent specific moves (empty-state slots, delight surfaces, motion personality tokens) before it writes, and the VLM review packet asks rubric questions about distinctiveness after. Ban lists and Baseline status are versioned, dated data, not code.

**Contradictions resolved.**
- Evidence grades: three schemes (r1 S/M/O, r2 P/S/O/U, r3 A-D) are unified on **A** normative standard or spec, **B** measured/vendor-research with method stated, **C** reasoned practitioner mechanism, **D** opinion, unverified, or snippet only. Anything D is taste at most. Anything below B cannot be error or gate.
- ORG007 menu-count cap (r1) rejected: r2 F2.24 shows Hick's law misapplied. Replaced by no numeric cap; existing ORG rules stay.
- SLOP035 sameness score dropped: duplicates SLOP027-029; SLOP031 grid-all-equal merged into GRID001.
- COLOR003/004 (banding, P3) downgraded to taste: grade D, invented thresholds. r3 GRID thresholds (F3.15, D) taste only.
- r1 F1.34 confirm-password: unverified, dropped. SEC/DEP statistics (r2): grade O/U, so messages carry mechanism only and rules sit in the supply pack at advisory until a source is verified (META003).
- Carbon: advisory unless a profile declares a budget. Lighthouse perf: never a gate.
- Duplicate ids merged: STATE008 + TOUCH003 (hover-only reveal); MOTION003 + VEST001 + SDA001 (reduced motion/autoplay); STATE009 + DELIGHT001 (empty-state slots); COG004 into FORM003/STATE; PLAT002 = r2 baseline fallback; THEME001 = r2 light-dark/color-scheme; I18N005 merged into existing I18N002; ICON001 + ASSET003 + CRAFT014 -> one ICON001; TYPE006 + TABLE002 + NUM001 -> TYPE006; TOKEN011/012/013 + MOTION004/005 -> one motion-token family (TOKEN011-013).
- Id scheme: new ids continue existing numbering per family; families new to crunk (FORM, MOTION, VEST, COG, TOUCH, LINK, DEP, SEC, DRIFT, DELIGHT, META...) start at 001. r3's A11Y numbers are re-based after r1's A11Y003-011 and r2's A11Y012-015.

**crunk deliberately will not:** call an LLM itself (the review packet is read by the calling agent); output one a11y score; print statistics in messages; gate on opinion, awards, trend lists or Lighthouse perf; let a profile relax the floor; offer an `ack` MCP tool (humans only); fetch the network in any gated check (T5 is opt-in advisory, and anything needed for CI runs offline from pinned artifacts); treat Figma/Penpot as source of truth (interop only); ship pixel-diff SaaS (Chromatic/Percy/Argos skipped).

---

## 2. RULE CATALOGUE (new ids)

Legend. Tier T0 static, T1 solve, T2 render, T3 live, T4 human, T5 networked (new, advisory only). Class G gate, C craft (error in beta/live), A advisory, T taste. NR = never relaxed by a profile. Grade per section 1. "Beside" = existing rule extended or adjacent.

### A11Y (floor)
| id | statement | tier | class | checker | grade | sources | beside | NR |
|---|---|---|---|---|---|---|---|---|
| A11Y003 | Interactive target at least 24x24 CSS px or spacing exemption | T1 | G | taffy box sizes plus spacing exemption | A | r1 A11Y003, r3 TOUCH001 | A11Y001 | NR |
| A11Y004 | Focused element not fully obscured by sticky/fixed layers | T3 | G | Playwright focus walk, bbox overlap | A | r1 A11Y004 | STATE001 | NR |
| A11Y005 | Icon-only or unlabeled control has an accessible name | T0 | G | AST/DOM name computation | A | r1 A11Y005 | A11Y001 | NR |
| A11Y006 | Dragging and gesture actions have a single-pointer alternative | T0 | G | handler scan, pair with click/button | A | r1 A11Y006, r3 GEST001 | none | NR |
| A11Y007 | Document and language-switched spans declare `lang` | T0 | G | attribute check; CJK `lang` nuance | A | r1 A11Y007, r3 I18N007 | I18N001 | NR |
| A11Y008 | Consistent help/navigation order across screens | T0 | A | flow graph compare | B | r2 A11Y013 | flows | no |
| A11Y009 | Redundant entry avoided in multi-step forms | T0 | C | flow field repeat | A | r2 A11Y014 | FORM | no |
| A11Y010 | Accessible authentication: no cognitive-test-only login | T0 | G | form shape check | A | r2 A11Y015 | FORM | NR |
| VEST001 | Autoplay, parallax, large-scale motion honour reduced-motion; no flashing above threshold [VERIFY: section 6] | T0/T3 | G | CSS media-query scan; T3 confirms | A | r3 VEST001-002, r1 MOTION003, r2 SDA001 | STATE005 | NR |
| COG001 | Plain-language copy slots: error, confirm and destructive text states cause and next step [VERIFY: section 6] | T0 | C | copy-key tone tag plus pattern | B | r3 COG001-003 | CONTENT001-007 | no |
| CVD001 | State never conveyed by colour alone; checked under CVD simulation [VERIFY: section 6] | T2 | G | render plus CVD matrix oracle | A | r2 CVD001 | STATE005 | NR |
| CONTRAST003 | `contrast_model` selectable (WCAG 2.2 ratio gate; APCA advisory) | T0 | G/A | ratio gate unchanged; APCA advisory | A/C | tools verdict | CONTRAST001-002 | gate NR |

### STATE, FORM, MOTION, PLAT
| id | statement | tier | class | checker | grade | sources | beside | NR |
|---|---|---|---|---|---|---|---|---|
| STATE008 | No hover-only reveal of essential action; touch has a path | T0 | G | CSS `:hover` reveal without focus/touch path | B | r1 STATE008, r3 TOUCH003 | STATE001 | NR |
| STATE009 | Every list/collection has designed empty, loading, error slots (delight copy allowed in slot) [VERIFY: section 6] | T0 | C | scene slot presence | B | r1 STATE009, r3 DELIGHT001 | STATE001-007 | no |
| STATE010 | Async mutation declares pending and failure states [VERIFY: section 6] | T0 | C | handler/flow scan | B | r1 STATE010 | STATE | no |
| STATE011 | Optimistic update declares rollback | T0 | A | flow scan | C | r2 STATE011 | STATE010 | no |
| FORM001 | Every input has a programmatic label, not placeholder-only | T0 | G | DOM label graph | A | r1 FORM001 | A11Y001 | NR |
| FORM002 | Input type, autocomplete and inputmode match field purpose | T0 | C | attribute lookup table | A | r1 FORM002 | FORM001 | no |
| FORM003 | Inline error names field and fix, linked via aria-describedby; no silent disable [VERIFY: section 6] | T0 | C | DOM link check | A | r1 FORM003, r3 COG004 | COG001 | no |
| FORM004 | Checkout or signup has a guest/low-friction path | T0 | A | flow check | D | r2 FORM004 | flows | no |
| MOTION001 | Every animation/transition has a reduced-motion branch [VERIFY: section 6] | T0 | G | CSS/JS scan | A | r1 MOTION001 | VEST001 | NR |
| MOTION002 | Durations and easings come from motion tokens [VERIFY: section 6] | T0 | C | literal vs token | C | r1 MOTION002, TOKEN011, r2 MOTION005 | CRAFT012 | no |
| MOTION003 | Exit shorter than enter; no linear easing on layout motion [VERIFY: section 6] | T0 | T | token value compare | D | r2 MOTION004-005 | MOTION002 | no |
| PLAT001 | Use platform primitives (dialog, details, popover) before custom widgets | T0 | C | element scan | B | r1 PLAT001 | COMP | no |
| PLAT002 | Baseline-status-driven fallback: feature newer than profile baseline needs fallback | T0 + data | C | Baseline data file vs CSS/JS features | B | r3 PLAT002, r2 | none | no |
| THEME001 | `color-scheme` and `light-dark()` declared; both themes pass floor | T0/T2 | C | CSS scan; render per theme | B | r1 THEME001, r2 | COLOR001 | no |
| TOUCH002 | Spacing between adjacent targets; thumb-zone placement of primary action on mobile [VERIFY: section 6] | T1 | A | taffy | C | r3 TOUCH002 | A11Y003 | no |

### TOKEN, TYPE, LAYOUT, RESP, GRID, COLOR, ICON
| id | statement | tier | class | checker | grade | sources | beside | NR |
|---|---|---|---|---|---|---|---|---|
| TOKEN011 | Motion tokens (duration, easing) defined | T0 | C | token tree | C | r1 TOKEN011 | TOKEN002-010 | no |
| TOKEN012 | Elevation scale tokens defined and used [VERIFY: section 6] | T0 | C | token tree | C | r3 ELEV001-002 | TOKEN011 | no |
| TOKEN013 | Tint/neutral tokens derived, not ad hoc (TINT001) [VERIFY: section 6] | T0 | A | derivation check | C | r3 TOKEN013, TINT001 | COLOR | profile-relaxable |
| TYPE004 | Measure 45-90ch for body text [VERIFY: section 6] | T1 | C | parley line length | B | r1 TYPE004 | TYPE001-003 | no |
| TYPE005 | Line-height and heading scale stay in token ratio band [VERIFY: section 6] | T0 | A | token compare | C | r1 TYPE005 | TYPE001 | no |
| TYPE006 | Numeric columns and figures use tabular numerals and right align | T0 | C | `font-variant-numeric` plus table scan | B | r1 TYPE006, r3 TABLE002, NUM001 | TYPE | no |
| FONT001 | Font fallback metrics adjusted (size-adjust, Capsize/fontaine) to limit CLS [VERIFY: section 6] | T0 | C | `@font-face` scan | B | r3 FONT001-004 | fonts.toml | FONT003 relaxable |
| TABLE001 | Data tables have header scope, caption; responsive strategy declared [VERIFY: section 6] | T0 | G | DOM check | A | r3 TABLE001, TABLE004 | A11Y | NR |
| VIZ001 | Charts have text alternative, not colour alone, direct labels [VERIFY: section 6] | T0/T2 | C | scene check | B | r3 VIZ001-003 | CVD001 | no |
| LAYOUT006 | No horizontal scroll at 320 CSS px (reflow) | T1 | G | taffy at 320 | A | r1 LAYOUT006 | RESP001 | NR |
| RESP002 | Container queries or fluid sizing instead of per-breakpoint duplication [VERIFY: section 6] | T0 | A | CSS scan | C | r1 RESP002 | RESP001 | no |
| GRID001 | Equal-card grid monotony: grid of identical tiles without hierarchy (merges SLOP031) [VERIFY: section 6] | T1 | T | tile similarity | D | r3 GRID001-002, r1 SLOP031 | SLOP | profile-relaxable |
| ICON001 | Icons come from one family; each has a gloss/label; no emoji as icons [VERIFY: section 6] | T0 | C | asset scan | B | r1 ICON001, r3 ASSET003, r2 CRAFT014 | ASSET | no |
| COLOR005 | Accent/neutral ratio and hue count within profile [VERIFY: section 6] | T1 | A | palette stats | C | r3 COLOR005 | SLOP001 | profile-relaxable |
| COLOR006 | Banding/gamut notes | T2 | T | none until method verified | D | r3 COLOR003-004 | none | no |

### SLOP, CONTENT, DELIGHT (craft and taste)
| id | statement | tier | class | checker | grade | sources | beside | NR |
|---|---|---|---|---|---|---|---|---|
| SLOP030 | Gradient-hero plus three-card plus testimonial template signature | T1 | T | scene pattern | C | r1 SLOP030 | SLOP026-029 | profile-relaxable |
| SLOP032 | Decorative glow/blur stacks and default shadow tells [VERIFY: section 6] | T0 | T | CSS value scan | C | r1 SLOP032 | SLOP003 | profile-relaxable |
| SLOP033 | Stock-AI copy tells ("elevate", "seamless") [VERIFY: section 6] | T0 | A | word list as versioned data | C | r1 SLOP033 | CONTENT | data-expiring |
| SLOP034 | Default-font-default-radius-default-blue sameness vs the project's declared signature [VERIFY: section 6] | T1 | T | token compare to profile signature | C | r1 SLOP034 | RADIUS001 | profile-relaxable |
| CONTENT008 | Headings are specific, not generic ("Features", "Welcome") [VERIFY: section 6] | T0 | A | list | C | r1 CONTENT008 | CONTENT001-007 | no |
| CONTENT009 | Buttons use verb plus object [VERIFY: section 6] | T0 | A | pattern | C | r1 CONTENT009 | CONTENT | no |
| CONTENT010 | Tone tags present on every copy key [VERIFY: section 6] | T0 | C | key metadata | C | r3 S10 | CRAFT013 | no |
| CONTENT011 | Social proof and statistics are sourced or marked placeholder; no fake-proof [VERIFY: section 6] | T0 | G | pattern plus source slot | B | r1 CONTENT011, r2 TRUST001 | CONTENT | NR (TRUST) |
| CONTENT012 | Long copy has heading rhythm | T0 | T | text scan | D | r2 CONTENT012 | none | no |
| CONTENT013 | Dates, currency and numbers use typed formatting, not strings | T0 | C | type check; Intl | B | r2 CONTENT013, I18N | I18N | no |
| DELIGHT002 | Charm moment declared and referenced (positive requirement) [VERIFY: section 6] | T0 | A | presence | C | r3 DELIGHT002-003, S8 | profiles.toml | profile-relaxable |
| DELIGHT003 | Illustration system and signature declared [VERIFY: section 6] | T0 | A | presence | C | r3 S8 | DELIGHT002 | profile-relaxable |

### LINK, DRIFT, PERF, SEO, EXPORT, MAIL, PRINT, I18N
| id | statement | tier | class | checker | grade | sources | beside | NR |
|---|---|---|---|---|---|---|---|---|
| LINK001 | Internal links and anchors resolve to a screen/fragment | T0 | G | graph | A | r2 LINK001 | flows | NR |
| LINK002 | Link text is distinct and purposeful; external links marked [VERIFY: section 6] | T0 | C | text scan | B | r2 LINK002 | A11Y | no |
| LINK003 | Redirect/canonical chain sanity (offline map) [VERIFY: section 6] | T0 | A | graph | C | r2 LINK003 | SEO | no |
| DRIFT001 | Component usage drift from source: scene diverges from component definition beyond budget [VERIFY: section 6] | T0 | C | diff metrics | C | r2 DRIFT001-002 | COMP | budget relaxable |
| DRIFT003 | Token drift in code vs `design/` (ingest) [VERIFY: section 6] | T0 | C | crunk-ingest | B | r3 DRIFT003-004 | CRAFT012 | budget relaxable |
| PERF001 | Image dimensions, lazy-load and format hints present | T0 | C | attribute scan | B | r1 PERF001-003 | EXPORT | no |
| SEO001 | Title, description, single h1, canonical (extends crunk-web SEO) | T0 | A | existing GRL pack | B | r1 SEO001-005 | web pack | no |
| MAIL001 | Email: table layout, inline CSS, 600px, dark-mode hints | T0 | C | export scan | B | r3 MAIL001-003 | EXPORT | no |
| PRINT001 | Print stylesheet: hide chrome, show URLs, page breaks | T0 | A | CSS scan | C | r3 PRINT001-003 | EXPORT | no |
| I18N003 | Text expansion headroom (30%) in fixed-width components | T1 | C | taffy pseudo-loc | B | r2 I18N003 | I18N001 | no |
| I18N004 | Plural/ICU message forms for counted nouns | T0 | C | key scan | A | r2 I18N004-006 | CONTENT | no |
| I18N002+ | RTL logical properties (extends existing I18N002; r3 I18N005 merged in) | T0 | G | existing | A | r3 I18N005 | I18N002 | NR |
| I18N005 | CJK/language-specific typography and `lang` fonts | T0 | A | font stack scan | C | r2 I18N007 | A11Y007 | no |
| ASSET001 | Asset license/provenance recorded; ASSET002 missing-file integrity [VERIFY: section 6] | T0 | G | manifest check | A | r3 ASSET001-002 | EXPORT | NR |

### SUPPLY pack (crunk-supply; `crunk check --pack supply`; T0 offline, T5 networked)
| id | statement | tier | class | checker | grade | sources | NR |
|---|---|---|---|---|---|---|---|
| DEP001 | Lockfile present; no floating versions [VERIFY: section 6] | T0 | G | manifest | A | r2 DEP001 | no |
| DEP002 | Advisory DB match (pinned offline snapshot) [VERIFY: section 6] | T0/T5 | A | snapshot lookup; T5 refresh | C | r2 DEP002 | no |
| DEP003 | Dependency freshness/abandonment | T5 | A | registry metadata | D | r2 DEP003 | no |
| SEC001 | CSP and security headers declared in deploy config [VERIFY: section 6] | T0 | G | config scan | A | r2 SEC001 | NR |
| SEC002 | No secrets/keys in design files or exports [VERIFY: section 6] | T0 | G | pattern | A | r2 SEC002 | NR |
| SEC003 | External scripts use SRI [VERIFY: section 6] | T0 | G | attribute | A | r2 SEC003 | NR |
| SEC004 | Form posts use HTTPS and CSRF indication [VERIFY: section 6] | T0 | A | scan | C | r2 SEC004 | no |
| THIRD001 | Third-party embeds inventoried with purpose [VERIFY: section 6] | T0 | C | scan | B | r2 THIRD001 | no |
| CONSENT001 | Cookie/tracker consent gate precedes tracking scripts | T0 | G | script order | A | r2 CONSENT001-002 | NR |
| TRUST001 | Trust claims (badges, "secure") backed by evidence file [VERIFY: section 6] | T0 | G | pairs CONTENT011 | B | r2 TRUST001 | NR |
| LEGAL001 | Privacy/terms/accessibility statement links present; HUMAN items for sign-off | T0/T4 | G | link plus HUMAN | B | r3 LEGAL001 | NR |
| CARBON001 | Page weight/carbon budget (only when profile declares one) | T2 | A | measured bytes | C | r2 CARBON001 | no |

### META
| id | statement | tier | class | checker |
|---|---|---|---|---|
| META001 | Every rule declares evidence grade, tier, relaxable, fp_budget, data_files; grade < B cannot be error or gate | T0 | G (build of crunk itself) | rule-metadata lint in crunk-rules tests |
| META002 | Waivers listed as events; floor rules cannot be waived inline | T0 | G | extends WAIVE001 |
| META003 | Messages carry mechanism and an explain link, never statistics | T0 | G (crunk tests) | message lint |

Totals: about 85 ids in the catalogue (including 4 meta/merge notes); about 22 are gates, about 60 craft/advisory/taste.

**Never relaxed by any profile (set NR):** A11Y (including VEST and COG gating criteria), CONTRAST gate, STATE gates, LINK, SEC, CONSENT, TRUST, LEGAL, ASSET001-002, FORM001, MOTION001, TABLE001, LAYOUT006, I18N002. **Relaxable by profile:** SLOP, GRID, GEST thresholds, TINT, FONT003, DELIGHT, DRIFT budgets, COLOR005 ratios.

---

## 3. ARCHITECTURE

Dependency order, bottom up.

1. **crunk-rules (existing).** Rule pages `.md` (mdtest header) plus `.rs`. New: rule metadata struct (evidence, tier, relaxable, fp_budget, data_files), `relaxable=false` floor enforced in `phase_profile.rs`/profile resolution, new families registered in `family.rs`. Phase profiles: new families join structure group (FORM, LINK, TOUCH, STATE) or beta group (SLOP, DELIGHT, DRIFT, PERF, MOTION taste) per cost; live-only families stay METRIC/EXPERIMENT. Depends on nothing new.
2. **Versioned data files** (`data/*.toml` generalising crunk-spec `SLOP060.toml`): fields `retrieved`, `source`, `schema`, `expires`, `sha256`. Loader in crunk-rules; stale data downgrades its rules to advisory with a "data stale" note and emits a doctor finding. Files: ban lists (SLOP033), Baseline status (PLAT002), autocomplete/inputmode table (FORM002), advisory snapshot (DEP002). Depends on 1.
3. **Profiles** (`profiles.toml`): add `floor` (read-only), `positive` (signature, charm_moment, illustration, voice), `contrast_model`, `wcag` (2.2 default, 2.1 per jurisdiction), `carbon_budget`, `decisions` per existing `[decisions]`. Depends on 1.
4. **Check integration** in crunk-check: T0 rules as GRL/Rust in crunk-rules; T1 via crunk-layout; T2 via render ledger (resvg for SVG; CVD matrix oracle); T3 via Playwright container pinned plus vendored hash-pinned axe-core (offline). Differential oracles (Style Dictionary v5, Terrazzo, culori, colorjs) are test-only. `not_run` reporting exists; extended to print required-unresolved, T4 manual items with last-ack date, and not_run per rule, never a single score.
5. **crunk-supply (new crate)**: rule pack with same report format; depends on crunk-rules metadata, data files, `check --pack supply`; T5 networked runner behind `--net`, advisory only, results cached in the data files with retrieved/expires. Offline path is default and the only CI path.
6. **`crunk serve` MCP** (crates/crunk, beside serve_patch.rs): sparse-first tools outline, node, search, check(only,tier,files), explain, render, review_packet, tokens, code_map; resource `guidelines`; no ack tool; structured errors with next-step breadcrumbs. Depends on 1-5 via the existing query crate (crunk-query, pure).
7. **Review packet** (`crunk review`/MCP `review_packet`): annotated PNG with rulers, layout JSON, tokens, a11y tree, findings, rubric (distinctiveness, charm, hierarchy); consumed by the calling agent; T4 advisory only. Depends on 4, 6.
8. **Companions and interop**: Playwright MCP and Chrome DevTools MCP consumed not wrapped; Storybook manifest ingest for COMP008; Penpot import and Figma MCP trial; Claude Design interop via DTCG plus guidelines. Spikes: Servo `--engine servo`, Blitz parity oracle.
9. **Eval corpora** (`crates/crunk-check/tests/corpora/`): seeded-defect (each rule has a minimal bad and good fixture), known-good gallery (real references that must stay clean), regeneration A/B (agent produces N designs with and without crunk guidance; measured by sameness and findings). Drives the promotion ladder.
10. **Docs**: rule pages, crunk-quickstart.md, `crunk tutorial`, `crunk guidelines`, `crunk next` breadcrumbs, agent guideline text.

---

## 4. WORK BREAKDOWN

Hierarchy: milestone -> epic -> story (user capability) or task/chore. Points are small integers. Stories carry persona/want/value and Given/When/Then. Parent chains reach an epic; epics belong to a milestone.

**Epics**
- **E1 Rule substrate**: rule metadata, floor enforcement, versioned data, promotion ladder exist so every other rule is trustworthy by construction. (M1)
- **E2 Floor and craft rules**: accessibility, state, form, motion, link, type and layout rules ship with gates only where evidence supports. (M1-M2)
- **E3 Charm and voice**: positive requirements, tone tags, delight slots and profiles make distinctiveness produced and visible. (M4)
- **E4 Agent surface**: `crunk serve` MCP, review packet, guidelines and breadcrumbs let an agent told "adopt crunk" succeed. (M3)
- **E5 Supply pack and networked tier**: crunk-supply and T5 cover dependencies, security, consent, trust and legal without leaking network into gates. (M5)
- **E6 Renderers, oracles and companions**: pinned T3, resvg, oracles and interop spikes back the claims the rules make. (M3-M6)
- **E7 Evidence and eval**: corpora, promotion decisions, docs, tutorial and dated data keep the catalogue honest. (M1-M6)

**Milestones**
- **M1 Vertical slice** (E1, E2, E7): 8 rules plus infra, proves metadata -> floor -> data -> check -> explain -> eval.
- **M2 Floor and craft completion** (E2, E7).
- **M3 Agent surface and renderers** (E4, E6).
- **M4 Charm and profiles** (E3, E7).
- **M5 Supply and T5** (E5).
- **M6 Oracles, promotion, hardening** (E6, E7).

### M1 Vertical slice
M1 rules (8): A11Y003, A11Y007, MOTION001 (with VEST001 reduced-motion core), FORM001, LINK001, STATE009, CONTENT011, TYPE006. Mix: 5 gates, 2 craft, 1 advisory, T0/T1 only, all offline.

**E1 Rule substrate**
- **W1** Task, 3, parent E1: Add rule-metadata struct and registry (evidence grade A-D, tier, relaxable, fp_budget, data_files) in crunk-rules. Deps: none. Belongs: grades and tiers are the contract the floor/craft/taste layers stand on.
- **W2** Task, 3, parent E1: META001 test lint: grade < B cannot be error/gate; every rule page declares metadata. Deps: W1. Belongs: stops weak claims becoming gates.
- **W3** Task, 3, parent E1: Floor enforcement: profiles cannot relax `relaxable=false` rules; waiver of floor rule is an error (META002 core). Deps: W1. Belongs: floor never relaxed.
- **W4** Task, 3, parent E1: Versioned-data loader (retrieved/source/schema/expires/sha256) in crunk-rules; stale downgrades to advisory plus doctor finding; migrate SLOP060.toml as first consumer. Deps: W1. Belongs: ban lists and Baseline are data, not code.
- **W5** Task, 2, parent E1: META003 message lint (no statistics, explain text required). Deps: W1. Belongs: messages state mechanism.
- **W6** Task, 2, parent E1: Register new families and phase-profile placement. Deps: W1. Belongs: phase profiles run the right families per stage.

**E2 M1 rules**
- **W7** Story, 5, parent E2, deps W1,W3: "A11Y003 target size and A11Y007 lang." Persona: frontend agent building a mobile screen. Want: crunk to fail undersized targets and missing language. Value: users with motor or screen-reader needs can operate the result. Given a scene with a 20px button and no `lang`, When `crunk check` runs at T1, Then A11Y003 and A11Y007 are errors anchored at the nodes and neither can be waived. Belongs: floor, grade A.
- **W8** Story, 5, parent E2, deps W1,W3: "MOTION001 plus VEST001 core." Persona: designer agent adding animation. Want: every animation to be required to carry a reduced-motion branch. Value: vestibular-sensitive users are not made ill. Given a CSS animation without `prefers-reduced-motion`, When check runs, Then MOTION001 errors and the remedy names the media query. Belongs: floor and the vestibular family.
- **W9** Story, 3, parent E2, deps W1,W3: "FORM001 labels and LINK001 internal links." Persona: agent generating a signup flow. Want: unlabeled inputs and dead internal links to fail. Value: forms are usable by assistive tech and nobody lands on a 404. Given a placeholder-only input and a link to a missing screen, When check runs, Then both fail with fix guidance. Belongs: floor.
- **W10** Story, 3, parent E2, deps W1,W5: "STATE009 empty slots, CONTENT011 fake proof, TYPE006 tabular numerals." Persona: agent filling a dashboard. Want: designed empty/loading/error slots, honest proof and aligned figures. Value: the screen looks considered rather than templated. Given a list with no empty slot, an unsourced "10,000 customers", and a numeric column in proportional digits, When check runs, Then three findings with mechanism-only messages and craft/advisory levels per the catalogue. Belongs: craft/advisory, first charm-adjacent rules.
- **W11** Task, 2, parent E2: Rule pages (.md + mdtest) for the 8 rules with evidence and remedy. Deps: W7-W10. Belongs: every rule is explainable.

**E7 M1**
- **W12** Task, 3, parent E7: Seeded-defect corpus harness: one bad and one good fixture per rule; recall/fp counters run in CI. Deps: W1. Belongs: promotion needs measurement.
- **W13** Task, 2, parent E7: Known-good gallery seed (5 references) must stay clean. Deps: W12. Belongs: false positives block promotion.
- **W14** Chore, 2, parent E7: `explain` prints evidence grade, tier, relaxable and data freshness; breadcrumb to next step. Deps: W1,W4. Belongs: agent discoverability.
- **W15** Chore, 2, parent E7: Update quickstart, `crunk guidelines` and tutorial with the four-layer model and the M1 rules. Deps: W11. Belongs: agents told to adopt crunk must learn the model.

### M2 Floor and craft completion (E2, E7)
- **W16** Story, 5, parent E2, deps W7: "Remaining floor a11y rules: A11Y004, 005, 006, 010, VEST001 T3, CVD001, TABLE001, LAYOUT006, STATE008." Persona: accessibility reviewer. Want: the full WCAG 2.2 AA floor at the right tiers. Value: conformance claims rest on checks that report not_run when unproven. Given each seeded-defect, When run at its tier, Then it fails; and at a lower tier Then it reports `not_run`, never clean. Belongs: floor.
- **W17** Story, 5, parent E2, deps W9: "Form craft: FORM002, FORM003, A11Y009, COG001." Persona: agent building forms. Want: autocomplete/type/error-link guidance. Value: forms complete faster with fewer errors. Given a card field lacking autocomplete, When check runs, Then FORM002 advises with the table version shown. Belongs: craft.
- **W18** Story, 5, parent E2, deps W1,W4: "Motion, theme and platform: TOKEN011, MOTION002-003, THEME001, PLAT001, PLAT002." Persona: agent styling. Want: tokenised motion, both themes, Baseline-aware features. Value: output ages well across browsers. Given a feature newer than the profile baseline with no fallback, When check runs, Then PLAT002 cites the dated data file. Belongs: craft; Baseline as data.
- **W19** Task, 5, parent E2, deps W1: Type/layout/token family: TYPE004-005, TOKEN012-013, FONT001, RESP002, ICON001, COLOR005.
- **W20** Task, 5, parent E2, deps W6: LINK002-003, DRIFT001/003, PERF001, SEO001 integration, MAIL001, PRINT001, I18N003-005, ASSET001-002, TABLE/VIZ001, CONTENT008-010, 012-013 (split into per-family tasks of <=5 points at refinement). Belongs: remaining craft.
- **W21** Task, 3, parent E7, deps W12: Corpus fixtures for all M2 rules; fp budget declared per rule.
- **W22** Chore, 2, parent E7: Document NR set and profile relaxation table.

### M3 Agent surface and renderers (E4, E6)
- **W23** Story, 8, parent E4, deps W1, crunk-query: "`crunk serve` MCP." Persona: coding agent told to adopt crunk. Want: sparse-first tools (outline, node, search, check, explain, render, tokens, code_map) over MCP. Value: it can iterate on a design without loading whole files. Given a project, When the agent calls `check(only=[A11Y003], tier=T1)`, Then it receives structured findings with next-step breadcrumbs; and no `ack` tool exists. Belongs: agent-first.
- **W24** Task, 3, parent E4, deps W23: `guidelines` MCP resource plus `crunk next` breadcrumbs.
- **W25** Story, 5, parent E4, deps W23, W26: "Review packet." Persona: calling agent doing a VLM review. Want: annotated PNG with rulers, layout JSON, tokens, a11y tree, findings and rubric in one call. Value: it can judge distinctiveness without crunk calling a model. Given a screen, When `review_packet` runs, Then the packet contains all six parts and findings are labelled T4 advisory. Belongs: advisory taste layer.
- **W26** Task, 5, parent E6, deps W4: T3 runner: pinned Playwright container, vendored hash-pinned axe-core; offline; results into render ledger. Belongs: gated checks run offline.
- **W27** Task, 3, parent E6: resvg render path for SVG assets; CVD matrix oracle.
- **W28** Task, 3, parent E6: Print required-unresolved, T4 outstanding with last-ack date, not_run per rule; remove any single score (S5).
- **W29** Chore, 3, parent E6: Spike: Servo engine and Blitz parity oracle, report only.
- **W30** Task, 3, parent E6: Storybook manifest ingest for COMP008; Penpot import trial; Figma MCP trial note.
- **W31** Chore, 2, parent E4: Agent-guideline text for MCP usage and tutorial mode.

### M4 Charm and profiles (E3, E7)
- **W32** Story, 5, parent E3, deps W1,W4: "Positive requirements in profiles." Persona: product designer. Want: declare signature, charm moment, illustration system, voice in `profiles.toml`. Value: distinctiveness becomes an explicit commitment someone can see missing. Given a profile with no charm moment and `phase=beta`, When check runs, Then DELIGHT002 advises with a remedy; and declaring one referenced in a scene clears it. Belongs: presence-only positive layer.
- **W33** Story, 5, parent E3, deps W10: "Tone tags on copy keys." Persona: content-minded agent. Want: tone tags on keys feeding voice checks and the packet rubric. Value: copy consistency is structured, not guessed. Given a key without tone, When check runs, Then CONTENT010 fires with the allowed tags. Belongs: voice.
- **W34** Task, 5, parent E3, deps W4: SLOP030-034 and SLOP033 word list as expiring data; profile-relaxable; messages mechanism-only.
- **W35** Task, 3, parent E3, deps W32: DELIGHT003, GRID001, merge of SLOP031; taste class only.
- **W36** Task, 3, parent E3: Distinctiveness profile preset: relaxes SLOP/GRID, never floor (r2 F2.28).
- **W37** Task, 5, parent E7, deps W12: Regeneration A/B corpus: N agent runs with and without guidance; measure findings and sameness.
- **W38** Chore, 2, parent E7: Tutorial chapter "making it yours" with charm/voice moves.

### M5 Supply and T5 (E5)
- **W39** Task, 5, parent E5, deps W1: crunk-supply crate scaffold, `check --pack supply`, shared report format.
- **W40** Story, 5, parent E5, deps W39: "Security floor: SEC001-003, DEP001, CONSENT001, TRUST001, LEGAL001." Persona: release owner. Want: offline checks for CSP, secrets, SRI, lockfile, consent order, trust claims and legal links. Value: the design cannot ship with unsafe or legally risky facts. Given a script before consent, When check runs with `--pack supply`, Then CONSENT001 errors and cannot be waived; and LEGAL001 raises HUMAN items. Belongs: floor families in supply pack.
- **W41** Task, 5, parent E5, deps W39,W4: T5 networked tier (`--net`), advisory only, cached with retrieved/expires; DEP002 snapshot; DEP003 freshness.
- **W42** Task, 3, parent E5: SEC004, THIRD001, CARBON001 (only with declared budget).
- **W43** Chore, 2, parent E5: Verify SEC/DEP evidence at source and set grades (see risks).

### M6 Oracles, promotion and hardening (E6, E7)
- **W44** Task, 5, parent E6: Differential oracles (Style Dictionary v5, Terrazzo, culori/colorjs) in tests for tokens and contrast; DTCG 2025.10 conformance.
- **W45** Task, 3, parent E6: Capsize/fontaine metrics oracle for FONT001; eslint-plugin-jsx-a11y ingest.
- **W46** Task, 5, parent E7: Promotion ladder run: for each advisory rule compute recall and fp from corpora, promote or hold; record in rule metadata.
- **W47** Task, 3, parent E7: Data-expiry CI job: `crunk doctor` fails release when any data file expired.
- **W48** Chore, 2, parent E7: Claude Design interop doc via DTCG plus guidelines; update full rule docs index.

All items have a parent in an epic. Dependencies are listed per item; W1 gates almost everything, W4 gates data-backed rules, W23 gates review packet.

---

## 5. OPEN RISKS AND VERIFY AT SOURCE FIRST

1. **Evidence quality.** Most r1 sources are opinion-grade, r2 is snippets only, SEC/DEP statistics unverified. Verify at primary sources before any rule above grade C ships: WCAG 2.2 SC (2.5.8, 2.4.11, 3.3.7-8), EN 301 549 V4.1.1 status, Baseline data format, autocomplete token list.
2. **Tooling versions and dates** in crunk-tools.md are search snippets (dated 2026-12-22); confirm axe-core, Playwright, Style Dictionary v5, Servo/Blitz status before pinning.
3. **Source-id mapping.** r1/r2/r3 finding ids cited in the catalogue are by proposed rule id; individual statements were condensed and must be reconciled against run files when each rule page is written (thresholds especially: 45-90ch, 24px, 320px).
4. **False-positive risk** of heuristic T0 scans (STATE009, SLOP, CONTENT): corpora must exist before they leave advisory.
5. **Ban-list whack-a-mole** (F1.17): expiring data and the regeneration A/B corpus are the only mitigation; measure, do not assume.
6. **Scope creep** into supply pack: keep T5 strictly advisory and offline-default.
7. **Phase-profile placement** of new families is unreviewed; confirm against `phase_profile.rs` when W6 lands.
8. **Id collisions** with future work: reserve ranges per family when the catalogue is filed.

---

## 6. RECONCILIATION AGAINST THE RUN FILES (2026-12-22)

Method: every catalogue row was checked against the run files (run1, run2, run3, tooling). Rows carrying `[VERIFY: section 6]` have a threshold, grade, id meaning or class that the runs do not support as written. Where this section and a table row disagree, this section wins. The run's own id meaning wins over the catalogue id; remap when the rule page is written.

### 6.1 Systemic problems

1. **Cited ids are catalogue ids, not run ids.** Many ids (A11Y, CONTENT008-010, DELIGHT002-003, SLOP032-034, TOKEN012-013, SEC/DEP, LINK002-003, DRIFT, I18N) mean something different in the run that is cited. The "sources" column therefore does not prove the statement. Cross-check per row before a page is written.
2. **A11Y ids collide.** Catalogue A11Y003-010 collide with r1 A11Y003-011 and r2 A11Y012-015. Canonical (run ids win): A11Y003 non-semantic clickable control (r1, grade S); A11Y004 ARIA misuse; A11Y005 decorative icon aria-hidden; A11Y006 image alt missing; A11Y007 lang; A11Y008 overlay contract; A11Y009 multiple/missing h1 (fold into A11Y002); A11Y010 alt-is-filename; A11Y011 landmarks; A11Y012 dragging alternative (WCAG 2.5.7); A11Y013 consistent help (3.2.6); A11Y014 redundant entry (3.3.7); A11Y015 accessible authentication (3.3.8). New A11Y016 focus-not-obscured (2.4.11) is supported by no run; it comes only from section 5, verify at WCAG.
3. **SEC/DEP are contradictory.** Section 1 says grade O/U and advisory; the catalogue lists SEC001-003 and DEP001 as grade A gates. Treat all SEC/DEP as advisory until verified at primary sources.
4. **Target size is a duplicate.** The 24px rule already exists as LAYOUT005 (with spacing exemption). The 24px value is supported (r1 F1.49). The 44px coarse-pointer value is r3 TOUCH001 (HIG).

### 6.2 Per-rule discrepancies

- MOTION001: r1 MOTION001 is uniform-entrance (grade O). The "every animation needs a reduced-motion branch" gate is not supported: r1 F1.8 and r2 F2.7 say reduced motion is not "no animation" and warn against blanket kills. WCAG 2.3.3 is AAA, not AA (verify). Ship as craft, not a never-relaxed gate. Overlaps CRAFT010, TOKEN010.
- VEST001: r3 grade B, catalogue A. Source r2 SDA001 is right.
- MOTION002: r1 MOTION002 is layout-property animation; the easing token rule is r1 TOKEN011. MOTION003 cites "r2 MOTION004-005" which are r3 ids.
- TOUCH002: r3 is destructive action within 8px of a primary. The "thumb-zone placement" addition is explicitly discouraged by r3; drop it.
- Drag rule: source is r2 A11Y012, not r3 GEST001 (proximity inversion).
- COG001: r3 COG001 is icon-only controls, COG002 timeouts, COG003 step count. Plain-language and error copy source is r2 F2.16.
- CVD001: no run chose a threshold. Advisory only.
- STATE009: r1 state-copy-slots (NN/g, ungraded), r3 grade C; catalogue B is overstated. Advisory until a corpus exists. STATE010: r1 is loading-kind-mismatch (NN/g 0.1/1/10s), not pending/failure states.
- FORM003: r1 grade M (Baymard snippets), catalogue A. WCAG 3.3.1 supports a partial case.
- CONTENT011: r1 grade O/M; round-stat detector is invented. Gate and NR unsupported; advisory. Overlaps CRAFT009.
- CONTENT008-010: r1 008 is vague-CTA (verb plus object, catalogue splits it), r1 009 stock constructions, r1 010 specificity floor. Catalogue 010 (tone tags) maps to r3 S10/DELIGHT002.
- DELIGHT002/003: r3 DELIGHT002 is playful tone not on error/payment/destructive copy; r3 DELIGHT003 is autoplay budget. Catalogue uses them for charm and illustration requirements (r3 B8/S8). The tone guardrail and autoplay rule are missing from the catalogue; add.
- TYPE004: measure is 45-80ch in r1, 45-90 (Butterick), at most 75 (GOV.UK), at most 80 (WCAG 1.4.8, AAA). Catalogue picks 45-90; grade B is overstated. TYPE005: r1 is heading text-wrap balance; the "ratio band" is unsupported. TYPE006: supported.
- TABLE001: r3 is numeric alignment, grade B; the header-scope/caption gate at grade A is unsupported.
- FONT001: r3 is font-variation-settings; fallback metrics come from tooling.md (Capsize/fontaine) and overlap CRAFT004.
- VIZ001: r3 is pie over 5 slices; text alternative and direct labels unsupported. r3 VIZ003 (truncated bar baseline, error) is omitted.
- LAYOUT006: supported (320px, WCAG 1.4.10/1.4.12). RESP002: r1 is vh/svh and viewport meta; "container queries" unsupported.
- GRID001: r3 GRID001 is content edges on a declared grid (grade D); equal cards is r1 SLOP031. ICON001 duplicates SLOP040; the cited "r2 CRAFT014" is r3 CRAFT014.
- COLOR005: r3 is silent gamut clipping; accent/neutral ratio is unsupported (60-30-10 is heuristic). TOKEN012/013: r3 012 is scale derivation, 013 clamp min under 1rem or ratio over 2.5; elevation and tint belong to r3 ELEV001-002 and TINT001 (tint values grade C).
- SLOP032 is r1 chrome-ornament-density; SLOP033 palette-near-default (deltaE under 4); SLOP034 backdrop-blur count over 2. Catalogue meanings are unsupported.
- LINK001 supported (frequency of href=# unverified). LINK002 is r2 flow-edge reachability; LINK003 is external URL 2xx (T5).
- DRIFT001 is r2 cross-page token subset; DRIFT003 is r3 token-bypass count per scene.
- I18N003: r2 says +50%, and +150% for strings under 10 chars; 30% is the German figure only. I18N004 is no fixed width on text containers (plural/ICU unsupported). RTL is existing I18N002; icon mirror registry (r2 I18N006) is omitted; CJK is r2 I18N007.
- ASSET001-002: r3 grade C; ASSET002 is licence incompatibility. Grade A NR gate unsupported (r3 B5 and r3 grade conflict internally).
- SEC ids are offset by one: r2 SEC001 secrets, SEC002 service-role keys, SEC003 headers, SEC004 SRI. CSRF is unsupported. DEP001 is registry resolution (network); lockfile/floating-version unsupported; DEP002 young/low-download deps; DEP003 bloat budget.
- CONSENT001 reject-all parity (grade P); CONSENT002 no pre-ticked; script-before-consent is a network-tier test. TRUST001 is countdown/scarcity bound to data, not trust badges. THIRD001 is a third-party origin budget. LEGAL001 supported by secondary sources; verify EN 301 549 status.

### 6.3 Thresholds checked

Supported: 24px, 320px, 44px, 600px email width (r3: about 600, 650 max). Partial: 45-90ch, 30% headroom. Heuristic (grade C): 1.5 gap ratio, tint values. The "about 85 ids, 22 gates" counts were not recomputed.

### 6.4 Overlaps with existing crunk rules (do not duplicate)

A11Y003(target) with LAYOUT005; A11Y005 with A11Y001; A11Y009 with A11Y002; STATE008 with STATE001/COMP003; STATE009/010 with STATE002; MOTION001/VEST001 with CRAFT010; MOTION002/TOKEN011 with TOKEN010; TOKEN012 with CRAFT006/CRAFT007; FONT001 with CRAFT004; ICON001 with SLOP040; I18N002+ with I18N002; I18N003 with I18N001; LAYOUT006 with LAYOUT001/RESP001/I18N001; SLOP030 with SLOP027; SLOP032 with SLOP003/SLOP004; SLOP033 with SLOP060/CONTENT006; CONTENT011 with CRAFT009; CONTENT010 with CRAFT013; CONTENT013 with CONTENT001; GRID001 with SLOP020/SLOP029; COLOR005 with COLOR001/SLOP001; DRIFT with COMP009/TOKENS001/EXPORT001; MAIL/PRINT/ASSET with EXPORT001-003; FORM001 with A11Y001/STATE003; TOUCH with LAYOUT005. SEO001 "existing GRL pack" was not verified to exist.

### 6.5 Findings in the runs not in the catalogue (triage list for the craft-umbrella ticket)

r1: A11Y003-006 and 008-011 as defined, F1.7 roving tabindex, F1.8 scroll-behavior, PERF002-003, SEO002-005, COMP010 competing primaries, EXPORT004 favicon. r2: VT001-002, ANCH001-002, I18N006, I18N007. r3: GEST001-003, VIZ002-003, NUM002-003, FONT002-004, ELEV001-002, TINT001, COG002-003, BAND001-002, MAIL002-003, PRINT002-003, TABLE003, DRIFT004, DELIGHT002/003 as r3 defines them.
