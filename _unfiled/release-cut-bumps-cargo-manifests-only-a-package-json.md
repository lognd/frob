+++
id = "01M9G9VW81K6XDEQ0FRV954MPJ"
title = "release cut bumps Cargo manifests only: a package.json version in a TypeScript+Rust monorepo is neither bumped nor reported as skipped"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-10T15:41:32Z"
updated = "2026-12-15T15:39:05Z"
labels = ["no-criteria"]
+++

release bump and cut also set package.json version (root and workspace members), member pins and package-lock.json versions. Files: crates/frob-release/src/bump_js.rs.
