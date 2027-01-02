<!-- mdtest: rule=DECL014 -->
# DECL014 attr-declared-twice

A key has two `declare attr` rows.

## What it does

A key is declared once. A second `declare attr KEY` is an error even when it repeats the same type, because two rows would have to be kept in step forever. The error is raised at the second row and names the first. The std pack's keys count as declared first.

## Why it matters

One key has one declared type in the whole model, so `attr KEY` means the same thing wherever it is written.

## Remedy

Remove the second declaration, or rename one of the keys.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr stage: int;
declare attr stage: str;
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr stage: int;
declare attr stage: int;
```

### Clean case 3

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
declare attr stage: int;
declare attr phase: str;
```
