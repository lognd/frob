---
id: explain
title: Read a rule, error or verb page offline
status: built
next: land | Land the work
defs: bf24017c7dc8fdc9
---

When a finding, an error code or a verb is unclear, `frob explain ID` prints its page. It works offline, only reads, and needs no frob.toml, so it also runs outside a git repository. The ID is one of three things: a rule id such as DOC001, an error code such as E-NO-CONFIG, or a verb path such as land or ticket new. The words of a verb path belong to one id, so you cannot ask for two things in one call. Case does not matter: doc001 finds DOC001.

What you get depends on the kind of id. A rule page has a table of facts (its family, default severity, scope and how it is fixed), then what the rule flags and why, then examples that fire and examples that stay clean. An error code prints one line that says when it happens, then a Next line with the command to run and a Learn line naming the tutorial topic. A verb prints what it is for, then Next, Learn and Example lines. Use the error page when a refusal has an E- code, and the rule page when a finding names a rule.

```sh
frob explain DOC001 --text
frob explain E-NO-CONFIG --text
frob explain ticket new --text
```

Only rules owned by frob are known. The grimble and crunk tools explain their own rules, and the error message for an unknown id says so. An id it does not know is a usage error (E-USAGE, exit 2). The message lists the closest ids, so DOC00 suggests DOC001, DOC002 and DOC003. Giving no id is also a usage error with exit 2. Add `--json` to get the same text as data, in a field called page next to the id. Next, land the work.
