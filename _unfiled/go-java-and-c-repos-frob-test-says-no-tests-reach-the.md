+++
id = "01M9GMH3YGY83QZM9W7QB2P78J"
title = "Go, Java and C repos: frob test says 'no tests reach the touched set', DOC001 emits a capability-gap row per file, no test or coverage provider"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01M67VDQ8WGS0SYG4J4NFXNQJE"
reporter = "lognd"
created = "2026-12-10T18:47:54Z"
updated = "2026-12-23T03:49:49Z"
+++

Pilot go/java/c. frob test --base main on a Go change prints 'no tests reach the touched set; nothing was run' (should say go test selection is unsupported, TEST001 unresolved only names frob.toml). DOC001 reports 'capability gap: visibility' at 1:1 for every .go/.java/.c file, noise per file instead of one summary. Providers are nextest/pytest/vitest/jest/dotnet/unity/command/file only; go test and mvn/gradle need command with allowed_tools and have no coverage (command refuses --coverage). Document the supported-language matrix in quickstart/coverage guide.
