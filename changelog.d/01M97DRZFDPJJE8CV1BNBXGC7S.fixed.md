`frob release bump` keeps a `>=` dependency requirement and leaves `<`, `>`, `<=`, `*` and comma-list requirements untouched, instead of silently rewriting them to a caret requirement.
