# crunk research run 3 of 3

> **Status:** draft | **Owner:** crunk | **Decisions:** none | **Audience:** contributor

Scope: new material only. Nothing here repeats an F1.x or F2.x finding, an existing crunk rule, a run 1 or run 2 rule id, or an already-vetted designer. "extends F#.n" marks building on earlier work.

Evidence grades: A = primary spec or peer-reviewed or vendor-measured; B = reputable practitioner or documentation source; C = secondary blog or opinion; D = unverified claim. Search coverage note: most Part A material comes from search snippets, not full-page reads. Items graded C or D should be re-verified before a rule ships.

Gaps I could not fill (say so rather than pretend): optical sizing performance numbers, `unicode-range` plus variable-axis interaction, tagged-PDF output from Paged.js, sparklines and small multiples, prefers-reduced-sound (no standard exists that I found), Polaris/GOV.UK/Open Props rule-structure internals, Sa11y/Polypane scoring, any data on which Stylelint rules users disable.

---

# PART A: findings

## F3.1 Gestalt checks: inner gap must be smaller than outer gap, and common region beats proximity
- Observation: Palmer's common-region work and 2017 replications show elements inside one bounded area group together, and that extrinsic cue (region) outranks intrinsic cues (proximity, similarity, connectedness). The practical layout defect is a label closer to the previous field than to its own field, or a heading equidistant between two sections.
- Sources: https://palmerlab.berkeley.edu/pdf/Palmer.pdf ; https://link.springer.com/content/pdf/10.3758/s13423-017-1254-3.pdf
- Root cause: spacing tokens applied uniformly, so intra-group and inter-group distances collapse.
- Rule candidates (T1 solve, uses taffy boxes): GEST001 "proximity inversion": for each heading/label and its following content, gap-to-own-content must be strictly less than gap-to-previous-sibling group. GEST002 "common region contradiction": a card or bordered region must not contain children whose inner gaps exceed the gap between the region and its neighbours. GEST003 "orphan group boundary": two adjacent groups with equal gap to each other and to their internal items (no visible grouping). Threshold: ratio of outer to inner gap at least 1.5 (advisory default, tunable in profile).
- Existing coverage: SPACE001 and LAYOUT rules check scale membership and alignment, not relational gap ordering. Extends F1 spacing findings only by the relational constraint.
- Charm angle: deliberate rhythm (tight inside, generous outside) is the cheapest visible sign of craft.
- Evidence quality: A for the perceptual principle, C for the 1.5 ratio (heuristic, needs the eval set in F3.20).

## F3.2 Cleveland-McGill encodes a ranking for chart-form choice
- Observation: position > length > angle > area > volume holds on average in replications, but individual differences exist and it fails for multi-value comparison.
- Sources: https://arxiv.org/pdf/2212.10533 ; https://arxiv.org/pdf/1908.08893
- Root cause: generated charts default to pie, donut and 3D because they look rich.
- Rule candidates (T0 on a chart spec, T1 for sizes): VIZ001 pie/donut with more than 5 slices or any slice-to-slice comparison task declared; VIZ002 3D or area/volume encoding where bar/position would serve; VIZ003 truncated bar-chart baseline (bars must start at zero; lines may not). Severity advisory except VIZ003 error.
- Existing coverage: none for data viz (dataviz is a skill, not a rule family).
- Charm angle: restraint plus direct labels; a well-labelled dot plot is more distinctive than a default donut.
- Evidence quality: A (ranking) with an explicit caveat; do not write the numbers into messages (see F3.18).

## F3.3 Tables: alignment, tabular figures, one separator device
- Observation: guidance converges: right-align numbers, left-align text, headers aligned to data, tabular figures, one light row separator (rule or stripe, not both heavy), no centred numbers; dates/IDs/postcodes are exceptions.
- Sources: https://www.pencilandpaper.io/articles/ux-pattern-analysis-enterprise-data-tables ; https://stockio.com/blog/data-table-design-sortable-searchable ; https://medium.com/mission-log/design-better-data-tables-430a30a00d8c
- Root cause: tables inherit body text styles.
- Rule candidates (T0 for CSS, T1 for header/cell alignment): TABLE001 numeric columns not right-aligned or not decimal-aligned; TABLE002 numeric cells without `font-variant-numeric: tabular-nums`; TABLE003 both stripes and heavy borders; TABLE004 table lacking `caption`/accessible name and `th scope`. (TABLE004 partially overlaps A11Y run-1 ids; keep only the visual half here and leave semantics to A11Y003-011 if they cover it.)
- Existing coverage: TYPE001-003 and run-1 TYPE004-006 do not mention numerals; extends F1 type findings.
- Charm angle: a typographically tidy table is the signature of editorial tools.
- Evidence quality: B (consistent practitioner agreement, no controlled study found).

