+++
id = "01MANM4X9Z82J0F8AG3Q0NMM9H"
title = "Move the reasons out of the finished reviews under docs/, then delete those pages"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:08Z"
updated = "2026-12-25T03:33:08Z"
idempotency_key = "pages-2026-12-PN07"
labels = ["no-story"]
scope = ["docs/audits/code-pattern-taxonomy-2026-12.md", "docs/audits/frob-pilot-2026-12.md", "docs/audits/frob-pilots-2026-12g.md", "docs/audits/reuse-duplication-2026-12e.md", "docs/audits/rules-gate-decision-2026-12.md", "docs/audits/rules-gate-pass2-2026-12.md", "docs/audits/rules-gate-pass3-2026-12.md", "docs/design/README.md", "docs/design/crunk/research/run1-ai-slop-and-designers.md", "docs/design/crunk/research/run2-process-motion-i18n-trust.md", "docs/design/crunk/research/run3-gaps-and-structure.md", "docs/design/crunk/research/tickets.md", "docs/design/grimble/LANGUAGE.md", "docs/design/grimble/README.md", "docs/design/grimble/SOURCE-OF-TRUTH-CHECKLIST.md", "docs/design/grimble/boundaries.md", "docs/design/grimble/capability-narrowing-audit.md", "docs/design/grimble/debt-forms.md", "docs/design/grimble/design-guarantees.md", "docs/design/grimble/evidence-foundations.md", "docs/design/grimble/flows-v2.md", "docs/design/grimble/independent-approval.md", "docs/design/grimble/language-audit.md", "docs/design/grimble/link-staleness-opinion.md", "docs/design/grimble/links.md", "docs/design/grimble/pilot-*.md", "docs/design/grimble/reserved-words.md", "docs/design/grimble/unknown-callee.md", "docs/design/grimble/work-truth.md"]

[[links]]
kind = "blocked-by"
target = "01MANM4QMKTSESMQNRHGB57GZF"

[[acceptance]]
text = "Every listed line has its reason in place or is gone"
bound = false

[[acceptance]]
text = "The listed pages are gone, no others, and the ticket names the last commit that had them"
bound = false

[[acceptance]]
text = "DOC002 and DOC006 report nothing new"
bound = false
+++

The owner agreed on 24 December 2026 (question 1). `pages.move_reason_first.PN07` lists for each page the lines that point at it. For each line: write the reason where the line stands, in a sentence or two, or drop the pointer when it carries none. Then delete the page. Most lines are in LANGUAGE.md: 11 of them name language-audit.md as the source of a ruling. Shares no file with PN05 and PN06. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG2).

Plan: docs/design/shared/pages-2026-12/README.md, key PN07. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
