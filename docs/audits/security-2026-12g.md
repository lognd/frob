# Security audit, December 2026 (part g)

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Dynamic audit of frob, grimble and crunk built from this worktree. Every finding below was reproduced by running the built binary or a local failing test; nothing here comes from reading alone.
Findings already in security-2026-12, 12b and 12c are not repeated.

## Findings

### 1. The update GitHub token goes to any URL that starts with the API root (Medium)

Ticket 01M9NHZMQGATQN45GACSSGPN1S.

`GithubSource::get` (`crates/frob/src/update/source.rs`) decides whether to attach `Authorization: Bearer <GH_TOKEN>` with `url.starts_with(&self.root)`. A prefix test is not a host test: `https://api.github.com.evil.example/x` matches `https://api.github.com`.
Reproduced with a loopback test: the root was `http://127.0.0.1:5361` and the download URL `http://127.0.0.1:53613/a.zip`; the second listener received `authorization: Bearer SECRETTOKEN`, plus the GitHub accept headers.
Asset URLs come from release JSON and from the on-disk update cache, so anyone who can alter either supplies the URL. `download` also accepts `http://`, so a plain-text download carries the token.
Fix direction: compare scheme, host and port exactly, or send no token from `download`.

### 2. Agent manifest item names can climb out of the agent home on Windows (Medium)

Ticket 01M9NHZQ91B173NMADGEC3G3HT.

`Manifest::parse` (`crates/frob/src/agent/mod.rs`) rejects names containing `/`, space or `:`, but not `\` or a leading `..`. The claude emitter formats the name into `{name}.md`, `agents/{name}.md` and `skills/{name}/SKILL.md`.
With `items = ["instruction:..\\x = evil.md"]` in `frob.toml`, `frob agent sync --agent claude --home H/inner` wrote `H/x.md` (the report says `written: ["../x.md"]`). Reproduced with the built binary on Windows.
The reach is `.md` or `SKILL.md` files with repo-controlled content, at any depth up, for example a user-level instruction file. `sync` is not gated by pack trust.
Fix direction: accept only a plain-word name, and refuse a joined target that is not under the home.

### 3. Terminal escape sequences in ticket titles reach the terminal in text output (Low-Medium)

Ticket 01M9NHZRAFWTE6E93KQWTCV0TK.

`frob ticket list --format text` and `ticket show --format text` print the title raw. A ticket titled with ESC `[2J` and an OSC 0 title sequence printed both (`cat -v` shows `^[[2J^[]0;pwn^G`). The JSON form escapes them.
Tickets reach a clone through the ledger from other contributors, so a hostile ticket can clear the screen, rewrite the window title or forge lines of output. `board` and `doctor` showed no such text in this run.
Fix direction: strip C0 and C1 controls other than newline and tab from every ledger-sourced string in the text and md renderers.

## Probed and found sound

- crunk `tokens_file` with `../` and with `..\` both refuse with `E-SPEC` (`contained` in `crunk-spec/src/validate.rs`); command-renderer `cwd` goes through `RelPath`.
- crunk screen and state ids with `..` or separators are refused (`valid_id`).
- A palette key holding an ESC byte in `crunk.toml` is refused before it is printed.
- grimble `.grmb` nesting is bounded (`MAX_NESTING`).
- `check.base = "--output=..."` created no file; the repo check did not honour the option.
- A directory junction to an outside directory was not followed by `frob check`.
- The update archive path matches by base name only and never writes the archive's paths to disk; the `MAX_BINARY` cap and the digest check run before the swap.

## Not covered

Symlink cases (Windows here refused to create one without privilege), the MCP serve path beyond what 12c covered, and decompression-bomb memory use in `lzma_rs::xz_decompress` (the `tar.xz` body is unbounded after the digest passes, which needs a hostile release to matter; no bomb could be built with the available encoder, so it is not claimed).
