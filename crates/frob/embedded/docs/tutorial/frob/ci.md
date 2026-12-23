---
id: ci
title: Run frob check in CI
status: built
next: ratchet | Hold the line on findings
defs: 587400836dc7d0a4
---

A check nobody runs holds nothing. Put `frob check` in your CI so a red repository blocks the merge. `frob next --ci` prints the exact workflow step to paste under `steps:` in a file under .github/workflows:

```sh
frob init
frob next --ci --text
frob check --fail-on error --text
```

The job fails on the exit code: 0 clean, 1 findings at or above `--fail-on` (the default is `[check] fail_on` in frob.toml). `frob next` offers this step as ADOPT004 until a workflow runs `frob check`, and LADDER001 fails when your declared `[adoption] level` needs a CI step you removed:

```sh
frob explain LADDER001 --text
```

fails closed: a workflow that does not run `frob check` is a gap `frob next` keeps naming, never a pass. Next, hold the line on findings you cannot fix yet: `frob tutorial ratchet`.
