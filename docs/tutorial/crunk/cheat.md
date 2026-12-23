---
id: cheat
title: The commands on one page
status: built
next: first | Start again from the first run
defs: 0da92af20dc9ec1f
---

The exit codes are 0 ok, 1 findings or drift, 2 usage, 3 refused. Every verb takes `--json`. This is the whole loop, in order:

```sh
crunk init --text
crunk next --text
crunk check --text
crunk doctor --text
crunk rule list --text
crunk explain TOKEN004 --text
crunk tokens --check --text
crunk tokens --target css --text
crunk design new screen home --text
crunk design show --text
crunk tutorial --text
```

What each is for: `crunk init` scaffolds crunk.toml and the token sheet; `crunk next` names the next adoption step; `crunk check` runs the rules and exits 1 at the fail threshold; `crunk doctor` reports the project state; `crunk rule list` names the pack rules that are on; `crunk explain` prints a rule or a token; `crunk tokens --check` finds drift in the generated files; `crunk design new` scaffolds a design file; `crunk design show` returns the design system in brief.

Off the loop: `crunk tokens` regenerates the token files, `crunk tokens extract LITERAL` promotes a literal to a token, `crunk design edit FILE --patch PATCH.json` changes a design file by id, `crunk tokens rename` renames a token everywhere, and `crunk baseline adopt` records debt.

fails closed: exit 3 means refused, never a partial success. Next, start again from the first run.
