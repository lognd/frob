+++
id = "01M9GMGZXZ2RCHH7GRD3MRY2BJ"
title = "grimble vet reads only Cargo.lock: uv.lock, go.sum, package-lock, packages.lock.json, Maven/Gradle locks give E-USAGE 'no Cargo.lock'"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-10T18:47:50Z"
updated = "2026-12-23T07:00:49Z"
+++

Pilot python/go/java/csharp. grimble vet on a non-Rust repo exits with 'no Cargo.lock at <dir>'. Advisory source is RustSec only. Design: parse other lockfiles into the same package model and take OSV advisories per ecosystem; until then say 'vet supports Cargo.lock only' in help and doctor.
