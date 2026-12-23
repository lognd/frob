+++
id = "01MAHDSN31PNSH7Q8193CG90M7"
title = "Receiver typing precision debt: remaining unresolved-edge env.read accepts on node crunk"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-23T12:25:09Z"
updated = "2026-12-23T17:42:08Z"
labels = ["standalone"]

[[acceptance]]
text = "gob-symbols types the remaining receivers (filter_map(Result::ok) over ReadDir to DirEntry.path, type aliases to std maps, serde_json as_object, OnceCell get_or_init) so the crunk env.read, net.connect, thread and process.spawn accepts in design/model.grmb can be deleted."
bound = false
+++

Standalone: The call-graph resolver cannot type receivers of plain std/alias/closure-param values (read_dir entries .path(), type-alias HashMap .get, slice .get(range), OnceCell get_or_init), so name-matched unresolved edges reach gob-cli Env.get/Env.path and raise CAP001 env.read on node crunk. Ticket 01M9ZPRRQCCV141HEAHC58VZSP closed after only a partial fix.
