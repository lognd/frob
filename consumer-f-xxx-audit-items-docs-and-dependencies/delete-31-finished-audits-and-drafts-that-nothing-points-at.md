+++
id = "01MANM4SV87QQZW0BZKPCD35WG"
title = "Delete 31 finished audits and drafts that nothing points at"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:05Z"
updated = "2026-12-25T03:33:05Z"
idempotency_key = "pages-2026-12-PN04"
labels = ["no-story"]
scope = ["docs/audits/binding-duplication.md", "docs/audits/completeness-2026-12.md", "docs/audits/correctness-2026-12.md", "docs/audits/crunk-pilot-2026-12.md", "docs/audits/crunk-pilot-2026-12b.md", "docs/audits/crunk-pilot-2026-12i.md", "docs/audits/crunk-pilots-2026-12g.md", "docs/audits/docs-2026-12g.md", "docs/audits/docs-accuracy-2026-12h.md", "docs/audits/docs-completeness-2026-12m.md", "docs/audits/docs-pilot-2026-12.md", "docs/audits/grimble-effectiveness-2026-12g.md", "docs/audits/grimble-pilot-2026-12.md", "docs/audits/grimble-pilot-2026-12b.md", "docs/audits/grimble-pilot-2026-12c.md", "docs/audits/grimble-redteam-2026-12f.md", "docs/audits/grimble-redteam-2026-12g.md", "docs/audits/grimble-redteam-2026-12h.md", "docs/audits/grimble-redteam-2026-12j.md", "docs/audits/perf-correctness-2026-12k.md", "docs/audits/performance-2026-12.md", "docs/audits/refactoring-2026-12.md", "docs/audits/security-2026-12.md", "docs/audits/security-2026-12b.md", "docs/audits/security-2026-12c.md", "docs/audits/security-2026-12g.md", "docs/audits/security-2026-12l.md", "docs/design/grimble/model-caps-review.md", "docs/design/grimble/salvage/boundaries.primary-draft.md", "docs/design/grimble/salvage/debt-forms.primary-draft.md", "notes/v1/gap/README.md", "CHANGELOG-v1.md", "CHANGELOG.md", "README.md", "docs/contributing/changelog-fragments.md"]

[[links]]
kind = "blocked-by"
target = "01MANM4QMKTSESMQNRHGB57GZF"

[[acceptance]]
text = 'Each of the 61 observations has a ticket, or the word "rejected" with a reason in this ticket'
bound = false

[[acceptance]]
text = "The 31 files are gone, and the ticket names the last commit that had them"
bound = false

[[acceptance]]
text = "CHANGELOG-v1.md is gone, and README.md, CHANGELOG.md and docs/contributing/changelog-fragments.md link to the tag"
bound = false

[[acceptance]]
text = "DOC002 and DOC006 report nothing new"
bound = false
+++

The owner agreed on 24 December 2026 (questions 1 and 2). The files of `pages.delete_now`: 27 audits, two drafts under grimble/salvage, one review packet, one index of the old notes. No page that stays points at them. Eleven of them end with 61 small observations that were never filed (`pages.never_filed` counts them by page; some are defects, some only notes): judge each line before its page goes, as WORK031 will ask of every page later. CHANGELOG-v1.md (337,000 words) goes as well: apart from its note at the top it is the CHANGELOG.md of the tag v0.531.0. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG2).

Plan: docs/design/shared/pages-2026-12/README.md, key PN04. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
