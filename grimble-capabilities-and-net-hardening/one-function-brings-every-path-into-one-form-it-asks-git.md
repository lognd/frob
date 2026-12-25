+++
id = "01M8MZARKE7KX7BG3T4TYS3JE4"
title = "One function brings every path into one form; it asks git, never the disk"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-11-30T00:57:56Z"
updated = "2026-12-25T14:47:59Z"
labels = ["no-story"]

[[acceptance]]
text = 'The lines about `config\app.toml`, `Config/app.toml` and `C:/Users/x/a.csv` in D63 are a test'
bound = false

[[acceptance]]
text = "A relative path counts from where the code runs (the folder of its `package.json`, else the root, moved by `cd`, `cwd=`, `working-directory` and `WORKDIR`), and when that folder cannot be read it is Unresolved"
bound = false

[[acceptance]]
text = "For a path that git does not know the spelling in the permission or the `never` counts"
bound = false

[[acceptance]]
text = "Links that git tracks are followed by git's own text, a circle is Unresolved"
bound = false

[[acceptance]]
text = "`judge_resolved` is gone"
bound = false

[[acceptance]]
text = 'A permission with `..` or `\` in it is refused'
bound = false
+++

`may`, `never`, `owns` and `at` use one function. `\` becomes `/`, `.` and `..` are worked out, a path that leaves the repository fits no relative permission. See D63. `LANGUAGE.md:59` loses "default `Secret`".

Why this text is new: D63. Decided in D19 (docs/design/grimble/review-2026-12/01-decisions.md#d19). The old text stands in the history of this ticket.
