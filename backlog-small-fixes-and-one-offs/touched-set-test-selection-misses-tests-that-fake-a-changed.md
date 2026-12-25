+++
id = "01M2VFD1H39S1D6V13KY0Y36YX"
title = "touched-set test selection misses tests that fake a changed function signature"
type = "bug"
category = "todo"
priority = "low"
points = 2
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "human"
created = "2026-09-19T00:00:00Z"
updated = "2026-12-25T14:48:33Z"
aliases = ["T-4643"]
labels = ["v1-cluster:C4a", "triage:accepted", "no-criteria"]
scope = ["docs/design/tickets.md"]

[[acceptance]]
text = "A function with `@pytest.fixture` whose name begins with `test` (`test_client`), and a `test_` method of a class that pytest does not collect (`class StoreContract`), are never given to pytest as a test; one test file holds them beside a constant that two test modules share and a helper"
bound = false
+++

Systemic gap found while burning down CI run 35448990233: T-4550 changed _shared_check_spawn_fn's signature (added files=/timeout=) and T-4556 changed _probe_land_once's signature (added whole_land=), and BOTH landed cleanly with green touched-set tests -- but each landing broke a DIFFERENT test file (test_ticket_runner_base_forward_t4105.py, tests/unit/verify/test_drain.py respectively) that monkeypatches/fakes that exact function with a hardcoded local stub signature. Neither breakage surfaced until the next full CI run, because frob's touched-set test selection (the pre-land gate) selects tests that CALL a changed symbol (via frob:tests bindings plus call-graph reachability) but has no mechanism to select tests that FAKE/monkeypatch-replace a changed symbol with a same-named local double whose signature can silently drift out of sync. A land whose diff changes a function's signature must also run every test that monkeypatches that same symbol (by grepping for a monkeypatch.setattr call naming that module and symbol, or a lighter heuristic: any local def whose name starts with _fake_ or _stub_ or mock and references the changed symbol's module), not just tests reachable via the call graph. Recommend extending the touched-set selector (or a new gate) to flag or require running tests containing a monkeypatch/setattr target matching a changed function's module+qualname pair whenever that function's signature (not just its body) changes.
