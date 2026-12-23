---
id: agents
title: Let a coding agent work here
status: built
next: land | Work a ticket and land it
defs: 07eade53ec1bbad0
---

An agent told "adopt frob" runs `frob next`, follows the one command it prints and repeats. `frob init --agent` also writes the agent's project settings and an AGENTS.md block that says so. `frob next --for agent` prints bare lines, `step, command, topic`, with no prose:

```sh
frob init --agent
frob next --for agent --text
```

Hooks keep the agent inside its ticket. `frob agent install` registers the native hook handlers in the agent's settings, touching only frob-owned entries; `--check` prints the plan and writes nothing. `frob agent brief` prints the leased ticket, its scope and the standing rules:

```sh
frob init
frob agent install --agent claude --check --text
frob agent brief --text
```

Edits outside the lease are flagged as SCOPE001, so the agent widens the lease with `frob lease widen` instead of wandering.

fails closed at the gate, not in the hook: a hook that cannot read its payload lets the call through (it fails open), but every check still runs at `frob check`. Next, work a ticket and land it.
