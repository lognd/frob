<!-- mdtest: rule=VMOD023 -->
# VMOD023 link-invalid

A declared `link` is unapproved, has an end that is not product code or not code, repeats a call path the code already holds, or names a call site the code does not hold.

## What it does

A `link NAME : MECH { from "SEL"; to "SEL"; key "K"; assumed ... }` declares an edge the call graph cannot see (a queue, an event bus, a route table, a reflective call). It is an assumption, so it must be approved by someone other than its author before it is trusted. VMOD023 reads each link and gives one reason per finding. Reason `unapproved`: no live `[[approval]]` row of class `link` in `grimble.lock` names the link's identity (mechanism, `from`, `to`, `key`; the name and `because` are not part of it) at its fingerprint now; the link is then inert and carries no evidence. Reason `end-not-product`: `from` or `to` names test code, a link relates product units only. Reason `not-an-edge`: `from` or `to` names a data file (`.json`, `.yaml`, `.yml`, `.toml`, `.csv`, `.tsv`, `.ini`, `.env`, `.db`, `.sqlite`, `.sqlite3`, `.parquet`); units that only share state (a table, a file, a cache key) are not linked. Reason `redundant`: the symbol graph already holds a Must call path from `from` to `to`, so the link says nothing the code does not already say. Reason `unfounded`: for mechanism `reflect` the function `from` holds no dynamic call (a computed callee or a function value), and for mechanism `other` it holds no unresolved call, so there is no site for the link to stand in for; it is judged only when `from` names a function of a parsed file, and not for the other mechanisms, whose sites no adapter emits yet.

The reasons that read port sites or keys (`unfounded` for the other mechanisms, `dead-site`, `site-ambiguous`, `loop`, `key-mismatch`, `unused`), the `stale` reason of the site fingerprint, expiry and the derived sorries are not built yet. `unused` waits for a walk that consumes links.

## Why it matters

A link is a statement the tool cannot check. Letting the author approve their own statement would make it free to write.

## Remedy

Have a reviewer who did not write the link approve it, or delete the link. For `end-not-product` and `not-an-edge`, name the product unit that holds the call site or the handler. For `redundant` and `unfounded`, delete the link.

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
