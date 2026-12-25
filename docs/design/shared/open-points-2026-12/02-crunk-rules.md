# Crunk: the rules

> **Status:** draft | **Owner:** crunk | **Decisions:** CK9 and CK16 in [01-crunk.md](01-crunk.md) | **Audience:** contributor | **Implementation:** planned

Crunk has 157 built rules, five more in its picture gallery, and plans about 300. Four agents looked up what each of them rests on:
a standard, the project's own files, or an opinion. This page says what becomes of every one.

**The rule for rules** (CK9): a check may fail only if its message can name a public standard, a file of the project, or two files that disagree.
What only an opinion supports is a question to a reviewer.

| | Built rules | Planned rules |
|---|---|---|
| stay as they are | 24 | - |
| stay with a new sentence | 48 | - |
| become a rule | - | 59, listed in section 2 |
| go into another rule | 29 | 41 |
| become part of a question | 25 | 98 |
| go | 36 | 53 |

The remaining planned rows were 20 facts about file formats, which are tests of the exporter and no rules, and the rows on law, which stand in the law section of
[03-language.md](03-language.md).

## 1. The 13 questions

A packet asks the first five always and the others when their condition is met, eight at most. The facts are found by the program and stand beside the question.
A sign on its own is never a reason for a `change`.

| Key | Asked when | Question | Facts beside it | In place of |
|---|---|---|---|---|
| `first` | always | What do you see first, and is it what this step is about? | the step the screen serves; how many filled buttons compete | COMP010, CRAFT003, GRID001, SLOP020, SLOP021, SLOP029 |
| `words` | always | Does every button say what happens, every heading what follows, and every message what to do now? | all buttons, headings and messages as a list | COG001, CONTENT008, CONTENT009, CONTENT012, DELIGHT002, FORM003, ICON001, LINK002, SEO002 |
| `together` | always | Does what belongs together stand together, in the order people do it? | labels that are nearer to another field; gaps inside a group that are wider than the gap to the next one | COG003, GEST001, GEST002, GEST003, SLOP026, SLOP027, SLOP028, TABLE003, TYPE004 |
| `grey` | always | Would you still understand it in grey? | the same picture without colour | A11Y005, CRAFT005, CRAFT011, CVD001, VIZ001 |
| `own` | always | Could this be the page of any other product? Where is what the brief calls its signature? | counts of well-known defaults: untouched accent colour, gradients, glows, equal cards, one radius everywhere, stock words | CONTENT009, CONTENT010, CRAFT006, CRAFT007, CRAFT008, CRAFT010, CRAFT012, MOTION001, SLOP001, SLOP003, SLOP004, SLOP010, SLOP014, SLOP022, SLOP030, SLOP032, SLOP033, SLOP034, SLOP040, SLOP060 |
| `true` | the text holds numbers, quotes, seals or a deadline | Is every one of them true, and who can show it? | the numbers, names and deadlines found | CONTENT011, TRUST001 |
| `serious` | the step pays, deletes, sends or signs | Can one check it before, put it right or take it back, without typing anything twice or opening an account for nothing? | outcomes of the step; fields asked for twice | A11Y009, COG001, FORM004, TOUCH002 |
| `numbers` | there is a chart or a table of numbers | Can one compare the values, and does nothing look bigger than it is? | where the axis starts; alignment of the number columns; dates and amounts written by hand | CONTENT013, NUM002, TYPE006, VIZ001, VIZ002, VIZ003 |
| `otherwise` | there is dragging, a time limit, a riddle at sign-in, large movement or a hand-made dialog | Is there another way for somebody who cannot do that? | where the tool found it | A11Y006, A11Y008, A11Y010, A11Y104, ANCH002, COG002, PLAT001, PLAT002, RESP002, VEST001, VT002 |
| `dark` | there is a dark theme | Do raised areas look raised, and can one still see where things end? | the dark picture beside the light one | ELEV001, ELEV002 |
| `languages` | there is more than one language | Do signs, line breaks and arrows fit each language, and is no sentence glued together from parts? | texts joined in code; arrows and their direction per language | A11Y007, FORM002, I18N004, I18N005, I18N006, I18N007 |
| `paper` | there is a print or mail device | Does it work on paper or in a mail program that turns the colours around? | the print and the inverted picture | MAIL002, MAIL003, PRINT001, PRINT002, PRINT003 |
| `player` | it is a game | Which of these does the game handle, and how: volume per kind of sound, vibration off, time limits, subtitles of two short lines, no text inside pictures? | what `design/game` says | GX001 |

When more than three of the conditional questions apply, the order is `serious`, `otherwise`, `true`, `languages`, `numbers`, `dark`, `paper`;
`player` is about the game as a whole: its subject is `game`, and it comes back only when `design/game/**` or the devices have changed (CK14, rule 6). Where the program
cannot see a condition the page file says it: `serious = "takes money"`, `has = ["chart", "drag"]`.

## 2. New rules

`needs` says what a rule must have to run (CK16); `controls` is what `tryControls` writes down (CK2, rule 12). "Not when" is the exemption that is built in;
every other exception is an `accept` with a reason and an end.

