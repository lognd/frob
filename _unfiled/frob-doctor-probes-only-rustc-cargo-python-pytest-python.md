+++
id = "01M9GMGY3AKD20QGM9S3NAYZA9"
title = "frob doctor probes only rustc/cargo/python/pytest; python probe fails behind the Windows Store stub"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-10T18:47:48Z"
updated = "2026-12-17T18:59:37Z"
labels = ["no-criteria"]
+++

Pilot go/java/csharp/python. doctor Toolchain lists rustc, cargo, python, pytest only: no go, java/mvn/gradle, dotnet, node, uvx, even though dotnet, vitest, jest providers exist and COV004 says 'dotnet is not installed'. python shows '-' when the first python3/python on PATH is the WindowsApps Store stub although a real python is later on PATH (doctor.rs:417 probe_any).
