+++
id = "01MA2NMKKYFKHZ40NVXJ18C9GB"
title = "evidence command provider denies git grep -x (E-EVIDENCE-FLAG) with no way to allow it"
type = "bug"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-17T18:53:37Z"
updated = "2026-12-17T18:53:37Z"
+++

git grep -x is refused as a denied flag by the evidence command provider. Existing 01M9PY6WNNRGHJFCWZS9MBXCX7 covers only the python -c message. Wanted: allow read-only git grep flags or say how to extend the allowlist. Source: lithos mail 20261215T093613Z.
