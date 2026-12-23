+++
id = "01M9NGW7YYFWJAC9AJF6F4HC02"
title = "docs: quickstart gives wrong reasons for AFFECT001 and COV004 advisories and omits cargo-llvm-cov prerequisite"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01M67VDQ8WGS0SYG4J4NFXNQJE"
reporter = "lognd"
created = "2026-12-12T16:20:17Z"
updated = "2026-12-23T03:46:56Z"
+++

quickstart.md lines 182-186 attribute AFFECT001 and COV004 to 'no language adapter'. Reproduced: AFFECT001 concerns opaque text files (Cargo.lock, created by the quickstart's own cargo generate-lockfile); COV004 says 'rust coverage not run: cargo-llvm-cov is not installed'. cargo-llvm-cov is not listed as a prerequisite.
