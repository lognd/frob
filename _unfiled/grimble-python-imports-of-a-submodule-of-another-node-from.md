+++
id = "01M9P03Q75Z8W7CCAYVTHZQM5A"
title = "grimble: Python imports of a submodule of another node (from lib.sh import run, import lib.sh, from lib import sh) are not charged to the caller"
type = "bug"
category = "done"
outcome = "fixed"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-12-12T20:46:31Z"
updated = "2026-12-15T15:36:10Z"
labels = ["grimble", "redteam", "no-criteria"]

[[acceptance]]
text = "In a two-node repo, app code calling lib.sh.run (which spawns) via from lib.sh import run, import lib.sh as s, from lib import sh, from lib.sh import run as r, and importlib.import_module('lib.sh') is charged or reported by CAP001 or SYS013"
bound = false

[[acceptance]]
text = "A host-limited grant on the callee is enforced for these forms as it already is for from lib import run"
bound = false
+++

Only from lib import run (via __init__ re-export) and import lib; lib.run are attributed today; the other forms yield neither CAP001 nor SYS013, so a caller escapes its own grants. from lib import * gives only an unresolved SYS013 and misattributes net.listen.
