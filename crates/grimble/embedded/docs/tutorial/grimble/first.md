---
id: first
title: Your first model
status: built
---

A grimble model is a file under design/ that names the parts of your system. The smallest valid model declares the language version and a module:

```grmb expect=clean
grimble = "2";
module model;
```

Save it as design/model.grmb, then run `grimble check`. It prints nothing and exits 0 when the model holds.
