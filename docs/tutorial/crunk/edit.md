---
id: edit
title: Change a screen by id
status: built
next: cheat | The commands on one page
defs: ba49215f60819726
---

`crunk design edit FILE --patch PATCH.json` changes a screen, a component or a design/content file without opening it. The patch is a JSON array of RFC 6902 operations, and an array element is addressed by its id or name, so a state is named in the path by its id, not by a position. `crunk design new screen NAME` makes a file to edit. This patch renames the first state:

```text
[{"op": "replace", "path": "/states/default/id", "value": "ready"}]
```

Save it as patch.json and preview with `--dry-run`, which prints the diff and writes nothing. Without `--dry-run` the result is checked against the file's schema first, then written atomically, and comments and key order elsewhere stay as they were:

```sh
crunk init --text
crunk design new screen home --text
crunk design edit design/screens/home.screen.toml --patch patch.json --dry-run --text # exit 3
```

That last line is exit 3 here only because this page cannot write patch.json for you: a patch that cannot be read is a refusal that names it (E-EDIT-READ) and leaves the file untouched. A patch that does not apply, or that leaves the file invalid, is refused the same way. Run `crunk check` after a real edit.

fails closed: nothing is written unless the patched file is valid. Next, the commands on one page.
