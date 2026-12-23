+++
id = "01M9PV62X05QSQ70NGYBPGSTTY"
title = "Minor grimble CLI message gaps: ack of unknown flow, fmt skipped file exit 0 and byte offsets, show unknown scenario no suggestions, plan flag"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-13T04:39:40Z"
updated = "2026-12-23T08:31:44Z"
+++

1) grimble ack flow/nonexist --reason x says 'flow/nonexist has no bound code ... bind each end' for a flow that does not exist at all; should say no such flow (cf. explain which suggests ids). 2) grimble fmt with an unparseable file prints 'fmt: ok', exit 0 and only a stderr WARN; error is 'hole at bytes 125..126: unexpected character #' with no line:col while check gives 5:3. 3) grimble show --prose nosuch: 'no scenario named nosuch' without listing known scenarios. 4) frob plan without --from-design: 'missing required arguments: --from-design' with remedy repeating '--text' (a required flag that is the only mode). 5) grimble config --for is required but --help text first line and arg [ACTION] suggest a positional file; the error 'invalid value src/shortener/api.py for ACTION' is confusing. 6) every grimble command prints a timestamped WARN about CAP005 ledger on stderr, even in --text.