## F3.4 Numerals: tabular vs proportional, lining vs old-style, small caps as deliberate choices
- Observation: numerals should match context: tabular in columns and counters that update, proportional in running text, old-style only in text with a face that has real old-style figures. Faux small caps (scaled capitals) are a known craft defect.
- Sources: https://websolutionmaster.com/blog/tabular-figures-for-numbers-and-tables (C); Butterick is already vetted, so cite his rules only as already in run 1.
- Rule candidates: NUM001 live-updating counter or price without tabular-nums (layout shift jitter); NUM002 `font-variant-caps: small-caps` on a font without real small-cap glyphs (needs font feature table from fonts.toml); NUM003 `font-feature-settings` spelling used where `font-variant-*` exists.
- Existing coverage: none.
- Charm angle: numerals are one of the cheapest ways to give a site a typographic voice.
- Evidence quality: B.

## F3.5 Variable fonts: optical size and axis hygiene
- Observation: `opsz` axis plus `font-optical-sizing: auto` adjusts glyph design by size (Roboto Flex, Amstelvar 8-144 pt; Fraunces switches below about 18pt). Setting `font-variation-settings` manually overrides automatic opsz and the axis must then be kept in sync with font size. Subsetting plus WOFF2 reduces size. No measured cost figures were found.
- Sources: https://web.dev/articles/variable-fonts ; https://fonts.google.com/knowledge/glossary/optical_size_axis ; https://css-tricks.com/?p=322735
- Rule candidates (T0 against fonts.toml axis metadata): FONT001 `font-variation-settings` used for an axis that has a registered high-level property (wght, wdth, opsz, slnt, ital); FONT002 `font-optical-sizing: none` on a font with an opsz axis without a recorded decision; FONT003 loading multiple static weights of a family that ships a variable file; FONT004 axis range declared in @font-face narrower than the range actually used (silent clamping).
- Existing coverage: TYPE rules do not read font axis metadata; CRAFT font rules unaffected. Extends F1 type findings with font-metadata-aware checks.
- Charm angle: opsz is the difference between "set in a font" and "set with a type designer's intent".
- Evidence quality: A for mechanics, no data on payoff.

## F3.6 text-box-trim and baseline-aware vertical rhythm need a Baseline-driven fallback
- Observation: `text-box-trim` supports Chrome/Edge 133 and Safari 18.2; Firefox status is reported inconsistently across sources, so a rule must read versioned data rather than hard-code.
- Sources: https://developer.mozilla.org/en-US/docs/Web/CSS/text-box-trim ; https://caniemail-style data not applicable.
- Rule candidate: PLAT002 (run 2 unassigned "baseline-status-driven fallback"): any CSS feature whose Baseline status in the pinned data file is "limited" must have an `@supports` fallback or a recorded decision. Also covers text-box-trim, `field-sizing`, view transitions already in run 2 VT rules (do not duplicate VT).
- Existing coverage: run 1 PLAT001 covers platform feature checks generally; PLAT002 adds the data-driven fallback requirement.
- Evidence quality: A (platform data), data file freshness is the risk (see F3.19).

## F3.7 Fluid type and space scales (Utopia model)
- Observation: Utopia defines fluid scales via `clamp()` between a min and max viewport, with a size ratio per end. The checkable property is token generation consistency, not any single value.
- Sources: https://utopia.fyi ; https://smashingmagazine.com/2021/04/designing-developing-fluid-type-space-scales/
- Rule candidate: TOKEN012 type/space tokens must derive from one declared scale function (min/max viewport, ratios) so intermediate sizes are consistent; TOKEN013 `clamp()` min below 1rem for body or max/min ratio greater than 2.5 (zoom failure; links to WCAG 1.4.4 and F1 text-resize rules).
- Existing coverage: TOKEN002-010 and run-1 TOKEN011 check token validity and usage; none checks scale derivation.
- Charm angle: a coherent modular scale gives every generated site proportional harmony; the ratio choice is a profile knob (a distinctiveness lever, safe to vary).
- Evidence quality: B.

