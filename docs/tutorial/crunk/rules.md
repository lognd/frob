---
id: rules
title: See which rules run
status: built
next: tokens | Keep the token files honest
defs: f6d502695287a1d4
---

`crunk check` always enforces the core rules. The std pack rules are opt-in, switched on in the `[packs]` table of crunk.toml, and `crunk rule list` names the ones that table turns on. A fresh project has none switched on, and the list says so:

```sh
crunk init --text
crunk rule list --text
```

To run the markup rules, add `crunk_web = true` under `[packs]` and list again (the rows are pack, family and rule id). `crunk explain RULE` prints one rule's page offline: what it does, why, and the remedy. `crunk check --only FAMILY` runs only a family or a comma separated list of ids, and `--fail-on error|none` sets the severity that exits 1:

```sh
crunk init --text
crunk explain TOKEN004 --text
crunk check --only TOKEN --text
```

A rule id that does not exist is a usage error, never a pass:

```sh
crunk init --text
crunk explain NOSUCHRULE999 --text # exit 2
```

fails closed: a finding at or above the threshold exits 1, and an unknown rule exits 2. Next, keep the token files honest.
