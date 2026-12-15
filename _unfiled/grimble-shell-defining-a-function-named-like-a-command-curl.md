+++
id = "01M9NB9R97APNEG0H6D3FB8M1B"
title = "grimble shell: defining a function named like a command (curl) silently blinds every use of that command in the file"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T14:42:48Z"
updated = "2026-12-15T15:37:19Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble flags net.connect for curl in a shell script"
outcome_text = "a decoy function curl() never hides real curl calls elsewhere in the script"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a shell file that defines a function named curl and elsewhere runs curl When grimble check runs with no grants Then the other curl calls are still CAP001 net.connect or reported Unresolved"
bound = false
+++

Repro: sh/m.sh has k01() { curl http://x; } and k26() { curl() { :; }; curl http://x; }. grimble check reports no CAP001 net.connect at k01 (also hides command curl and env curl); delete k26 and all three are reported. Source: docs/audits/grimble-redteam-2026-12d.md
