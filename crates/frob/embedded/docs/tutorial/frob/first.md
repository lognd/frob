---
id: first
title: Your first check
status: built
next: tickets | Make and link tickets
defs: e2f3b9b517e6d8de
---

frob keeps tickets and rule findings in your repository. In a git repository with a commit and a git identity, `frob init` writes `frob.toml` and is safe to repeat. `frob check` prints nothing wrong and exits 0 when the repository holds:

```sh
frob init
frob check --text
frob explain DOC001 --text
```

Every rule has a page you can read offline: `frob explain RULE` says what it flags, why, and the remedy.

fails closed: a finding you do not understand is a failure, never a pass. Next, make a ticket.
