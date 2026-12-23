---
id: drift
title: Keep docs and code in step
status: built
next: ratchet | Hold the line on findings
---

A doc that describes code goes wrong the day the code moves. Bind them: a comment `// frob:doc docs/notes.md#reading` above a function names the markdown section that describes it (`path#heading-slug`). `frob ack SYMBOL --reason TEXT` records the pair's digests in frob.lock and commits it, saying you read both. Edit either side alone and `frob check` fails with DRIFT001 naming the facet; a link to a file or heading that does not exist is DRIFT002:

```text
// frob:doc docs/notes.md#reading
pub fn read_notes() -> u32 { 1 }
```

`frob stale` lists everything waiting for an ack, one line each with the command to copy. `--class` keeps one class (doc-code, code or tutorial) and `--diff ID` prints what changed since the ack. It exits 0 when nothing is stale and 1 when something is:

```sh
frob init
frob stale --text
frob stale --class doc-code --text
frob explain DRIFT001 --text
frob explain DRIFT002 --text
```

Read the diff before you ack; an ack nobody read is the failure this exists to stop. If the doc moved, `frob doc remap` rewrites the links from docs/MOVED.toml instead of re-acking.

fails closed: a stale or dangling link is a finding and a stale row exits 1, never a quiet pass. Next, hold the line on findings you cannot fix yet.