## F3.8 Color craft: tinted neutrals, chroma at the ramp ends, elevation in dark mode
- Observation: OKLCH is better than LCH but not perfectly uniform; chroma must fall off near black and white to stay in gamut; even-lightness steps are not even-contrast steps. Neutrals with a small chroma tint (practitioner figure about 0.005-0.015) feel cohesive with the brand hue. Material dark theme: higher elevation means lighter surface, built as a white overlay on #121212 (Material 3 moved to a surface tint). 60-30-10 is a visual weight heuristic only.
- Sources: https://www.w3.org/Graphics/Color/Workshop/slides/lilley/lilley.html ; https://blog.logrocket.com/oklch-css-consistent-accessible-color-palettes ; https://m2.material.io/design/color/dark-theme ; https://onesignal.com/blog/11-shades-of-gray-a-color-system-story/
- Rule candidates (T0 on tokens): TINT001 pure-grey neutral ramp (chroma exactly 0) when brand hue chroma is above a threshold (advisory, decision-silenced); COLOR005 ramp step where converted-out-of-gamut colors are clipped (silent gamut clipping), compute in OKLCH; ELEV001 dark theme where a higher-elevation surface is not lighter than the lower one (monotonic elevation check); ELEV002 dark theme shadows as the only elevation cue (shadows are weak on dark).
- Existing coverage: COLOR001-002, run-1 COLOR003-004, CONTRAST and run-2 CVD001 cover palette validity and contrast, not ramp structure or elevation.
- Charm angle: tinted neutrals plus monotonic elevation are the visible craft difference between a template and a designed dark mode.
- Evidence quality: A (gamut math, Material doc), C (tint numbers, 60-30-10).

## F3.9 Touch ergonomics: target size by reach, input type, not thumb-zone dogma
- Observation: Hoober's 2013 observation (1,300+ people: 49% one-handed, 36% cradled, 15% two-handed) is dated and contested; Osmani's counter is to enlarge targets in hard-reach areas rather than relocate controls.
- Sources: https://www.uxmatters.com/mt/archives/2013/02/how-do-users-really-hold-mobile-devices.php ; https://addyosmani.com/blog/touch-friendly-design/ ; https://smashingmagazine.com/2016/09/the-thumb-zone-designing-for-mobile-users
- Rule candidates (T1 solve plus media features): TOUCH001 `@media (pointer: coarse)` target size at least 44px for primary actions (extends F1 target-size findings; use the stricter of WCAG 2.5.8 24px and 44px as profile choice); TOUCH002 destructive action adjacent (under 8px) to a primary action on coarse pointers; TOUCH003 hover-only disclosure with no coarse-pointer equivalent (`@media (hover: none)`). Never encode the thumb-zone map as a rule: data is dated.
- Existing coverage: run-1 A11Y rules cover size and pointer cancel; TOUCH adds adjacency and hover parity.
- Evidence quality: C for thumb zones, A for pointer/hover media features.

## F3.10 Vestibular and cognitive accessibility beyond WCAG
- Observation: documented vestibular triggers: parallax and reverse parallax, animated scrolling beyond about 0.25s, large-scale motion, tight high-contrast parallel lines. COGA supplements WCAG with objectives (do not rely on memory, familiar icons and terms, help users find things) with testable statements still in progress. Older-user guidance (NN/g 12pt default; ACL 14pt) is dated and inconsistent.
- Sources: https://webaim.org/articles/seizure/ ; https://alistapart.com/article/designing-safer-web-animation-for-motion-sensitivity ; https://w3.org/WAI/WCAG21/Understanding/animation-from-interactions ; https://www.w3.org/TR/coga-usable/ ; https://www.nngroup.com/alertbox/seniors.html
- Rule candidates: VEST001 scroll-linked transforms or parallax without a `prefers-reduced-motion: reduce` branch that removes the translation (extends F1 MOTION; this is the scroll-driven specific case); VEST002 repeating stripe/grating patterns above a spatial-frequency/contrast threshold on large areas (T2 render); COG001 icon-only controls without a text label or tooltip name (extends run-2 icon gloss idea only via CRAFT014 below); COG002 timeouts or session expiry without warning and extension path; COG003 multi-step flow without a visible step count and without save/resume; COG004 error text without a stated fix (overlaps STATE001-007; keep as pointer only if no overlap).
- Existing coverage: run-1 MOTION001-003 and A11Y003-011 cover reduced motion and timing generally; run-2 A11Y012-015 extend. VEST001/VEST002 are the new specific cases; COG002/COG003 are flow-level and need the flows file.
- Evidence quality: B for vestibular triggers, C for age figures (conflict, no rules from them), D for prevalence (none found).

