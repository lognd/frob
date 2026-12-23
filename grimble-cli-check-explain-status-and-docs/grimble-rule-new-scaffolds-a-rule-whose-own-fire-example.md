+++
id = "01M9PV61AVNF5CKV0W06N5T3SV"
title = "grimble rule new scaffolds a rule whose own fire example fails and which does not compile; --only error says check does not load project rules"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-12-13T04:39:38Z"
updated = "2026-12-23T09:03:57Z"
+++

Repro: grimble rule new NOURL001 --from src/shortener/api.py:25 writes rules/NOURL001.grl with find check_alive($$$ARGS) and example fire 'def check_alive(url):  #~ error'. Next: grimble check warns 'rules/NOURL001.grl does not compile ... has no clean example', and grimble check --only NOURL001 errors E-CHECK-ONLY 'check does not load project rules in this build' which contradicts docs/guides/grimble.md ('every rules/**/*.grl runs in grimble check'). After adding a clean example, --only NOURL001 is accepted, so the message is wrong, it should say the rule file failed to compile. grimble rule test then fails 'NOURL001 fire FAIL (expected the rule to fire)' because the pattern call-form does not match the def line it was built from, and grimble rule why NOURL001 src/shortener/api.py:24 says 'no node matches the find'. Expected: scaffold passes rule test out of the box or states what to edit.
