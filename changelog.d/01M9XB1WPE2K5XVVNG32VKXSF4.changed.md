gob-walk gains one file-glob front, `Pattern` and `PatternSet` with explicit `Dialect`s (`PathSegments`: `*` stays in a segment; `Plain`: `*` crosses `/`), so crates stop calling `globset` directly.