## F3.11 Low bandwidth and low-end device rendering as a declared profile
- Observation: `Save-Data` is a low-entropy client hint that must be served with `Vary: Save-Data` and can combine with Device-Memory; `prefers-reduced-data` is still experimental.
- Sources: https://developer.mozilla.org/docs/Web/HTTP/Headers/Save-Data ; https://web.dev/articles/optimizing-content-efficiency-save-data
- Rule candidates (T0 over bundle manifest): BAND001 a page declaring a "lite" profile must have a defined fallback for hero media, web fonts and animation (named in profiles.toml); BAND002 the first-view payload budget is a number in the profile, with the same budget applied to the artifact manifest (not a stat in the message, see F3.18). Do not gate on `prefers-reduced-data`.
- Existing coverage: run-1 PERF001-003 handle budgets generally. BAND adds the declared alternative-experience requirement.
- Charm angle: a low-bandwidth design that is typographic first can be the most distinctive version of a site.
- Evidence quality: A (MDN), experimental feature support caveat.

## F3.12 Asset provenance and licensing manifest (illustration, photography, icons, generated assets)
- Observation: C2PA provides provenance but no licensing terms, is opt-in, and is stripped by re-encoding or screenshots, so absence of credentials is silent. Platform licensing for AI images is contractual and varies by tier and revenue; secondary sources report pure AI output is not copyrightable in the US and reuse by others is possible; a claimed March 2026 court development is unverified.
- Sources: https://arxiv.org/pdf/2503.14519v1 ; https://photutorial.com/can-you-use-ai-images-commercially/ ; https://getimg.ai/blog/can-ai-generated-images-and-videos-be-used-commercially
- Rule candidates (T0 over an `assets.toml`): ASSET001 every raster, vector and icon file must have a manifest entry with source, licence and (for generated assets) generator and plan tier; ASSET002 licence incompatible with the declared use (non-commercial licence on a commercial profile); ASSET003 illustration or photo set inconsistent in declared style tokens (stroke weight, palette reference, corner treatment) across the manifest. Treat C2PA as supporting evidence only, never as required.
- Existing coverage: run-1 ICON001 and run-2 LEGAL001, THIRD001 touch licences in code deps and icons; this is the asset-file layer, extends F2 legal findings.
- Charm angle: a declared illustration system (one stroke weight, one palette, one corner) is what turns clip-art into identity.
- Evidence quality: C (legal claims are secondary; message must not state law, only "licence not recorded").

## F3.13 Email and print/PDF as export surfaces with their own rule set
- Observation: email: classic Outlook desktop uses the Word engine (no float, flex, grid); tables for layout, inline styles, about 600 px width (650 max), background images need VML, dark mode is client-controlled (Apple Mail honours color-scheme; Yahoo does not invert). Print: `@page`, `break-inside: avoid`, `orphans`/`widows`, margin boxes only in paged renderers (Prince, WeasyPrint, Paged.js); heading hierarchy must hold in print. Tagged-PDF output from these tools was not verified.
- Sources: https://developer.woocommerce.com/docs/features/email/email-html-best-practices/ ; https://frontendmasters.com/blog/simple-typographic-email-template/ ; https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_pages ; https://mgifford.github.io/ACCESSIBILITY.md/examples/PRINT_ACCESSIBILITY_BEST_PRACTICES.html
- Rule candidates: MAIL001 an email target using flex/grid/float/position or external stylesheet; MAIL002 email without explicit background and text colours on every container (dark-mode inversion safety) and without a plain-text alternative; MAIL003 email width over 650px or no alt text on images and no live-text fallback for image-only content; PRINT001 print stylesheet missing for a page that declares a print export (EXPORT001-003 exist; this checks CSS content); PRINT002 figures, tables rows and heading-with-next missing break-inside/break-after avoidance; PRINT003 link URLs not exposed in print for external links.
- Existing coverage: EXPORT001-003 and run-1 EXPORT004 handle export presence and format; contents of those targets are new.
- Evidence quality: B (client behaviour documented by caniemail-style sources, caniemail data itself not fetched).

