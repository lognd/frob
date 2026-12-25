+++
id = "01MAPT9EQ6R1VB9J7P3KDXNHWV"
title = "crunk reads the theme of Tailwind as text and starts no node"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:43Z"
updated = "2026-12-25T14:39:43Z"
idempotency_key = "open-2026-12-C31"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-tailwind/**", "crates/crunk-ingest/src/tailwind/**", "crates/crunk-check/src/tailwind.rs", "crates/crunk-spec/**", "crates/crunk-rules/**", ".github/workflows/ci.yml", "crates/gob-dev/changes.toml"]

[[links]]
kind = "blocked-by"
target = "01MAPT8VRJ39X8BVMVRYEFSNYC"

[[acceptance]]
text = "Version 4 is a sheet that imports `tailwindcss` or has an `@theme`, version 3 a `tailwind.config.{js,cjs,mjs,ts}`; the nearest one at or above a file counts, and imports of files in the repository are followed"
bound = false

[[acceptance]]
text = "TW001, TW004 and TW005 fire as in 02-crunk-rules.md without an install; what a theme computes, a plugin or a preset is one `opaque-value` for the whole theme"
bound = false

[[acceptance]]
text = "One test per version compares the table with a file that was written once from a real install, with its version"
bound = false

[[acceptance]]
text = "BP001 to BP003 take the widths of the theme when no token of the kind `breakpoint` exists; BP002 asks only for the families that `[rules.BP002] base_required` lists"
bound = false

[[acceptance]]
text = "TW006 is no rule any more: a theme that gives `4` another size is the project's own scale"
bound = false

[[acceptance]]
text = '`node/helper.mjs`, `engine = "node"`, `--trust-node-tailwind`, `CRUNK_TRUST_NODE_TAILWIND`, `CRUNK_REQUIRE_NODE`, the job `crunk-node` and the class `node` in `crates/gob-dev/changes.toml` are gone'
bound = false
+++

The owner ruled that no code of a repository runs for this check. What a class means is seen in its text, in the table of Tailwind's own values and in the keys that the theme names. The engine that starts node goes, and with it the first security hole of 75G7HWS for good.

Rules: TW001 TW003 TW004 TW005 BP002.

Decided in CK5 (docs/design/shared/open-points-2026-12/01-crunk.md#ck5). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C31.

no-story: the story behind it is the decision page; this ticket builds one part of it.
