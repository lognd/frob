+++
id = "01M9GMGW508PK9ZTA75PP5ST4S"
title = "A plain Python repo fails frob check (exit 1) when uv is not installed: required ruff stage runs uvx with no remedy"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-10T18:47:46Z"
updated = "2026-12-17T18:55:20Z"
labels = ["no-criteria"]
+++

Pilot python. frob check on pyproject repo without uvx: TOOL001 'tool stage ruff could not run: program not found: uvx' [required], exit 1. Message lacks a remedy (install uv, or use an installed ruff via def/command, or disable the stage). Also doctor never mentions uvx.
