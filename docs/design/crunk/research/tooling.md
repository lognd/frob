# crunk tooling research (2026-12-22)

> **Status:** draft | **Owner:** crunk | **Decisions:** none | **Audience:** contributor

Method: crunk.md and crate READMEs skimmed (crunk already plans: taffy+parley T1 solve, Playwright T2/T3 via gob-exec, axe-core T3, DTCG 2025.10 canonical tokens, `crunk serve` MCP, human ack lock, Figma/Penpot as interop targets). Web evidence is from search snippets only (about 14 searches, few page fetches). Anything marked UNVERIFIED needs a primary-source check before relying on it. Dates are as reported by the sources.

## 1. Candidates

### Renderers and browser drivers
| Tool | What / maturity / licence | How crunk uses it | Cost / risk | Verdict |
|---|---|---|---|---|
| Playwright (library) | Microsoft; Chromium/Firefox/WebKit; Apache-2.0; very active (2026 features incl. ARIA snapshots). `toHaveScreenshot` is built in, baselines in repo; docs warn output differs by OS/GPU/headless. | Already the T2/T3 renderer. Keep. Add: pin browser build, render in a pinned container for baselines, ARIA snapshot (`ariaSnapshot`) as a cheap text a11y-tree artifact, trace/video off by default, Firefox + WebKit as optional extra engines for cross-engine VIS rules. | Node dependency (already accepted). Cross-OS pixel drift: crunk must never compare PNGs across platforms; compare layout-solve JSON and same-container renders only. | ADOPT (already) |
| Playwright MCP (@playwright/mcp) | Microsoft, Apache-2.0. Fast moving: reports of 0.0.70 (Apr 2026), 0.0.75 (May 2026), 0.0.87 (reported 10 Dec 2026, adds change summaries after each action, response substitution). Accessibility-snapshot driven, not pixel driven. | CONSUME (not re-export). Agents already use it to look at a running app. crunk should not wrap it; instead crunk's agent guidelines tell agents: "use Playwright MCP to explore, `crunk` verbs to judge". Pre-1.0 and churning, so do not depend on its tool names in code. | Version churn; extension protocol break (extension must be 0.7.0). | TRIAL as recommended companion, document only |
| Chrome DevTools MCP | Google; Chrome stable only, Node 20.19+. Tools: performance traces (LCP/CLS/FCP condensed from ~30 MB to ~4 KB), `lighthouse_audit` (non-performance categories: a11y, SEO, best practices, agentic browsing; sources conflict on whether perf is included), network, console. | CONSUME as the perf/CWV investigator for agents; use its trace insight output as the model for crunk's own WEBPERF summaries (sparse summary first, drill down). | Needs real Chrome, not Chromium; tool surface may drift. | TRIAL (recommended companion) |
| Servo (embedded crate) | `servo` v0.1.0 crate (reported Apr 2026), `WebView`, pixel readback, `servo-shot` CLI renders URL/HTML to PNG on stable Rust; v0.5 mentioned by Phoronix (details UNVERIFIED). MPL-2.0. | Candidate pure-Rust T2 renderer: no Node, no Chromium download, deterministic fonts, can embed in the crunk binary. Good for "render this scene to a PNG for the agent" fast path. | Web-compat is partial; a pixel result is not what Chrome users see. Large build (SpiderMonkey/Stylo), long compile time, GPU/software GL requirements in CI. | TRIAL as optional `--engine servo` spike; do not make it the oracle |
| Blitz (DioxusLabs) | Stylo + Taffy + Parley + Vello; README says pre-alpha; blitz-html 0.3.0-alpha.4 (May 2026). Apache/MIT. Rust-native, matches crunk's taffy+parley stack. | The design already names it as a parity oracle between taffy-alone and Chromium. Useful because it shares crunk's layout crates, so divergence tells you whether crunk's style mapping or the engine is wrong. | Pre-alpha, missing CSS; no evidence found of a headless screenshot path beyond its renderer crate. | TRIAL (parity oracle only, behind a feature flag), re-evaluate each quarter |
| resvg | Pure-Rust SVG renderer; now under Linebender; relicensing from MPL-2.0 to Apache-2.0/MIT reported (Arch pkg Aug 2026 lists Apache-2.0 AND MIT; older mirrors still say MPL-2.0, so verify in repo); 0.48.x current. | Render SVG assets/icons/illustrations (not HTML) deterministically in-process: icon contrast, SVG a11y (title/desc), size budgets, and diffable PNG thumbnails for the gallery contact sheet with no browser. | SVG only, no HTML/CSS layout. | ADOPT (SVG assets) |
| wkhtmltoimage | Archived upstream, old WebKit (Qt WebKit), security issues. | none | Dead | SKIP |

