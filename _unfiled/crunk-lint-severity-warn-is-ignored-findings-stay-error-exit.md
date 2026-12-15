+++
id = "01M9PTHJKKE0H25QF8VY13BP97"
title = 'crunk: [lint] severity "warn" is ignored (findings stay error, exit 1), though docs and the shipped preset use it'
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T04:28:28Z"
updated = "2026-12-15T15:36:39Z"
labels = ["no-criteria"]
+++

Repro: crunk init in an empty dir; crunk.toml ships SPACE001 = "warn". Add styles/components/a.css with .a{margin:13px}; crunk check --text -> 'error SPACE001' and exit 1. Also COLOR001 = "warn" has no effect. --json shows severity:error. docs/guides/crunk.md section Rules says [lint] sets a rule to error, warn or off; --fail-on warn is refused with 'Warn and Advisory were retired'. Expected: either honour warn (non-gating) or reject it at load and drop it from the preset (crates/crunk-spec/src/presets/default.toml:45) and docs.
