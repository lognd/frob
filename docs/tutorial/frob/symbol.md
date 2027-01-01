---
id: symbol
title: Find a helper before you write one
status: built
next: land | Land the work
defs: a028c52d930236b1
---

Before you write a helper, ask whether the repository already has one. `frob symbol list WORDS` takes words that describe the job and searches the public functions of the workspace for them. It only reads; it never changes a file.

It looks at the Rust source under each `crates/*/src` directory. Only plain `pub fn` items count: `pub(crate)` and private functions are left out, and so is anything in a module named tests. Words are lowercased and split at anything that is not a letter, digit or underscore. A word matches when it appears inside a name, a signature or the first doc line. A name match scores 2 and any other match scores 1, so a function named for the job comes before one that only mentions it. It prints at most 20 functions, best first. Each line has the function path, its signature and its doc line.

Rows from the `[[owner]]` table in `frob.toml` come first, under a heading called Owners. A row is shown when its capability text shares a word with your query, and it names the crates that own that job. If an owner already covers it, use that crate before you write a new helper. With no match it prints `No public fn matches those words.` and still exits 0, which is also what a repository with no crates directory gives:

```sh
frob init
frob symbol list parse config file --text
```

Giving no words is a usage error (E-USAGE, exit 2). Outside a git repository the verb refuses with E-NO-CONFIG (exit 3) and names `git init`. Add `--json` to get the same hits as data, each with its file and line. Next, land the work.
