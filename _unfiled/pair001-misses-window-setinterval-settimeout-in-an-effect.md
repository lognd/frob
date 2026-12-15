+++
id = "01M9R5M31H5VR9155HZFYZDNK1"
title = "PAIR001 misses window.setInterval/setTimeout in an effect and an effect passed by name, though RES001 sees the same acquire"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T17:01:19Z"
updated = "2026-12-15T15:34:43Z"
labels = ["no-criteria"]
+++

Evidence (grimble check, tsx file):
useEffect(() => { const id = setInterval(() => {}, 10); }, []);          -> PAIR001 + RES001 (ok)
useEffect(() => { const id = window.setInterval(() => {}, 10); }, []);   -> RES001 only; PAIR001 silent (MISSED)
const eff = () => { const id = setInterval(() => {}, 10); }; useEffect(eff, []);  -> RES001 only; PAIR001 silent (MISSED)
In the same file document.addEventListener and el.addEventListener inside an effect do fire PAIR001, and RES001 resolves window.setInterval, so the two rules disagree on what an acquire is. PAIR001's page says it fires for an effect that starts a timer (setInterval, setTimeout, requestAnimationFrame) and returns no cleanup; window.-qualified timers are the usual way to get a numeric handle in TypeScript (avoids the NodeJS.Timeout type). Also the unresolved RES001 for new AbortController() whose signal is passed to fetch inside the effect is reported as 'unresolved' while PAIR001 raises an Error for the fetch on the same line, i.e. the two rules reach opposite verdicts on one pattern. Expected: PAIR001 recognises member-qualified timer calls (window/globalThis/self) and effects passed as an identifier.