| Rule | Name | Fails when | Needs | Rests on | Not when | In place of |
|---|---|---|---|---|---|---|
| A11Y120 | name-where-none-counts | `aria-label` or `aria-labelledby` stands on an element that cannot carry a name (a plain `div`, `span`, `p`, `code`). | files | [ARIA in HTML, a must for authors](https://www.w3.org/TR/html-aria/) | a component that passes a role on is Unresolved in source and decided on the running page | A11Y004 |
| A11Y121 | alt-is-the-file-name | The text of an image is its file name or a stand-in (`image`, `picture 1`). | files | [WCAG 1.1.1 A, failure F30](https://www.w3.org/WAI/WCAG22/Techniques/failures/F30) | a list of uploaded files | A11Y010 |
| A11Y122 | two-mains | A page has two visible `main` elements. | files, running | [HTML standard](https://html.spec.whatwg.org/multipage/grouping-content.html#the-main-element) | two branches of which one is shown | A11Y011 |
| A11Y123 | field-without-name | A form field has no name: no label, `aria-label`, `aria-labelledby` or `title`. A placeholder is not a name. | files | [WCAG 1.3.1 and 4.1.2 A, failure F68](https://www.w3.org/WAI/WCAG22/Techniques/failures/F68) | a field inside a wrapper the tool cannot follow is Unresolved | A11Y005, FORM001 |
| A11Y124 | autofill-word-wrong | An `autocomplete` value is not one the HTML standard knows for that field. | files | [HTML standard, supports WCAG 1.3.5 AA](https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#autofill) | - | FORM002 |
| A11Y125 | table-without-headers | A data table does not mark its headers (`th`, `scope`, `headers`, or the ARIA roles). | files | [WCAG 1.3.1 A, failure F91](https://www.w3.org/WAI/WCAG22/Techniques/failures/F91) | a table used for layout, marked `role=presentation` | TABLE001 |
| A11Y126 | zoom-blocked | The viewport tag forbids zoom or stops it below 200 percent. | files | [WCAG 1.4.4 AA, ACT rule b4f0c3](https://www.w3.org/WAI/standards-guidelines/act/rules/b4f0c3/) | a full-screen canvas with a zoom of its own | RESP002 |
| A11Y127 | text-does-not-grow | A font size in viewport units cannot reach 200 percent at any browser zoom up to 500 percent. | files | [WCAG 1.4.4 AA, failure F94](https://www.w3.org/WAI/WCAG22/Techniques/failures/F94) | a page with a text size control of its own | TOKEN013 |
| A11Y128 | no-way-past-the-header | Pages repeat a header or a menu and offer no way past it: no skip link, no main area, no headings. | running | [WCAG 2.4.1 A](https://www.w3.org/WAI/WCAG22/Understanding/bypass-blocks.html) | a site with one page | A11Y011 |
| A11Y129 | link-looks-like-text | A link inside running text is marked by colour alone, and the two colours are closer than 3 to 1. | layout | [WCAG 1.4.1 A, failure F73](https://www.w3.org/WAI/WCAG22/Techniques/failures/F73) | menus and lists of links | CVD001 |
| A11Y130 | error-without-words | A field is marked as refused (`aria-invalid="true"`), and no text belongs to it through `aria-describedby` or `aria-errormessage`. | layout | [WCAG 3.3.1 A](https://www.w3.org/WAI/WCAG22/Understanding/error-identification.html) | one message above the form that names all fields | FORM003, STATE003 |
| A11Y131 | not-for-the-keyboard | Something reacts to a click or a tap and cannot be reached and used with the keyboard, item by item in tabs, menus and lists too. | controls | [WCAG 2.1.1 A and 4.1.2 A, failure F59](https://www.w3.org/WAI/WCAG22/Techniques/failures/F59) | a click area over a real button or link that does the same | A11Y003, SEO101 |
| A11Y132 | focus-on-something-hidden | Tab reaches something inside an `aria-hidden` part. | controls | [WCAG 4.1.2 A, ACT rule 6cfa84](https://www.w3.org/WAI/standards-guidelines/act/rules/6cfa84/) | a guard that passes the focus on at once | A11Y004 |
| A11Y133 | focus-covered | The element that has the focus is entirely covered by a fixed bar or banner. | controls | [WCAG 2.4.11 AA, failure F110](https://www.w3.org/WAI/WCAG22/Techniques/failures/F110) | something the user opened and can close | A11Y004, A11Y016 |
| A11Y134 | no-way-out | A dialog or layer cannot be left with the keyboard. | controls | [WCAG 2.1.2 A](https://www.w3.org/WAI/WCAG22/Understanding/no-keyboard-trap.html) | Tab may stay inside when a key or a button closes it | A11Y008 |
| A11Y135 | only-under-the-mouse | Something appears only when the mouse is over it: a control the keyboard never reaches, or a note that cannot be closed, entered or kept open. | controls | [WCAG 2.1.1 A and 1.4.13 AA](https://www.w3.org/WAI/WCAG22/Understanding/content-on-hover-or-focus.html) | a shortcut for something that also stands on the page | STATE008 |
| A11Y136 | order-changes-between-pages | Help or menu entries stand in another order on another page. Only pages with the same layout, on the same device, are compared. | running | [WCAG 3.2.3 AA and 3.2.6 A](https://www.w3.org/WAI/WCAG22/Understanding/consistent-help.html) | an order the user made | A11Y008, A11Y013 |
| A11Y137 | paste-blocked | A password or one-time code field refuses paste or a password manager. | controls | [WCAG 3.3.8 AA](https://www.w3.org/WAI/WCAG22/Understanding/accessible-authentication-minimum.html) | "repeat the new password" at sign-up | A11Y010, A11Y015 |
| A11Y138 | moves-or-plays-by-itself | Sound plays longer than 3 seconds or something moves longer than 5 seconds by itself beside other content, and nothing stops it. | controls | [WCAG 1.4.2 A and 2.2.2 A](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html) | a progress display | DELIGHT003, MOTION001, VEST001 |
| A11Y139 | flashes | Something flashes more than three times within a second, above the limits for size and red. | controls | [WCAG 2.3.1 A](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html) | - | VEST001 |
| A11Y140 | focus-cannot-be-seen | The ring around the focused element is taken away and nothing takes its place. | files | WCAG 2.4.7 AA | an element that is never focused | CRAFT001, STATE001 |
| A11Y141 | unknown-aria | A role, or an attribute that begins with `aria-`, does not exist, or its value is none the standard allows. In JSX and TSX the linter of the project says it. | files | WAI-ARIA 1.2, ARIA in HTML | an attribute that a program fills in | - |
| A11Y142 | film-without-words | A `video` is not `muted`, has no `<track kind="captions">`, and its row in `design/assets.toml` says nothing about words. The answer is "cannot tell", never an Error. | files | WCAG 1.2.2 A | `captions = "in the picture"` or `"no sound"`; players of other sites | CK13 |
| ASSET004 | file-missing | A picture, font, icon or media file that something names is not there. | files | plain defect | files the build makes, named in `[crunk] built` | ASSET002 |
| ASSET005 | licence-not-kept | The licence of a file asks for a credit that is shown nowhere (CC BY), or forbids commercial use (CC BY-NC). Which licence asks for what stands in a list that ships with the program; a word that is not in it is SPEC001. | files | [CC BY 4.0 s.3(a), CC BY-NC 4.0 s.2(a)(1)](https://creativecommons.org/licenses/by/4.0/legalcode.en) | `permission = "why"` in the same row | ASSET001, ASSET002 |
| ASSET006 | file-without-a-row | A picture, icon, font or sound ships and `design/assets.toml` says nothing about it, or a row there covers no file. | files | `design/assets.toml` | `[crunk] built`: files the build makes | CK13; ASSET003 |
| CONSENT004 | no-button-to-refuse | A layer of the banner has a button to say yes and none to say no. | running | the row `eu.banner_refuse` | only what carries a `data-satisfies` | D60; CONSENT001 |
| CONSENT005 | consent-ticked | An optional consent is ticked before the person did anything. | running | the row `eu.consent_ticked` | the same | D60; CONSENT002 |
| CONTENT014 | stand-in-text | A text that ships is a stand-in: `lorem ipsum` anywhere; `TODO`, `TBD` or `XXX` in capitals as the whole text or at its start; `placeholder` as the whole text; a page title that a generator wrote (`Vite App`, `Vite + React`, `Create Next App`, `React App`; the list stands in data). | files | plain defect | examples in a drawing | CRAFT009, LAUNCH101 |
| DRAFT001 | unfinished-in-use | Something with `sorry` is built, used by something that is judged, or shown by an outcome with a real test (grimble reports that case). | files | two files disagree | - | CK8 |
| FEEL001 | event-for-one-sense | An event the player must notice (`needed = true`) is given through one channel only, or only through sight. | files | Xbox accessibility guideline 103 | - | CK14 |
| FEEL002 | feedback-without-switch | A feedback event names a switch in the settings that does not exist. | files | `design/game/feedback.toml` | - | CK14; the check exists without an id |
| GX022 | only-colour-tells | Two forms of a HUD element with `glance = true` give the same picture in grey. | running | WCAG 1.4.1 A | - | CK14 |
| I18N008 | direction-missing | A page in a language written from right to left has no `dir="rtl"`. | files, running | [W3C internationalisation](https://www.w3.org/International/questions/qa-html-dir) | the same language in Latin letters | I18N002 |
| I18N009 | plural-form-missing | A counted text lacks a plural form its language needs, or the form for everything else. | files | [CLDR plural rules](https://cldr.unicode.org/index/cldr-spec/plural-rules) | - | I18N004 |
| LAW001 | duty-without-an-answer | A duty of the countries in `[market]` applies, and nothing in the project says how it is met. | files | the row of the law it names | before its first day; a `sorry` lets the work land | D60 |
| LAYOUT006 | sideways-at-320 | At a width of 320 CSS px the page scrolls sideways. | layout, running | WCAG 1.4.10 AA | tables, maps, diagrams and toolbars, which need two directions | LAYOUT006, RESP001 |
| LAYOUT007 | wider-text-breaks | With line height 1.5, paragraph spacing 2, letter spacing 0.12 and word spacing 0.16 times the font size, text is cut off or covers other text. | layout, running | WCAG 1.4.12 AA | - | LAYOUT006 (run 1) |
| LINK004 | link-leads-nowhere | A link or form leads to a route, file or `#place` that does not exist, or has no address and does nothing. | files, last part running | [plain defect](https://developers.google.com/search/docs/crawling-indexing/links-crawlable) | `[crunk] elsewhere` lists paths that another program serves | EXPORT004, LINK001 |
| LINK005 | redirect-in-a-circle | The redirects and canonical addresses of the project form a circle or end at a route that does not exist. | files | [plain defect](https://developers.google.com/search/docs/crawling-indexing/301-redirects) | other domains | LINK003 |
| LOOK001 | nobody-looked | A built view or its text differs from the last one somebody said yes to. Asked for only before a release. | person | the project's reviewer list | same pixels; another machine and the same facts | CK10; HUMAN001, HUMAN002, GALLERY002, GALLERY003, GALLERY004 |
| LOOK002 | build-differs-from-drawing | A built view differs from the drawing it was built from, and nobody approved the difference. After the landing one repair ticket. | running | two files disagree | 1 px in a size; example text | CK2; VIS001 |
| MAIL004 | mail-style-dropped | An email uses a style sheet file or `@import`, or more than 16,384 characters of style, which Gmail throws away. | files | [Gmail's own page](https://developers.google.com/workspace/gmail/design/css) | a font link with a system font behind it | MAIL001 |
| MAIL005 | mail-breaks-in-outlook | An email for classic Outlook is laid out with flex, grid, float or position and has no table behind it. | files | [Microsoft's own page](https://learn.microsoft.com/en-us/previous-versions/office/developer/office-2007/aa338201(v=office.12)) | only for a device that names classic Outlook | MAIL001 |
| MOTION002 | motion-off-scale | A duration or an easing is written as a number although the project has motion tokens. | files | [the project's own law](https://www.designtokens.org/tr/2025.10/format/) | 0 s, and the near-zero values of a reduced-motion rule | MOTION002, TOKEN011 |
| RESP003 | viewport-tag-missing | A page has media queries for width and no viewport tag, so no phone ever uses them. | files, running | [plain defect, MDN](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name/viewport) | a framework that adds the tag (Next.js) | RESP002 |
| SEO121 | page-title-wrong | A page has no title, an empty one or two, or more than one description. | files, running | [WCAG 2.4.2 A, HTML standard](https://html.spec.whatwg.org/multipage/semantics.html) | email and `srcdoc` frames; a title set at run time is decided on the running page | SEO001, SEO002 |
| SEO122 | language-links-broken | A `hreflang` code is not valid, or the page it names does not link back. | files, running | [Google: without the way back the tags are ignored](https://developers.google.com/search/docs/specialty/international/localized-versions) | another domain is Unresolved | SEO005 |
| SEO123 | data-block-broken | A block of `application/ld+json` is not valid JSON. | files | [plain defect](https://developers.google.com/search/docs/appearance/structured-data/sd-policies) | - | SEO005 |
| THEME002 | dark-never-comes | A style uses `light-dark()` and no `color-scheme` names both, so the dark value never shows. | files | [CSS Color 5](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/light-dark) | `color-scheme` set in another file of the project | THEME001 |
| TRUST002 | extra-ticked | A paid extra is chosen before the person did anything. | running | the row `eu.extra_ticked` | the same | D60 |
| TRUST003 | countdown-starts-again | A countdown starts again when the page is loaded a second time. | controls | the row `eu.false_time_limit` | the same | D60 |
| TYPE007 | font-never-loaded | A named font is not a system font and nothing in the project loads it. | files | plain defect | system fonts by name; fonts a framework loads | CRAFT004, SLOP011 |
| TYPE008 | weight-not-in-the-file | A weight or width of a variable font lies outside the range its `@font-face` states. | files | [plain defect, web.dev](https://web.dev/articles/variable-fonts) | another block of the same family covers it | FONT004 |
| VIEW001 | view-without-picture | A view has no source of pictures: no drawing shows it and no test calls `snapshot` for it, or the last full run brought none. The same for a built part. | files, running | `design/pages/NAME.toml` | a view with `sorry` | CK2; GALLERY001 |
| VIEW002 | view-with-two-sources | A test calls a view that the drawing still lists, or two tests call it. `--fix` takes the name out of the drawing. | files | two files disagree | `data-new-look-of`: drawn anew on purpose | CK2 |
| VIEW003 | promise-broken | A `must` line does not hold, in the drawing or on the built page. | layout, running | `design/pages/NAME.toml` | - | CK3 |
| WEBPERF109 | first-picture-loads-late | The largest picture of the first view has `loading="lazy"`. | running | [measured: 13 to 15 percent faster without, web.dev](https://web.dev/articles/lcp-lazy-loading) | decided for each declared device | PERF001, PERF002 |
| WEBPERF110 | over-the-budget | A page or scene is heavier than the budget the project wrote down. No budget, no rule. | running | [the project's own number](https://web.dev/articles/performance-budgets-101) | - | BAND002, DEP003, PERF003 |

One more is a hint and never an Error: **WEBPERF111**, a page that only some visitors need is part of the first download. It prints the bytes.
Whether splitting helps depends on the size of the app, and no standard says so.

## 3. What becomes of the built rules

All of these read files, and these need more: **layout** for A11Y001, CONTRAST002, GX002 to GX005, GX016 and LAYOUT001 to LAYOUT005, which read the drawing while there is
one and the boxes of the last shots afterwards; **pixels, running** for STATE005; **files, running** for A11Y102.

**Stay as they are:** BP001, BP003, COLOR001, COLOR002, SPACE001, SIZE001, RADIUS001, LAYER001, TYPE001, TYPE002, TYPE003, TOKEN002, EXPORT001, ORG004, ORG006, TW002,
CONTENT007, SCENE005, LAYOUT001, LAYOUT002, LAYOUT005, GX005, GX018, GX021.

**Stay with a new sentence.** The old id stays unless the text names a new one.

| Rule | Fails when |
|---|---|
| BP002 | A class with a width in front (`md:flex`) is of a family that the project listed in `[rules.BP002] base_required`, and the same class string has nothing of that family without a width. No list, no rule. |
| CONTRAST001 | A pair of `[pairs]` is below its floor in one of the modes the two values depend on. |
| CONTRAST002 | Text in a drawing or on a built page is below the floor against what it stands on, in one of the modes it depends on. |
| TOKEN003 | A value points at a name that no token file has, or in a circle. |
| TOKEN004 | Nothing uses this value: no code, no drawing, no pair, no other value. |
| TOKEN006 | A value that depends on an axis does not name every value of that axis. |
| TOKEN007 | A value is used for something of another kind, such as a length as a colour. |
| ORG001 | A style sheet lies outside the folders that the project listed. No list, no rule. |
| ORG002 | A class is not written in the case that the project chose. No choice, no rule. |
| ORG003 | A class of a component does not start with its name. Only where the project asked for it. |
| TW001 | The value in brackets (`p-[13px]`, `bg-[#282828]`) is on no scale and in no palette of the project. The text of the class is enough to see it. |
| TW003 | Tailwind 3 only: a class such as `bg-brand/50` names a colour whose entry in the theme has no `<alpha-value>`, so the `/50` does nothing. |
| TW004 | A class uses one of Tailwind's own colours (`text-red-500`), and the project's theme does not define that name. |
| TW005 | A class uses a step of Tailwind's own scale (`p-4`, `rounded-lg`) that the theme does not define and whose size is on no scale of the project. |
| COMP002 | A drawing uses a part in a form that nobody has drawn or captured (`<Button variant="quiet" state="busy">`), with an attribute nobody knows, or in a place outside every width it was drawn for. |
| CONTENT003 | A drawing, a `must` line or code names a text that no message file has, or leaves a place in a text empty. |
| I18N002 | A project with a language that runs from right to left uses left and right where start and end are needed. |
| CONTENT004 | The same key is defined twice for one language, so nobody can say which text is shown. |
| CONTENT005 | A text uses a word that `[words]` in the brief replaces with another one. |
| CONTENT006 | A text uses a word from `[never] words` in the brief. |
| CRAFT009 | A text that ships is a stand-in. New id: CONTENT014. |
| SCENE001 | The drawing uses something the drawer cannot draw (a property, a tag, an at-rule), or gives one property both in `style` and in the block for widths. |
| SCENE002 | Two boxes of one view have the same name, or a name is empty. A box without a name is fine. |
| SPEC001 | A design file cannot be read, has a key nobody knows, names a page, view or box that is not there, or leaves out what must be said. A missing brief counts. So does HTML in the shot of a device with `html = false`, or none in the shot of another one. |
| LAYOUT003 | Something reaches past the edge of the view, on one of the devices of the brief, or beside one of the breakpoints in `design/tokens`. |
| LAYOUT004 | Text or something to press lies in the unsafe edge of a device. |
| STATE005 | Two views of a page give the same picture on every device, so nobody can tell them apart. |
| CRAFT001 | The ring around the focused element is taken away and nothing takes its place. New id: A11Y140. |
| GX002 | Something to choose cannot be reached with the pad (a shortcut key counts as a way). |
| GX003 | From something the pad can reach, no move, back key or press leads back to the start or off the view. |
| GX004 | A view for the pad marks no thing, or more than one, as chosen when it opens. |
| GX014 | Code that builds an interface in Unity writes a colour or a text size as a number. Clear and plain white are allowed. |
| GX016 | Text is smaller than the distance allows: 26 px body height on a television at 1080 lines, 18 px on a PC, 18 px per 100 DPI in the hand. |
| GX017 | A prompt shows an action that has no sign for one of the devices. |
| GX020 | Subtitles start smaller than the text on the device allows, have no solid background to switch on, or cannot name the speaker. |
| A11Y001 | A button, a link or another control that is no field has no name. Fields are A11Y123. |
| A11Y101 | A picture has no text: no `alt`, no name, and no mark that it is decoration. |
| A11Y102 | The `html` element has no `lang`, or an empty one. |
| A11Y103 | A frame that people can reach has no title. |
| LAUNCH102 | A `link` with a `rel` that needs an address has none. |
| LAUNCH104 | A `meta` with a name has no content. |
| LAUNCH105 | An address starts with `javascript:`, which React 19 and the project's own content policy do not run. |
| LAUNCH107 | A script is loaded over plain http, which a page on https refuses. `localhost` is exempt. |
| LAUNCH108 | An `on...` attribute stands on a page whose own content policy does not run it. |
| WEBPERF101 | A picture has no room kept for it, so the page jumps when it arrives. `aspect-ratio` counts. |
| WEBPERF104 | A script in the head holds up the first picture: no `async`, `defer` or `type="module"`. |
| WEBPERF105 | A font is loaded in advance without `crossorigin`, so it is loaded twice. |
| WEBPERF108 | Text stays invisible while its font loads: the `@font-face` has no `font-display`, or `auto`. |

**Go into another rule or become a question.**

| Rule | Now |
|---|---|
| TOKENS001 | EXPORT001: it reports the same files |
| ORG005 | ORG001: a style sheet outside the listed folders is the same mistake, wherever it lies |
| COMP004 | COLOR001, SPACE001, SIZE001, RADIUS001, TYPE001: they read drawings too |
| COMP005 | COLOR002: it reads drawings too |
| SCENE003 | SCENE001 |
| SCENE004 | SCENE001 |
| RESP001 | LAYOUT003 |
| STATE001 | A11Y140, for what can be seen when the focus is gone. The other four looks belong to the part, not to the page |
| STATE003 | A11Y130 |
| GALLERY001 | VIEW001 |
| GALLERY002 | LOOK001 |
| GALLERY003 | LOOK001 |
| GALLERY004 | LOOK001 |
| GALLERY005 | PLAN057 of grimble: a route whose page no step names |
| HUMAN001 | LOOK001 |
| HUMAN002 | LOOK001 |
| UX006 | PLAN075 of grimble: an outcome after a step on a page does not say what the person sees (CK1, rule 4) |
| WAIVE001 | EXC001, which all three programs share |
| CRAFT004 | TYPE007 |
| SLOP011 | TYPE007 |
| GX015 | LAYOUT004: a HUD element is text or something to press, like any other |
| GX019 | TOKEN006: a mode for a colour weakness is an axis like any other |
| A11Y104 | SEO121. Its other half, where the focus goes after a change of page, is the question `otherwise` |
| LAUNCH101 | CONTENT014 |
| LAUNCH103 | LAUNCH102 |
| SEO101 | A11Y131 |
| SEO102 | LAUNCH102 |
| SEO103 | LAUNCH104 |
| WEBPERF102 | WEBPERF101 |
| CRAFT003, SLOP020, SLOP021, SLOP029 | question `first` |
| A11Y002 | question `words` |
| SLOP026, SLOP027, SLOP028 | question `together` |
| CRAFT005, CRAFT011 | question `grey` |
| TOKEN010, CRAFT006, CRAFT007, CRAFT008, CRAFT010, CRAFT012, SLOP001, SLOP003, SLOP004, SLOP010, SLOP014, SLOP022, SLOP040, SLOP060 | question `own` |
| GX001 | question `player` |

**Go.**

| Rule | Why |
|---|---|
| TOKEN005 | the case of a name is taste, and the three layers are a book's idea, not the project's. A name twice with another spelling is COLOR002 |
| TOKEN008 | two values of the same size may mean two things. The likeness is a hint in `crunk next` |
| TOKEN009 | inside one repository a name is changed everywhere at once with `tokens rename` |
| EXPORT002 | all exports come from one source, so this is a test of crunk itself |
| EXPORT003 | `export figma` says it at the moment it matters |
| COMP001 | the list of props stands in the code |
| COMP003 | the forms are the ones that are drawn |
| COMP006 | role, name, keys and size are judged where they are real: A11Y101, A11Y131, LAYOUT005 |
| COMP007 | there is no status `ready` any more, and the look of a built part is read from the running code |
| COMP008 | there is no second list of props to compare |
| COMP009 | the look of a built part comes from the last full test run and is no file of the repository (CK4, rule 5). `crunk show` names its commit |
| CONTENT001 | a drawing may hold text. In code this is I18N, and only where the project ships message files |
| CONTENT002 | a number of letters says nothing about fitting. LAYOUT001 and LAYOUT003 measure the real text in every language |
| I18N001 | it lengthened texts to see whether they still fit a number of letters. The real texts are measured in every language (CK2, rule 11) |
| SCENE006 | the text is taken from the message file, nobody writes it twice |
| STATE002 | the views of a page stand in its file, and what a person sees after each outcome is asked by the model (`shows`) |
| STATE004 | crunk makes the pictures itself. A view without a source of pictures is VIEW001 |
| STATE006 | the list of views stands in the page file |
| STATE007 | no file carries a digest of itself any more. The approval holds it |
| CRAFT002 | the forms of a part are the ones that are drawn or captured |
| UX001 | grimble: every page of the model is reached, and every route has a page (D32) |
| UX002 | grimble: every path ends |
| UX003 | grimble: every page is reached (D32) |
| UX004 | a movement belongs to the part that moves. Its length is a value, and MOTION002 reads it |
| UX005 | what people did stands in a session file, and a finding there goes to a ticket |
| UX007 | grimble: a step names all its outcomes, and a scenario handles each |
| UX008 | there are no personas, and no page of research to keep fresh |
| UX009 | the same |
| UX010 | grimble: `monitored_by` |
| UX011 | an experiment is a flag with an end |
| UX012 | the same |
| CRAFT013 | voice is part of the brief |
| LAUNCH106 | browsers have closed this hole themselves |
| WEBPERF103 | without the attribute a browser already does the right thing |
| WEBPERF106 | whether a newer format is much smaller is a hint in `crunk next`, with the bytes |
| WEBPERF107 | the main style sheet is meant to hold up the first picture |

## 4. Where each planned id went

Tickets and the research page use these ids, sometimes one id for two ideas. A number that also belongs to a built rule means the planned idea here.
`ask:` names the question, "gone" is explained in section 5.

| Family | Number -> now |
|---|---|
| A11Y | 003 -> A11Y131; 004 -> A11Y120, A11Y132, A11Y133; 005 -> A11Y123, ask:grey; 006 -> ask:otherwise; 007 -> ask:languages; 008 -> A11Y134, A11Y136, ask:otherwise; 009 -> ask:serious; 010 -> A11Y121, A11Y137, ask:otherwise; 011 -> A11Y122, A11Y128; 012 -> ask:otherwise; 013 -> A11Y136; 014 -> ask:serious; 015 -> A11Y137; 016 -> A11Y133 |
| ANCH | 001 -> gone; 002 -> ask:otherwise |
| ASSET | 001 -> ASSET005; 002 -> ASSET004, ASSET005; 003 -> ASSET006 |
| BAND | 001 -> gone; 002 -> WEBPERF110 |
| CARBON | 001 -> gone |
| COG | 001 -> ask:words, ask:serious; 002 -> ask:otherwise; 003 -> ask:together |
| COLOR | 005 -> gone; 006 -> gone |
| COMP | 010 -> ask:first |
| CONSENT | 001 -> CONSENT004; 002 -> CONSENT005; 003 -> law table |
| CONTENT | 008 -> ask:words; 009 -> ask:words, ask:own; 010 -> ask:own; 011 -> ask:true; 012 -> ask:words; 013 -> ask:numbers |
| CONTRAST | 003 -> gone |
| CRAFT | 001 -> A11Y140; 003 -> ask:first; 004 -> TYPE007; 005 -> ask:grey; 006 -> ask:own; 007 -> ask:own; 008 -> ask:own; 009 -> CONTENT014; 010 -> ask:own; 011 -> ask:grey; 012 -> ask:own; 013 -> gone |
| CVD | 001 -> A11Y129, ask:grey |
| DELIGHT | 002 -> ask:words; 003 -> A11Y138 |
| DEP | 001 -> grimble vet; 002 -> grimble vet; 003 -> WEBPERF110 |
| DRIFT | 001 -> COLOR001, SPACE001, SIZE001, RADIUS001, TYPE001; 003 -> COLOR001, SPACE001, TYPE002, TW001; 004 -> gone |
| ELEV | 001 -> ask:dark; 002 -> ask:dark |
| EXPORT | 004 -> LINK004 |
| FONT | 001 -> ask:own; 002 -> gone; 003 -> gone; 004 -> TYPE008 |
| FORM | 001 -> A11Y123; 002 -> A11Y124, ask:languages; 003 -> A11Y130, ask:words; 004 -> ask:serious |
| GEST | 001 -> ask:together; 002 -> ask:together; 003 -> ask:together |
| GRID | 001 -> ask:first |
| I18N | 002 -> I18N008; 003 -> LAYOUT001, LAYOUT003 in every language; 004 -> I18N009, ask:languages; 005 -> ask:languages; 006 -> ask:languages; 007 -> ask:languages |
| ICON | 001 -> ask:words |
| LAYOUT | 006 -> LAYOUT006, LAYOUT007 |
| LEGAL | 001 -> law table |
| LINK | 001 -> LINK004; 002 -> ask:words; 003 -> LINK005 |
| MAIL | 001 -> MAIL004, MAIL005; 002 -> ask:paper; 003 -> ask:paper |
| MOTION | 001 -> A11Y138, ask:own; 002 -> MOTION002; 003 -> gone |
| NUM | 002 -> ask:numbers; 003 -> gone |
| PERF | 001 -> WEBPERF109; 002 -> WEBPERF109; 003 -> WEBPERF110 |
| PLAT | 001 -> ask:otherwise; 002 -> ask:otherwise |
| PRINT | 001 -> ask:paper; 002 -> ask:paper; 003 -> ask:paper |
| RESP | 002 -> A11Y126, RESP003, ask:otherwise |
| SEC | 001 -> grimble; 002 -> grimble; 003 -> grimble; 004 -> grimble |
| SEO | 001 -> SEO121; 002 -> SEO121, ask:words; 003 -> gone; 004 -> gone; 005 -> SEO122, SEO123 |
| SLOP | 001 -> ask:own; 003 -> ask:own; 004 -> ask:own; 010 -> ask:own; 011 -> TYPE007; 014 -> ask:own; 020 -> ask:first; 021 -> ask:first; 022 -> ask:own; 026 -> ask:together; 027 -> ask:together; 028 -> ask:together; 029 -> ask:first; 030 -> ask:own; 032 -> ask:own; 033 -> ask:own; 034 -> ask:own; 040 -> ask:own; 060 -> ask:own |
| STATE | 008 -> A11Y135; 009 -> model: `shows` (PLAN075); 010 -> model: `shows` (PLAN075); 011 -> model: an outcome with `shows` |
| TABLE | 001 -> A11Y125; 003 -> ask:together |
| THEME | 001 -> THEME002 |
| THIRD | 001 -> law table |
| TINT | 001 -> gone |
| TOKEN | 011 -> MOTION002; 012 -> TOKEN002 and the `shadow` kind; 013 -> A11Y127 |
| TOUCH | 002 -> ask:serious |
| TRUST | 001 -> ask:true |
| TYPE | 004 -> ask:together; 005 -> gone; 006 -> ask:numbers |
| VEST | 001 -> A11Y138, A11Y139, ask:otherwise |
| VIS | 001 -> LOOK002 |
| VIZ | 001 -> ask:grey, ask:numbers; 002 -> ask:numbers; 003 -> ask:numbers |
| VT | 001 -> gone; 002 -> ask:otherwise |

## 5. Planned ideas that are not built

| Id | Idea | Why not |
|---|---|---|
| DEP001 | Lockfile is present and no dependency version floats. | No requirement. Published libraries may use version ranges and ship no lockfile. |
| DEP003 | Dependency count, weight, freshness or abandonment stays within a budget. | No standard or measured threshold. A small, finished library may go years unreleased. |
| SEC004 | Forms show a sign of CSRF protection, such as a hidden token. | Markup cannot decide this. Server-side or cookie protections leave nothing in the form. |
| THIRD001 | Number and size of third-party origins stay within a budget. | Web medians set no limit. Shops may need payment, fraud and map providers. |
| LEGAL001 | Every site links to terms of use. | No law read requires it. A brochure site has no contract. |
| CARBON001 | Page weight stays within a declared carbon or byte budget. | Guidelines give no number, carbon figures are estimates, and some pages are deliberately heavy. |
| MOTION003 | Exit animations are shorter than enter animations. | Only a vendor style guide. Slow exits can be deliberate, and pairing them is unreliable. |
| MOTION003 | No linear easing on layout motion. | No source found. Linear is correct for progress bars, marquees and spinners. |
| PLAT002 | Data source: web-features lists browser support and Baseline status for web features. | A fact row, not a rule. |
| THEME001 | Every project declares color-scheme and ships a dark theme. | No standard requires a dark theme. A light-only site is legitimate. |
| TOUCH002 | The main action on mobile sits within thumb reach. | No requirement or measurement supports it. Submit buttons can properly follow the last field. |
| TOKEN012 | Type and spacing values come from one declared scale formula. | No standard or measurement found. A hand-tuned, uneven type scale can be deliberate. |
| TOKEN013 | Tint and neutral colours are derived from the brand hue. | No source supports it. A pure grey neutral ramp can be chosen on purpose. |
| TYPE005 | Line height and heading sizes stay within a set ratio range. | Unsupported by WCAG. A display heading with line height 1.0 is normal. |
| FONT001 | Use normal font properties instead of font-variation-settings where they exist. | Only advice, and the page still renders. Setting optical size by hand can be deliberate. |
| TABLE001 | Every data table has header scope and a caption. | Not required. Header cells alone suffice for simple tables. |
| TABLE001 | Every data table declares how it adapts to small screens. | WCAG exempts data tables from reflow. A two-column table fits any screen. |
| RESP002 | Use container queries or fluid sizing instead of repeated breakpoint rules. | No source, only an authoring preference. Ordinary media queries work well. |
| GRID001 | Content edges line up with a declared column or baseline grid. | Evidence graded weak. Optical alignment or off-grid images can be deliberate. |
| COLOR005 | Accent-to-neutral ratio and hue count stay within set limits. | Only a rule of thumb. Dashboards and multicolour brands need many colours. |
| COLOR005 | No colour ramp step is silently clipped when out of gamut. | CSS maps out-of-range colours, so they are valid. Vivid wide-screen accents are intended. |
| COLOR006 | Notes on gradient banding and colour range. | No verified method or threshold. A subtle gradient may look fine on its screen. |
| A11Y004 | Ban redundant roles, such as role=button on a button. | Harms no user. Some cases, like role=list on unmarked lists, are deliberate. |
| A11Y005 | Icons beside text are hidden from screen readers; label pairs use lists. | Untitled icons are already skipped and show no failure. The list part rests on one blog. |
| A11Y009 | A page has exactly one h1. | WCAG does not require it. Login cards or long documents may differ. |
| A11Y011 | A screen must have a complete set of landmarks. | WCAG does not require landmarks. Dialogs or landing pages have no repeated blocks. |
| CVD001 | State colours stay distinct under colour blindness simulation. | No pass threshold exists. Red and green states may also differ by icon and label. |
| CONTRAST003 | Let users choose APCA as an advisory alternative to WCAG contrast. | A setting, not a check. APCA is not a standard. |
| STATE010 | Loading indicator type matches the declared expected wait. | The wait class is self-declared, so it proves little. Limits are rules of thumb. |
| SEO003 | Every page declares a canonical link. | Google requires no canonical method. Sites with one URL per page need none. |
| SEO005 | A robots.txt file and sitemap are present. | Named only in a blog list. A private app needs neither. |
| VT001 | View transitions are enabled on every page or none. | Only both ends of a navigation need it. Some sites animate only certain pages. |
| ANCH001 | Anchored elements declare fallback positions and a base layout. | Fallbacks are optional. A mid-page badge can never overflow. |
| NUM003 | Flag font-feature-settings where a font-variant property exists. | Code style with no visible defect. Some stylistic sets have no other spelling. |
| FONT002 | Turning off optical sizing needs a recorded decision. | Turning it off is a supported choice, such as deliberately pinning a display cut. |
| FONT003 | Flag several static font weights where a variable file exists. | Savings depend on style count. Two static weights can be smaller. |
| TINT001 | Flag pure grey neutrals when the brand hue is strong. | Taste and practitioner preference. A pure grey system can be deliberate. |
| BAND001 | A lite profile declares fallbacks for hero media, fonts and animation. | Honouring data saving is optional. A lite page may have no hero media. |
| DRIFT004 | Flag regeneration that removes a decision record but keeps its code. | No source. A record may be retired because its silenced rule was removed. |
| CRAFT013 | A voice file is present. | A process preference, not a visible defect. Small utility apps have few labels. |
| SLOP034 | More than two background blurs in one screen. | No measurement supports the count of two. Platform-style interfaces use several blurs. |
| CONTENT010 | Every piece of copy carries a tone tag. | No standard or study requires it. Large apps may use one plain voice. |
| DELIGHT002 | A charm moment is declared and used. | A check on taste with no study. Tax forms or emergency pages need none. |
| DELIGHT003 | An illustration system and a signature are declared. | No standard or study. A data tool may have no illustrations. |
| LINK002 | External links are visibly marked. | No requirement behind it. In a sources list every link is external. |
| LINK003 | Every external URL returns a success response. | Network results cannot be reproduced offline. Live sites may block bots or be briefly down. |
| DRIFT001 | A screen differs from its component definition by more than a budget. | No metric or budget exists. Size or density variants can be legitimate. |
| PERF001 | Images below the fold load lazily and carry format hints. | Only optimisation advice. Small pages with compressed images have no defect. |
| SEO001 | Every page has a description, canonical link and exactly one h1. | None is required. Logged-in apps or two-section pages are legitimate. |
| MAIL001 | Email is 600px wide and has dark mode hints. | 600px is only custom, and Gmail strips dark mode queries. Wider emails render correctly. |
| - | Keywords repeated too often, or text hidden from people. | Google names no number, and text for screen readers is hidden on purpose and looks the same. |
| - | A staging site without `noindex`. | Which address is staging stands in no file we read. A password or a header at the host does it better. |
| - | Source maps go out to visitors. | Nothing forbids it, and error reports need them. What must not go out is a secret, and grimble's SEC rules look for that. |
| - | `robots.txt` says nothing about AI crawlers. | Whether they may read the site is the owner's wish, and no answer is wrong. |
| - | No `llms.txt`. | A proposal, no standard. No rule could say what must stand in it. |
| - | Text leaves the server uncompressed. | The host or the CDN switches it on, and no file of the project shows it. |
