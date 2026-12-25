<!-- mdtest: rule=PLAN046 -->
# PLAN046 plan-unreached

A unit a `handler` realization binds is reached by nothing running: no product unit calls it.

## What it does

Fires once per unit (`path::name`) a `handler` realization of an impl binds when the symbol graph shows no caller of it outside test code and outside itself, no unresolved call spelled like it, and no decorator or attribute that could register it with a framework. A function that only tests call is exactly this case: the model says the step is done, the tests pass, and nothing ever starts it (a purge no timer runs; D32 of the review of 2026-12). The caller may be a route, a command, a timer or any product unit; the check goes one hop, so a unit called only by another unreached unit is not named until that one is.

It is Unresolved, never an Error and never clean, when the unit carries a decorator (`@app.post`, `@task`) or an attribute (`#[...]`) that may register it with a framework this check has no table for, or when a call the graph cannot resolve is spelled like the unit. A realization of a whole file, one of another kind (`api`, `cli`, `ui`, `topic`, `job`: their starts need framework tables), an impl whose whole body is `sorry`, and `main` are not judged. Pages with no route are not judged yet, for the same reason.

PLAN046 is a guard rule: an `accept` of it is refused (MDL013) and the message names the fix. It takes no waiver because a step promises that the code runs.

## Why it matters

A step bound to code nothing starts makes a model that is green and wrong: the evidence is real, the feature is not.

## Remedy

Call the unit from a route, command or timer. If it is not wired yet, say so: put `sorry ticket="..." because="not wired yet";` in the impl (the debt is counted as owed and a release stops at it). The word `planned` before a realization (D41) is the planned spelling and is not in the language yet.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor ops : human;
goal ops { attr dimension = action; clean; }
step ops.purges;
scenario sc satisfies ops.clean { ops.purges -> end ok; verified_by "tests/test_purge.py::test_removes"; }
impl ops.purges for sc { handler "jobs/purge.py::old_accounts"; verified_by "tests/test_purge.py::test_removes"; }
```

```python file=jobs/purge.py
def old_accounts():
    return 1
```

```python file=tests/test_purge.py
from jobs.purge import old_accounts


def test_removes():
    assert old_accounts() == 1
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor ops : human;
goal ops { attr dimension = action; clean; }
step ops.purges;
scenario sc satisfies ops.clean { ops.purges -> end ok; verified_by "tests/test_purge.py::test_removes"; }
impl ops.purges for sc { handler "jobs/purge.py::old_accounts"; verified_by "tests/test_purge.py::test_removes"; }
```

```python file=jobs/purge.py
def old_accounts():
    return 1
```

```python file=jobs/night.py
from jobs.purge import old_accounts


def nightly():
    return old_accounts()
```

```python file=tests/test_purge.py
from jobs.purge import old_accounts


def test_removes():
    assert old_accounts() == 1
```

### Clean case 3

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor ops : human;
goal ops { attr dimension = action; clean; }
step ops.purges;
scenario sc satisfies ops.clean { ops.purges -> end ok; verified_by "tests/test_purge.py::test_removes"; }
impl ops.purges for sc { handler "jobs/purge.py::old_accounts"; sorry ticket="01MB0000000000000000000003" because="no timer yet"; }
```

```python file=jobs/purge.py
def old_accounts():
    return 1
```

```python file=tests/test_purge.py
from jobs.purge import old_accounts


def test_removes():
    assert old_accounts() == 1
```