## F3.14 Delight and personality: checkable guardrails, not the delight itself
- Observation: empty states are the safest place for personality, but humour during errors, outages or anxiety states is an anti-pattern; effective empty-state copy acknowledges the state, explains the cause, and gives an action (vendor-reported across 156 variants, method unverified). "No completed tasks" tested as judgmental in one report.
- Sources: https://soroush.uk/writing/empty-state-ux-design-context-aware/ ; https://www.userintuition.ai/reference-guides/microcopy-research-testing-labels-buttons-and-empty-states/ ; https://blog.logrocket.com/ux-design/empty-states-ux-examples/
- Rule candidates: DELIGHT001 empty state must contain cause plus action (structural check on screens: heading, one sentence, one CTA slot) (extends run-1 STATE008-010; do not duplicate their empty-state check, apply only if absent there); DELIGHT002 playful tone key (voice.toml tag `playful`) must not be used for error, payment, destructive or outage copy (context tags on copy keys); DELIGHT003 any autoplaying sound or looping animation beyond a budget without a pause control and without a reduced-motion path (note: no prefers-reduced-sound standard found).
- Existing coverage: CONTENT001-007 and run-1 CONTENT008-011 cover voice and copy; context-tag/tone coupling is new.
- Charm angle: personality concentrated at low-stakes moments (empty, success, 404) and silent at high-stakes ones is the rule that keeps charm from turning into slop.
- Evidence quality: C.

## F3.15 Print/editorial grids translated to CSS
- Observation: no searched source was found in this run on modular/baseline grid translation (not covered by search, Müller-Brockmann is already vetted). Mark as taste plus T1 check only.
- Rule candidates: GRID001 content edges must land on a declared column or baseline grid (T1, tolerance in profile); GRID002 more than one distinct measure (line length) in running text across sibling sections without a decision. Evidence quality: D for this run; rely on F1 grid findings and the vetted designers.

## F3.16 Linter and guideline structure: what to copy
- Observation: Stylelint ships strict-by-default rules with `ignore*`/`except` secondary options, per-rule severity (warning/error, function severity in newer versions) and `reportDisables` that can make an inline disable itself an error. Lighthouse accessibility is a weighted pass/fail average with weights 3-10 tied to axe impact; manual and low-impact audits are unscored. Carbon runs automated accessibility checks per change, manual checks periodically, and marks components "Not tested" per release.
- Sources: https://stylelint.io/user-guide/configure ; https://stylelint.io/developer-guide/rules ; https://developer.chrome.com/docs/lighthouse/accessibility/scoring ; https://carbondesignsystem.com/components/overview/accessibility-status
- Takeaways (feed structural proposals): (1) each rule has weight/impact, not just severity; (2) waivers themselves are reportable (crunk already has WAIVE001; extend to a profile flag "report waivers" like `reportDisables`); (3) "Not tested" must be a first-class status, which crunk already has as `not_run`; keep it visible per release in the summary; (4) manual checks have their own cadence (T4 ack) and must show last-acked date.
- Evidence quality: A for tool behaviour; nothing found on which rules users disable.

## F3.17 False-positive economics: budgets and effective-FP measurement
- Observation: Google's Tricorder defines an effective false positive as the developer taking no positive action and keeps a "not useful" click rate under 10%; wording alone often drives "not useful" clicks. Coverity reports that confusing messages are labelled false by users and that users with little understanding of a tool distrust it. Johnson et al. (ICSE 2013, 20 developers) found false positives and warning presentation are barriers to use. A "30% FP rate kills trust" figure appears in a summary only and is not confirmed.
- Sources: https://cacm.acm.org/magazines/2018/4/226371-lessons-from-building-static-analysis-tools-at-google/pdf ; https://cacm.acm.org/research/a-few-billion-lines-of-code-later ; https://cs.gmu.edu/%7Ejohnsonb/docs/icse2013.pdf ; https://research.google/pubs/pub43477/
- Rule candidates: none; this is a metadata and process finding (see structural proposals S1, S2).
- Evidence quality: A for Tricorder numbers, C/D for universal thresholds. Do not quote any threshold in a message (F3.18).

