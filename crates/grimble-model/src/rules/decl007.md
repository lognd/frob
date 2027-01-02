<!-- mdtest: rule=DECL007 -->
# DECL007 interface-cycle

Interfaces extend each other in a cycle.

## What it does

An interface lists supers after a colon. The chain of supers must end; an interface that extends itself, directly or through others, is an error. The error is raised at the least-named interface of the cycle and prints the whole cycle.

## Why it matters

A super has to be complete before the interface that extends it, so a cycle has no meaning and no member set.

## Remedy

Remove one super from the cycle.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface a : b {
}
interface b : a {
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface a {
  attr x: int;
}
interface b : a {
  attr y: int;
}
```
