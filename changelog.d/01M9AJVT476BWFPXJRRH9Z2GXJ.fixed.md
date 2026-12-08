The workspace opaque-region test now lists DOC006, DSL001, PARSE001 and GX014 as lexical rules, so their island fire cases pair with the existing Unresolved companions instead of failing.
The text-scan ratchet test now names its `frob:tests` targets by full path and splits `rule_evidence` into three single-job helpers, so the frob self-check passes on it.
