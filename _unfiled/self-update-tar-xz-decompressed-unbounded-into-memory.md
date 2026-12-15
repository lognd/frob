+++
id = "01M9R5FKTHNX77TJ5K0SYCN078"
title = "self-update: tar.xz decompressed unbounded into memory; checksum from same origin as asset"
type = "security"
category = "done"
outcome = "fixed"
priority = "low"
points = 3
reporter = "lognd"
created = "2026-12-13T16:58:52Z"
updated = "2026-12-15T15:36:06Z"
labels = ["no-criteria"]
+++

crates/frob/src/update/install.rs extract(): lzma_rs::xz_decompress inflates the whole archive into an unbounded Vec; only the entry read is capped by MAX_BINARY, so a malicious release asset is a decompression bomb (memory exhaustion). Also the sha256 comes from the same origin as the archive (integrity only, no signature), so a compromised release origin can serve both. Fix idea: cap decompressed size via a limited writer; add signature or pinned-key verification.