## F3.18 Automated accessibility coverage is partial: do not let a green score claim sound
- Observation: weights in Lighthouse come from axe impact; automated suites catch only a fraction of real issues. Quoted fractions (20-40%, "57%") are unsourced blog claims.
- Sources: https://developer.chrome.com/docs/lighthouse/accessibility/scoring ; https://www.boia.org/blog/why-google-lighthouse-scores-arent-useful-for-evaluating-accessibility ; https://dev.to/chris_devto/your-accessibility-score-is-lying-to-you-5fh2
- Implication: crunk must never print a single accessibility "score". It reports required-unresolved count plus a "manual checks outstanding" list (the T4 tier) beside the pass count. This extends run-1 A11Y rules by changing what the summary says, not what is checked.
- Evidence quality: A for weighting, D for coverage percentages.

## F3.19 Design-system drift across regenerations and versioned data
- Observation: drift appears as local overrides of spacing, colour, type and props; named metrics are adoption rate and detachment count; the suggestion to parse code for token bypass is plausible and aligns with what crunk can do statically. No rigorous study linking detachment to adoption was found; "38% adoption" is unverified.
- Sources: https://www.uxpin.com/studio/blog/design-system-governance/ ; https://bradfrost.com/blog/post/a-design-system-governance-process/ ; https://www.figma.com/resource-library/enterprise-design-systems/
- Rule candidates (extends run-2 DRIFT001-002): DRIFT003 token-bypass count per scene (raw hex, px literals, or raw font-family outside token files) with a budget that cannot rise between regenerations without a recorded decision; DRIFT004 a regeneration that removes a decision-record without removing the code it justified.
- Evidence quality: B (mechanism), D (percentages).

## F3.20 Evaluation: how to know a rule helps
- Observation: only vendor and internal data were found (Tricorder "not useful" clicks; Lighthouse impact weights). No public good/bad site corpus for design rules was found in this run.
- Proposal (not a sourced finding): maintain three corpora. (a) Seeded-defect: known-good generated pages with one injected defect per rule; measures recall. (b) Known-good gallery: hand-picked pages from vetted designers and gov systems that must stay clean; measures false positives. (c) Regeneration A/B: same brief generated twice with and without the rule; reviewed blind at T4. Each rule records recall, FP rate on (b) and a promotion criterion (see S2).
- Evidence quality: D (process proposal), reasoning from Tricorder methodology.

---

# PART B: answers to run-2 open questions

## B1 Where LINK, DEP, SEC checks live
Recommendation: split by what the check reads.
- LINK001-003 stay in crunk. They read the flows/screens route graph (design files) and can run offline from the declared graph. Anything that needs the network (external link liveness) is outside the hermetic gate.
- DEP and SEC read manifests, lockfiles and bundles, not design files. Put them in a separate crate/pack (suggested name `crunk-supply`) that shares the rule metadata, waiver and report format with crunk but has its own input kinds. Reason: crunk's contract is "checks design files"; widening it to manifests blurs tiers, makes its `not_run` semantics ambiguous, and drags audit-database data into the design hermetic path. A single `crunk check --pack supply` front end keeps the user experience unified.
- Exception: SEC rules that read only design files (inline script in scene, form posting to insecure target, tokens in content) stay in crunk.
Evidence: reasoning from crunk-tools.md delegation rule (CI gates run offline from pinned artifacts), no external source.

## B2 Networked checks as an opt-in tier
Yes: a T5 "networked" tier, off by default, never a CI gate, results time-stamped and always advisory. Covers external link liveness, advisory database refresh (the pinned snapshot is still what gates), live header checks, and third-party SDK reachability. It must not affect required-unresolved. Output marks "checked at <date>, may be stale". Mirrors the Lighthouse-advisory decision in crunk-tools.md.

