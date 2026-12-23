---
id: first
title: Your first model
status: built
next: capabilities | Say what a node may do
defs: 2b30f76eb734a0f9
---

A grimble model is a file under design/ that names the parts of your system. The smallest valid model declares the language version and a module:

```grmb expect=clean
grimble = "2";
module model;
```

Save it as design/model.grmb and run the check. `grimble init` seeds exactly this file and is safe to repeat. The check prints nothing wrong and exits 0 when the model holds:

```sh
grimble init
grimble check --text
```

fails closed: a file that does not parse is an error, never a pass. Next, give the code an owner.
