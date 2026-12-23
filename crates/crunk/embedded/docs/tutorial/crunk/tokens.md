---
id: tokens
title: Keep the token files honest
status: built
next: edit | Change a screen by id
defs: eb4252be2c011d3f
---

The palette and scales in crunk.toml are the source; `styles/tokens.css` is generated from them. `crunk tokens --check` compares the files on disk with the render, exits 1 on drift and writes nothing. `crunk tokens` rewrites them, and `--dry-run` reports what it would write:

```sh
crunk init --text
crunk tokens --check --text
crunk tokens --dry-run --text
```

`--target` prints one export instead of writing files (css, tailwind, json, uss, csharp, dtcg or figma-variables), which is how you read a format before you ship it. `crunk explain` also takes a token name, with or without the leading dashes, and lists where it is defined and every use site:

```sh
crunk init --text
crunk tokens --target css --text
crunk explain color-ink --text
```

A literal that should have been a token is promoted with `crunk tokens extract LITERAL`, which takes a hex colour, a px or rem length or an ms or s duration. It adds the token and rewrites every use, `--name KEY` picks the key, `--scale spacing|font-sizes|radii` picks the scale a length joins, and `--dry-run` shows the change first.

fails closed: drift is exit 1 and nothing is written until you run `crunk tokens` yourself. Next, change a screen by id.
