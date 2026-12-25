+++
id = "01MAPT95CPPV3CPN1T5R88V2B3"
title = "An approval file is named by its content; the old rows and the files nobody can read go"
type = "story"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-25T14:39:34Z"
updated = "2026-12-25T14:39:34Z"
idempotency_key = "open-2026-12-F42"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ack/**", "crates/gob-review/**", "crates/gob-lock/**", "frob.reviews/**", "frob.lock"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "The 47 files that a row names get their subject, their fingerprint and their new name; the check has the same findings before and after"
bound = false

[[acceptance]]
text = "The other 51 files do not say what they approve; they go, and the ticket lists them"
bound = false

[[acceptance]]
text = "`frob.lock` holds no row of an approval any more"
bound = false

[[acceptance]]
text = "A file whose name is not the digest of its content is refused"
bound = false
+++

Today `frob.reviews/` holds 98 files with running numbers, and `frob.lock` has a row for each approval. After this change a yes is one file whose name is the digest of its content, and no row stands beside it. Two tickets never write the same file.

Decided in FL21 (docs/design/shared/open-points-2026-12/04-frob.md#fl21). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F42.

no-story: the story behind it is the decision page; this ticket builds one part of it.
