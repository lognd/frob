+++
id = "01MAPT8XN4CAJAX1T5XYAM0YXR"
title = "crunk: one brief, and `[crunk]` in the host config"
type = "story"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:26Z"
updated = "2026-12-25T14:39:26Z"
idempotency_key = "open-2026-12-C04"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-spec/**", "crates/crunk/src/init/**", "crates/gob-config/**", "docs/reference/config/crunk.md"]

[[links]]
kind = "blocked-by"
target = "01MAPT8VRJ39X8BVMVRYEFSNYC"

[[acceptance]]
text = 'Every row of the table "Today / Then" is done, and an old key is refused with its new place'
bound = false

[[acceptance]]
text = "Crunk runs when `[crunk]` is there or one of the files or folders that CK6 rule 6 names; without a brief that is SPEC001"
bound = false

[[acceptance]]
text = "`crunk init` writes the brief with one question per section and an empty `[crunk]`, and no colour, font or preset; an empty section counts as `sorry`"
bound = false

[[acceptance]]
text = "A list of words without a language belongs to the source language; another language without a list is named in `next`"
bound = false

[[acceptance]]
text = "A device with `medium`, `seen_from`, `safe`, `client` or `max_kb` loads; the defaults of CK6 hold"
bound = false

[[acceptance]]
text = "What a rule reads from the brief and from `[crunk]` has a direction like every setting (FL19): a device that goes, `html = false`, a word that leaves `[never]` or `[words]`, a pair that leaves `[pairs]` need a yes for `config:NAME`"
bound = false

[[acceptance]]
text = "LAYER001 looks for `Key`s of the kind `layer` in `design/tokens/`, ORG002 has `knob class_case`, and their tables `[[layers]]` and `[org]` are gone"
bound = false

[[acceptance]]
text = "`sorry` in the brief and in page files takes `because`, `owner` and `until`, no `ticket`"
bound = false
+++

`design/brief.toml` holds audience, feel, signature, never, words, pairs and devices. The settings of the program stand in `[crunk]` of the one config file (`frob.toml`, else `grimble.toml`, else `crunk.toml`), with `[market]`, `[rules.ID]` and the reviewers beside it. The table "Today / Then" of CK6 says where every key of today goes; `crunk.design.toml` and `phase` go.

Words: brief, audience, feel, signature, never, device.

Rules: SPEC001 CONTENT005 CONTENT006.

Takes away: `crunk init` `--css-root` `--force` `--preset`.

Decided in CK6, CK8 (docs/design/shared/open-points-2026-12/01-crunk.md#ck6, #ck8). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C04.

no-story: the story behind it is the decision page; this ticket builds one part of it.
