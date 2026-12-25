---
id: vet
title: Vet your locked dependencies
status: built
next: debt | Park a finding with a dated accept
defs: 36ab8a34f075acd7
---

`grimble vet` reads Cargo.lock and reports advisories, unvetted additions, duplicate versions and missing registry metadata. The first run leaves a local marker, so `frob next` stops offering ADOPT003. An allowlist in grimble-vet.toml (`allow = ["serde"]`) names packages you have vetted by hand:

```sh
grimble vet --text
```

Advisories come from an offline RustSec snapshot, never the network. Fill it from a checkout of the advisory-db with `grimble vet refresh PATH`, and check its age with `--check`, which exits 1 when it is stale or missing:

```sh
grimble vet refresh --check --text # exit 1
```

On a branch, `grimble vet --base main` vets only the packages that are new against Cargo.lock at that ref.

fails closed: a repository with no Cargo.lock refuses with E-USAGE, and a missing or stale snapshot is reported, never taken as no advisories. Next, park what you cannot fix today.
