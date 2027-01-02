<!-- mdtest: rule=EVAL003 -->
# EVAL003 fail

A `fail` rule written by the model's author holds.

## What it does

`fail "message" when CONDITION;` states something that must never be true of the model. When the condition holds, grimble stops with the author's message, quoted, and names the first node that makes it true (in sorted order of full name). A `{term}` in the message prints a value; `{{` and `}}` print braces. A condition that cannot be decided also fails.

## Why it matters

The model's own invariants are checked with every load, so a broken invariant cannot be merged unnoticed.

## Remedy

Change the named node so the condition no longer holds, or, if the rule is wrong, edit the `fail` rule.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
node alpha : trusted {
  clearance Secret;
  implements crate_node;
  attr crate = "alpha";
  attr layer = 5;
}
fail "{n} is too high" when some n: crate_node where not attr layer of n <= 4;
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
node alpha : trusted {
  clearance Secret;
  implements crate_node;
  attr crate = "alpha";
  attr layer = 1;
}
fail "{n} is too high" when some n: crate_node where not attr layer of n <= 4;
```