## B3 WCAG baseline
Gate on WCAG 2.2 AA; treat 2.1 AA as the legal floor selectable per jurisdiction profile. Basis: EN 301 549 V4.1.1 was adopted 24 August 2026 and published 2 September 2026 and moves web requirements to WCAG 2.2 A/AA, but V3.2.1 (WCAG 2.1) stays the legal reference until the Commission cites V4.1.1 in the Official Journal (citation expected late 2026; I did not confirm the date from a primary source). The EAA has applied since 28 June 2025. Because 2.2 is a superset of 2.1 (one criterion dropped, 4.1.1 Parsing, being obsolete), gating on 2.2 satisfies both; the profile only changes which extra criteria are required rather than waivable. Re-verify the citation status before release. Sources: https://wcagc.com/blog/en-301-549-v4-wcag-2-2 ; https://www.dwt.com/insights/2026/09/european-accessibility-act-ict-standards-update (secondary, grade C).

## B4 Dated statistics in messages
Agree with run 2: messages state the mechanism, never a number. Corollary: statistics live only in the rule's doc page, each with source URL and retrieval date in a `[evidence]` front-matter block; a CI lint (META003 below) fails any rule message containing a digit followed by `%` or a year. Thresholds that are parameters (target size, ratio) are fine because they are normative, not claims about the world.

## B5 What a distinctiveness profile may never relax
Never relaxable (hard floor, immune to profiles and to `crunk:waive` without a recorded decision plus T4 ack): A11Y (including VEST, COG), CONTRAST, STATE, LINK, SEC, CONSENT, TRUST, LEGAL, ASSET001-002 (licence recorded), PRINT/MAIL none. Relaxable by profile: SLOP, GEST thresholds, TINT, FONT003, DELIGHT, GRID, DRIFT budgets, COLOR005 ratio choices. Reason: profile knobs should change taste, never harm or legal exposure. Stylelint's `reportDisables` is the precedent for making disabling itself a reportable event.

## B6 Carbon (run-2 CARBON001): advisory or gate
Advisory by default, gate only when the profile declares a carbon budget. Evidence is weak (estimation models vary), so a gate would violate the evidence-quality floor in S2. Pair with BAND002 since page weight is the shared lever.

## B7 Versioned data files
Yes. Ban lists (SLOP), Baseline status, prevalence and font axis tables, licence compatibility and gamut tables ship as dated, hashed data files under `data/` with `retrieved`, `source`, `schema` and `expires` fields; checks read them, never the network. A rule using a file past `expires` downgrades to advisory and says "data stale" (not "clean"). Updating data is a reviewed PR; the Baseline-driven PLAT002 and F3.6 depend on this. Mirrors Carbon's "tied to a release version" approach.

## B8 One coherent model: sound versus unique and charming
Four layers, in decreasing strictness:
1. Floor (hard gates, never relaxed): the B5 list. Binary, offline, high evidence (grade A/B), near-zero FP budget.
2. Craft (default-on, error in phase `beta`/`live`, waivable with a reason): GEST, TABLE, NUM, FONT, TOKEN, DRIFT. Weighted; each has recorded recall/FP.
3. Positive requirements (the "charm floor", checked structurally): a project must declare and satisfy, per phase: one signature (a decision record naming at least one non-default choice in type, colour, motion or voice), one charm moment (DELIGHT-compliant empty/success/404 state), a declared illustration/icon system (ASSET003), a voice (voice.toml). These are presence checks, not taste judgements, so they can gate; the content of the choice is free.
4. Taste prompts (advisory T4): SLOP-family and review-packet questions asked of a human or VLM ("what would you remove?"). Never gate; recorded as ack in crunk.lock with date.
Profiles tune layers 2-4 only. This resolves the tension: soundness is bounded and non-negotiable, uniqueness is required to exist but never prescribed in content.

---

# New designer and practitioner vetting (not previously vetted)

Verdicts based on what I found in this run; most vetted via secondary sources, so grade B at best.
- Stephen Palmer (common region): accept as scientific basis for GEST; primary paper available. Grade A.
- William Cleveland and Robert McGill: accept for VIZ rules with the caveat in F3.2. Grade A.
- Jonathan Hoober (thumb zones): accept only as context; data dated 2013. Grade C.
- Addy Osmani (touch ergonomics): accept as counterweight to thumb zones. Grade B.
- Utopia authors (James Gilyead, Trys Mudford): accept as the reference for fluid scale derivation. Grade B.
- W3C COGA task force: accept as objectives source; reject treating them as testable until statements mature. Grade B.
- Tricorder authors (Sadowski et al.): accept for false-positive methodology. Grade A.
- Brittany Johnson et al.: accept for developer-adoption barriers. Grade A.
- Stylelint, Lighthouse, Carbon maintainers: accept as structural precedents only; their rule content is not design evidence. Grade A for behaviour.
- Rejected as sources: AI-licensing explainer blogs and compliance-vendor blogs as primary authority; use only as pointers to verify.

