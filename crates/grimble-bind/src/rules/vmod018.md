<!-- mdtest: rule=VMOD018 -->
# VMOD018 evidence-does-not-reach

A test cited as evidence of an impl makes no call that reaches the unit the impl binds.

## What it does

Only with `[grimble] reach = "component"` (default `off`). Fires once per test unit a `verified_by` clause of an `impl` cites when that test does not reach a unit the impl binds. The walk starts at the cited test and follows resolved, symbolic call edges through test code (at most 8 test-code hops) and product code; the test reaches the impl when a bound unit, a member of it or, for a file binding, any unit of the file is called on the way. Nothing runs. Decided no is an Error: no path exists and no call on the walk could hide one. Unresolved when a dynamic call, a call through a local function value, an unproven (May or name-only) call, or an unresolved call spelled like the bound unit could hide a path, when the test unit cannot be read, or when the walk spends its 20,000 edge expansions; the message names the first such gap. An unresolved call to a logger or a library is ignored. A test cited in an `on_fault` body is not read here: VMOD014 judges that it is a test unit, and the `system` reach rule will judge the policy when it exists. A clause `for idempotent` is judged by PLAN006, an impl that binds nothing by PLAN004. A test that mocks the bound unit is decided no with the reason `mocked`: a Python `patch("pkg.mod.fn")` (decorator, statement or `with` header, which taints the whole test), `patch.object(mod, "fn")`, `mocker.patch`, `monkeypatch.setattr`, a TypeScript `jest.mock`/`vi.mock` of the bound file, or a `spyOn(mod, "fn")` the test gives a `mockImplementation`/`mockReturnValue`. A patch whose target is computed, a `patch.object` or `spyOn` named like the bound unit on an owner that is not resolved, a `jest.mock` that spreads the real module, a mocked alias module and a mockall `expect_NAME` named like the bound unit are Unresolved with the reason `patch-opaque`, never clean. A mock below the unit is not read. A skipped test and a literal-driven (route, command) reach are not judged yet, so a test that only drives the unit through a process, an HTTP client or a command line is decided no. A `[[evidence.runner]]` in `grimble.toml` with an `oracle` and `compares` is a differential runner, and it is judged the same way once per runner (only with `reach`, for an impl whose `verified_by` cites its cases): the runner must reach both ends, and the oracle and what it compares must share no unit in the call graph, or one bug in that unit makes both sides agree. A common helper is listed under `[evidence] shared` (globs of files) only when it cannot hide such a bug. A shared unit or an end the runner does not reach is an Error; a gap on either walk is Unresolved. The runner also must fit the impl: `compares` must be a unit the impl binds, a member of it, or the file or directory holding it; when it is not, that is the one finding for the runner (an Error, or Unresolved when the impl only possibly binds such a unit) and the reach walks are not run. The differential item still counts as kind `test`, so the check never widens what counts.

## Why it matters

A test that never calls the unit it is cited for says nothing about it, whatever it asserts.

## Remedy

Cite a test that calls the real unit (remove the patch of it, or test the unit it patches around), directly or through a helper or fixture in test code. Where the call is real but invisible to the walk, restructure the test so the call is a plain call.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb config="reach"
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/test_w.py::test_run"; }
impl customer.lands for sc { handler "work.py::run"; verified_by "tests/test_w.py::test_other"; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb config="reach"
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/test_w.py::test_run"; }
impl customer.lands for sc { handler "work.py::run"; verified_by "tests/test_w.py::test_run"; }
```

### Fires case 3

```grmb expect=fire file=design/m.grmb config="reach"
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/test_w.py::test_run"; }
impl customer.lands for sc { handler "work.py::run"; verified_by "cases/a"; }
```

```toml file=grimble.toml
[[evidence.runner]]
cases = "cases/**/expect.toml"
unit = "tests/diff.py::agrees"
oracle = "oracle.py::parse"
compares = "subject.py::parse"
```

```toml file=cases/a/expect.toml
op = "x"
```

```python file=common.py
def helper():
    return 1
```

```python file=oracle.py
import common


def parse():
    return common.helper()
```

```python file=subject.py
import common


def parse():
    return common.helper()
```

```python file=tests/diff.py
import oracle
import subject


def agrees():
    assert oracle.parse() == subject.parse()
```

### Clean case 4

```grmb expect=clean file=design/m.grmb config="reach"
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/test_w.py::test_run"; }
impl customer.lands for sc { handler "subject.py::parse"; verified_by "cases/a"; }
```

```toml file=grimble.toml
[[evidence.runner]]
cases = "cases/**/expect.toml"
unit = "tests/diff.py::agrees"
oracle = "oracle.py::parse"
compares = "subject.py::parse"
```

```toml file=cases/a/expect.toml
op = "x"
```

```python file=oracle.py
def parse():
    return 1
```

```python file=subject.py
def parse():
    return 1
```

```python file=tests/diff.py
import oracle
import subject


def agrees():
    assert oracle.parse() == subject.parse()
```
