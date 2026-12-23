# Why crunk: what each part catches

> **Status:** current | **Owner:** crunk | **Decisions:** none | **Audience:** user

Crunk is the checker for a project's visual and interaction design: the colours, type, spacing, layout, components, screens, copy and accessibility that make up what people actually see and use. It keeps three things in agreement: the written design (tokens, components, screens), the code that implements it, and the rules of readable, usable interfaces. Each card below is closed by default. Open one to see what a rule family catches, why it matters in plain words, a real story (a public source, or a commit from this repository), and the rule ids and commands that catch it.

Every rule id links to its generated page under [docs/reference](../reference/rules/). Every story is either linked to a source that was fetched and read, or names a commit hash that you can check with `git show <hash>`. Where no public story could be verified, the card says so. Stories describe what a source reports and do not claim that crunk would have prevented the incident.

Companion pages: [why grimble](grimble.md), the [crunk guide](../guides/crunk.md) and the CLI list in the [crunk reference](../reference/cli/crunk.md) (`crunk --help`).

## Readable and usable by everyone

<details>
<summary><strong>Contrast</strong>: text and role pairs that are hard to read (CONTRAST001, CONTRAST002)</summary>

**What it catches.** A palette role pair below its contrast floor, and text in a scene that is hard to read against what it sits on (including translucent colours and opacity).

**Why it matters.** Low contrast is not a matter of taste. It is the difference between a screen a tired, older or low-vision person can read and one they cannot, and it is cheap to check by computation.

**Real story (public).** WebAIM's annual survey of the home pages of the top one million sites (the 2026 report, from an analysis in February 2026) found low-contrast text on 83.9% of pages, up from 79.1% in its 2025 report. It is the highest figure in the list of problems the report gives. Source: [WebAIM Million](https://webaim.org/projects/million/) (fetched).

