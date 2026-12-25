+++
id = "01MAPT9HZX2CSKW2P6XJ05P4X4"
title = "Looks stand in `frob.acks` until they have landed; `frob.lock` keeps the pins of packs"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-25T14:39:46Z"
updated = "2026-12-25T14:39:46Z"
idempotency_key = "open-2026-12-F17"
labels = ["no-story", "design:open-points-2026-12", "creates:frob.acks"]
scope = ["crates/frob-ack/**", "crates/gob-lock/**", "frob.lock", ".gitattributes", "frob.acks"]

[[links]]
kind = "blocked-by"
target = "01MAPT96VKWFTN754M6AVBJXE0"

[[acceptance]]
text = "After the change `frob.lock` holds the pins of packs and nothing else; the 595 rows are gone and nothing new is asked"
bound = false

[[acceptance]]
text = "A look is one JSON line in `frob.acks` with item, section, state and `because`; it says nothing any more once its state stands on the base, and the next look takes it out"
bound = false

[[acceptance]]
text = "`merge=union` on `frob.acks` loses no line when two tickets add one each; `frob.lock` merges normally"
bound = false

[[acceptance]]
text = "A link comes only from the source (`documented_by`, `frob:doc`) or from a `name:` link on a page, never from `ack`"
bound = false

[[acceptance]]
text = "DRIFT003, DRIFT005, DRIFT007, DRIFT008, AFFECT001 and EXC005 are gone with their pages"
bound = false

[[acceptance]]
text = "Without a readable base everything is new and the run is Unresolved; the full run asks for no looks"
bound = false

[[acceptance]]
text = "A change in section 3.2 of a page counts for a link to section 3, one in 3.3 does not count for a link to 3.2"
bound = false
+++

DRIFT001 needs no stored row: the item differs from the base, its section does not, and no line in `frob.acks` has the new state. The 595 rows of today go.

Words: ack, frob.acks.

Rules: DRIFT001.

Takes away: `frob ack` `--all` `--base-ref` `--class` `--revoke` `--ticket` `--until`, `grimble ack` `--all` `--rename`, `[drift.doc_code] error_after, severity, tier, warn_after`, `[drift.doc_doc] error_after, severity, tier, warn_after`, `[drift.tutorial] error_after, severity, tier, warn_after`.

Decided in FL21 (docs/design/shared/open-points-2026-12/04-frob.md#fl21). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F17.

no-story: the story behind it is the decision page; this ticket builds one part of it.
