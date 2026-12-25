---
id: usecases
title: Say why, as goals
status: built
next: flows | Say which nodes talk
defs: 60a0b8a0bfaf6f57
---

A use case starts with a system, an actor and a goal. A scenario says how a goal is met in steps, and `verified_by` names the test that proves it. Name the proof with a clause such as `verified_by "tests/t.rs::it_works";` on the scenario and on the impl that carries out each step. A goal directly under an actor may omit it. With no `verified_by` on the scenario or its impl the check reports PLAN005: a scenario nobody proves is unverified, not fine.

```grmb expect=fire rule=PLAN005
grimble = "2";
module model;
node app : trusted { owns "src/**"; owns "design/**"; owns "grimble.toml"; owns ".gitignore"; clearance Public; may fs.read because="reads the notes file"; }
system s { }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; }
impl customer.lands for sc { handler "src/lib.rs::run"; }
```

Run `grimble explain PLAN005` for the rule page. Rules for derived obligations from goals are planned and not taught here.
