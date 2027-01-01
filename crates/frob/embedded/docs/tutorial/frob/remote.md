---
id: remote
title: Check the remote is fresh
status: built
next: land | Land the work
defs: 1f4c2b289f6117e1
---

The ledger and the base branch should agree with the remote before you start work. `frob remote status` prints the cached one-line freshness, with no network call and no state change. `frob remote refresh` probes the remote (bounded, and it never prompts for a password), syncs the ledger and fast-forwards the base. A repo with no remote has nothing to probe, so both report `frob:local-only` and exit 0:

```sh
frob init
frob remote status --text
frob remote refresh --text
```

`frob remote status` is built for a shell prompt: one line from the cache, such as `frob:2h-stale 1-conflict`. When the cache is older than its time limit, a git hook can start `frob remote refresh --background`, which returns at once, so no prompt waits on the network. `frob remote refresh` skips the probe inside the time limit or after a recent failure; `--force` probes anyway. It exits 0 when it worked, 3 when the failure can be retried (offline, no credentials, rate limit) and 1 when a person must act (a diverged base, a ledger conflict). Those need a remote, so this page shows the local-only case. Next, land the work.
