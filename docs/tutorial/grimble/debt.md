---
id: debt
title: Park a finding with a dated accept
status: built
next: loop | Read a finding and fix it
defs: 354cbacbb0322328
---

When a finding cannot be fixed today, park it with an accept: the rule, the atom it covers, a named owner, an end date (or an open `ticket=`) and a reason. Nothing is parked silently. An accept is debt, so it ends: it may run 90 days by default (`[grimble] accept_max_days`), and once its date passes, or its ticket closes, the finding is live again and CAP007 reports the lapsed accept. Write it inside the node whose code uses the atom:

```grmb expect=fire rule=CAP007
grimble = "2";
module model;
node app : trusted {
  clearance Public;
  owns "src/**";
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
  accept CAP001 for fs.read owner=alice until=2020-01-01 because="reviewed, notes file is public";
}
```

A date too far out is refused, not trusted. This accept names a date nearly a thousand years away, so the clause itself is the error MDL013 and the use it meant to park stays live:

```grmb expect=fire rule=MDL013
grimble = "2";
module model;
node app : trusted {
  clearance Public;
  owns "src/**";
  owns "design/**";
  owns "grimble.toml";
  owns ".gitignore";
  accept CAP001 for fs.read owner=alice until=2999-01-01 because="reviewed, notes file is public";
}
```

A date inside the limit is accepted and silences the use until that day. See every accept in the model and how many findings each one suppresses:

```sh
grimble exceptions list --text
```

A grant that you decide to keep belongs in a `may` line, not in an accept. Run `grimble explain MDL013 --text` and `grimble explain CAP007 --text` for the rule pages.
