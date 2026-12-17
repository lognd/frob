+++
id = "01M9NBRDEYXVA87G9GE74XJ7BZ"
title = "One blake3 hex/tagged digest helper replaces 12 one-line copies"
type = "chore"
category = "done"
outcome = "duplicate"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T14:50:47Z"
updated = "2026-12-17T19:12:20Z"
persona = "maintainer"
capability = "fix a digest helper once for every product"
outcome_text = "Every content/blob digest in frob, grimble and crunk comes from one gob helper"

[[links]]
kind = "duplicates"
target = "01M9XB2AZY8SREH8Y1ZTQ753BS"

[[acceptance]]
text = "Given the workspace When grep for blake3::hash(..).to_hex().to_string() in crates/*/src Then only the shared helper matches"
bound = false

[[acceptance]]
text = "Given each migrated caller When its existing tests run Then digests are byte-identical to before"
bound = false
+++

Copies of blake3::hash(b).to_hex().to_string(): frob-ledger reindex.rs:81 blob_id; frob-mirror mapfile.rs:106 content_hash, journal.rs:74 value_digest, projection.rs:433; frob-evidence record.rs:277 digest_hex; frob agent/digest.rs:29 address and agent/engine.rs:136 hash, accept_review_cmd.rs:202; frob-check sibling/spawn.rs:152; frob-release changelog.rs:199. Tagged blake3:+hex copies: gob-config compute.rs:112 blake3_tagged (the only shared one), gob-check config.rs:361, gob-packs lock/semantic.rs:13 and :67, frob-check packs.rs:52. Hex-of-bytes copies: crunk-gallery render/mod.rs:348 hex, crunk-check review.rs:166 (32-char prefix), gob-packs digest/mod.rs:55 to_hex, frob-ack eval.rs:74. Proposed home: gob-text (or gob-fs) digest module: hex(bytes), tagged(bytes), hex_prefix(bytes,n), to_hex(&[u8;32]); gob-config re-exports blake3_tagged. Risk low: pure functions, identical output.
