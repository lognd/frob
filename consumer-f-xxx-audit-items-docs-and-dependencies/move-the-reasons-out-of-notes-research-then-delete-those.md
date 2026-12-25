+++
id = "01MANM4W25PV20VG55SKK687GA"
title = "Move the reasons out of notes/research, then delete those pages"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:07Z"
updated = "2026-12-25T03:33:07Z"
idempotency_key = "pages-2026-12-PN06"
labels = ["no-story"]
scope = ["docs/contributing/agents.md", "docs/design/crunk/crunk.md", "docs/design/frob/tickets.md", "docs/design/grimble/grmb-spec.md", "docs/design/grimble/rule-families-ci.md", "docs/design/grimble/rule-families-coh.md", "docs/design/grimble/rule-families-neat.md", "docs/design/grimble/rule-families.md", "docs/design/shared/architecture.md", "docs/design/shared/build-test-ci.md", "docs/design/shared/charter.md", "docs/design/shared/code-model.md", "docs/design/shared/documentation.md", "docs/design/shared/grl-spec.md", "docs/design/shared/grl-v2/02-prior-art.md", "docs/design/shared/packs-and-plugins.md", "docs/design/shared/rules.md", "docs/design/shared/universal-model.md", "notes/README.md", "notes/research/calculi.md", "notes/research/cicd-survey.md", "notes/research/crunk-design-2026-10-08.md", "notes/research/docgen-survey.md", "notes/research/docs-survey.md", "notes/research/grmb-corpus/README.md", "notes/research/grmb-evidence/cycles.md", "notes/research/grmb-r1-synthesis.md", "notes/research/jira.md", "notes/research/lint-catalogue-2026-10-08.md", "notes/research/lint-reuse-research-2026-10-08.md", "notes/research/neatness.md", "notes/research/paradigms.md", "notes/research/reading-list.md", "notes/research/rule-languages.md", "notes/research/rust-ecosystem.md", "notes/research/text-shaping-spike.md", "notes/research/u-testing-audit.md", "notes/review/formal-review-2026-10-08.md", "notes/review/grimble-review.md"]

[[links]]
kind = "blocked-by"
target = "01MANM4TY3BVTGP0YKYYD5R45T"

[[acceptance]]
text = "Every listed line has its reason in place or is gone"
bound = false

[[acceptance]]
text = "The listed pages are gone, no others, and the ticket names the last commit that had them"
bound = false

[[acceptance]]
text = "DOC002 and DOC006 report nothing new"
bound = false

[[acceptance]]
text = "The five tickets that notes/research/lint-reuse-research-2026-10-08.md 6.5 suggests are filed or rejected with a reason"
bound = false
+++

The owner agreed on 24 December 2026 (question 1). `pages.move_reason_first.PN06` lists for each page the lines that point at it. For each line: write the reason where the line stands, in a sentence or two, or drop the pointer when it carries none. Then delete the page. After PN05, because both change ten of the same pages. notes/research/grmb-evidence/evidence.md is not in the list: it goes with the decision register that cites it (Z5Q6808). Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG2).

Plan: docs/design/shared/pages-2026-12/README.md, key PN06. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
