A deeply nested Rust, markdown or YAML file no longer crashes frob or grimble: nesting past 256 levels is reported as an unparsed file, and parsing and the run itself use a large stack.
