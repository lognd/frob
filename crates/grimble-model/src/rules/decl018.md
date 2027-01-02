<!-- mdtest: rule=DECL018 -->
# DECL018 implements-twice

A node lists the same interface twice.

## What it does

A node says `implements I;` once. A second line naming the same interface is an error even though it adds nothing, because two lines would have to be kept in step. The error is raised at the second line and names the first.

## Why it matters

One line per interface keeps a search for `implements I` exact.

## Remedy

Delete the repeated line.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface i {
  attr a: int;
}
node n : trusted {
  clearance Secret;
  implements i;
  implements i;
  attr a = 1;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface i {
  attr a: int;
}
node n : trusted {
  clearance Secret;
  implements i;
  attr a = 1;
}
```
