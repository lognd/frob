+++
id = "01MA2NMHSZPRZNSJ0Q8CAJXFXW"
title = "evidence provider pytest requires a pytest program on PATH even when python -m pytest works"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR3ZBT5YTTR9D02X288FF"
reporter = "lognd"
created = "2026-12-17T18:53:35Z"
updated = "2026-12-23T07:43:04Z"
+++

frob evidence --provider pytest fails when no pytest executable is on PATH although the project interpreter can run python -m pytest. Provider should launch through the configured interpreter like frob test does; failing that, the error should name the missing program and how to install it. Source: lithos mail 20261215T093613Z (grimble findings gate section). Doctor side is 01M9M2RG17WVCX54SN890AHWHM.
