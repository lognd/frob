+++
id = "01M1T07NVJHS386FV4MF4TDPXR"
title = "frob:tests covers= failure-path binding"
type = "security"
category = "done"
outcome = "wont-fix"
priority = "low"
points = 3
parent = "01M1QDTYTRW714S858S0TP6YWM"
reporter = "agent"
created = "2026-09-06T00:00:00Z"
updated = "2026-12-25T01:23:43Z"
aliases = ["T-3954"]
labels = ["v1-cluster:B4", "triage:accepted"]
scope = ["src/frob/gates/_coverage.py", "src/frob/graph/dsl.py"]

[[acceptance]]
text = "given a docstring containing a conditional-behavior claim (a failure/error-path sentence) and a frob:tests directive with no covers=failure-path evidence, when frob check runs, then a new rule reports the missing failure-path coverage"
bound = false

[[acceptance]]
text = "given frob:tests <symbol>::<test> covers=failure-path pointing at a test that actually exercises the failure branch, when frob check runs, then the finding is satisfied"
bound = false
+++

Convergence 1 of T-3928 (backend audit item 4 + frontend audit item 3, arrived independently). Also T-3919 item 4 and T-3942 item 6 -- do NOT file separate tickets on those epics for this ask, cite this one. FINDING THIS WOULD HAVE CAUGHT: backend -- docstrings claiming 'in one transaction', 'can be reached', 'per-IP lockout check', 'no loop is ever nested' that were all FALSE; frontend item 3 -- a docstring stating a FAILURE behaviour ('cleared on failure so the next mutation gets to retry') that the code does not implement, with frob:tests satisfied by a HAPPY-PATH test only. PREFER THE FRONTEND FRAMING per T-3928's own guidance: it binds a SENTENCE to a TEST rather than inferring an invariant from keywords, which is more implementable. Add a 'covers="failure-path"' (or similar) attribute to frob:tests, and a rule flagging a symbol whose docstring states a conditional/failure behaviour with no covers=failure-path evidence. Verify against what exists first: git grep confirms no covers= attribute on frob:tests today.

T-4036 item 3 is the FOURTH independent arrival of docstring-claims-as-obligations (T-3919 item 4, T-3928's own convergence 1 which is this ticket, T-3942 item 6, now this). Cross-referenced, not refiled. NEW MOTIVATING DETAIL from this arrival: gate:DOC verifies pointer FRESHNESS (does the anchor still resolve), never CLAIM TRUTH (is the sentence still accurate) -- the consumer concedes the fully general form (any docstring claim) is out of reach today, but proposes a NARROW, more tractable first slice worth folding into this ticket's design: a numeric literal in a docstring naming a buffer stride or size. In their own pass this narrow rule would have caught the same bug TWICE, eight ABI functions apart -- a docstring numeric claim (e.g. "returns a 16-byte buffer") that the actual return size no longer matches. Worth considering as the FIRST shippable slice of this ticket rather than trying the fully general keyword-based form first, since a numeric-literal-vs-actual-size mismatch is a much narrower, more mechanical check than inferring intent from words like atomic/idempotent.


F-273 M-4/M-5/M-6, cross-referenced rather than refiled -- the FOURTH arrival of docstring-claims-as-obligations (T-3919 item 4, T-3928's convergence 1 which is this ticket, T-3942 item 6, T-4036 item 3, now this). This arrival's framing is the MOST IMPLEMENTABLE yet, worth adopting as the design's primary approach rather than one option among several.

THREE CONCRETE FINDINGS: a token-scrubbing behaviour (M-4), a 429-as-success behaviour (M-5), and a stale-Turnstile-token behaviour (M-6) are each described in prose in their UT (unit-test) spec rows -- naming a specific error class (RateLimitedError, "invalid/expired-token") -- but each row's bound test exercises only the happy path. COV counted all three covered because a test exists per COMP id at all, regardless of which branch it actually exercises.

PROPOSED MECHANISM, the most implementable framing across all four arrivals: bind frob:tests at the BRANCH level rather than the symbol level for error paths -- a UT row that NAMES an error class in its prose must have a specific test asserting that class was raised/returned, not merely a test that exists for the symbol as a whole. This is strictly more mechanical than the keyword-based docstring-invariant proposals from the earlier three arrivals (atomic/idempotent/etc. keyword matching): here the binding target is an EXPLICIT NAMED CLASS in the spec row's own text, not an inferred claim from prose keywords -- closer to T-3928's own "bind a sentence to a test" framing (frontend item 3, already this ticket's chosen preferred approach) than to the keyword-inference approach. When this ticket is designed, treat "a UT row naming an error class needs a test asserting that class" as the concrete first-shippable slice.
