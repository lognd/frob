+++
id = "01M9PY4HN4ZR3XNS7K08P8497P"
title = "Lowercase-hex encoder copied into frob update, crunk-gallery, gob-packs and the update tests; no shared helper in gob-text"
type = "chore"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-13T05:31:15Z"
updated = "2026-12-15T15:37:44Z"
labels = ["no-criteria"]
+++

Identical 'bytes.iter().fold(String::new(), |s,b| write!(s, "{b:02x}"))' encoders: crates/frob/src/update/install.rs:243 hex, crates/frob/src/update/tests.rs:77 hex (test copy of the same), crates/crunk-gallery/src/render/mod.rs:348 hex, crates/gob-packs/src/digest/mod.rs:55 to_hex. Further hex fns: crunk-check/src/review.rs:166 (blake3 prefix), gob-trust key.rs hex_val (decoder), plus per-type to_hex in gob-ir and gob-trust that go through blake3. No workspace hex dependency exists, so every crate grows its own.
Fix: one pub fn hex_lower(&[u8]) -> String (and the matching decoder from gob-trust key.rs) in gob-text or gob-fs, and delete the copies; the update tests should call the production helper rather than their own copy.
