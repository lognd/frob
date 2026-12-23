+++
id = "01M65CP8BAY8R4SSVGY7TED887"
title = "LOG: JS import('x').then(cb) callbacks are not followed"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-10-30T03:12:10Z"
updated = "2026-12-23T08:05:29Z"
scope = ["crates/grimble-check/**"]
+++

Found while working CS763EX. Dynamic import resolved only for direct await/assignment forms.
