---
id: loop
title: Read a finding and fix it
status: built
next: debt | Park a finding with a dated accept
defs: 0d7e39e422a750d3
---

The daily loop is: check, read the finding, explain the rule, fix or park, check again. A finding line gives the file, the line, the severity, the rule id and a message that names the fix. Here the code reads a file and no grant covers it, so `grimble check` exits 1:

```grmb expect=fire rule=CAP001
grimble = "2";
module model;
node app : trusted {
  clearance Public;
  owns "src/**";
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
}
```

The exit code is the gate: 0 means the model holds and 1 means at least one error or required unresolved finding stands. Warnings are advice and do not fail it. Read the rule page offline, then follow its remedy:

```sh
grimble explain CAP001 --text
```

An id that does not exist exits 2 and names the closest ones, so a typo never reads as a pass:

```sh
grimble explain CAP01 --text # exit 2
```

If the finding is right, fix it with a grant, as the capabilities topic shows. If it cannot be fixed today, park it with an accept (the debt topic). To adopt a whole rule's standing errors as dated baseline debt in one step, use `grimble baseline adopt RULE --reason "..." --ticket ID`, and `grimble baseline prune` drops the rows that no longer occur. Unknown means fail: a finding the tool cannot decide stays a finding until a person vets it.
