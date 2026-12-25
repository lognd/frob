# Crunk: sixteen decisions

> **Status:** draft | **Owner:** crunk | **Decisions:** CK1 to CK16, proposed here | **Audience:** contributor | **Implementation:** planned

Crunk holds the design of an interface as text files. Its page ([crunk.md](../../crunk/crunk.md)) and its tickets left 47 questions open.
These sixteen decisions answer all of them; [06-evidence.md](06-evidence.md) lists which one answers which. The rules that follow from them stand in [02-crunk-rules.md](02-crunk-rules.md).

For the twelve hardest questions two agents argued opposite sides and I decided. Readers and writers who had never seen the project tested the words, and a critic attacked
the finished page. What a study says was looked up in the study itself. The shop example is not made up for the page:
a test program of about 240 lines draws it, checks it and compares it with a build. Its output is copied here as it came. **[E]** marks an estimate.

| | Decision | In short |
|---|---|---|
| [CK1](#ck1) | Who says when a view is seen | the model: `declined => end err(declined) shows page basket.declined` |
| [CK2](#ck2) | How long a drawing lives | until the thing is built. Then the two are compared, and from that day the running page counts |
| [CK3](#ck3) | What has to stay true for ever | one line each: `must = ["message above lines"]` |
| [CK4](#ck4) | Buttons and other parts | one HTML file per part until it is built; from then on its look is read from the running part |
| [CK5](#ck5) | Colours, sizes, modes | one home, `design/tokens/*.toml`; a value changes along one axis |
| [CK6](#ck6) | Who it is for and how it should feel | one page, `design/brief.toml` |
| [CK7](#ck7) | Texts | only in the message files that ship |
| [CK8](#ck8) | "Not worked out yet" | `sorry = "why"`, on the thing itself. No phases, no status |
| [CK9](#ck9) | What may fail a check | what a standard, a file or two files say. Taste is a question to a reviewer |
| [CK10](#ck10) | Who looks, and what is kept | a listed reviewer who can see and did not make it; the answer, never a picture |
| [CK11](#ck11) | Real people who tried it | one small file per session; it counts as evidence |
| [CK12](#ck12) | What crunk does not store | personas, journeys, sitemap, metrics: the model has them already |
| [CK13](#ck13) | Pictures, icons, fonts | one list with source and licence |
| [CK14](#ck14) | Games | the files that exist, and only keys that a rule reads |
| [CK15](#ck15) | Commands | `show`, `diff`, `check`; twelve others go |
| [CK16](#ck16) | What a rule needs to run | `needs = pixels` in place of five numbered tiers; what is not there yet is **owed** |

**Words**

| Word | Means |
|---|---|
| page | what one address or one screen shows. It has the same name in the model and in the design |
| view | one form of a page: `basket.declined`. Not "state": the model uses that word for stored things |
| box | something on a page that has a name: `data-id="buy"` |
| part | a piece that many pages use: a button, a notice |
| drawing | the finished look of a page or part in HTML, made before anybody has built it |
| shot | a picture of a view plus a text file that says what is on it |
| yes, no | somebody who did not make it has looked at the shots and said so (`frob approve`, `frob reject`) |
| owed | a check cannot run yet because something is missing: shots, a browser, a yes. It stops no landing. A release needs zero |

**The whole way**

```
 design/brief.toml           who it is for, how it feels, what it must never look like        once per product
 the model                   declined => .. shows page basket.declined                        WHEN it is seen
 design/pages/basket.toml    [declined] must = ["message above lines", ..]                    WHAT must be true, for ever
 design/drawings/basket.html                                                                  HOW it looks, until it is built
        |
        |   crunk show basket.declined     pictures and a table of facts, in seconds. No program runs
        v
 the code, and a test that calls snapshot(page, "basket.declined").  The same change takes `declined` out of the drawing
        |
        |   the full test run              compares the running page with the drawing, which git still has.
        |                                  Differences are one repair ticket, and a release waits for it
        v
 the running page is the truth now.  Every later change is compared with the page as it was before
        |
        v
 before a release: a reviewer looks at every view whose picture changed
```

## The example

A tea shop. The customer pays; the bank may say no. These are all the design files the page has.

```toml
# design/brief.toml
[audience]                                # the actors of the model that see a page
customer = "Buys a gift twice a year. On a phone, on a train, with bad signal."
[feel]
customer = "Calm. First what happened to the money, then what to do."
[signature]                               # what one would know it by without the logo
is = "The basket is a till receipt with a torn edge."
at = ["basket.filled#edge", "basket.declined#edge"]
[never]
looks = ["a bank form", "an alarm because one card was declined"]
words = ["oops", "seamless", "try again later"]
[device.phone]
size  = [390, 844]
touch = true
[device.desktop]
size  = [1280, 800]
```

```toml
# design/pages/basket.toml: its sections are the views. There is no other list of them
because = "A refused card must never cost the customer the basket."
[filled]
serious = "takes money"                   # a reviewer gets one more question
must = ["buy in view"]
[paying]                                  # the bank is answering
must = ["buy disabled"]
[declined]                                # the bank said no
must = ["message above lines", "focus on message", "buy in view", "message says basket.declined"]
[unclear]                                 # the bank did not answer in time
sorry = "the bank has not told us how long to wait"
[empty]
must = ["buy absent", "shelf in view"]
[broken]                                  # our own server does not answer
must = ["buy absent", "message says basket.broken"]
```

```html
<!-- design/drawings/basket.html, shortened. A box without data-view stands in every view of the first tag -->
<main data-id="basket" data-view="filled paying declined empty broken" style="display:grid; gap:var(--space-4); max-width:560px">
  <h1 data-id="title" data-copy="basket.title" style="margin:0; font-size:var(--text-title)"></h1>
  <Notice data-id="message" tone="warn" data-view="declined" data-copy="basket.declined"></Notice>
  <Notice data-id="message" tone="warn" data-view="broken" data-copy="basket.broken"></Notice>
  <ul data-id="lines" data-view="filled paying declined" style="display:grid; gap:var(--space-2)">
    <li data-id="line" data-repeat="3" style="display:flex; justify-content:space-between"><span>Tea, 2 tins</span><span>16.00</span></li>
  </ul>
  <hr data-id="edge" data-view="filled paying declined" style="border:0; border-top:2px dashed var(--color-muted)">
  <Button data-id="buy" variant="primary" data-view="filled" data-step="customer.presses_buy" data-copy="basket.buy"></Button>
  <Button data-id="buy" variant="primary" state="busy" data-view="paying" data-copy="basket.paying"></Button>
  <Button data-id="buy" variant="primary" data-view="declined" data-step="customer.presses_buy" data-copy="basket.other_card"></Button>
  <a data-id="shelf" href="page:shelf" data-view="empty broken" data-copy="basket.shelf"></a>
</main>
```

What `crunk show basket.declined` prints beside the pictures. It found a real mistake in my own file: the button's text colour had no value for dark.

```
basket.declined   drawing, 6 pictures: phone and desktop; light, dark, light with more contrast
  box      role     says                                                      contrast, worst       height, smallest
  title    heading  Your basket                                               15.6 desktop dark     23 px
  message  alert    Your bank said no to this card. You have not paid. You...  6.8 desktop light    60 px
  line     item     Tea, 2 tins16.00                                          15.6 desktop dark     18 px
  total    text     Total 48.00 EUR, delivery included                         6.0 desktop dark     18 px
  buy      button   Pay with another card                                      1.7 desktop dark     48 px
  error  CONTRAST002  buy: contrast 1.7 to 1 in dark, 4.5 are needed (WCAG 1.4.3). `color.on-action` has no value for dark
```

Then I let the page be built with other markup and planted four mistakes. `crunk diff` named exactly those four and nothing else:

```
height       buy       48 -> 40 px                                                    filled, paying, declined
extra        ?         is shown, the drawing leaves it out: "Questions? Call your bank." declined
extra        buy       is shown, the drawing leaves it out                            broken
text colour  message   warn -> ink                                                    declined, broken in dark
4 differences, 30 pictures of each, 2.2 s in one browser run
```

---

<a id="ck1"></a>

## CK1. The model says when, the page file says what

**Question.** The model has pages, steps and outcomes. Crunk has screens, flows, states and a sitemap. Both tell the same story. Which one says when a customer sees "your bank said no"?

**For the design files.** A designer changes the flow without touching the model, and crunk works in a project that has no model.

**Against.** Then two lists of outcomes stand side by side and nobody compares them: a new outcome gets no picture, a drawn state is never reached.
In a test, 8 of 8 readers understood both forms. But asked to send the customer to another page after a refusal, 4 of 4 writers did it with one word in the model, and 0 of
4 in the design files: they invented four different ways.

**Decided:** the model says **when**, in one clause. The page file says **what** must be true then, and the drawing shows it.

```grmb
page basket { entry;  ui "web/Basket.tsx::Basket"; }
page thanks { ui "web/Thanks.tsx::Thanks"; }
step customer { presses_buy { on page basket.filled, basket.declined;  ui "web/Basket.tsx::buy"; } }    // where the person is when it happens

scenario buy satisfies customer.buys fails only with { declined, unclear } {
  customer.presses_buy
    -> system.charges_card shows page basket.paying => {                  // the wait has a view of its own
         ok       => end ok             shows page thanks           verified_by "tests/web/buy.spec.ts::pays";
         declined => end err(declined)  shows page basket.declined  verified_by "tests/web/buy.spec.ts::card_refused";
         timeout  => retry max 2 within 5 s else end err(unclear)   shows page basket.unclear
                     verified_by sorry because="the bank has not told us how long to wait" owner=mira until=2027-02-01;
       }
}
```

**Exact rules**

1. `shows page NAME.VIEW`, or `shows page NAME` when the page has no design file. It stands after an `end`, and after a step of ours that takes long.
2. The views of a page are the sections of `design/pages/NAME.toml`. The model names them and never lists them.
   The last part of a name is the view if the parts before it name a page with a file. A name that is not there is MDL006 and prints the nearest one.
   Two systems with a page of the same name keep their files in `design/pages/SYSTEM/NAME.toml`, the drawings likewise. In the model the system says which one is meant.
   Everywhere else the folder stands in front of the name, `admin/orders.empty`: in `snapshot`, in `crunk show`, in `page:admin/orders.empty`. A page at the top keeps its short name.
3. A step of a person says where it happens, `on page basket.filled, basket.declined`. That is the view the person sees before the step, so an outcome that goes on with
   another step of the person needs no `shows`.
4. As soon as a page has a design file, PLAN075 asks for four things: `on page` at every step of a person that has a `ui`;
   `shows` at every `end` that follows such a step; `shows` at the step of ours with which the person has waited more than 1 second (the sum of D20, with its repeats),
   and that view stays until the next `shows`;
   and in the test of an outcome that `shows` a view, the call of `snapshot` with that name. One second is the limit after which a train of thought breaks (Nielsen 1993).
   A step without a number fails nothing; `next` asks how long it takes. Night jobs, calls between programs and a scenario that `blocks` a harm owe nothing.
5. A view that no outcome shows is no error, because a page has small forms the model does not know (a half-filled field). `crunk show basket` lists it, and `next` mentions it.
6. **Crunk never reads the model.** Grimble reads the names in `design/pages/` and the actors in `design/brief.toml` itself, through one small shared reader.
   For a reviewer's packet (CK10) grimble writes the step, its outcomes and the views before and after, and frob joins the two halves.
   Without frob crunk says `the model is not read here`. `grimble scenario show NAME --json` writes its half as a file, and `crunk approve ... --add FILE` takes it.
7. What a view does to the person is a line of the page file, because no file of the model says it: `serious = "takes money"`.
   A page file has these keys and no others. None of them is needed: `[paying]` alone is a view with a name.

   | Key | Stands | Says |
   |---|---|---|
   | `because` | at the top, or in a view | why the page or the view is as it is. The reviewer reads it |
   | `must` | in a view | what stays true (CK3) |
   | `serious`, `has` | in a view | what it does to the person; `chart`, `drag`: what the reviewer is asked about besides (CK9) |
   | `satisfies` | in a view | the duty of a law that it meets (D60) |
   | `sorry`, with `owner` and `ticket` | in a view, or at the top for the whole page | not decided yet (CK8) |
   | `[[VIEW.accept]]`, `[[VIEW.exempt]]` | below the view | one exception (CK8, rule 5) |
8. Whether every page can be reached is checked on the model (PLAN008, D32): `shows page thanks` after a step on `basket` counts as the way from the one to the other, and
   `from` is written only for a way no scenario takes. A route whose page no step names is PLAN057. So `design/flows/`, the sitemap and UX001 to UX012 go.
   One sentence of UX006 survives in rule 4.

<a id="ck2"></a>

## CK2. A drawing lives until the thing is built

**Question.** The page is drawn, then built. What happens to the drawing?

**For keeping it.** Only a drawing can say what must *not* be there. Moran and others (2018, with Huawei) let a program compare drawings with the running app:
96% of planted faults found, where ten developers comparing by eye found about half. Whoever measures only the build approves its first mistakes with it.

**Against.** From then on every change is made twice, and people do not do that. Of 114 designers and developers asked by Feng and others (2023), 86% wanted the product to
match the drawing closely; 57% saw the two drift apart sometimes and 26% almost always, and what runs often became the truth anyway. A drawing nobody updates is worse than none.

**Decided: both, one after the other.** The drawing is the truth until the thing is built. Then the two are compared, box by box, and every difference is repaired or
approved. From that day the running page is the truth, and a later change is compared the same way: the page before it with the page after it. It is one comparison with two uses.

```ts
// tests/web/buy.spec.ts: the test the model names for this outcome. One line is new
test("card_refused", async ({ page }) => {
  await fillBasket(page, 3);
  await bankAnswers(page, "declined");
  await page.locator("[data-id=buy]").click();      // by the name of the box, so the test runs in every language
  await snapshot(page, "basket.declined");          // one picture for each mode of the tokens; the test itself runs once per device
});
```

```diff
 # the same change, in design/drawings/basket.html
-<main data-id="basket" data-view="filled paying declined empty broken">
+<main data-id="basket" data-view="filled paying empty broken">
```

**The drawing: exact rules**

1. A drawing is the finished look, not a sketch of boxes: real texts, real colours, real parts, `var(--..)` in place of numbers, no script.
   Shadows, gradients and turned boxes are allowed; the program compares shadow and radius, and a reviewer judges the rest.
2. These attributes exist:

   | Attribute | Means |
   |---|---|
   | `data-id` | the name of a box. A box without one is fine. Two boxes may share a name if no view shows both; otherwise SCENE002. The code needs it on the first tag and on boxes that a `must` line, a step or the signature names |
   | `data-view` | the views in which the box stands. On the first tag: the views this file draws |
   | `data-new-look-of` | on the first tag: views that run already and get a new look here |
   
   | `data-copy`, `data-with-NAME` | the key of a text, and what stands in one of its places (CK7) |
   | `data-step` | the step of the model that this box starts. Grimble checks that it exists and happens on this page |
   | `data-satisfies` | the duty of a law that this control meets, `data-satisfies="law.eu.order_button"` ([D60](03-language.md#d60)). It stands in the code as well |
   | `data-repeat` | shown so many times; it counts as one box |
   | `href="page:shelf"` | the way to another page. A name nobody has is LINK004 |

3. The change that builds a view takes its name out of `data-view`; `crunk check --fix` does it, without a condition. When no name is left the file goes. Git keeps it.
4. **Something built can be drawn anew.** `data-new-look-of="declined"` on the first tag says so, and until it is built nothing is compared.
   `crunk show` prints the running and the drawn form, `crunk diff` says what is still to do. When it is built, rule 3 ends the drawing like any other.
   The last drawing is still in git and is a good start.
5. Header, menu, footer and banners are drawn once, in `design/drawings/layout.html`, around `<main data-page></main>`, with a page file of their own.
   `crunk show` puts every page into it, so "in view" counts with the height of the header. A page without it says `data-layout="none"`.
   A folder of drawings may have a `layout.html` of its own, for a second site ([FL34](04-frob.md#fl34)); a page takes the nearest one above it.

**The shots: exact rules**

6. A view has exactly one source of pictures. Neither drawn nor called by a test: VIEW001, and the message names both ways out.
   Still in `data-view` *and* called by a test, without `data-new-look-of`: VIEW002, and the message prints both ways out. The name in `snapshot` is written out;
   one that no file has is SPEC001 with the nearest.
   One view has one call; a second one is VIEW002 and names both tests. A switch that changes the look makes two views. A view marked `sorry` (CK8) owes neither.
7. Crunk never starts the program. The project's own tests do, and call one small helper. `crunk init` writes it as a file for TypeScript or Python, about 300 lines
   **[E]**; EXPORT001 watches the file. `crunk check --fix` adds one project of the test program for each device that the brief names.
   All tables for mock data, sessions, network and `[app] start` go.
8. The helper waits for fonts and pictures, stops animations, hides the text cursor and uses the clock the test has set.
   `[crunk] mask = ["pay-frame"]` names boxes that are painted grey: a frame of somebody else, a map, the world behind a game's display.
   The full run takes one view in twenty twice. Two different pictures from one commit are a finding on the test and name the box.
9. A shot is a PNG, the page's HTML and one JSON file. Any program may write it; a Unity test writes it itself, without HTML (CK16, rule 1).
   The part that reads the page is one JavaScript file, so a test in PHP or C# can run it in the browser.

   ```json
   {"schema":"crunk.shot/1", "view":"basket.declined", "device":"phone", "modes":{"theme":"dark"}, "language":"en", "commit":"9f3c1e7",
    "system":"ubuntu-24.04 chromium-131", "size":[390,844], "scale":2,
    "boxes":[{"id":"buy", "in":"basket", "role":"button", "says":"Pay with another card", "at":[16,640,358,48], "ink":"#ffffff", "ground":"#8fd3b0",
              "size":16, "weight":400, "pressable":true, "disabled":false, "focus":false}]}
   ```
   Zero is the upper left corner, in the units of `size`. The picture shows the whole page, and a line marks the end of the first screen.
10. Shots lie in `.frob/crunk/shots/`, or in `.crunk/shots/` where frob is not used, and never go into git. The full test run keeps its shots as an artifact.
11. **Languages.** The full run takes the source language. The slow lane (FL13) runs the same tests once for every other language, through one function `setLanguage` that
    the project writes. It takes pictures in the language with the longest texts and in one that runs from right to left, and only the facts in the others.
    `must` lines and the rules on layout read them all.
12. `await tryControls(page, "basket.filled")` reads what one moment cannot show. It goes through the page with Tab, opens and closes what opens, moves the mouse over what reacts,
    pastes into the fields and watches for five seconds. It is called once per page, on one device, in a test of its own, because it changes the page.
    The nine rules that need it are owed until then.

**The comparison: exact rules**

13. **When.** Tests run after landing (FL1), and then the drawing is gone. So the run that has the shots compares:
    every view whose name left a drawing since the last finished full run, with the drawing as the last commit that had the name shows it.
    A view that was never drawn is not compared. The builder gets the answer earlier by running the one test and then `crunk diff`.
14. **What.** There or not, order, role, text, disabled, colour of text, ground and border, font, size and weight of type, width, height, the gap to the box before, the
    distance to the edge of the box around it, radius, shadow. Only inside the first tag, so a header is no finding. Boxes are paired by `data-id`, the others by role and
    text. Sizes may differ by 1 px. Example text and the size of a box that holds nothing else are left out; of repeated boxes one is compared.
    Something visible that the drawing does not have is reported even without a name. The last line of the report says what was not compared: line height, animation, the content of pictures.
15. A colour is named by its token: the one whose value fits in every picture. One cause is one finding:
    a width is reported at the outermost box that differs, a height at the innermost, the same difference in several views once.
16. A difference is LOOK002. After the landing it turns no run red: the differences of one change are **one repair ticket** for whoever landed it, and a release waits.
    Where tests run before a merge, it stops the merge. `--base REF` tells the two apart: as long as REF does not contain the commit, a finding of a `running` rule is an
    Error; on a commit that REF contains it is listed for the repair ticket, and the exit code is 0.
    It ends when the code is repaired, when a new drawing with the change is compared, or when a reviewer approves the
    look with the difference on the list (CK10).
17. **"Before"** is the newest full run on a commit that the base contains. A step of the CI file downloads it and names the folder: `crunk diff --before DIR`;
    crunk opens no connection. Else it is the local store, found by digest. Else the packet says "no old picture".
18. Pictures from two different systems are never compared pixel by pixel. Playwright's own page warns that system, hardware and settings change them.
    Then only the facts are compared, and the line says so.

**Watch in the first real project:** of the first 100 differences, how many end in a change of the code? Under 20, the comparison is not worth its cost: drop LOOK002, keep the `must` lines.

<a id="ck3"></a>

## CK3. What must stay true gets one line

**Question.** The drawing goes. What keeps the next change from moving the message below the fold?

**For nothing more.** The reviewer sees old and new side by side. Every line of this kind is one more thing to maintain.

**Against.** Reviewers miss things: any two people who watch the same test session agree on about 30% of the problems (Hertzum and others, 2014).
A few promises matter more than all others, and they are easy to check by machine. Panchekha and others (2018) checked 14 such promises on 62 pages and found 64 errors with 13 false reports.

**Decided:** `must` lines in the page file. They are checked on the drawing first and on the build for ever after. All readers in the test read every line right.

| Line | Holds when |
|---|---|
| `A in view` | the whole box is on the first screen, without scrolling, under the header. On the build: in the window at the moment of `snapshot` |
| `A above B` | A ends before B begins, from top to bottom |
| `A before B` | A is read first: it is higher, or it stands in the same row on the side where reading begins. So on the right in Arabic |
| `A enabled`, `A disabled`, `A absent` | as it says; `absent` also when it is only hidden |
| `focus on A` | drawing: the box can take the focus. Build: it has it when the test arrives |
| `A says KEY` | its text is that text of the message file, in every language that was run |
| any of them `.. on DEVICE` | only there: `card before sum on desktop` |

**Exact rules**

1. A line that does not hold is VIEW003 and names device, mode, language and both numbers. It runs for everything there is, or for the device after `on`.
2. A line about a box that is not there does not hold. Of repeated boxes the first is meant. A name that no drawing and no shot of the page has is SPEC001 with the nearest
   name. The page file may come first: for a view that is neither drawn nor built only VIEW001 is reported, and its `must` lines wait.
   There are no other words and no numbers; sizes belong to parts and tokens.
3. `focus on message` is no duty from WCAG. It is a promise of this page, and moving the focus is only right after the person did something (WCAG 3.2 counts it as a change of context).
4. A page needs no `must` line. Three to five per view is plenty; a page with none and a built view gets a hint in `next`.
5. **A line that goes takes a promise back.** It stops no landing, but the view then waits for a yes before the next release as if its picture had changed,
   and the packet prints the line that went (CK10, rule 1).

<a id="ck4"></a>

## CK4. A part is drawn like a page, and read from the code afterwards

**Question.** A drawing says `<Button variant="primary">`. What does that look like, before and after `Button.tsx` exists?

**For a drawn part that stays.** Something must say it before there is code. And if the look always comes from the code, the code cannot be wrong.

**Against.** Forty parts would have two looks each, one in the code and one in the drawing. The list of properties, anatomy and bindings that crunk.md asks for repeats the code once more.

**Decided:** a part lives as a page does (CK2). Its drawing is one file, `design/components/NAME.html`, with one element for each form that the code does not have yet.
When a form is built, the drawn and the running look are compared once, and the drawn one goes. From then on every full test run reads the look out of the running part and keeps it beside
the pictures, so drawings of new pages always use the real look. Nobody commits that file.

```html
<!-- design/components/button.html: what is still to be built. The form `primary` runs already, so it is not in here -->
<template data-width="120 560">
  <button data-when="variant=danger" style="min-height:48px; background:var(--color-warn); color:var(--color-on-warn); ..."><slot></slot></button>
  <button data-when="variant=danger state=busy" disabled style="min-height:48px; background:none; color:var(--color-muted); ..."><slot></slot></button>
</template>
```
```html
<!-- .frob/crunk/shots/parts/button.html: written by the test run on 9f3c1e7, fetched with the pictures, never in git -->
<template data-commit="9f3c1e7" data-width="120 560">
  <button data-when="variant=primary" style="min-height:48px; background:var(--color-action); color:var(--color-on-action); ..."><slot></slot></button>
  <button data-when="variant=primary state=busy" disabled style="min-height:48px; background:none; color:var(--color-muted); ..."><slot></slot></button>
</template>
```

**Exact rules**

1. In a drawing a tag with a capital letter is a part; `<DatePicker>` is `date-picker.html`. Before anything is drawn, crunk puts in the element whose `data-when` has
   exactly the pairs written on the tag. A tag without pairs takes the element without `data-when`. A drawn form goes before a captured one.
   The browser and the built-in solver get the same HTML.
2. A pair is an attribute that stands in some `data-when` of the file. Attributes HTML knows and every `data-` one move to the element.
   Anything else is COMP002, and so is a form that does not exist; the message lists the forms. So a typing mistake is not swallowed.
3. What stands between the tags goes into `<slot>`, other parts too. A second place has a name: `<slot name="icon">`, filled by `slot="icon"`. A part may use other parts, not itself.
4. **A part is captured by a test, like a view:** `snapshot(page, "button", { variant: "primary", state: "busy" })`, once per form.
   For a part the helper also writes its HTML with a fixed list of properties (display, flex and grid, padding, gap, sizes, border, radius, colours, type). It writes what the style
   sheets set, never a measured width. A value gets the name of a token when exactly one token of the fitting kind has it, else it stays a number.
   The look is that of the brief's first device.
   A part that a drawing uses and that is neither drawn nor called by a test is VIEW001. A program without HTML, such as a Unity game, keeps the drawn file.
5. **What was captured is a result, like a picture** (CK2, rule 10). `frob test fetch` brings it along, and a step of the CI file puts it in the same place there.
   Where it is not at hand, whatever needs that part is owed, and `crunk show` prints how to get it. `crunk show button` says from which commit each form comes.
   The rules of CK2 hold for forms as for views: rule 3 (what is built leaves the drawing), rule 4 (a new look of a form that runs says `data-new-look-of="variant=primary"`), and
   the comparison with LOOK002. So a changed look stands in the reviewer's packet as before and after. COMP009, "the drawing uses an older look", goes.
6. Hover, focus and the pressed look are forms like the others: `data-when="variant=primary state=hover"`. The helper puts the part into that state.
7. `data-width="120 560"` says between which widths the part works. It is drawn at both ends. For a built part the test says it,
   `snapshot(page, "button", { .. }, { width: [120, 560] })`. A part that looks different in a narrow place has two elements with two
   ranges, and crunk takes the one that fits. A place outside every range is COMP002 and prints both numbers. No `@container` stands in a part file.
8. The lists of properties, anatomy, bindings, variants and keys go, and so do COMP001, COMP003 and COMP006 to COMP009.
   What a control needs (role, name, size) is judged where it is real: on the page.

<a id="ck5"></a>

## CK5. Design values have one home and change along one axis

**Question.** Colours stand in `crunk.toml`, in `design/tokens/` and in DTCG files. Which one counts? And how do dark and high contrast go together?

**For the exchange format as source.** DTCG is what other tools read, and a second format always drifts.

**Against.** It is verbose JSON without comments, and a report of a W3C community group, not a standard.
Its resolver module allows several modes at once, but when two of them set the same value the last one wins and nobody is told.

**Decided:** `design/tokens/*.toml` is the only source. Everything else, DTCG included, is written from it; an import writes these files once.
A value may depend on **one** axis. Whoever needs two axes puts a second name in between.

```toml
# design/tokens/look.toml, shortened
[axis.theme]
values  = ["light", "dark"]
follows = "prefers-color-scheme"
[axis.contrast]
values  = ["normal", "more"]
follows = "prefers-contrast"

[color]
ink-soft   = { theme.light = "#5c6170", theme.dark = "#9095a3" }
ink-strong = { theme.light = "#2b2e38", theme.dark = "#d5d7de" }
muted      = { contrast.normal = "{color.ink-soft}", contrast.more = "{color.ink-strong}" }     # both axes, one step each
[font]
body = { value = "'Courier New', monospace", because = "prices stand under each other, as on a receipt" }
[surface.receipt]                              # a kind that joins others
ground = "{color.paper}"
edge   = "{color.muted}"
radius = "{radius.box}"
```

```css
/* what the export writes. I tried all 14 combinations of system setting, attribute and nested attribute in a browser: all right */
:root { color-scheme: light dark;
  --color-ink-soft: light-dark(#5c6170, #9095a3);  --color-ink-strong: light-dark(#2b2e38, #d5d7de);  --color-muted: var(--color-ink-soft); }
[data-theme="light"] { color-scheme: light }   [data-theme="dark"] { color-scheme: dark }
@media (prefers-contrast: more) { :root:not([data-contrast]) { --color-muted: var(--color-ink-strong); } }
[data-contrast="normal"] { --color-muted: var(--color-ink-soft); }   [data-contrast="more"] { --color-muted: var(--color-ink-strong); }
```

**Exact rules**

1. The kinds are `color, space, size, radius, text, font, weight, layer, shadow, duration, ease, breakpoint, number` and two joined ones.
   `surface` has `ground, edge, edge-width, radius, shadow, pad, image, slice` (four numbers, for a frame whose corners must not stretch).
   `type` has `font, size, weight, line` (a factor) and `spacing`. `frame`, `material`, `border` and `transition` go: they were these with other words.
   Angles, strings and keyframes are not built.
2. All files under `design/tokens/` are read as one. The same name in two files is TOKEN002. A value that points at a name nobody has, or in a circle, is TOKEN003.
3. A value that depends on an axis names every value of that axis (TOKEN006). Two axes in one value do not load. A mode for a colour weakness is an axis like any other.
4. **CSS:** a colour on an axis with exactly the values light and dark goes out as `light-dark()`, which all browsers have had since May 2024.
   Everything else goes out as attribute blocks and one media query that an attribute can overrule.
   Ticket N87B0DN describes a form that loses the system setting in nested blocks; it takes the text of this rule.
   **Others:** Tailwind points at the CSS variables and holds no values. JSON has one entry per value of the axis, USS one file, C# one class, Figma one mode.
   What a target cannot show it leaves out, and the export prints which. Each format has one path inside the project in `[crunk.export]`, or a list of them, so EXPORT001 can watch its files:
   `css, json, tailwind, uss, csharp, dtcg, figma`. For Figma the row also says how many modes the plan has, `figma = { file = "..", modes = 4 }`;
   with more values on an axis, or more than 5,000 variables, nothing is written.
5. Pictures are taken for the first value of every axis, then for each other value alone: light, dark, light with more contrast.
   Contrast is calculated for *all* combinations, because that needs no picture.
   An axis that a page or its layout sets itself (`<body data-site="admin">`) is not varied there: that page has this one value.
6. `crunk import css FILE` reads the variables a project has. The value decides the kind; the first word of the name decides only between kinds of one type, such as the
   lengths. A name that does not follow from its place is kept with `css = "--ink"`. A dark block becomes `theme.dark`.
   The variables move into a file of their own, which is an export from then on, and the old place gets an `@import`. What it cannot place it lists and leaves alone.
   It never proposes a scale.
7. Widths: a page uses plain CSS that adapts (wrapping, `auto-fit`) first. Where that is not enough, it may have one `<style>` block with nothing but
   `@media (min-width: N)` or `(max-width: N)` around rules for named boxes, and N is a `breakpoint` of the project (BP001).
   What changes with the width stands only there, also its value for the narrowest screen, because a `style` attribute would always win. Everything else is SCENE001.
   The built-in solver learns these two forms; until then such a drawing needs a browser.
8. **Tailwind is read as text.** Crunk starts no node, so no code of the repository runs for it (the owner's ruling of 17 December).
   A sheet that imports `tailwindcss` or has an `@theme` is version 4, `tailwind.config.{js,cjs,mjs,ts}` is version 3; the nearest one at or above a file counts, and imports of
   files here are followed. A class is judged by its text: the value in brackets, `p-[13px]` (TW001), else the table of Tailwind's own colours and steps (TW004, TW005), unless the
   theme names that key. What a theme computes, a plugin or a preset cannot be told: one place per theme, cause `opaque-value`.
   Without tokens of the kind `breakpoint` the rules BP001 to BP003 use the widths of the theme, else Tailwind's.
9. `[palette]` and `[scales]` go. `[pairs]` in the brief names colours that meet where no drawing shows it, such as text on a canvas:
   `line = { of = ["color.edge", "color.paper"], as = "line" }`. `as` is `text` (4.5 to 1, and what counts when nothing is said), `large` or `line` (3 to 1). CONTRAST001 checks them.

<a id="ck6"></a>

## CK6. One brief, and the reason stands beside the value

**Question.** Who the product is for, its voice, its signature, its devices: today these stand in up to four planned files (`profiles.toml`, `voice.toml`,
`design/personas/`, a design brief). What is left?

**For several files.** Different people write them, at different times.

**Against.** Every reviewer and every agent needs all of it at once, and a fact with two homes has none.

**Decided:** `design/brief.toml`, as in the example. `crunk.design.toml` goes.

| Section | Holds | Read by |
|---|---|---|
| `[audience]` | actor = one sentence on who they are and where they are | every reviewer's packet; an actor the model does not have is MDL006 |
| `[feel]` | actor = how it should feel | the reviewer's packet |
| `[signature]` | `is` one sentence, `at` the boxes that carry it | the question "could this be any other product" |
| `[never]` | `looks` for the reviewer, `words` for the rule CONTENT006 | both |
| `[words]` | `basket = ["cart", "bag"]`: say basket, never the others | CONTENT005 |
| `[pairs]` | colours that meet where nobody draws it | CONTRAST001 |
| `[device.NAME]` | `size`, `touch`, `safe` (edges to keep free), `seen_from = "hand", "desk" or "tv"` (`hand` with `touch`, else `desk`), `medium = "print" or "mail"`, `dpi`; for mail also `client` and `max_kb`; `html = false` where the program draws its own screen (CK16, rule 1) | every rule about size, and the shots |

**Exact rules**

1. Why something was chosen stands beside it: `body = { value = "..", because = ".." }`. A file of decisions, a voice file, guidelines and profiles do not exist.
2. A plain list of words belongs to the source language and is read only there. Others are written `words = { en = ["oops"], de = ["hoppla"] }`.
   A language without a list is named in `next` and not checked.
3. Several first ideas are several drawings on a branch. One is taken, the others are deleted, git keeps them.
   There is no folder of directions, no measure of distance between them and no "round". Drawing several first helps (Dow and others 2010, 33 beginners, web adverts), so
   the tutorial says it. A rule cannot want it.
4. `crunk init` writes the brief with its sections and one question in each, an empty `[crunk]` and the helper for the tests (CK2, rule 7).
   No colours, no font, no `--preset`. An empty section counts as a `sorry` (CK8).
5. A television, a phone and a page on paper are all `[device.NAME]`. `[[platform]]`, `[[game.profile]]` and `design/profiles.toml` go.
6. **When crunk runs:** when the config file has `[crunk]`, or when there is a file under `design/pages`, `drawings`, `components`, `tokens` or `game`, or `design/assets.toml`.
   If the brief is missing then, that is SPEC001. So a misspelt brief switches nothing off in silence.
7. **What a rule reads from the brief is a setting** and follows [FL19](04-frob.md#fl19): a device that goes, `html = false`, a word that leaves `[never]` or `[words]`,
   a pair that leaves `[pairs]` need a yes, `config:device.tv`. The sentences for the reviewer are free.
   In `[crunk]` a longer `mask`, `elsewhere` or `built` is looser, because it hides more, and so is a shorter `assets`. Every change of `shots_on` asks.

**Where the tables of today go.** Settings of the program stand in `[crunk]` of the one config file that the repository has: `frob.toml`, else `grimble.toml`, else
`crunk.toml`. `[market]`, `[rules.ID]` and the reviewers stand there too. `NAME.acks`, `NAME.reviews/` and `NAME-baseline.toml` carry the name of that file.

| Today | Then |
|---|---|
| `[project] css_root, root_font_size`, `[jsx]` | `[crunk] styles`, `code` (which files; found by their ending when nothing is said), `root_px = 16` |
| `[project] tokens_file`, `[tokens] json_file`, `[tailwind] tokens_file`, `[figma]` | `[crunk.export]`, one path for each format (CK5, rule 4) |
| the rest of `[tailwind]` | gone: found in the files (CK5, rule 8) |
| `[org]` | `[crunk.org] model`, which two rules read. The rest stands with its one rule: `class_case` `[rules.ORG002]`, `component_prefix` `[rules.ORG003]`, `tokens_only_custom_props` `[rules.ORG004]`, `ignore` `[rules.ORG001] exclude` |
| `[palette]`, `[scales]` | the kinds `color`, `space`, `size`, `radius`, `text`, `duration` in `design/tokens/` |
| `[typography]`, `[layers]`, `[breakpoints]` | the kinds `font`, `weight`, `layer`, `breakpoint` in `design/tokens/` |
| `[breakpoints] base_required` | `[rules.BP002] base_required`; without the list the rule does not run |
| `[lint]`, `[tokens] max_duration_ms`, `[rules]` | `[rules.ID]`, as for every rule (D56) |
| `[review]` | `[reviewers.NAME]`, one list for all three programs (FL31) |
| `[packs]` | gone: `web` is on wherever crunk is set up, the pack `design_cycle` ends (CK16, rule 5) |
| `[[platform]]` | `[device.NAME]` in the brief; the project's tests start the browser (CK2, rule 7) |
| `[game]` | CK14 |
| `[decisions]`, `[tokens] header`, `[tokens.prefixes]`, `[[screen]]`, `[[session]]`, `[[mock_set]]` | gone |
| - | new: `ids`, `copy`, `copy_calls`, `source` (CK7), `mask`, `shots_on` (CK2, CK10), `assets = ["web/**"]` (what ships), `built = ["dist/**"]` (files the build makes), `elsewhere = ["/blog/**"]` (paths another program serves) |

<a id="ck7"></a>

## CK7. Texts have one home: the files that ship

**Question.** Crunk plans its own text files in `design/content/`. The program ships message files. Which one is right?

**For a file of its own.** It can hold length limits and tone, which a message file cannot.

**Against.** Then every text stands twice, and one is wrong soon. How long a text may be is not a number of letters but whether it fits, and the layout rules measure that in every language.

**Decided:** only the message files the program ships. Crunk is told where they are and reads them.

```toml
# frob.toml, else grimble.toml, else crunk.toml (CK6)
[crunk]
ids    = "data-id"                        # the attribute that names a box, in drawings and in the code
copy   = "web/locales/{locale}.json"      # there is no second copy
source = "en"
```

**Exact rules**

1. In a drawing a text of the interface is `data-copy="basket.declined"`. Text written straight into a drawing is an example of the customer's data (`Tea, 2 tins`) and is
   never checked as copy.
2. A place for a value is filled by the drawing: `data-copy="basket.total" data-with-amount="48.00 EUR"` for a text that says `Total {amount}`.
   Places may be written `{x}`, `{{x}}`, `%(x)s`, `%{x}` or `{0}`. A place nobody fills is CONTENT003, and so is a text that has other places in another language.
3. A key no file has is CONTENT003, wherever it stands: drawing, `must` line or code. In the code a key is the first argument of the calls in
   `[crunk] copy_calls = ["t", "gettext", "_"]`. The same key defined twice for one language is CONTENT004, because nobody can say which text is shown.
4. JSON (flat or nested), `.po` and YAML are read first; another format when a project has it. Without `copy` in the config texts stand in the drawing as they are, the
   rules on texts are off, and `crunk status` says so. `copy` takes one pattern or a list, for a repository with more than one program.
5. Which languages are photographed says CK2, rule 11.
6. A length limit, tone rules and a glossary as files go. Words to use and to avoid stand in the brief.

<a id="ck8"></a>

## CK8. "Not worked out yet" is one line on the thing

**Question.** crunk.md has project phases (`alpha`, `beta`, `live`) that switch rules on, and a status on every file (`draft`, `ready`, `changed`, `completed`) with a
digest. How does a half-done design pass a check?

**For phases.** An idea on the first day should not fail for a missing label. GOV.UK works in such phases.

**Against.** A phase switches off rules for everything at once, also for what is long finished, and somebody has to remember to move it.
A status is typed by hand and can be stamped again. Figma's own mark for "changed since ready" misses a changed token and an updated library.

**Decided:** neither. A page, a view, a part or a value of an axis may say `sorry = "why"`, the word the model has for the same thing. Everything without that line is judged.

**Exact rules**

1. `[unclear] sorry = "the bank has not told us how long to wait"` in a page file; `owner` and `until` may follow.
   `<template data-sorry="why">` on a part, `sorry = { more = "why" }` under an axis. The reason is one sentence, read by the same check as every other reason.
2. The line takes the thing out of every rule that judges it, and out of the shots. It does not work on something in use:
   built, used by something that is judged, or shown by an outcome that names a real test. That is DRAFT001, and the message says by what.
   An outcome that shows such a view says `verified_by sorry` too. Grimble reports this case, because it reads both files.
3. `crunk status` counts these things, the oldest first. A release is stopped only through rule 2: a view nobody can reach yet does no harm.
4. **Some rules cannot be switched off for a project,** because they stand for a WCAG criterion of level A or AA:
   A11Y001, A11Y101 to A11Y103, A11Y120 to A11Y140, A11Y142, CONTRAST001, CONTRAST002, LAYOUT005 to LAYOUT007 and SEO121.
   `[rules.ID] enabled = false` does not load for them and names the criterion. What was wrong before crunk came goes into the baseline, which only shrinks (FL22).
5. A single place can have an exception (D44): owner, reason and end. For a box it stands in the page file, for a part or a line of a style sheet in a comment of its file
   (`frob:accept`, [FL22](04-frob.md#fl22)).
   It is an Error when nothing needs it any more:

   ```toml
   [[declined.accept]]
   rule = "CONTRAST002"
   at = "buy"                              # one box; `on = "phone"` narrows it to one device
   owner = "mira"
   until = 2027-03-01
   because = "the colour comes from the payment company and changes with their new kit"
   ```
   `[[declined.exempt]]` has the same keys without `until`, for what is right as it is. Where a rule could not tell, `cause = "opaque-value"` stands in place of `rule` (D65).
6. `phase`, the profiles that go with it, `status`, `content_hash` and `handoff ready` go.

Eight readers met the line in the test, four with `sorry` and four with `unfinished`. All eight read it right, so the word the model already has stays the only one.
Writers left alone did not agree on any word (they wrote a status, `skip`, `unknown`, `draft`), and all four readers took `draft` for "a draft of the text".

<a id="ck9"></a>

## CK9. A rule may fail; taste asks

**Question.** Crunk plans about 300 rules, many against "slop": gradients, equal cards, stock words. May such a rule stop a release?

**For.** An agent repairs what is red and overlooks what is grey. Published lists of such signs exist, and most of them can be counted.

**Against.** Nobody can say who is right. Twenty professional designers who judged the same pages agreed only weakly (alpha 0.25, Peng and others, 2025 preprint);
the best model of 2024 picked the better of two pages as often as a coin (GPT-4V, 52%, Wu and others 2024).
Google switches off a review check when more than 10% of its reports help nobody (Sadowski and others 2018).

**Decided:** a check may fail only if its message can name one of three things: a public standard, a file of the project, or two files that disagree.
Everything else is a **question** that a reviewer answers with the picture in front of them. The program puts the facts beside the question.

From 297 planned and 157 built rules this leaves 13 questions; the full table is in [02-crunk-rules.md](02-crunk-rules.md). The first five are always asked:

| Question | What stands beside it |
|---|---|
| What do you see first, and is it what this step is about? | the step; how many filled buttons compete |
| Does every button say what happens, every heading what follows, and every message what to do now? | all of them as a list |
| Does what belongs together stand together, in the order people do it? | labels nearer to another field |
| Would you still understand it in grey? | the same picture without colour |
| Could this be the page of any other product? Where is what the brief calls its signature? | known defaults that were found: untouched accent colour, equal cards, stock words |

**The test.** Eight reviewers who knew nothing of the project looked at two sheets with seven of the questions:
the view above with its mistake repaired, and a payment page in which I had planted six faults (a loud advert first, `OK` as a button, labels under their fields, a choice
shown only by red and green, no trace of the brief, an invented rating with a countdown).

| | clean sheet, 4 reviewers | sheet with faults, 4 reviewers |
|---|---|---|
| `change` | 1 of 28 answers | 28 of 28 |
| `fine` | 20 | 0 |
| `cannot_tell` | 7 | 0 |
| planted faults that were named | - | five by all 4, the labels by 2 |
| control question right | 4 of 4 | 4 of 4 |

The one `change` on the clean sheet was right: the brief promises a torn edge, and my drawing has a dashed line.
The seven `cannot_tell` showed what a packet lacks if it holds only the pictures of one view, and rule 2 of CK10 follows from them. The faults were coarse;
how well fine ones are found is not known.

**Exact rules**

1. The families SLOP and CRAFT end. There is no level "advisory" and none "taste". What the program can only guess is a `hint` in `next`, as everywhere (AD-2).
2. A packet asks at most 8 questions: the five above and those whose condition is met. If more than three are, this order counts:
   `serious`, `otherwise`, `true`, `languages`, `numbers`, `dark`, `paper`. The packet names what it left out, and that comes first the next time.
   Where the program cannot see the condition the page file says it: `serious = ".."`, `has = ["chart", "drag"]`. `player` is about the game as a whole (CK14, rule 6).
3. An answer is `fine`, `change` or `cannot_tell`. A `change` names the view, the number of the box on the picture and why; it holds for that view only. Boxes carry numbers on the pictures.
4. `cannot_tell` names what is missing and has three ways out: the packet is made again with it (`--add basket.filled`, a view, a file or a number), the next reviewer on
   the list answers, or somebody opens the running page and answers there. Until then the answer is owed.
5. A question may become a rule when at least 90 of 100 answers were `change` for the same sign, over five projects. An answer names its sign:
   one that was printed beside the question, or `other`. The count is made in frob's own repository from answer files that projects hand in.
   No other way leads from taste to a rule. A reference gallery and a "sameness" measure are not built.
6. A number in a rule's message is measured on the project or names its source on the rule's page. Percentages from studies stand on the page, never in the message (META003).

<a id="ck10"></a>

## CK10. Who looks, and what is kept

**Question.** Who may say yes to a picture, when is it needed, and where does the yes stand? crunk.md has review rows in `crunk.lock`, `crunk ack`, `crunk review`,
`crunk approve`, gallery verdicts and a signed form.

**For a person only.** Models are poor judges of looks, as CK9 shows.

**Against.** The owner's ruling: the top approval is an independent, capable reviewer, who may be an agent. And a person who must look at 40 pictures for one colour stops looking.

**Decided:** any reviewer on the project's list who can see pictures and did not make this one. It is asked for only before a release (LOOK001), as the owner decided on
8 October. By then the change has landed and cannot carry a file any more, so a yes and a no are both kept as events in the ledger (FL21); without frob they are files.

```
$ frob approve page:basket.declined --review
packet .frob/packets/page-basket.declined/
  why asked     `color.warn` changed: 9 views show it. One answer counts for all nine
  pictures      before.png, now.png, side by side: phone and desktop, light, dark, more contrast
  facts         message: text colour #8a4b00 -> #7a3f00, contrast 6.8 -> 8.1. Nothing else changed
  brief         Calm. First what happened to the money, then what to do.
  around it     before: basket.paying.  after: basket.paying (other card), or the customer leaves
  questions     6. And one to show that you looked: which picture carries a small sign, and which sign?
  answer file   answers.toml
```

```toml
# answers.toml, filled in by the reviewer
sign  = "picture 3, a key"
first = "fine"
own   = { say = "change", view = "basket.declined", box = 5, sign = "other", because = "the brief says torn, this is a dashed line" }
```

```json
{"by":"vera", "decision":"approved", "packet":"2f91c0aa", "changed":"color.warn", "commit":"9f3c1e7", "system":"ubuntu-24.04 chromium-131",
 "about":[{"subject":"page:basket.declined", "fingerprint":"facts=b3:77e0..;phone-light=b3:1f..;phone-dark=b3:9c.."},
          {"subject":"page:basket.broken",   "fingerprint":".."}],
 "answers":{"first":"fine", "words":"fine", "together":"fine", "grey":"fine", "own":"fine", "serious":"fine"}}
```

The last one is what is kept, broken into lines here. It has the form that every answer has ([FL21](04-frob.md#fl21)), yes or no, and holds no picture.
A no also opens one repair ticket. Without frob it is a file, named by the digest of its content.

**Exact rules**

1. **Asked:** every built view whose picture or text differs from the last one somebody said yes to, or which lost a line in the page file (`must`, `serious`, `satisfies`).
   Nobody is asked when the pictures are equal, or when only the system changed and the facts are equal.
   A changed text in another language is shown as a list of old and new, with the picture where there is one. A yes to a *drawing* counts too:
   if the comparison with the build finds nothing (CK2), `frob sync` writes the new record itself and names the first yes in `carried`; without frob `crunk check --release`
   works it out each time. So an early yes costs nothing extra.
2. **The packet** holds more than the pictures of the view: the picture without colour; the views before and after it in the scenario, because whether one can go back is
   not to be seen on one picture; and for each number or claim in the text where it comes from (message file, or filled in by the program).
   Its new pictures come from a full test run on the system in `[crunk] shots_on`, never from the computer of whoever made the change. `frob test fetch` brings them along with
   the results, and `frob approve page:` calls it by itself. Without frob one names the folder with the downloaded shots: `crunk approve page:X --review --shots DIR`.
   Shots of another commit are refused.
3. **What changed is one packet and one answer:** a token, a font, a part, or a new page with all its views.
   The packet lists all views it touches and shows the three with the largest change. A view in which two such things changed has a packet of its own, and so has one whose own page
   file or text changed as well.
4. The control question asks for a small sign, one of twenty shapes, that the program puts into a corner of one picture.
   No text of the packet names it, so it keeps out reviewers that cannot see. A wrong answer refuses the file. The sign is not part of what is compared.
5. A no opens the repair ticket and holds up the release, and nothing else: what has landed stays. It holds for this picture and ends when the picture changes.
   Who disagrees writes why (`--reason ".."`) and asks again; the next reviewer reads the no first.
6. An answer to one question stays good as long as the picture in that place stays the same, so after a small change only the open questions come back.
7. Pictures never go into git (the owner's ruling of 2 October). What the reviewer saw can be made again from the commit.
8. **A project without frob has the same gate,** as the owner decided: `crunk check --release` asks LOOK001, and `crunk approve page:NAME.VIEW --review` and `crunk reject`
   write the same text as a file into `NAME.reviews/` (CK6), and `--release` reads it from the branch. In a repository with frob they name the `frob` command.
9. A project that takes up crunk writes its present views into the baseline (`baseline adopt`), each with the fingerprint of its pictures: `"page:basket.filled = b3:77e0"`.
   Each is asked when it changes for the first time: another picture is a new finding, and the line goes with the first yes (FL22).
10. `crunk ack`, `crunk review`, `--all-stale`, `require_signed`, `provenance`, gallery verdicts, HUMAN001 and HUMAN002 go.

<a id="ck11"></a>

## CK11. Real people who tried it count as evidence

**Question.** Somebody watched three customers use the page, or used it with a screen reader. Where does that go, and what is it worth?

**For leaving it out.** It is a document, and frob is not a research tool.

**Against.** It is the only evidence for "a customer understands what happened", and the model already has requirements of that kind with nothing to show for them.

**Decided:** one small file per session.

```toml
# design/observations/2026-12-19-basket.toml
kind     = "watched"                        # watched | screen_reader | playtest
scenario = "buy"
build    = "0.533.8"
people   = 3                                # a number. Never a name, an address or a recording
notes    = "b3:c41e.."                      # digest of the notes, which stay where they are
seen     = { scenario = "b3:9d02..", "basket.declined" = "b3:77e0.." }          # `grimble check --fix` writes the first, `crunk check --fix` the others
[[found]]
at     = "basket.declined#message"
what   = "Two of three looked for the reason in the bank's app first."
fixed  = "web/locales/en.json"              # or ticket = "01M..", or left = "why nothing is done"
```

**Exact rules**

1. A requirement or a goal about what a person understands or can do may name the file under `verified_by`.
   Its kind of evidence is `observed`, the sixth beside example, property, fault, static and measured.
   It counts for nothing else, and never as the second of `evidence 2 kinds`. Whoever wrote it cannot vouch for it: on a ticket it counts as attested only when a listed
   reviewer has said yes to `ticket:K` with this file in the packet, and when `build` holds the landing of that ticket ([FL29](04-frob.md#fl29)).
2. It is good as long as the scenario's text is the one that was watched. Then it falls back to "bound", with the reason "the scenario changed after the session".
   A view that changed does not end it; `crunk status` names it. `--fix` fills `seen` only in a file that the base does not have. In an old one it never changes a digest,
   or the session would renew itself.
3. Every `[[found]]` says what became of it. An open one with neither of the three keys is SPEC001.
4. Without a model `scenario` is free text and nothing falls back.
5. Files about heuristics, walkthroughs, personas and journeys go: a walkthrough is the reviewer's questions, the rest is CK12.

<a id="ck12"></a>

## CK12. What crunk does not store

Section 8 of crunk.md plans a file for every phase of the design cycle. Most of it exists already, in the model, where the tests read it. Two homes would drift, so these are not built:

| Planned | Where it stands |
|---|---|
| personas | `actor` in the model, one sentence in `[audience]` |
| the "job" of a page or person | `goal` in the model |
| journeys, flow files, prototypes | `scenario` in the model |
| sitemap, information architecture | the pages of the model (PLAN008, D32) |
| content model | `entity` and `contract` |
| goals, signals, metrics | a requirement with a `bound` and `monitored_by` |
| experiments | a flag with an owner and an end (D28, D44) |
| heuristics, cognitive walkthrough | the reviewer's questions (CK9) |
| comments on a design | a no with its reason (CK10) |
| "ready for development" | nobody marks it. A view that is drawn and has no `sorry` can be built. `crunk next` names it, and `ticket plan` reads it in the document that the programs hand each other ([small point 13](04-frob.md#small)) |

<a id="ck13"></a>

## CK13. Pictures, icons and fonts stand in one list

**Question.** Where does a file come from, may we use it, and was it made by a model?

**For the folder alone.** The files are there; a list is one more thing to keep.

**Against.** A licence cannot be read from a PNG. A credit that is owed and not shown is a legal fault nobody sees.

```toml
# design/assets.toml. One row per file or group of files
["web/img/torn-edge.svg"]
kind    = "illustration"                    # icon | illustration | photo | font | sound | video
licence = "own"
made_by = "model"                           # hand | model | bought
["web/fonts/*.woff2"]
kind    = "font"
family  = "Courier Prime"
licence = "OFL-1.1"
source  = "https://quoteunquoteapps.com/courierprime/"
["web/img/kettle.jpg"]
kind    = "photo"
licence = "CC-BY-4.0"
source  = "https://example.org/kettle"
credit  = "credits.all#kettle"              # where it is shown: PAGE.VIEW#BOX, as everywhere
```

**Exact rules**

1. A picture, icon, font or sound that ships (`[crunk] assets`) and that no row covers is ASSET006. A row that covers nothing is the same finding.
2. **A licence is a word of a list that ships with the program:** its SPDX name (`CC-BY-4.0`, `OFL-1.1`, `MIT`), and beside it whether it asks for a credit and whether it allows
   commercial use. Two words more are `own` and `bought`. Any other word is SPEC001 with the nearest one, so a slip hides no credit.
   A credit that is owed and shown nowhere is ASSET005. So is a licence that forbids commercial use, unless the row says `permission = "why this use is allowed"`, which needs a yes
   like an `exempt` (`accept:design/assets.toml::web/img/kettle.jpg:ASSET005`). What else a licence asks for, such as its text beside the font, is not checked, and the page
   of the rule says so.
   The row that names a file goes before one with a pattern; two patterns that fit the same file are SPEC001.
   A file that something names and that is not there is ASSET004; files the build makes are in `[crunk] built`.
3. A film with sound owes its words: a `<track kind="captions">` in the code, or in its row `captions = "in the picture"`. Without sound it says `captions = "no sound"`,
   or `muted` in the code. With none of these the answer is "cannot tell" (A11Y142), because no program hears whether somebody speaks.
4. Sizes, densities and formats are read from the files. The text of a picture stands where it is used: `alt` with its key in the drawing, the code or the message file, never here.
5. `design/fonts.toml` goes. A font that is not in the repository is measured with the bundled face of the same widths if there is one:
   Liberation Sans and Mono join Liberation Serif for Arial, Courier New and Times New Roman. Without one the fallback is used and every finding says so.
   What cannot be decided this way is owed: the shots decide once the view is built.
6. Icons in a drawing are `<img src="web/icons/bin.svg">`, or a part. There is no token type for them.

<a id="ck14"></a>

## CK14. Games use the files that exist, and only keys a rule reads

**Question.** The program can already read `design/game/hud/<id>.toml`, `input.toml` and `feedback.toml`, though no command uses them yet.
Open tickets add `design/hud/`, `design/feedback.toml` and a table `[game]` in `crunk.toml`, with more keys.

**Decided:** these files are the only home, the `[game]` tables move into them, and a key exists only if a rule or a reviewer reads it.

```toml
# design/game/hud/oxygen.toml
element = "oxygen"                          # its forms are drawn like a part: design/components/oxygen.html, data-when="level=low"
glance  = true                              # read in passing: its forms must differ without colour
# design/game/feedback.toml
[[events]]
event  = "hull_hit"
needed = true                               # the player must notice it
give   = ["sound", "touch"]                 # sight | sound | touch
toggle = "settings.vibration"
```

| Today | Then |
|---|---|
| `[[game.action]]`, `devices` | `input.toml`, same keys |
| `[game.subtitles]` | `[subtitles]` in `feedback.toml` |
| `[[game.profile]]`, `profile` in a HUD file | `[device.NAME]` in the brief, `device` in the HUD file |
| `glyph_height_pct` | measured from the font file |
| `colour_blind_modes` | an axis of the tokens |
| `coverage`, `ftue.toml`, `gx-a11y.toml` | the question `player` |
| `presentation`, `priority` | gone: nothing read them |

**Exact rules**

1. `glance = true`: two forms that give the same picture in grey are GX022 (WCAG 1.4.1). The game's test takes each form alone on a plain ground: `Snapshot("oxygen", level: "low")`.
2. `needed = true` asks for two of sight, sound and touch, and one that is not sight (FEEL001; Xbox accessibility guideline 103 names both).
   FEEL002 keeps the check on switches that exists today without an id. FEEL003 is cut: how fast feedback must come is a `within` on the step.
3. Whether text over two pictograms is readable, how sound is grouped and how subtitles break is the question for games (CK9).
   On a ground that moves, text needs a plate or an outline of its own (CONTRAST002).
4. A television, a hand-held and a PC are devices of the brief (CK6). Sizes in GX016 follow `seen_from`.
5. The marks for moving with a pad (`data-focus-*`, `data-nav-*`) and GX002 to GX005 stay. A shot carries them as `nav` and `first`.
6. The question `player` has a subject of its own, `game`. Its fingerprint covers `design/game/**` and the devices of the brief, so it comes back only when one of them has changed.

<a id="ck15"></a>

## CK15. Three commands for looking, and twelve fewer

**Question.** crunk.md plans `render`, `snapshot`, `gallery`, `review`, `critique` and `handoff`, all of which make or judge pictures.

**Decided:** two words, found by all four writers in the test: `show` and `diff`. Every command of today with what becomes of it stands in [08-commands.md](08-commands.md#crunk).

| Command | Does |
|---|---|
| `crunk show basket`, `crunk show basket.declined`, `crunk show button` | pictures and the table of facts, from the drawing or from the last shots. The role comes from the HTML, so no browser is needed for it |
| `crunk diff`, `crunk diff REF`, `--before DIR` | what this change does: tokens first, then pictures; drawing against build, or before against after |
| `crunk check`, `--fix`, `--only ID`, `--base REF`, `--release` | the rules |
| `crunk render FILE`, `FILE#VIEW` | for programs: one drawing in, the place of each box out, for every view on every device of the brief |
| `crunk approve`, `crunk reject` | only where frob is not used, with `--shots DIR` and `--add FILE` (CK10, rules 2 and 8) |
| `crunk export NAME`, `crunk tokens` | write one format to its path or to `--out`; print the values with their names. All exports at once: `crunk check --fix` |
| `tokens rename`, `import css`, `import dtcg`, `init` | as today |
| `explain`, `next`, `status`, `doctor`, `fmt`, `rule`, `baseline`, `serve`, `tutorial` | the words all three products share; `status --view law` prints the duties of the law (D60) |

These go or are not built: `new`, `edit --patch`, `tokens extract`, `snapshot`, `fix`, `gallery`, `query`, `review`, `ack`, `handoff`, `critique` and the group `design`.
An agent edits a text file as any other; a patch by address was a second way to do it.

**Exact rules**

1. `render` takes one row of the brief with `--device NAME`, or a screen of its own with `--size 390x844`, never both. Without a brief and without `--size` it is exit 2.
   Each axis stands at its first value; `--axis theme=dark` sets another. Devices without HTML are named as left out.
   A drawing that the built-in solver cannot place ends with exit 3 and says why; no browser is started.
2. `export NAME --out FILE` writes another file inside the project, `--out -` prints the document and nothing else. A format without a path and without `--out` is exit 2,
   with the line to add. An export is a generated file ([FL20](04-frob.md#fl20)): the run before the landing writes it, and builders leave it out.
   Where no run does that, one that is out of date is EXPORT001, and `check --fix` writes it.
3. `tokens --check` and `--target`, `export dtcg --from` and `import dtcg --out` go.

<a id="ck16"></a>

## CK16. A rule says what it needs; the rest is somebody else's

**Question.** Rules carry a tier from T0 to T4, and T3 means "a program runs". But crunk no longer starts programs.

**Decided:** one word that says it: `needs = files | layout | pixels | running | controls | person`. A rule may list two and runs with each as soon as it is there.

| `needs` | Runs | In |
|---|---|---|
| `files` | reads text | every check |
| `layout` | on a drawing: the built-in solver places the boxes, with real font widths. On a built page: the boxes of the last shots | every check |
| `pixels` | a browser draws the drawing | where one is installed, and in the full test run |
| `running` | reads the shots and the page's HTML from the project's tests | after the tests ran |
| `controls` | reads what `tryControls` wrote down: keyboard, mouse, movement (CK2, rule 12) | after the tests ran |
| `person` | a yes from a reviewer | before a release |

1. **Owed or Unresolved.** Owed: what the rule needs is not there yet (no shots, no browser, no yes). The check prints one line with the count
   and with the sentence "a release waits for them, a landing does not". It is no finding; a release needs zero. Unresolved:
   the rule ran, could not decide, and has to know. Only this counts in FL8.
   A rule about colour, space or type only counts such places ([D65](03-language.md#d65)).
   A rule that can never look at anything says so and is not clean ([D56](03-language.md#d56)). `--tier` goes.
   **A device without HTML** (`html = false` in the brief: a game, a program for the television) does not owe the rules that read HTML, what `tryControls` writes down, or the two
   measurements of rule 4. `crunk status` says so once, and GX002 to GX005 judge the way through a view instead. The line states a fact and is no switch:
   HTML in a shot of such a device, or none in the shot of another one, is SPEC001.
2. What a `running` rule finds after the landing is one repair ticket, as in CK2, rule 16.
3. A rule about a whole page (one `main`, one title) reads the page's HTML from the shots. In the source it reports only what is certain in one file.
4. Two measurements need no picture: the page at 320 px, and with the wide letter spacing of WCAG 1.4.12. The helper takes both for LAYOUT006 and LAYOUT007.
5. **One runner.** Rules about code and files are run by the one runner of D56. Where grimble checks the repository it runs them;
   where it does not, crunk starts the same runner with the pack `web`. Never both. `web` needs no table, it is on wherever crunk is set up ([D57](03-language.md#d57)).
6. **Not crunk's:** dependencies, licences of packages and the supply chain (`grimble vet`), security headers and cookies (grimble, pack `websec`), law (the shared table in
   the law section of [03-language.md](03-language.md)). The planned packs `supply`, tier T5 and `--net` are not built, and neither are DEP001 to DEP003, THIRD001 and CARBON001.
7. **Data that ages** (which browser knows what, what a shop asks for) ships in the program with a date. That it is old never fails a user's check.
   When it is older than its limit the finding says "as of March 2026", and the slow lane of frob's own repository opens a repair ticket.
   No test depends on the date, and nobody refreshes it at run time.
   One thing goes by the calendar: a duty begins on the day that its law names ([D60](03-language.md#d60)). Until then it is listed with the days left.
8. The solver stays as adopted in D113, with the test that compares it with a browser. Saved layout results in git go: the solver gives them again from any commit.
   Comparing pictures needs a reader for PNG; that dependency is allowed.

---

## What this changes in decisions that exist

| Decision | Change |
|---|---|
| D108, D109, D111, D116 | stay. In D109 the tables `[palette]` and `[scales]` are no longer a view: they go |
| D110 (file kinds) | new table: `design/brief.toml`, `pages/`, `drawings/`, `components/NAME.html` (both only for what is not built yet), `tokens/`, `assets.toml`, `observations/`, `game/` |
| D112 (tiers) | the five levels stay in substance and get names (CK16) |
| D113 (layout) | stays without saved layout results; the solver learns `@media` with a width |
| D114 (commands) | the list of CK15 |
| the rules for Tailwind (TW001 to TW005) | stay, but read the files themselves. The node helper, its CI job and both variables for it go (CK5, rule 8) |
| D115 (families) | SLOP, CRAFT, HUMAN, UX, VIS and GALLERY end. New are ASSET, DRAFT, FEEL, LINK, LOOK, MAIL and VIEW, and from page 03 LAW, CONSENT and TRUST |
| D117 (design cycle) | release-only stays. The files of section 8 and the rows in `crunk.lock` go |
| D12 (kinds of evidence) | a sixth kind, `observed` (CK11) |
| crunk.md | sections 2, 4, 4.1, 5, 6, 8 and 9 are rewritten from this page. Section 7 (games) keeps its marks |
| config-consolidation.md 4.6 | `crunk.design.toml` goes (CK6). The rest stays: one config file, and crunk has its table in it |
| independent-approval.md 5.2, 7, 12.2 | the review kinds of section 7 become one class, `picture`; none of them needs a person. A walk with a screen reader is an observation (CK11), a legal text is `law:ID@LANG` (page 03). The limit of five approvals in a row goes. A no is stored like a yes |
| verb-cohesion.md 8.1, 8.2, 8.4 | `show` and `diff` join the list for crunk, `snapshot` leaves it |

**Order of building.** A file kind or a rule goes in the change that brings what takes its place, never before:
CK5, CK7, CK6, CK4, CK2, CK3, CK16, CK1, CK9, CK10, then the others. Nobody uses crunk yet, so nothing is converted for users;
the change that brings a form converts the files of this repository with it.

## What could go wrong

| Risk | Sign | Then |
|---|---|---|
| The comparison finds only what nobody cares about | fewer than 20 of the first 100 differences end in changed code | drop LOOK002, keep `must` |
| Views are drawn and never built | VIEW001 is quiet, `crunk status` shows drawings older than 60 days | delete them or plan them; `next` lists them |
| Reviewers say yes to everything | the control question is right, and no `change` in 50 packets | plant a fault in a packet, as in the test above |
| Six pictures per view are too many | the full test run gets minutes longer | take shots only of views whose inputs changed |
| Reading a part's look from the running code gives poor HTML | the captured form and the running part differ in the first ten parts | keep the drawn file and compare only (CK2) |
| The solver and the browser differ | the parity test | the browser is right; the finding says which one drew it |

## Looked at and left alone

- Plain HTML as the form of a drawing, tokens only and no script (SCENE001). Nobody gave a reason to change it.
- Figma as a neighbour: import and export of values stay. Figma cannot be the source, because a file there changes without a commit.
- A canvas in the browser for people who like to drag boxes. It would need a second format.
- Letting the code be the only drawing from the first day. It is the cheapest way for one agent that builds at once, and CK2 allows it:
  build it, call `snapshot`, never draw. The view has its one source of pictures.
