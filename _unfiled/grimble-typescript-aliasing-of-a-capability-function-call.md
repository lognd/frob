+++
id = "01M9P03NJBW92ADG6RZ4Y596SK"
title = "grimble: TypeScript aliasing of a capability function (.call, arrays, objects, class fields, callbacks, promisify, require aliases) is not tracked"
type = "bug"
category = "done"
outcome = "fixed"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-12-12T20:46:28Z"
updated = "2026-12-15T15:37:26Z"
labels = ["grimble", "redteam", "no-criteria"]

[[acceptance]]
text = "cp.exec.call(null,x), [exec].forEach(e=>e(x)), {run: exec}.run(x), class field = exec, setTimeout(exec,..), .then(exec), promisify(exec) and promisify(execFile) each raise process.spawn CAP001 or a required unresolved"
bound = false

[[acceptance]]
text = "const m = require; m('child_process'), (require as any)('child_process'), createRequire(import.meta.url)('child_process'), process.mainModule.require(..) are resolved or reported unresolved"
bound = false
+++

Python handles every equivalent aliasing form; TypeScript yields no finding at all for these (measured with grimble check --only CAP001 on a scratch repo, 12h pass).
