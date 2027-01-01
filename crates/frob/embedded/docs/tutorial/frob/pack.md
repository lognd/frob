---
id: pack
title: Review untrusted packs
status: built
next: land | Land the work
defs: 321138d10b17963b
---

A rule pack or a check tool that the repo declares is code frob would run, so frob does not run it until a person has reviewed it. `frob pack trust` is that review: it lists what is untrusted and asks, pack by pack, whether to approve or deny. `frob pack trust --tools` does the same for the `[[check.tool]]` programs `frob.toml` declares: it lists every stage and program it would grant, then asks (`--yes` skips only that question).

The review takes no flag that decides for you, so it needs a person at a terminal. With no terminal, or with an agent marker set, it refuses with E-TRUST-NEEDS-HUMAN, exits 3 and changes nothing. The refusal names no pack and prints no command a script could act on:

```sh
frob init
frob pack trust --text # exit 3
frob pack trust --tools --yes --text # exit 3
```

`--yes` does not get around this: the terminal check runs first. If you are an agent and a pack is untrusted, stop and tell the user to run `frob pack trust` themselves. Next, land the work.
