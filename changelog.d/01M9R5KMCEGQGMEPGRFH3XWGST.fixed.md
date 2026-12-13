PATH001 now flags an absolute host path inside a format string such as `format!("/tmp/work-{}")`, an f-string or `.format`, instead of mistaking the placeholder braces for regex syntax.
