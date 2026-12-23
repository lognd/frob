<!-- mdtest: rule=VMOD023 -->
# VMOD023 link-invalid

A declared `link` is unapproved, or one of its ends is not product code.

## What it does

A `link NAME : MECH { from "SEL"; to "SEL"; key "K"; assumed ... }` declares an edge the call graph cannot see (a queue, an event bus, a route table, a reflective call). It is an assumption, so it must be approved by someone other than its author before it is trusted. VMOD023 reads each link and gives one reason per finding. Reason `unapproved`: no live `[[approval]]` row of class `link` in `grimble.lock` names the link's identity (mechanism, `from`, `to`, `key`; the name and `because` are not part of it) at its fingerprint now; the link is then inert and carries no evidence. Reason `end-not-product`: `from` or `to` names test code, a link relates product units only.

The reasons that read the code (`unfounded`, `site-ambiguous`, `redundant`, `loop`, `key-mismatch`, `not-an-edge`, `unused`), the `stale` reason of the site fingerprint, expiry and the derived sorries are not built yet.

## Why it matters

A link is a statement the tool cannot check. Letting the author approve their own statement would make it free to write.

## Remedy

Have a reviewer who did not write the link approve it, or delete the link. For `end-not-product`, name the product unit that holds the call site or the handler.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node d : trusted { owns "design/**"; }
link q : queue { from "a/p.py::publish"; to "a/c.py::consume"; key "jobs"; assumed because="the broker routes jobs" owner=lognd; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node d : trusted { owns "design/**"; }
```
