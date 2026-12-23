# crunk research run 2 of 3

> **Status:** draft | **Owner:** crunk | **Decisions:** none | **Audience:** contributor

Scope: thin territory only. Nothing from run 1 (F1.1-F1.54, its rule ids, its designers) is repeated. "extends F1.n" marks an overlap where only the new part is stated. Evidence grades: P = primary (spec, paper, vendor docs), S = secondary coverage of a primary, O = opinion/practitioner, U = unverified. All evidence below comes from search snippets; no page was fully fetched, so quoted numbers should be re-checked at source before they go into a rule message.

New rule-id prefixes are proposed fresh (DEP, SEC, LINK, DRIFT, CONSENT, TRUST, THIRD, CARBON, VT, SDA, ANCH, CVD, LEGAL) plus continuations I18N003-006 and A11Y012-015, which do not collide with run 1 (A11Y003-011, I18N only had 001-002 existing).

---

## Part A. Process-level failure modes of prompt-to-site generation

### F2.1 Hallucinated dependencies (slopsquatting)
- Observation: 19.7% of 2.23M package names recommended across 16 LLMs did not exist; commercial models about 5.2%, open models 21.7%. 43% of hallucinated names recurred across runs, which makes them pre-registerable by an attacker.
- Sources: https://www.theregister.com/2025/04/12/ai_code_suggestions_sabotage_supply_chain/ (coverage of the USENIX Security 2025 paper).
- Root cause: the model pattern-completes plausible package names; recurrence is what makes it exploitable.
- Rule candidate: DEP001 every dependency in the lockfile resolves in the registry; DEP002 dependency younger than N days or with under N downloads is flagged for human review; DEP003 dependency count and install weight budget per profile (bloat).
- Existing crunk coverage: none (crunk checks design files, not manifests).
- Charm angle: indirect; a lean dependency list is what lets a site be fast and small enough to have personality.
- Evidence: S, older models. Direction solid, exact percentages dated.

