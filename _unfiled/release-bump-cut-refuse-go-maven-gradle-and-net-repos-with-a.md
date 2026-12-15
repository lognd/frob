+++
id = "01M9GMGPW1G2YGVV32K5Y0N6MP"
title = "release bump/cut refuse Go, Maven, Gradle and .NET repos with a circular remedy; uv.lock is not bumped with pyproject"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-10T18:47:41Z"
updated = "2026-12-15T15:33:21Z"
labels = ["no-criteria"]
+++

Pilot (Temp/pilots/go, java, csharp, python). On go.mod/pom.xml/*.csproj repos, release bump and release cut fail with E-BUMP-NO-WORKSPACE 'run from the repository root' while already at the root, and cut's remedy is 'frob release bump' which fails identically. Design note: either support manifest bumpers for pom.xml <version>, csproj <Version>, package.json (tag-only for Go) or say plainly 'no supported manifest; release cut --tag-only'. On pyproject repos the bump edits pyproject.toml but leaves uv.lock's own-package version stale (reported 'lock: absent').
