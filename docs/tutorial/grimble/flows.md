---
id: flows
title: Say which nodes talk
status: built
next: usecases | Say why, as goals
---

A flow says that one node depends on another and what crosses between them. The subject depends on the object: `flow f : a writes b` moves data from a to b. The verbs are calls, reads and writes, and a sends line names the clearance of what crosses. Declare it as `flow f : n1 writes n2 { sends Internal; }` beside the two nodes. Without it, a scenario hop between two nodes fails closed, because a hop needs a flow that carries it:

```grmb expect=fire rule=SYS015
grimble = "2";
module model;
node n1 : trusted { owns "src/**"; clearance Public; }
node n2 : trusted { owns "design/**"; owns "grimble.toml"; owns ".gitignore"; clearance Public; kind store; }
system s {
  actor a : human;
  actor b : human;
  step a.one;
  step b.two;
  scenario t { a.one -> b.two => { ok -> end ok; } }
  impl a.one for t { in node n1; }
  impl b.two for t { in node n2; }
}
```

Direction matters: a flow that joins the two nodes the wrong way is still reported. Code that imports or calls across two nodes with no flow between them is SYS013. Run `grimble explain SYS015` for the rule page. Stricter flow claims are planned and not taught here.