### Visual regression services
| Tool | Status | Verdict |
|---|---|---|
| Playwright `toHaveScreenshot` | Free, in-framework; pinned-environment discipline required | ADOPT (implicitly: crunk's own pixel diff over Playwright PNGs, own thresholds, STATE005 style) |
| Chromatic | Storybook maintainers; SaaS; ~$179/mo entry (vendor roundup, UNVERIFIED) | SKIP as a dependency; crunk gallery/ack replaces its review flow. Offer a Storybook export path instead. |
| Percy (BrowserStack) | SaaS, ~$599/mo entry (UNVERIFIED), DOM upload re-render | SKIP |
| Lost Pixel | Team joined Figma, sunset announced 22 Apr 2026 (per a competitor's blog) | SKIP (dead) |
| Argos | OSS + hosted review, Playwright/Storybook friendly | SKIP for now; revisit only if hosted review of PNGs is wanted. Keep PNG artifacts + `crunk review` local. |

### Accessibility engines
| Tool | Notes | Verdict |
|---|---|---|
| axe-core | Deque, MPL-2.0, regular cadence (3 to 5 minors/yr); 4.11.x and 4.14.0 appear in 2026 notes (4.14.0 adds label-in-name check and EN 301 549 v4.1.1 groundwork; confirm on GitHub). WCAG 2.0 to 2.2 + best-practice tags. | ADOPT (already T3). Pin version in crunk.toml; record version in findings; map rule ids to crunk A11Y ids; load via Playwright `page.addScriptTag` from a vendored copy (offline, hash-pinned). |
| Lighthouse (13.x; 13.3.0 reported) | Apache-2.0. Wraps axe for a11y plus SEO/best-practices/perf. | TRIAL for WEBPERF/SEO/LAUNCH families (T3). Run via lighthouse npm or Chrome DevTools MCP. Use only lab metrics that are stable; fixed throttling profile; never a hard gate on a single run (median of N). |
| Lighthouse CI | UNVERIFIED current maintenance. | SKIP; crunk is its own CI runner and baseline store. |
| pa11y (v10 reported) | HTMLCS default (WCAG 2.0/2.1 standard) or axe runner. | SKIP: HTMLCS gives a second opinion but is WCAG 2.1 only; adds Node deps. Optional later. |
| IBM Equal Access checker | Apache-2.0, ACT implementer; no 2026 release info found; Radar dropped it. | TRIAL later as second-opinion engine (diverse failure modes catch different bugs) only after axe integration is solid. UNVERIFIED health. |
| eslint-plugin-jsx-a11y | Already planned for T0 TSX. | ADOPT (planned) |
| WebPageTest, web-vitals lib | No evidence found in this pass. web-vitals is tiny and in-page. | web-vitals: TRIAL inside Playwright for field-like CLS/INP assertions on scripted flows. WebPageTest: SKIP (service, UNVERIFIED status). |

### Design systems, tokens, color, type
| Tool | Notes | Verdict |
|---|---|---|
| W3C DTCG 2025.10 | First stable spec (Final CG Report 28 Oct 2025). Style Dictionary v5 (5.1.x reported), Terrazzo (@terrazzo/parser 2.4.0 full 2025.10 incl. resolvers) and Figma read it; Tokens Studio less confirmed. | ADOPT as canonical interchange (already decided). Use the DTCG files from the Style Dictionary and Terrazzo repos as conformance fixtures: import them, round-trip, diff. |
| Style Dictionary v5 | Amazon, Apache-2.0, Node. | TRIAL as a differential test oracle only (crunk exports CSS vars; compare to Style Dictionary output for same DTCG input). Do not make it a runtime dependency; crunk's Rust exporters stay. |
| Terrazzo | OSS, DTCG-first, has lint plugins and a CLI. | TRIAL as oracle and for its resolver tests; note overlap with crunk's TOKEN lints (a "competitor", read its rule names for gaps). |
| Tokens Studio | Figma plugin plus tooling; Figma-side authoring. | SKIP direct integration; covered by `crunk import dtcg`. |
| APCA / WCAG 3 | WCAG 3 still Working Draft (March and Sept 2026); contrast algorithm not settled (APCA vs alternatives such as DPS); Recommendation not expected before ~2028 to 2030. WCAG 2.x remains the legal standard. | ADOPT WCAG 2.2 ratio as the gate (as designed); implement APCA as advisory-only `contrast_model = "apca"` since it is a ~30-line formula; label as informational, never a fail. |
| culori (JS) / colorjs.io | Both CSS Color 4; Color.js has real gamut mapping (Verou, Lilley). | Use as test oracle for crunk-values Rust color math (OKLCH, sRGB<->OKLab, gamut-map, color-mix). In Rust, use the `palette` or own tiny implementation; avoid a JS runtime at T0. TRIAL as oracle. |
| Capsize / fontaine / Fontsource | Capsize metrics package (font metrics), fontaine fallback-metric generator (v0.5.0 reported), Fontsource (self-hosted OFL fonts npm). | ADOPT concepts and data: use `@capsizecss/metrics` (or `fontaine`) to feed `size-adjust`/`ascent-override` fallback checks (TYPE rule: fallback metric match limits CLS), Fontsource as the licence-clear font source recorded in `design/fonts.toml`. TRIAL for implementation. |

### Design tools and MCPs (consumed)
| Tool | Notes | Verdict |
|---|---|---|
| Figma MCP | Remote server `mcp.figma.com/mcp`; read design context, Code Connect, and `use_figma` write-to-canvas (remote only, Full seat, free in beta then usage-based); skills for write work; client support uneven. | TRIAL as consumed MCP for import (variables, components) and for human-facing canvas export; crunk stays source of truth. Never the check oracle (needs seat, network, auth, paid). |
| Penpot MCP | Penpot 2.15 shipped MCP (npm `@penpot/mcp`, free and open, hosted remote access); standalone repo archived 3 Feb 2026 and merged into main repo; Penpot 2.20 reported (Dec 2026, AI workflows, smarter tokens; UNVERIFIED). MPL-2.0, native DTCG tokens. | TRIAL as the preferred open interop (already listed first in the plan). Build `crunk import penpot` via Penpot's export plus token DTCG, not via MCP at first. |
| Storybook MCP / addon | `@storybook/addon-mcp` at localhost:6006/mcp; `@storybook/mcp` builds a server from components manifest (static analysis of CSF + prop types; Storybook 10.3 stable, 10.5 alpha). Chromatic can host the MCP. | TRIAL: for projects that use Storybook, consume its components manifest to fill COMP008 (code props vs spec) and the `[[code]]` mapping. Do not require Storybook. Also export crunk component specs to CSF stubs. |
| Excalidraw / tldraw | tldraw needs a production licence (per crunk.md). | Excalidraw: SKIP v1; tldraw SKIP. |

### Anthropic-side
- Claude Design (Anthropic Labs, launched 17 Apr 2026; June 2026 update imports design systems from GitHub/design files; Claude Code links `/design-sync` and `/design`; Sept 2026 note says it works in any conversation incl. Claude Code and the Artifacts tab, beta on paid plans; standalone claude.ai/design site reported open until 14 Dec 2026). Implication: agents will arrive with a design generator that outputs HTML/CSS prototypes. crunk's best fit: be the verifier for what these tools generate. Provide `crunk ingest` for generated HTML/CSS and a design-system file Claude Design can import (DTCG tokens plus agent-guidelines markdown). TRIAL (interop through files, no API dependency; product is a preview, details UNVERIFIED).
- Claude Code skills (a "frontend-design" skill, Claude in Chrome, built-in browser, computer use): present in this environment as skills (chrome-browser, built-in-browser, computer-use), but the web search found nothing citing them, so treat specifics as UNVERIFIED. Recommendation: ship crunk's own skill/agent guideline file (see below) rather than depend on third-party skills; document that agents may use Claude in Chrome or the built-in browser for exploratory looking, while verdicts come from `crunk check`. Computer use is too slow and non-deterministic for checks: SKIP for verification.
- MCP itself: stable, universal client support. crunk exposing `crunk serve` is correct.

### AI/vision design critique
- Research: UICrit (983 screens, 3,059 critiques, bounding boxes; few-shot plus coordinate-edge visual prompting gives ~55% improvement), Duan et al. visual prompting with iterative zoom patches, UIClip (CLIP-based quality score), a 2026 paper benchmarking MLLM-as-judge for UI/UX (WiserUI-Bench: pairwise preference vs real A/B tests) noting critiques often surface-level. No benchmark found for VLM visual-bug detection (UNVERIFIED gap).
- Conclusion: VLM critique is advisory, non-deterministic, and cannot be a gate. Best use: (a) deterministic checks decide; (b) crunk produces a compact "review packet" (annotated PNG with coordinate rulers, layout JSON, token list, a11y tree, findings so far, the rule catalogue for rubric) that the calling agent (already a vision model) reads; (c) the model's comments must be tied to bounding boxes and to a rule id or a "taste" bucket, then land as T4 Advisory findings feeding the human ack lock. crunk should not call an LLM itself (stays hermetic, no keys, no cost); the agent client does. Add a small eval set (known-bad screenshots) so the rubric is measured.

## 2. Proposed architecture

crunk renders itself (hermetic, fast, deterministic, no network):
- T0 static: tokens, DTCG, COLOR/CONTRAST (WCAG 2.2; APCA advisory), copy, component/screen specs, drift. Pure Rust.
- T1 solve: taffy + parley + bundled fonts; layout-solve JSON baselines committed; Blitz only as optional parity oracle.
- SVG/icon assets: resvg in-process.
- Contact sheets/thumbnails for gallery triage: derived from the layout-solve (SVG wireframe via resvg) when no browser available, so agents get a picture even at T1.

crunk drives but does not own (out-of-process via gob-exec, trust notice, pinned versions):
- T2/T3: Playwright + Chromium pinned (container digest), optional Firefox/WebKit; vendored axe-core (version and hash in the finding); Lighthouse (non-perf categories gated, perf advisory, median of N); web-vitals for scripted-flow CLS/INP; ARIA snapshot artifacts.
- Optional `--engine servo` once it passes the parity corpus.

crunk exposes (MCP, `crunk serve`):
- Sparse-first tools: `outline`, `node`, `search`, `check(only, tier, files)` returning findings for touched nodes only, `explain(rule)`, `render(screen,state,platform)` returning a PNG resource plus layout JSON, `review_packet(subject)`, `tokens`, `code_map`, `guidelines` (resource). Patch tool later. Resources for schemas. No ack tool (humans only, per 4.1). Return structured errors with next-step breadcrumbs. Pin `outputSchema` per verb; JSON only.

crunk consumes (documented, optional, never required for `crunk check`):
- Playwright MCP / Chrome DevTools MCP / Claude in Chrome for exploration; Figma MCP and Penpot (import/export); Storybook MCP manifest for code mapping. All are advisory inputs; verdicts stay in crunk's tiers.

Delegation rule: anything needed for a CI gate must run offline from pinned artifacts; anything needing an account, a GUI session, or a paid seat is interop only.

Quality of development process: parity corpus (scenes rendered by crunk-solve, Blitz, Chromium; thresholds in CI), differential tests vs Style Dictionary/Terrazzo (tokens) and culori/colorjs (color), axe-core fixture suite (WCAG 2.2 ACT test cases), seeded-bug gallery (each rule has a known-bad scene), and a VLM-critique eval set.

## 3. Ordered adoption plan
1. Lock the T2/T3 baseline: Playwright pinned container, vendored axe-core with hash, finding records engine and version; PNGs compared only within the same container; document in agent guidelines.
2. `crunk serve` MCP with sparse-first read tools and `check`/`render`/`explain`; add `review_packet`. Write the agent-guidelines resource and a skill file telling agents to use browser MCPs for looking and crunk for judging.
3. Differential oracles in CI: culori/colorjs.io for color math, Style Dictionary 5 and Terrazzo for DTCG round-trips, ACT axe fixtures; APCA as advisory `contrast_model`.
4. Lighthouse (non-perf) plus web-vitals as T3 WEB packs; perf advisory with median-of-N.
5. resvg for SVG assets and wireframe thumbnails (T1 picture without a browser).
6. Penpot import (DTCG first, then components), Figma variables export already planned; Storybook manifest ingest for COMP008.
7. Spikes (time-boxed, behind features): Servo `--engine servo`; Blitz parity oracle; IBM Equal Access as second a11y opinion; Capsize metrics for TYPE fallback rule.
8. VLM review: define rubric from the rule catalogue, annotated screenshot format with rulers/zoom patches, small eval set; findings are T4 advisory only.
9. Re-check quarterly: Playwright MCP stabilisation, Servo/Blitz maturity, WCAG 3 contrast choice, Claude Design interop surface.

## 4. Caveats
Searches returned snippets, several from vendor blogs; release dates for Playwright MCP, Penpot 2.20, axe-core 4.14, Lighthouse 13.3 and Servo versions are as reported and should be confirmed on GitHub/npm before pinning. Claude in Chrome, frontend-design skill, IBM Equal Access, Lighthouse CI, WebPageTest were not covered by usable results.
