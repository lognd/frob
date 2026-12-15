+++
id = "01M9R5GDGQC5KSYXHW143KZDSH"
title = "COLOR001/SPACE001 never see colour or length literals nested in a non-colour CSS function (linear-gradient, drop-shadow, light-dark, clamp, min)"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T16:59:18Z"
updated = "2026-12-15T15:37:22Z"
labels = ["no-criteria"]
+++

Evidence (default crunk init preset, crunk check --format text): a stylesheet with
.a { background: linear-gradient(#123456, #654321); }
.b { filter: drop-shadow(0 0 4px #abcdef); }
.c { color: light-dark(#123456, #654321); }
.d { background: radial-gradient(circle, rgb(1 2 3), hsl(10 20% 30%)); }
.e { padding: clamp(11px, 3vw, 37px); }
.f { margin: min(13px, 5%); }
yields NO COLOR001, NO SPACE001 and no Unresolved for any of these; only the plain .h { font-size: 13px } fires TYPE001. By contrast .a{color:#ff0000} fires. Cause: crates/crunk-ingest/src/facts.rs value_facts: 'any other function contributes only its nested var() references (its literals are the host function's business)' - but no host ever claims them (only var() fallback and color functions recurse, fallback_facts). COLOR001's doc says a colour literal 'in a stylesheet' must be a palette colour and promises unreadable colours are Unresolved, never clean; here they are silently clean. Gradients and shadows are among the most common places an off-palette colour hides. Expected: recurse into function arguments (excluding url()) for colours and lengths, or report Unresolved.