---

# New rule ids (checked against runs 1 and 2 and the existing list)

GEST001-003; VIZ001-003; TABLE001-004; NUM001-003; FONT001-004; TOKEN012-013; TINT001; COLOR005; ELEV001-002; TOUCH001-003; VEST001-002; COG001-004; BAND001-002; ASSET001-003; MAIL001-003; PRINT001-003; DELIGHT001-003; GRID001-002; DRIFT003-004; PLAT002; META001-003 (rule-metadata lints).

Run-2 unassigned items, now numbered:
- Optimistic-update rollback: STATE011 (an optimistic UI update must declare a rollback and an error surface).
- Long-copy heading spacing: CONTENT012 (headings in copy beyond a length need space/anchor structure; threshold in profile).
- Typed date/currency values: CONTENT013 (dates, currency and units must be typed values formatted by locale, not literals in copy).
- Checkout guest path: FORM004 (a flow with account creation before purchase must offer a guest path).
- Enter/exit asymmetry: MOTION004 (exit duration must be shorter than enter for the same element).
- No linear easing on layout-affecting motion: MOTION005.
- Baseline-driven fallback: PLAT002 (above).
- Icon metaphor gloss: CRAFT014 (each icon requires a recorded meaning gloss and a text label or accessible name; supports COG001).

Collision check: none of these appear in the existing list (A11Y001-002, BP, COLOR001-002, COMP, CONTENT001-007, CONTRAST, CRAFT001-013, EXPORT, GX, HUMAN, I18N001-002, LAYER, LAYOUT001-005, ORG001-006, RADIUS, RESP001, SCENE, SIZE, SLOP, SPACE, SPEC, STATE001-007, TOKEN002-010, TOKENS001, TW, TYPE001-003, WAIVE) nor in run 1 (A11Y003-011, FORM001-003, PLAT001, MOTION001-003, TOKEN011, STATE008-010, SLOP030-035, CONTENT008-011, COMP010, TYPE004-006, LAYOUT006, PERF001-003, RESP002, SEO001-005, THEME001, ICON001, ORG007, COLOR003-004, EXPORT004) nor run 2 (DEP001-003, SEC001-004, LINK001-003, DRIFT001-002, CONSENT, TRUST, THIRD, CARBON, VT, SDA, ANCH, CVD, LEGAL, I18N003-007, A11Y012-015).

---

# Structural proposals

S1. Rule metadata schema: every rule carries `evidence` (grade A-D plus dated source list in docs), `weight` (Lighthouse-style impact), `fp_budget` (target effective-FP rate, informed by the Tricorder 10% practice), `tier`, `relaxable` (floor or craft or taste), and `data_files`. A rule with evidence below B cannot be error severity or a gate (META001).
S2. Promotion ladder: taste prompt -> advisory -> craft error -> floor gate, requiring recall and FP numbers from the F3.20 corpora at each step; demotion if measured effective-FP exceeds budget.
S3. META002: waivers are first-class reportable events (like Stylelint `reportDisables`): per-run waiver count by family, and floor families cannot be waived inline.
S4. META003: message lint rejects embedded statistics and requires `explain` text stating mechanism, fix, and the decision key that silences it, because wording drives "not useful" outcomes.
S5. Summary never prints a single score; prints required-unresolved, outstanding T4 manual checks with last-ack date, and `not_run` per rule with reason.
S6. Dated, hashed, expiring data files (B7); stale data downgrades, never silently passes.
S7. Optional T5 networked tier and a `supply` pack sharing report format (B1, B2).
S8. Positive-requirements section in profiles.toml: signature, charm moment, illustration system, voice; presence-checked at gate time, contents free (B8).
S9. Three evaluation corpora per F3.20, with the known-good gallery drawn from already-vetted sources, run in CI on any rule or data change.
S10. Per-context tone tags on copy keys (DELIGHT002) so personality is machine-restricted to low-stakes contexts.