### F2.2 Secrets and unprotected data access in client code
- Observation: scans of vibe-coded apps repeatedly find hardcoded keys in client JS and databases with row-level security off (about 1 in 5 apps with a service-role key in the bundle in one scan; 170 of 1,645 Lovable apps exposed data in another).
- Sources: https://www.wiz.io/blog/common-security-risks-in-vibe-coded-apps ; https://thenextweb.com/news/lovable-vibe-coding-security-crisis-exposed ; https://www.theregister.com/2026/02/27/lovable_app_vulnerabilities ; https://dev.to/birol_dev/we-scanned-40-ai-built-production-apps-30-criticals-8-leaking-apps-and-the-three-patterns-we-51ai
- Root cause: the prompt asks for "works", and putting the key where the code runs is the shortest path to working.
- Rule candidate: SEC001 secret-pattern scan over exported bundles and source (high-entropy tokens, known key prefixes); SEC002 service-role/admin key names forbidden under any client-bundled path; SEC003 required response headers declared in deploy config (CSP, HSTS, Referrer-Policy, X-Content-Type-Options, frame-ancestors); SEC004 third-party script/stylesheet carries SRI hash or is vendored.
- Existing coverage: none.
- Charm angle: none directly; trust is a precondition for charm.
- Evidence: O/U. Vendor and blog scans, small samples, self-selected. Indicative only. HSTS prevalence ~25-28% in 2022 (https://almanac.httparchive.org/en/2022/security) shows even human sites skip headers.

### F2.3 Dead controls and unresolved routes
- Observation: generated pages ship buttons with no handler, `href="#"`, and links to routes that were never generated. AI assistants send users to 404 URLs roughly 3x more than Google (2.38% vs 0.84%, 16M URLs).
- Sources: https://ahrefs.com/blog/how-often-do-ai-assistants-hallucinate-links . No source found specifically on `href="#"` frequency.
- Root cause: each page is generated in isolation with no route table to check against.
- Rule candidate: LINK001 every `<a href>` and form action resolves to a screen declared in the flows file or to an allowed external; `#`, `javascript:void(0)` and empty handlers on buttons forbidden; LINK002 every flow edge has a reachable target screen and every screen has an inbound edge (no orphans); LINK003 external URLs and asset URLs return 2xx in an opt-in networked tier.
- Existing coverage: flows and screens exist in crunk but run 1 did not report a link-graph check; closest are STATE and COMP (not link resolution). This extends F1.1 (clickable divs) by checking the destination, not the element.
- Charm angle: a 404 page and an empty state with character are only reachable if routing is honest first.
- Evidence: P for Ahrefs (vendor, large sample), U for the dead-button claim.

### F2.4 Cross-page inconsistency and regeneration drift
- Observation: LLM output varies run to run even at temperature 0: in one study of 829 problems the share of tasks with zero equal outputs across requests was 60-73%; accuracy varied up to 15% across runs. Nothing found directly on multi-page UI consistency.
- Sources: https://arxiv.org/html/2308.02828v2 ; https://arxiv.org/pdf/2408.04667v5
- Root cause: no memory of earlier pages; each regeneration re-decides spacing, radii, copy tone.
- Rule candidate: DRIFT001 across all screens, the set of distinct values for spacing, radius, font-size and colour must be a subset of tokens (cross-page, not per-file); DRIFT002 a regeneration diff report: any token, component signature or copy key that changed without an accompanying design-file change is a failure.
- Existing coverage: extends STATE004/005 (render-ledger/state-diff) and COMP009 to whole-site and cross-regeneration scope. TOKEN rules check values per file.
- Charm angle: a consistent site reads as authored; drift is the fastest way for generated sites to look generated.
- Evidence: P for non-determinism, U for the design-consistency application.

### F2.5 Missing build and deploy path
- Observation: no sourced figure. Treated as a hypothesis from the security scans (F2.2): apps ship from a dev server.
- Rule candidate: EXPORT-adjacent check that a production build command exists and succeeds headless; deferred to run 3 to place.
- Evidence: U. Listed only for completeness.

---

## Part B. Interaction design and motion craft

### F2.6 Cross-document view transitions have three traps
- Observation: needs `@view-transition` on both pages, same-origin only; Chrome 126+, Safari 18.2+, not Firefox; a 4 s navigation timeout skips the transition. A JS matchMedia guard does not cover cross-document transitions, so reduced motion needs a CSS guard.
- Sources: https://developer.chrome.com/docs/web-platform/view-transitions/cross-document ; https://core.trac.wordpress.org/ticket/64529 ; https://shopify.dev/docs/storefronts/themes/best-practices/performance/cancel-view-transitions-on-interaction ; https://developer.chrome.com/blog/view-transitions-misconceptions
- Root cause: models write the same-document JS API pattern for a multi-page site.
- Rule candidate: VT001 `@view-transition` present on every page of a site or none (half-opt-in breaks it); VT002 any `@view-transition` or `::view-transition-*` rule must sit inside `@media (prefers-reduced-motion: no-preference)`.
- Existing coverage: extends F1 motion-policy (CRAFT010 plus MOTION001-003) to a mechanism run 1 did not name.
- Charm angle: a page-to-page morph of one shared element (a card becoming a header) is a signature move, cheap on a multi-page site.
- Evidence: P.

### F2.7 Scroll-driven animation: reduced motion is not "no animation"
- Observation: CSSWG declined to force-disable scroll-linked animation under reduced motion, so authors own it; the guidance is `@supports (animation-timeline: scroll())` plus a no-preference query, and reduced motion should swap to a calmer alternative rather than strip all feedback.
- Sources: https://developer.chrome.com/docs/modern-web-guidance/guides/ui-behaviors/scrollytelling ; https://developer.chrome.com/blog/nrk-casestudy
- Rule candidate: SDA001 any `animation-timeline` declaration must be inside both `@supports` and a no-preference media query, and the base state must be the finished, readable state (content visible without the animation).
- Existing coverage: F1 covers uniform fade-up entrances and blanket resets; this is the progressive-enhancement base-state rule.
- Charm angle: scroll-linked reveals tied to the content's meaning (a timeline that actually advances with time) are the opposite of generic fade-up.
- Evidence: P. No empirical scrolljacking study found; do not cite a number.

### F2.8 Anchor positioning, popover and interest invokers: specific failure shapes
- Observation: implicit anchors via popovertarget/interestfor make explicit anchor-name usually unnecessary; flip fallbacks need `position-try-fallbacks`; resetting inset/margin without `@supports` strands a popover at (0,0) in unsupporting browsers; do not move focus on interest (WCAG 3.2.1); drive aria-expanded from the popover toggle event; default interest delay is about 0.5 s.
- Sources: https://developer.chrome.com/docs/css-ui/anchor-positioning-api ; Chrome modern-web-guidance guides on popover and interest invokers.
- Rule candidate: ANCH001 anchor-positioned elements must have a `position-try-fallbacks` and an `@supports` base layout; ANCH002 no `focus()` call from interest/hover handlers.
- Existing coverage: extends F1 (overlays not native dialog/popover) to the positioning layer.
- Charm angle: tooltips and menus that flip gracefully at viewport edges read as polish.
- Evidence: P (vendor docs).

### F2.9 Easing carries the feel; duration is a range, not a rule
- Observation: easing is the strongest link from classical animation to UI (asymmetric acceleration and deceleration; linear is the failure case). Design-system numbers: GitLab ~200 ms for hover/focus and 500 ms for active feedback; Sprout 0.15/0.3/0.6 s; SAP under 100 ms reads as immediate and 100 to 1000 ms as fluid. The Disney 12 principles transfer only partly.
- Sources: https://m1.material.io/motion/duration-easing.html ; https://seeds.sproutsocial.com/visual/motion/ ; https://design.gitlab.com/product-foundations/animation-feedback ; https://www.sap.com/design-system/fiori-design-web/v1-154/foundations/interaction/timing ; https://medium.com/ux-in-motion/ui-animation-principles-disney-is-dead-8bf6c66207f9
- Root cause: models pick `0.3s ease` everywhere.
- Rule candidate: taste only for the durations; mechanically checkable: exit duration shorter than enter duration for the same element, and no `linear` easing on position/size transitions. Both are new relative to F1 easing tokens.
- Existing coverage: extends F1 easing tokens; nothing yet checks enter/exit asymmetry.
- Charm angle: easing personality (a slight overshoot reserved for one affirmative moment) is the cheapest identity in motion; ties to CRAFT003 one-moment.
- Evidence: O/P mix. Design-system specs, not measured outcomes. The "Disney is dead" article is opinion.

### F2.10 Optimistic UI is conditional
- Observation: show the expected result immediately only when success is likely and rollback is cheap; Duolingo advises against it for monetised or critical outcomes.
- Sources: https://blog.duolingo.com/frontend-prediction/ ; https://www.algolia.com/blog/engineering/maintaining-speed-perception-with-neuralsearch-and-optimistic-ui/
- Rule candidate: STATE-family candidate (id to be assigned in run 3; not STATE008-010): any optimistic update path must declare a rollback state and an error message key in the component state file; forbidden on actions tagged payment or destructive.
- Existing coverage: STATE001-007 require error/empty states but have no notion of rollback.
- Charm angle: instant feedback that gently reverts with a human line ("That didn't save. Back to how it was.") is more memorable than a spinner.
- Evidence: O (practitioner).

### F2.11 Reading patterns: the F-pattern is a failure mode, layer-cake is the target
- Observation: NN/g's eyetracking work (three studies, 500+ participants) documents the layer-cake pattern (fixations on headings and subheadings; most effective scanning) and a commitment pattern (reading nearly every word, driven by trust and motivation) beside the F-pattern. The F-pattern appears when structure is poor.
- Sources: https://www.nngroup.com/articles/layer-cake-pattern-scanning/ ; https://www.nngroup.com/articles/f-shaped-pattern-reading-web-content/ ; https://www.nngroup.com/reports/how-people-read-online-eyetracking-evidence/
- Rule candidate: CONTENT-family candidate: every section of long copy must open with a heading or subheading, and no run of body text between headings above N words; mechanically checkable. Overlaps F1 heading semantics only in that headings exist; this adds spacing between them.
- Charm angle: low; this is legibility.
- Evidence: P (NN/g reports), full text not read.

---

## Part C. Information architecture, content design, i18n

### F2.12 Text expansion beyond a pseudo-locale
- Observation: German and Dutch run about 30% longer, Finnish and Hungarian about 50%; strings under 10 characters grow 100-200% (IBM table, secondary); long compounds do not wrap and overflow fixed-width boxes.
- Sources: https://www.w3.org/International/articles/article-text-size/index.en
- Rule candidate: I18N003 render every component with a +50% pseudo-expansion and, for short labels (under 10 chars), +150%, and assert no clipping, overlap or horizontal scroll; I18N004 no fixed `width` on a text container; use `min-inline-size` or content sizing; include a deliberate unbreakable-compound test string with `overflow-wrap`/`hyphens` coverage.
- Existing coverage: extends I18N001 (pseudo-locale) with the short-string multiplier and the unbreakable-word case.
- Charm angle: a button that reflows gracefully in German is the same craft as one that fits in English.
- Evidence: P for the 30%/50% figures, S for the short-string table.

### F2.13 RTL: a mirror-list, not a mirror-all
- Observation: use logical properties on the inline axis; mirror directional icons; do not mirror text, numbers, checkmarks, media controls or logos; `:dir(rtl)` for pre-mirrored assets; `<bdi>` for fragments of unknown direction.
- Sources: https://firefox-source-docs.mozilla.org/code-quality/coding-style/rtl_guidelines.html ; https://specification.website/spec/i18n/rtl-support/ (secondary)
- Rule candidate: I18N005 physical `left/right/margin-left/padding-right` flagged outside an allowlist; I18N006 icon registry declares per icon `mirror: true|false`; arrows and chevrons default true, checkmarks and play false.
- Existing coverage: none for RTL (I18N001-002 are pseudo-locale and a second check).
- Charm angle: low.
- Evidence: P (Mozilla guidelines).

### F2.14 CJK: `lang` plus a font that matches
- Observation: Han unification means the same code point renders different regional glyph shapes; correct shape needs `lang` and a suitable font.
- Sources: https://www.w3.org/International/questions/qa-css-lang
- Rule candidate: I18N007 every text node in a CJK script carries a `lang` ancestor and the resolved font stack lists a font covering that region; flag fallback to a generic. Note: I did not confirm `text-spacing-trim` support, so that is not proposed.
- Evidence: P.

### F2.15 Locale-aware dates, numbers, currency
- Observation: "10/12/2025" is ambiguous (October 12 vs December 10); Intl APIs format by locale; currency is independent of locale (a French user can view a USD invoice); a date without a time zone has two values.
- Sources: https://www.w3.org/International/articles/intl/index.en.html ; https://www.w3.org/International/questions/qa-number-format.en.html ; https://intlayer.org/blog/date-time-number-formatting-locales.md (third-party). No source found on ISO 8601 display guidance.
- Rule candidate: CONTENT-family candidate: no literal date or currency strings in copy files; they are typed values formatted at render with a declared locale and currency code from content, never inferred from locale.
- Existing coverage: CONTENT rules cover copy keys, glossary, banned words, not typed values.
- Evidence: P for API behaviour, O for the locale-vs-currency point.

### F2.16 Plain language and error craft: what is and is not evidenced
- Observation: GOV.UK targets a reading age of about nine, but I found no underlying study and DfE dropped reading-age measures in its 2025 plain-language standard; error messages should be plain, positive, to the point; test with limited-English users. Mailchimp: tone varies with the reader's emotional state and "clarity over entertainment".
- Sources: https://www.gov.uk/guidance/content-design/writing-for-gov-uk ; https://dfedigital.blog.gov.uk/2025/03/19/introducing-the-dfe-plain-language-standard/ ; https://designsystem.parliament.uk/how-tos/writing-error-messages/ ; https://design.homeoffice.gov.uk/content-style-guide/designing-for-limited-english ; https://styleguide.mailchimp.com/voice-and-tone/
- Rule candidate: do not hard-gate on a readability score. Mechanical: each error message key must contain a next action (a verb phrase) and must not contain an unexplained code; voice file may declare a tone ladder keyed by state (error is the plainest tier).
- Existing coverage: CRAFT013 voice file present, CONTENT006 banned words. Neither ties tone to state.
- Charm angle: humour only in low-stakes states; the Mailchimp rule is the principled limit on charm.
- Evidence: P for the guidance, U for any numeric reading-age threshold.

---

## Part D. Trust, ethics, privacy, weight

### F2.17 Consent banners: the data say the default decides
- Observation: only 11.8% of scraped EU consent banners met minimal legal requirements; removing the first-layer opt-out button raised consent by 22-23 percentage points. A 2025 working paper found a banner maximising consent lifted welfare 11% while cutting consent 17%.
- Sources: https://arxiv.org/pdf/2001.02479 ; https://sics.haas.berkeley.edu/pdf_2025/paper_ffl.pdf (preprint) ; https://usenix.org/system/files/usenixsecurity24-bielova.pdf
- Rule candidate: CONSENT001 reject-all is present on the first layer with the same size, weight and contrast tier as accept-all; CONSENT002 no pre-ticked optional categories; no non-essential script runs before consent (a network-tier test).
- Existing coverage: none. Closest is F1 fake proof (different thing).
- Charm angle: an honest, brief, well-written banner is rare and visible.
- Evidence: P (2020 CHI), P preprint (2025).

### F2.18 Fake urgency and the FTC taxonomy
- Observation: the FTC's 2022 report names eight dark-pattern categories including fake countdown timers and false scarcity.
- Source: https://www.ftc.gov/system/files/ftc_gov/pdf/P214800%20Dark%20Patterns%20Report%209.14.2022%20-%20FINAL.pdf . No prevalence figures there; the confirmshaming label was not confirmed from the report.
- Rule candidate: TRUST001 any countdown or "only N left" element must bind to a declared data source in the content file; hard-coded numbers and timers that reset on load are errors.
- Existing coverage: extends F1 fake proof from testimonials/logos to urgency and scarcity.
- Evidence: P for the categories, U for prevalence.

### F2.19 Third-party weight and the carbon proxy
- Observation: median 83 third-party requests on desktop and 79 on mobile (top 1000: 129 and 106); the crawl does not scroll so lazy loads are undercounted. Sustainable Web Design v4 uses 0.055 kWh/GB data centre, 0.059 network, 0.080 devices, but per-view estimates range widely (0.08 to 1.76 g) and bytes are only a proxy.
- Sources: https://almanac.httparchive.org/en/2025/third-parties ; https://sustainablewebdesign.org/estimating-digital-emissions/ ; https://www.debugbear.com/blog/website-carbon-emissions
- Rule candidate: THIRD001 third-party origin budget per profile (count and bytes) with each origin listed in a manifest and justified; CARBON001 advisory only: report grams from bytes with the model version stamped, never a gate on the absolute number.
- Existing coverage: F1 PERF001-003 covers CWV and images, not origins.
- Charm angle: see F2.24, size clubs.
- Evidence: P for Almanac, S for the model; honesty about uncertainty is part of the rule.

### F2.20 JavaScript cost is a device distribution problem
- Observation: in 2017 a high-end phone parsed one news site's JS in about 4 s versus about 13 s on a Moto G4; in 2019 a median phone ran one social site's JS 3-4x slower than a flagship and a sub-$100 phone over 6x slower; cost shifted toward download and execution.
- Sources: https://v8.dev/blog/cost-of-javascript-2019 ; https://medium.com/@addyosmani/7d8950fbb5d4
- Rule candidate: ties to DEP003 and THIRD001: a JS-bytes budget measured under CPU throttling (a 4x-6x slowdown profile) rather than on the build machine.
- Existing coverage: F1 PERF001-003 are lab-metric rules; the throttling multiplier is new.
- Evidence: P but 2017-2019 data; direction durable, numbers dated.

### F2.21 Checkout and account friction (only if the site has commerce)
- Observation: Baymard: 18% of 1,026 US adults abandoned an order for not wanting to create an account; strict password rules linked to up to 19% abandonment among returning users with sign-in trouble; 39% abandoned over extra costs at checkout; average cart abandonment 70.22%; 47% of sites (2023) or 62% (later page) fail to make guest checkout most prominent. Figures differ between editions.
- Sources: https://baymard.com/learn/reduce-cart-abandonment ; https://baymard.com/blog/make-guest-checkout-prominent ; https://baymard.com/blog/current-state-of-checkout-ux ; Amazon Pay summary (secondary, 2017 data).
- Rule candidate: FORM-family candidate: a flow of type checkout must offer a guest path as the primary option and show total cost before the final step. Run 3 should assign an id.
- Evidence: P (Baymard, paywalled detail), S for the Amazon Pay numbers.

### F2.22 Legal footers and the European Accessibility Act
- Observation: the EAA became enforceable 28 June 2025; EN 301 549 v3.2.1 (WCAG 2.1 AA) gives presumption of conformity; the Commission notes no automated tool covers all of WCAG; transition rules for existing services are inconsistent across sources.
- Sources: https://www.dwt.com/insights/2025/07/european-accessibility-act-digital-products ; https://www.levelaccess.com/blog/eaa-compliance-in-2026-how-enforcement-has-evolved-and-what-to-expect-next/
- Rule candidate: LEGAL001 a profile flag `jurisdiction = eu` requires an accessibility statement route, privacy policy route and contact route in the flows file, and reports remaining WCAG criteria as HUMAN items (extends HUMAN001-002) because automation cannot clear them.
- Existing coverage: HUMAN001-002 exist but are not jurisdiction-linked.
- Evidence: S, law firm and vendor blogs. Not legal advice; verify baseline in run 3.

### F2.23 WCAG 2.2 criteria not covered by run 1
- Observation: 2.5.7 Dragging Movements (AA), 3.2.6 Consistent Help (A), 3.3.7 Redundant Entry (A), 3.3.8 Accessible Authentication (AA). Run 1 cited only 2.5.8.
- Source: https://www.w3.org/WAI/standards-guidelines/wcag/new-in-22/
- Rule candidates: A11Y012 any draggable or sortable component declares a single-pointer alternative (button or menu); A11Y013 the help/contact link appears in the same relative position on every screen (a cross-screen check using the flows file); A11Y014 a flow asking for the same field twice must carry the value forward or offer autofill; A11Y015 login/auth screens must not require cognitive-function tests (paste must be allowed in password and code fields, no transcription captchas).
- Existing coverage: none.
- Charm angle: none; these are the inclusion floor.
- Evidence: P.

---

## Part E. Perception and cognition

### F2.24 Hick's law is routinely misapplied
- Observation: it models choice among ordered or well-learned options (log-time decision); it does not apply to unordered lists, which are scanned linearly, and it does not support "fewer items is always better".
- Sources: https://ixdf.org/literature/article/the-hick-hyman-law-an-argument-against-complexity-in-user-interface-design ; https://en.wikipedia.org/wiki/Hick%27s_law
- Rule candidate: none; this is a guard. Do not add a hard menu-item-count rule; rank nav by grouping and label clarity. Extends F1.45 (Fitts/Hick basics): it argues for removing any count threshold from ORG007 and replacing it with a grouping and label-uniqueness check.
- Evidence: P/S. The Fitts misapplication search found nothing; no claim made.

### F2.25 Colour vision deficiency as a test, not just a ratio
- Observation: about 8% of European men and 0.4-0.5% of women have a colour-vision deficiency; 4-6.5% in Chinese and Japanese men.
- Source: https://pubmed.ncbi.nlm.nih.gov/22472762/
- Rule candidate: CVD001 render each state pair (success/error, selected/unselected, chart series) under protan, deutan and tritan simulation and require a minimum difference (not just contrast against the background). Extends F1's non-colour state channel by testing the result instead of requiring a second channel exist.
- Charm angle: palettes designed to survive simulation tend to be more distinctive than defaults.
- Evidence: P for prevalence. Threshold values are for run 3 to choose.

### F2.26 Not covered (searches thin)
Gestalt, ageing and low vision, vestibular beyond WCAG 2.3.3, touch-gesture design beyond 2.5.7, and low-bandwidth rendering produced no usable sources in this run. Do not treat absence as evidence.

---

## Part F. Platform features as opportunity and misuse

### F2.27 Newly available features need a fallback contract
- Observation: container queries are Baseline widely available (August 2025 digest); `@scope` became Baseline newly available in December 2025; `light-dark()` requires a `color-scheme` value, and unsupporting browsers revert the colours to initial values (Adobe tracker: use with caution); `:has()` can hurt performance in dynamic updates when anchored to broad elements (MDN), though one author measured no cost. Sources disagree on the date `:has()` reached widely available (February vs June 2026), so I did not pick one.
- Sources: https://web.dev/blog/baseline-digest-aug-2025 ; https://web.dev/blog/web-platform-12-2025 ; https://shadow-dom-css.adobe.com/ ; https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:has ; https://bugzilla.mozilla.org/show_bug.cgi?id=2083741
- Rule candidate: platform-support check driven from a versioned Baseline data file (not hand-written): feature used with Baseline status below the profile's target must have an `@supports` branch or a declared fallback; `light-dark()` without `color-scheme` is an error; `:has()` with a bare universal or `body` subject is a warning.
- Existing coverage: F1 THEME001 and PLAT001 cover dark mode and platform basics; the status-driven approach is new, and run 1's rule is hand-listed.
- Evidence: P (web.dev, MDN); dates conflicting, flagged.

---

## Part G. Brand and distinctiveness

### F2.28 Disciplined brutalism is usable; anti-design is not
- Observation: NN/g finds brutalism and neobrutalism raise usability cost when they break conventions; one academic study (Palacios) found striking visuals do not equal user-centred design; a reported 2026 study (secondary) found disciplined grid brutalism usable while chaotic anti-design struggled.
- Sources: https://www.nngroup.com/articles/brutalism-antidesign/ ; https://www.nngroup.com/articles/neobrutalism/ ; https://cris.pucp.edu.pe/en/publications/web-brutalism-assessing-usability-of-an-ugly-web/
- Rule candidate: taste only, as a profile dial: a "distinctiveness" profile may relax SLOP rules about sameness, but never A11Y, STATE or LINK rules. Make that precedence explicit in the profile spec.
- Existing coverage: profiles exist; the precedence between charm and correctness is not stated in what I read.
- Evidence: P for NN/g and Palacios, S for the 2026 study.

### F2.29 Awards are not a quality proxy
- Observation: Awwwards weights are Design 40, Usability 30, Creativity 20, Content 10; accessibility and performance are not separate criteria. A small analysis of 10 mobile nominees exists; no rigorous large study found.
- Sources: https://www.awwwards.com/mobile-guidelines ; https://blog.greenspector.com/en/analysis_sites_nominated_mobile_excellence_awwwards/ ; https://radar.zurb.com/article/your-award-winning-site-might-be-locking-people-out (opinion)
- Rule candidate: none. Guidance for the design corpus: never train a taste score on award sites without filtering by measured a11y and weight.
- Evidence: P for the weights, U for any effect size.

### F2.30 Constraint as identity: the size clubs
- Observation: 1MB Club, 512KB Club (showcases what can be done within 512KB and rejects sites that are too bare), 250KB Club, and Neocities (765,600+ sites, April 2024) show a stable community identity built on a budget. The 512KB Club was handed over in late 2025.
- Sources: https://kevquirk.com/sunsetting-the-512kb-club
- Rule candidate: a profile budget as a creative brief: a "tiny" profile with a hard byte cap, one font file, no JS or JS under N KB. The charm test is that the cap forces choices (system font stack plus one display face) that read as voice.
- Evidence: O. Directories, not analysis.

### F2.31 Kare, new detail only
- Observation: the Happy Mac was a "something is happening" indicator, so the loading state carried personality; she dropped a copy-icon cat pun because puns do not translate.
- Source: https://web.stanford.edu/dept/SUL/sites/mac/primary/interviews/kare/trans.html
- Rule candidate: CRAFT-family candidate: icon and illustration metaphors are registered with a gloss, and any pun or culture-specific metaphor is flagged for I18N review.
- Evidence: P (interview). No measured outcome data for microinteraction delight was found; do not claim an effect.

---

## Designer and source vetting (new names only)

| Name | Real famous work | Measured/verified effect | Verdict |
|---|---|---|---|
| Richard Turley | Bloomberg Businessweek art direction from 2011; SPD Magazine of the Year 2012; Creative Review studio of the year 2013 | Awards, editorial-and-design as one team; left 2014; print, not web | Accept for the editorial-plus-design-in-one-team model; do not generalise to web rules |
| NN/g (brutalism and neobrutalism articles, eyetracking reports) | Layer-cake/commitment patterns; usability cost of convention-breaking | 500+ participant eyetracking base; brutalism pieces are expert analysis | Accept (distinct pieces from the run-1 NN/g vetting) |
| Willenskomer (UI motion) | Essay arguing Disney principles solve a different problem | Opinion only | Accept as a caution, not a source of numbers |
| Size-club curators (1MB, 512KB, 250KB) | Directories with budgets | Community scale (Neocities 765,600+ sites) | Accept as constraint exemplars; no usability claims |
| Kev Quirk, Brad Taunt | Club maintainers | none | Weak; cite the clubs, not the people |
| Awwwards | Scoring weights 40/30/20/10 | No a11y or perf criterion | Reject as a quality proxy |
| Ahrefs, Baymard, Web Almanac/HTTP Archive | Large-sample studies | 16M URLs; checkout benchmarks; crawls | Accept as data sources with the caveats stated |
| Pentagram or any agency identity claims | Not searched with results | Nothing verified | Rejected for lack of evidence; do not cite |

## Proposed rule ids (none collide with run 1)

DEP001-003, SEC001-004, LINK001-003, DRIFT001-002, CONSENT001-002, TRUST001, THIRD001, CARBON001 (advisory), VT001-002, SDA001, ANCH001-002, CVD001, LEGAL001, I18N003-007, A11Y012-015. Unassigned candidates for run 3: optimistic-update rollback (STATE-family), long-copy heading spacing (CONTENT-family), typed date/currency values (CONTENT-family), checkout guest path (FORM-family), enter/exit asymmetry and no-linear-on-layout (MOTION-family), baseline-status-driven fallback check (PLAT-family), icon metaphor gloss (CRAFT-family).

## Open questions for run 3

1. Does crunk model a route/link graph from flows, and should LINK001-003 live in crunk or in a separate crate? DEP and SEC concern manifests and bundles, not design files; which tool owns them?
2. Which accessibility baseline: WCAG 2.1 AA (EAA via EN 301 549 v3.2.1) or 2.2? Needs a legal read.
3. Should networked checks (LINK003, dependency registry lookups, consent-before-scripts) form an opt-in tier so the default batch stays hermetic?
4. How should unverified or dated numbers be handled in rule messages (e.g. slopsquatting percentages, carbon grams)? Proposal: messages state the rule and the mechanism, never a statistic.
5. Carbon: advisory only or a gate? The model is a proxy with a wide error band.
6. Ban lists, Baseline status and prevalence data as versioned data files with a refresh date (extends F1.17).
7. Charm-versus-correctness precedence in profiles (F2.28): which rule families can a distinctiveness profile never relax?
8. Gaps this run could not fill: Gestalt, ageing and low vision, vestibular, touch gesture design, low-bandwidth rendering, hallucinated licences, illustration and photography direction, texture. Search with different terms or fetch full pages.
9. Verify by full-page fetch before use: layer-cake details, FTC confirmshaming wording, Baymard figures (editions differ), the 2026 brutalism study, `:has()` Baseline date.