**Real story (public, legal).** In Robles v. Domino's Pizza, a blind customer said he could not order food on the company's website and mobile app with screen-reading software; the Ninth Circuit's ruling stood after the US Supreme Court denied Domino's petition for certiorari on 7 October 2019, and the case went back to the district court. Source: [SCOTUSblog case page](https://www.scotusblog.com/cases/case-files/dominos-pizza-llc-v-robles/) (fetched: question presented, parties and the denial date); the detail on the underlying complaint comes from a search summary of press coverage, not from the opinion itself, which could not be read as text. The case is about screen-reader access, not contrast specifically; it is included here because it shows that interface access has legal consequences in the US.

**Real story (this repository).** `cd9c5c1fa5` "fix(crunk): run the crunk-web pack, clean fresh init, honest fix and contrast, coverage notes" (2026-12-06). Its body: CONTRAST002 now honours opacity and CONTRAST001 composites translucent colours, so a pair that looked fine as two hex values but was drawn through a see-through layer is judged as drawn. `d058b39ff3` (2026-12-02) made CONTRAST002 honour visibility.

**Caught by.** [CONTRAST001](../reference/rules/CONTRAST001.md), [CONTRAST002](../reference/rules/CONTRAST002.md). Commands: `crunk check`, `crunk explain CONTRAST001`.

</details>

<details>
<summary><strong>Names and structure for assistive technology</strong>: unnamed controls, skipped heading levels, silent route changes (A11Y001, A11Y002, A11Y104)</summary>

**What it catches.** A control with no name a screen reader can announce, headings that skip a level, and a page change that is not announced.

**Why it matters.** A button that reads as just "button", or a heading outline with holes, leaves a screen reader user guessing.

**Real story (public).** In the same WebAIM survey, 30.6% of pages had empty buttons, 46.3% had empty links, 51% had form inputs with missing labels, and 41.8% had skipped heading levels (2026 figures). Source: [WebAIM Million](https://webaim.org/projects/million/) (fetched).

**Real story (public, legal).** In 2008 Target settled a class action brought over the accessibility of Target.com for blind users, without admitting wrongdoing. WebAIM's account of the settlement says Target paid $6,000,000 to class claimants, at most $7,000 per claimant, and agreed to make the site comply with its own assistive-technology guidelines, with the National Federation of the Blind certifying and monitoring for three years. Source: [WebAIM, Target lawsuit settled](https://webaim.org/blog/target-lawsuit-settled/) (fetched; the settlement was announced 27 August 2008).

**Real story (this repository).** `d058b39ff3` "... A11Y001 needs a named label and skips aria-hidden subtrees ..." (2026-12-02) is the subject's wording: the check needs a named label and leaves hidden subtrees out.

**Caught by.** [A11Y001](../reference/rules/A11Y001.md), [A11Y002](../reference/rules/A11Y002.md), [A11Y104](../reference/rules/A11Y104.md), and [COMP006](../reference/rules/COMP006.md) for the accessibility contract of a component.

</details>

<details>
<summary><strong>Target size and layout</strong>: controls too small to hit, nodes clipped or overlapping (LAYOUT001 to LAYOUT005, RESP001, BP001 to BP003)</summary>

**What it catches.** Controls smaller than the minimum hit area, a child that overflows its parent, siblings that cover each other, content past the viewport edge or outside the safe area, and fixed widths or media queries that do not fit the declared breakpoints.

**Why it matters.** Small targets close together are missed by anyone with a tremor, a large thumb, or one hand free. Overlap and clipping hide the very control someone needed.

**Real story (public).** WCAG 2.2 success criterion 2.5.8 requires pointer targets of at least 24 by 24 CSS pixels unless an exception applies, because, as the W3C explains, "Some people with physical impairments cannot click small buttons that are close together." This is a standard rather than an incident, so no failure story is attached. Source: [Understanding SC 2.5.8](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html) (fetched).

**Real story (this repository).** Three commits show how many real-world exceptions a size rule needs: `cd9c5c1fa5` (2026-12-06, "LAYOUT005 applies the WCAG 2.5.8 exceptions"), `f7da678778` "LAYOUT005 spacing exception and tabindex wording" (2026-12-07), and `30028ddcb9` "LAYOUT001/002 skip overlays and clipped children, sort the overlap sweep" (2026-11-29).

**Caught by.** [LAYOUT001](../reference/rules/LAYOUT001.md), [LAYOUT002](../reference/rules/LAYOUT002.md), [LAYOUT003](../reference/rules/LAYOUT003.md), [LAYOUT004](../reference/rules/LAYOUT004.md), [LAYOUT005](../reference/rules/LAYOUT005.md), [RESP001](../reference/rules/RESP001.md), [BP001](../reference/rules/BP001.md), [BP002](../reference/rules/BP002.md), [BP003](../reference/rules/BP003.md). Commands: `crunk render`, `crunk snapshot`.

</details>

<details>
<summary><strong>Focus, press feedback and the states a screen must have</strong> (CRAFT001, CRAFT002, CRAFT005, STATE001 to STATE007)</summary>

**What it catches.** A stylesheet with no visible keyboard focus style, a pressed control with no response, a component or screen missing the states a user can reach (default, hover, focus, active, disabled; loading, empty, error, partial; form error and success; game menu and pause states), and screens whose states look the same or have no render on record.

**Why it matters.** Designs are usually drawn for the happy state. The empty list, the failed request and the focused button are where people get stuck.

**Real story (public).** None verified for this card; omitted rather than guessed.

**Real story (this repository).** `5f42948c80` "make STATE007 inapplicable on component-only projects" (2026-11-15). Its body: "inapplicable counted components while subjects counted only screens", two counts of different things that disagreed. `9f066cd681` "stamp screen content hashes with resolved token values" (2026-11-15) made a screen's recorded hash change when a token it resolves changes, so STATE007 stays accurate when a token moves.

**Caught by.** [CRAFT001](../reference/rules/CRAFT001.md), [CRAFT002](../reference/rules/CRAFT002.md), [CRAFT005](../reference/rules/CRAFT005.md), [STATE001](../reference/rules/STATE001.md), [STATE002](../reference/rules/STATE002.md), [STATE003](../reference/rules/STATE003.md), [STATE004](../reference/rules/STATE004.md), [STATE005](../reference/rules/STATE005.md), [STATE006](../reference/rules/STATE006.md), [STATE007](../reference/rules/STATE007.md). Commands: `crunk handoff stamp`, `crunk status`.

</details>

<details>
<summary><strong>Games and controller UI</strong>: focus traps, safe areas, text at distance, subtitles, remapping (GX001 to GX005, GX014 to GX021)</summary>

**What it catches.** Controls the pad cannot reach or cannot leave, scenes with no starting focus, colours and font sizes typed into UI code instead of taken from tokens, HUD outside the safe area, text too small for the viewing distance, missing glyphs, and missing remapping, colour-blind and subtitle options.

**Why it matters.** A controller player has no mouse to escape a trap, and a television is read from across a room.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `fca602445a` "GX015 reports a degenerate viewport as unresolved instead of comparing against NaN" (2026-12-02): a viewport with no usable size is now reported as unresolved instead of being compared as a number. `f052944c74` taught GX014 to read `UnityEngine`-qualified colours.

**Caught by.** [GX001](../reference/rules/GX001.md), [GX002](../reference/rules/GX002.md), [GX003](../reference/rules/GX003.md), [GX004](../reference/rules/GX004.md), [GX005](../reference/rules/GX005.md), [GX014](../reference/rules/GX014.md), [GX015](../reference/rules/GX015.md), [GX016](../reference/rules/GX016.md), [GX017](../reference/rules/GX017.md), [GX018](../reference/rules/GX018.md), [GX019](../reference/rules/GX019.md), [GX020](../reference/rules/GX020.md), [GX021](../reference/rules/GX021.md).

</details>

## One design, one source of truth

<details>
<summary><strong>Off-palette and off-scale values</strong>: colours, spacing, type, radii and sizes that skip the system (COLOR001, COLOR002, SPACE001, TYPE001 to TYPE003, RADIUS001, SIZE001, LAYER001)</summary>

**What it catches.** A colour literal that is not a palette colour, a `var(--color-x)` naming a custom property that does not exist, and spacing, font sizes, families, weights, radii, box sizes and z-index values that are not steps of the declared scales.

**Why it matters.** A design system holds only while every value goes through it. Each stray `#123456` or `13px` is a small decision made without the system, and a hundred of them are a different product.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `0ad9937f75` "dark-mode COLOR001" (2026-12-06). The code comment added with it says a literal is judged once, against the default palette, is not off-palette when any mode's palette holds it, and is reported once, not once per mode. The test added with the fix, `a_dark_palette_literal_is_not_off_palette_and_a_stray_one_is_reported_once`, pins both: a value held by any mode's palette is not off-palette, and a stray one is reported exactly once.

**Caught by.** [COLOR001](../reference/rules/COLOR001.md), [COLOR002](../reference/rules/COLOR002.md), [SPACE001](../reference/rules/SPACE001.md), [TYPE001](../reference/rules/TYPE001.md), [TYPE002](../reference/rules/TYPE002.md), [TYPE003](../reference/rules/TYPE003.md), [RADIUS001](../reference/rules/RADIUS001.md), [SIZE001](../reference/rules/SIZE001.md), [LAYER001](../reference/rules/LAYER001.md). Commands: `crunk design list colors`, `crunk tokens extract`, `crunk check --fix`.

</details>

<details>
<summary><strong>Design tokens and exported files</strong>: broken aliases, unused or duplicate tokens, generated files that drifted (TOKEN002 to TOKEN010, TOKENS001, EXPORT001 to EXPORT003)</summary>

**What it catches.** Token files that do not compile, aliases that do not resolve, unused or near-duplicate tokens, incomplete mode overrides, deprecated tokens still in use, and exports (CSS, Figma variables and others) that no longer match the spec or each other.

**Why it matters.** Tokens are the single source for colour and spacing. When a generated file falls behind its source, designers and developers see different values and neither knows.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** Two commits, one drift each:

- `1e474c1b44` "regenerate tokens.css from the renamed authored tokens" (2026-11-08). Its body: a custom token rename rendered the managed exports from the on-disk token files, so `tokens.css` kept the old name and `tokens --check` drifted; it now renders from the post-edit token text.
- `4fd800549d` "e2e hullbreach one-token-source and ThrustRed drift" (2026-10-26). Its body: the exporters render `crunk.toml` only, `design/tokens` does not reach them (filed as a ticket), so the test fixture keeps `ThrustRed` in the palette. A known gap, recorded in the commit instead of hidden.

**Caught by.** [TOKEN002](../reference/rules/TOKEN002.md), [TOKEN003](../reference/rules/TOKEN003.md), [TOKEN004](../reference/rules/TOKEN004.md), [TOKEN005](../reference/rules/TOKEN005.md), [TOKEN006](../reference/rules/TOKEN006.md), [TOKEN007](../reference/rules/TOKEN007.md), [TOKEN008](../reference/rules/TOKEN008.md), [TOKEN009](../reference/rules/TOKEN009.md), [TOKEN010](../reference/rules/TOKEN010.md), [TOKENS001](../reference/rules/TOKENS001.md), [EXPORT001](../reference/rules/EXPORT001.md), [EXPORT002](../reference/rules/EXPORT002.md), [EXPORT003](../reference/rules/EXPORT003.md). Commands: `crunk tokens --check`, `crunk tokens diff`, `crunk tokens rename`, `crunk export`.

</details>

<details>
<summary><strong>Tailwind and stylesheet organisation</strong>: default utilities that bypass the theme, stylesheets outside their buckets (TW001 to TW005, ORG001 to ORG005)</summary>

**What it catches.** Arbitrary Tailwind values off the design law, theme entries mapped to tokens that do not exist, colour or scale utilities taken from Tailwind's defaults instead of the project theme, and stylesheets, class names and custom properties outside their configured homes.

**Why it matters.** A framework default is a decision someone else made. Organisation rules keep a token defined in one place.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `a8173219eb` "TW003 ignores length fractions" (2026-12-02), one of several rule-precision fixes in that commit: the alpha-modifier check was taught to ignore length fractions.

**Caught by.** [TW001](../reference/rules/TW001.md), [TW002](../reference/rules/TW002.md), [TW003](../reference/rules/TW003.md), [TW004](../reference/rules/TW004.md), [TW005](../reference/rules/TW005.md), [ORG001](../reference/rules/ORG001.md), [ORG002](../reference/rules/ORG002.md), [ORG003](../reference/rules/ORG003.md), [ORG004](../reference/rules/ORG004.md), [ORG005](../reference/rules/ORG005.md).

</details>

<details>
<summary><strong>Components and the code that implements them</strong>: props, variants, bindings, stale hashes (COMP001 to COMP009, SPEC001, HUMAN001, HUMAN002)</summary>

**What it catches.** A component whose props or variants are inconsistent, a binding to a literal instead of a token, a "ready" component with no code mapping or whose mapped props differ from the design, a recorded hash that no longer matches its content or the token values it binds, and screens needing a human review with no current acknowledgement.

**Why it matters.** The design says one thing and the code another, and nobody notices until a customer does. A hash and an acknowledgement turn "someone looked at this" into something that goes stale when the thing changes.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `9f066cd681` (2026-11-15) folded the resolved value of every token into the screen content hash, "as COMP009 does for components", so changing a token invalidates the recorded hash instead of leaving a stale "ready" stamp.

**Caught by.** [COMP001](../reference/rules/COMP001.md), [COMP002](../reference/rules/COMP002.md), [COMP003](../reference/rules/COMP003.md), [COMP004](../reference/rules/COMP004.md), [COMP005](../reference/rules/COMP005.md), [COMP006](../reference/rules/COMP006.md), [COMP007](../reference/rules/COMP007.md), [COMP008](../reference/rules/COMP008.md), [COMP009](../reference/rules/COMP009.md), [SPEC001](../reference/rules/SPEC001.md), [HUMAN001](../reference/rules/HUMAN001.md), [HUMAN002](../reference/rules/HUMAN002.md). Commands: `crunk design list reviews`, `crunk approve`, `crunk status`, `crunk handoff stamp`.

</details>

<details>
<summary><strong>Scenes</strong>: the layout dialect and its solver (SCENE001 to SCENE006)</summary>

**What it catches.** A scene using CSS or tags the layout solver does not implement, duplicate or missing ids, scenes that do not load, and elements that name a copy key but carry no copy.

**Why it matters.** Layout checks are only as honest as the solver behind them. Anything the solver silently ignores is a gap in every layout and contrast verdict.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `0a06cdfeb6` (2026-12-03) is titled "...literal_copy, scene labels, SCENE006, CRAFT004, GX files and SLOP020 are linear, the scene interactive lookup is indexed, ... and zero-width and table borders are not card edges": a pass over how the scene rules scale and what they treat as an edge. `3708e37af6` made selector matching use a per-document tag, id and class index.

**Caught by.** [SCENE001](../reference/rules/SCENE001.md), [SCENE002](../reference/rules/SCENE002.md), [SCENE003](../reference/rules/SCENE003.md), [SCENE004](../reference/rules/SCENE004.md), [SCENE005](../reference/rules/SCENE005.md), [SCENE006](../reference/rules/SCENE006.md). Commands: `crunk render`, `crunk snapshot`.

</details>

## Content, polish and flow

<details>
<summary><strong>Copy and locales</strong>: text typed into markup, over-budget strings, missing translations, right-to-left (CONTENT001 to CONTENT007, I18N001, I18N002)</summary>

**What it catches.** Copy written into scene markup instead of keys, keys over their length budget, undefined or duplicate keys, glossary and voice violations, locales missing keys, text that no longer fits after pseudo-locale expansion, and physical left and right used in a project that ships a right-to-left locale.

**Why it matters.** Text grows in translation and flips direction in some languages. Layouts that only fit the original English break in other locales.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `d19c193b69` "register the I18N family owner" and `bea520ddfc` "add I18N001 pseudo-locale expansion and I18N002 RTL rules" are the commits that introduced the family. No bug story was verified, so none is told.

**Caught by.** [CONTENT001](../reference/rules/CONTENT001.md), [CONTENT002](../reference/rules/CONTENT002.md), [CONTENT003](../reference/rules/CONTENT003.md), [CONTENT004](../reference/rules/CONTENT004.md), [CONTENT005](../reference/rules/CONTENT005.md), [CONTENT006](../reference/rules/CONTENT006.md), [CONTENT007](../reference/rules/CONTENT007.md), [I18N001](../reference/rules/I18N001.md), [I18N002](../reference/rules/I18N002.md).

</details>

<details>
<summary><strong>Craft and the look of generated interfaces</strong>: one focal moment, shipped fonts, motion policy, repeated templates (CRAFT003, CRAFT004, CRAFT006 to CRAFT013, SLOP001 to SLOP060)</summary>

**What it catches.** Scenes with no focal point, custom fonts that are never shipped, shadows from several lights, placeholder content, missing motion policy, and the tells of a template: default accent colours, gradient overload, identical icon cards, nested cards, uniform radius, flat rhythm, emoji as icons, buzzword density.

**Why it matters.** Interfaces assembled without decisions look alike and read as careless. These checks are advisory and report their evidence.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `a8173219eb` (2026-12-02): "SLOP020 finds a trio among unlike cards, SLOP028 anchors at the dominant value, TYPE002 skips CSS-wide keywords and @font-face families". These are three precision fixes to taste rules in one commit.

**Caught by.** [CRAFT003](../reference/rules/CRAFT003.md), [CRAFT004](../reference/rules/CRAFT004.md), [CRAFT006](../reference/rules/CRAFT006.md), [CRAFT007](../reference/rules/CRAFT007.md), [CRAFT008](../reference/rules/CRAFT008.md), [CRAFT009](../reference/rules/CRAFT009.md), [CRAFT010](../reference/rules/CRAFT010.md), [CRAFT011](../reference/rules/CRAFT011.md), [CRAFT012](../reference/rules/CRAFT012.md), [CRAFT013](../reference/rules/CRAFT013.md), [SLOP001](../reference/rules/SLOP001.md), [SLOP020](../reference/rules/SLOP020.md), [SLOP021](../reference/rules/SLOP021.md), [SLOP060](../reference/rules/SLOP060.md). Command: `crunk check --report slop`.

</details>

<details>
<summary><strong>User flows and evidence</strong>: dead ends, unreachable screens, missing error paths, stale research (UX001 to UX012)</summary>

**What it catches.** Routes with no screen, flows that dead-end or cannot be reached, flows with no error path or a missing branch, motion on a flow, QA and research evidence that is missing or stale, and experiments with no guardrail.

**Why it matters.** Flows fail where nobody drew the failure branch, and evidence goes stale silently.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `dee2d30842` "design-cycle flow graphs judged once for UX002/003/006/007, one shared line-start index instead of two per-finding rescans" (2026-12-02), and `8a470f0f23` ran the research and metric checks (UX008 to UX012) with the date from an injected clock, so staleness is testable.

**Caught by.** [UX001](../reference/rules/UX001.md), [UX002](../reference/rules/UX002.md), [UX003](../reference/rules/UX003.md), [UX004](../reference/rules/UX004.md), [UX005](../reference/rules/UX005.md), [UX006](../reference/rules/UX006.md), [UX007](../reference/rules/UX007.md), [UX008](../reference/rules/UX008.md), [UX009](../reference/rules/UX009.md), [UX010](../reference/rules/UX010.md), [UX011](../reference/rules/UX011.md), [UX012](../reference/rules/UX012.md).

</details>

<details>
<summary><strong>Waivers and exceptions</strong> (WAIVE001, `crunk:waive`)</summary>

**What it catches.** A `crunk:waive RULE reason="..."` comment with no reason.

**Why it matters.** A silent exception is a permanent hole. A waiver that must say why can be reviewed and removed.

**Real story (this repository).** `0ad9937f75` (2026-12-06) is titled "CRLF positions, pack lint and waivers ...". Its sibling `576ea873ff` ("snapshot compares baselines CRLF-insensitively, treats read errors as failures") is the same line-ending family for snapshot baselines.

**Real story (public).** None verified for this card; omitted.

**Caught by.** [WAIVE001](../reference/rules/WAIVE001.md).

</details>

## What these cards leave out

Stories are only included when a source was fetched and read, or a commit was checked with `git show`. Cards marked "None verified" have no public story on this page. The legal stories (Domino's, Target) concern accessibility of whole sites and are not claims about any single rule.
