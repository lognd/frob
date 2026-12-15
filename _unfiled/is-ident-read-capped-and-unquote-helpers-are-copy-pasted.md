+++
id = "01M9Q0TYNE734EWXSC0TKS0WXC"
title = "is_ident, read_capped and unquote helpers are copy-pasted across crates with divergent definitions"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T06:18:26Z"
updated = "2026-12-15T15:36:12Z"
labels = ["no-criteria"]

[[acceptance]]
text = "One bounded-read helper in gob-fs and one named identifier-char predicate per lexical class are used by every crate; no local copies remain"
bound = false
+++

is_ident is defined 9 times (crunk-check ugui.rs, crunk rewrite.rs and extract.rs, crunk-scene rules.rs, crunk-layout style/map.rs, crunk-rules craft.rs, gob-symbols field_writes.rs, gob-ir symref.rs, gob-dev new_rule.rs) with differing character sets (some accept '-', some not, some take u8, some &str). read_capped is defined 5 times (frob agent_hook_cmd.rs, frob-evidence store.rs, gob-fs ensure.rs, crunk-gallery render/mod.rs, crunk-check review.rs) though gob-fs exists for bounded reads. unquote is defined 7 times (crunk-ingest, crunk-rules, crunk-spec, gob-check, gob-frameworks, gob-languages, grimble-lints). Related existing ticket P8497P covers only the hex encoder. Unify on gob-fs / gob-text helpers with explicit variants (css ident vs rust ident).
