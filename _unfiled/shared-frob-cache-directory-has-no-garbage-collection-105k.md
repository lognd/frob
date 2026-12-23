+++
id = "01M9NQGF86KGCYFHZGAQF151ZN"
title = "Shared frob cache directory has no garbage collection (105k per-repo dirs, doctor gc shows 0 passes)"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-12T18:16:11Z"
updated = "2026-12-23T02:40:22Z"
+++

On this machine %LOCALAPPDATA%\frob\cache holds 105,749 per-repo directories. frob doctor's gc section reports passes 0 and usage [] so nothing ever prunes them. Likely inflated by many throwaway test repos, but every new repo root adds a directory forever. Needs an age/size based sweep. Size on disk was not measured.
