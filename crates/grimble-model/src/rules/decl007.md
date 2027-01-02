<!-- mdtest: rule=DECL007 -->
# DECL007 cycle

Interfaces extend each other, or fns call each other, in a cycle.

## What it does

An interface lists supers after a colon. The chain of supers must end; an interface that extends itself, directly or through others, is an error. The error is raised at the least-named interface of the cycle and prints the whole cycle.

A `fn` that calls itself, directly or through others, is also a cycle. The error marks the call that closes the loop in each fn.

## Why it matters

A super has to be complete before the interface that extends it, so a cycle has no meaning and no member set. A fn that calls itself could run forever, and every load-time fn must finish.

## Remedy

Remove one super from the cycle, or remove one of the marked calls and write the condition out in full.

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
