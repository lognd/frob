+++
id = "01M9GMGTSD29YP7J7KC7JC8H7J"
title = "[tests] python: a bare interpreter name fails with E-INTERNAL unless also in allowed_tools; py launcher unusable; python coverage ignores that interpreter"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-10T18:47:45Z"
updated = "2026-12-17T19:04:36Z"
labels = ["no-criteria"]
+++

Pilot python. [tests] python = "python" (or "py") makes frob test exit E-INTERNAL 'program is not on the spawn allowlist' (pytest_runner in crates/frob-evidence/src/provider.rs builds Program::Tool; gob-exec runner.rs:291 checks allowed_tools). Design: auto-allow the configured interpreter, or turn into E-EVIDENCE-TOOL with remedy. Also PythonCoverage.required_tool is 'coverage' on PATH (coverage/python.rs:65, mod.rs:167) although the plan runs '<python> -m pytest --cov'; with pytest-cov installed only in that interpreter, ticket evidence add --coverage reports 'coverage tool is not installed'. Probe with the interpreter (-m coverage --version) instead.
