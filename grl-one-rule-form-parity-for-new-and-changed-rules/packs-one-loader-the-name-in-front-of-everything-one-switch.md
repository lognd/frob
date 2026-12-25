+++
id = "01MAPTA4MWR4FGHJ2TD5D7YEEB"
title = "Packs: one loader, the name in front of everything, one switch, one pin"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:40:06Z"
updated = "2026-12-25T14:40:06Z"
idempotency_key = "open-2026-12-L14"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-packs/**", "crates/grimble-check/src/packs.rs", "crates/grimble-check/src/pack_pass.rs", "crates/grimble-capabilities/**", "crates/gob-lock/**", "crates/gob-config/**", "crates/grimble-model/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8TCW49DWSYCBN0P75YPW"

[[links]]
kind = "blocked-by"
target = "01MAPT9ANGDGS7GXNDSB9QNN5K"

[[acceptance]]
text = "Outside its folder a name is written in full, `acme::TXN001`, `acme::ledger.post`; one function looks up every name of an effect, and every check on a bare effect also runs on a full one"
bound = false

[[acceptance]]
text = "Anything but rules, `let`s, effects, rows that find more, rows of open classes and duties is PACK005; a name twice, or a family that the program owns, is PACK004"
bound = false

[[acceptance]]
text = "A pack from outside needs a yes for `pack:NAME` when it comes and with every update, and the question shows its new and changed rows"
bound = false

[[acceptance]]
text = "A pack that is on and does not run, or a folder without a table, is PACK006, once, with the reason; a pack with code is PACK006 until the first one needs it"
bound = false

[[acceptance]]
text = "`paths` narrows what is judged and not what is seen; an entry that matches no file is an Error"
bound = false

[[acceptance]]
text = "A folder that differs from its pin is PACK001; the digest is the same with CRLF and LF"
bound = false

[[acceptance]]
text = "The item `pack` of the model is refused and names the config table"
bound = false

[[acceptance]]
text = "`grimble.packs.lock` is deleted; its pins stand in `frob.lock`"
bound = false

[[acceptance]]
text = """As a key in TOML the name of a pack's rule is quoted, `[rules."acme::TXN001"]`; without quotes the message prints the line"""
bound = false

[[acceptance]]
text = 'A rule that ships switched off stands in `pack.toml` as `off = { ID = "why" }`; `rule list` shows the reason and `[rules.ID] enabled = true` switches it on'
bound = false
+++

`packs/NAME/` with `pack.toml`, `atoms.toml`, `rules/`, `lib/`. `[packs.NAME]` switches it on, `[pack.NAME]` in `frob.lock` pins it. The second loader, the single-file form, and the keys and codes D57 lists as gone go in the same change.

Words: from, paths.

Rules: PACK001 PACK004 PACK005 PACK006.

Takes away: `[packs] enabled, external, lock`.

Decided in D57 (docs/design/shared/open-points-2026-12/03-language.md#d57). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L14.

no-story: the story behind it is the decision page; this ticket builds one part of it.
