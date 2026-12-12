# Why it exists: cards for frob, grimble and crunk

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Explanation (Diataxis: why). Each product has a page of collapsible cards. A card
answers one question: what does this feature catch, and what happens in real
projects when nothing catches it.

| Product | Page | What the cards cover |
|---|---|---|
| frob | [frob.md](frob.md) | tickets, leases, planning, check and trust, evidence, baselines, land, releases, health, agents |
| grimble | [grimble.md](grimble.md) | the design language and what each rule family catches |
| crunk | [crunk.md](crunk.md) | the design-system, contrast and accessibility checks |

## How to read a card

Click a card's title to open it. Every card has the same parts, in this order.

1. **What it does** or **what it catches**, in one or two lines.
2. **Why it matters**, in plain words.
3. **A story.** Either a public incident or postmortem with a link to the page
   that was read, or a commit from this repository's own git history, given as
   its hash, date and subject. A card may have both, one, or neither.
4. **Covers**: the commands and rule ids, linked to the
   [reference](../reference/cli/frob.md) pages.

## How the stories are chosen

- A public story is used only when its source was fetched and read, and only
  the facts that source states are repeated. Where a source is disputed or
  unclear, the card says so or leaves the detail out.
- A repository story is a commit that exists in this repository's history. The
  hash and subject are quoted exactly; the commit body is paraphrased only where
  the card says it is.
- If no verified story exists, the card says "none verified" instead of making
  one up.
- Stories describe systems and processes. They do not assign blame to people.

To check a repository story yourself, run `git show <hash>`.
