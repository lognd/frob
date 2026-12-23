//! Doc tests for the README and the guides: every `sh` block runs in a fresh repository, every link resolves.
// frob:ticket 01M4CTTQFF84AWJZKH89X572Y1
#![cfg(unix)]

use gob_path::Shown;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository root (two levels above this crate).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The `sh` fenced blocks of a markdown file, joined; a block tagged `sh no-run` (or any other tag) is skipped.
fn sh_blocks(markdown: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in markdown.lines() {
        if inside {
            if line.trim() == "```" {
                inside = false;
            } else {
                out.push_str(line);
                out.push('\n');
            }
        } else if line.trim() == "```sh" {
            inside = true;
        }
    }
    out
}

/// The UTC day `days` from now as `YYYY-MM-DD`, the zone `frob cycle` derives states from.
fn rel(days: i64) -> String {
    gob_time::Clock::today(&gob_time::SystemClock)
        .plus_days(days)
        .expect("in range")
        .to_string()
}

/// Rewrite a guide script for execution: current dates for the cycle and line continuations joined; no rule is turned off.
// frob:accept PATH001 because="false positive: the literal is a backslash-newline line continuation, not a path"
// frob:ticket 01MAH8N7MV2FCJGSPVJRVWGQFA
fn prepare(script: &str) -> String {
    script
        .replace("\\\n", "")
        .replace("<today>", &rel(0))
        .replace("<today+7>", &rel(7))
}

/// Directory holding the product binaries under test.
fn bin_dir() -> PathBuf {
    let frob = assert_cmd::Command::cargo_bin("frob").expect("frob binary");
    Path::new(frob.get_program())
        .parent()
        .expect("bin dir")
        .to_path_buf()
}

/// One lexical token of a doc command line.
#[derive(Debug, PartialEq)]
enum Tok {
    /// A shell word with quotes removed.
    Word(String),
    /// An unquoted operator: `&&`, `||`, `>`, `>>` or `<<`.
    Op(&'static str),
}

/// Split a command line into words and operators, honouring single and double quotes.
// frob:ticket 01MAH8N7MV2FCJGSPVJRVWGQFA
fn tokenize(line: &str) -> Vec<Tok> {
    let chars: Vec<char> = line.chars().collect();
    let mut tokens = Vec::new();
    let mut word = String::new();
    let mut pending = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let pair: String = chars[i..chars.len().min(i + 2)].iter().collect();
        let op = match pair.as_str() {
            "&&" => Some("&&"),
            "||" => Some("||"),
            ">>" => Some(">>"),
            "<<" => Some("<<"),
            _ if c == '>' => Some(">"),
            _ => None,
        };
        if c == '\'' || c == '"' {
            pending = true;
            let close = chars[i + 1..]
                .iter()
                .position(|&d| d == c)
                .expect("closing quote");
            word.extend(&chars[i + 1..i + 1 + close]);
            i += close + 2;
        } else if let Some(op) = op {
            if pending {
                tokens.push(Tok::Word(std::mem::take(&mut word)));
                pending = false;
            }
            tokens.push(Tok::Op(op));
            i += op.len();
        } else if c.is_whitespace() {
            if pending {
                tokens.push(Tok::Word(std::mem::take(&mut word)));
                pending = false;
            }
            i += 1;
        } else {
            word.push(c);
            pending = true;
            i += 1;
        }
    }
    if pending {
        tokens.push(Tok::Word(word));
    }
    tokens
}

/// The text `printf` prints for `format`: the `\n`, `\t` and `\\` escapes expanded.
// frob:ticket 01MAH8N7MV2FCJGSPVJRVWGQFA
fn printf_text(format: &str) -> String {
    let mut out = String::new();
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// A doc-script interpreter: runs the commands the guides show in `cwd`, products first on `PATH`.
// frob:ticket 01MAH8N7MV2FCJGSPVJRVWGQFA
struct Runner {
    /// Current directory, moved by `cd`.
    cwd: PathBuf,
    /// The fixed git identity file.
    git_config: PathBuf,
    /// The ticket handle captured from `frob ticket new`.
    handle: Option<String>,
    /// Everything the commands printed, shown when one fails.
    transcript: String,
}

impl Runner {
    /// Substitute the guide's example ticket handle with the one captured from `ticket new`.
    fn handled(&self, word: &str) -> String {
        match &self.handle {
            Some(h) => word
                .replace("~Q5FEE2P", h)
                .replace("Q5FEE2P", h.trim_start_matches('~')),
            None => word.to_owned(),
        }
    }

    /// Run one program with literal arguments and return its exit code and stdout.
    fn spawn(&mut self, words: &[String]) -> (i32, String) {
        let mut path = vec![bin_dir()];
        path.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        let name = &words[0];
        let local = bin_dir().join(name);
        let program = if local.exists() {
            local
        } else {
            PathBuf::from(name)
        };
        let mut args: Vec<String> = words[1..].to_vec();
        let capture =
            words.len() > 2 && words[0] == "frob" && words[1] == "ticket" && words[2] == "new";
        if capture {
            args.push("--json".to_owned());
        }
        let mut cmd = Command::new(program);
        cmd.args(&args)
            .current_dir(&self.cwd)
            .env("PATH", std::env::join_paths(path).expect("PATH"))
            .env("GIT_CONFIG_GLOBAL", &self.git_config)
            .env_remove("FROB_LOG");
        for (k, _) in std::env::vars() {
            if k.starts_with("NEXTEST") || k == "CARGO_TARGET_DIR" {
                cmd.env_remove(k);
            }
        }
        let out = cmd
            .output()
            .unwrap_or_else(|e| panic!("run {words:?}: {e}"));
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr);
        write!(self.transcript, "+ {words:?}\n{stderr}{stdout}")
            .unwrap_or_else(|e| panic!("append to transcript: {e}"));
        if capture {
            let marker = "\"handle\":\"";
            if let Some(at) = stdout.find(marker) {
                let rest = &stdout[at + marker.len()..];
                if let Some(end) = rest.find('"') {
                    self.handle = Some(rest[..end].to_owned());
                }
            }
        }
        (out.status.code().unwrap_or(-1), stdout)
    }

    /// Run one `&&` segment; returns its exit code.
    fn segment(&mut self, toks: &[Tok], heredoc: Option<&str>) -> i32 {
        let mut words = Vec::new();
        let mut redirect: Option<(bool, PathBuf)> = None;
        let mut it = toks.iter();
        while let Some(t) = it.next() {
            match t {
                Tok::Word(w) => words.push(self.handled(w)),
                Tok::Op(op @ (">" | ">>")) => {
                    let Some(Tok::Word(file)) = it.next() else {
                        panic!("redirect without a file")
                    };
                    redirect = Some((*op == ">>", self.cwd.join(self.handled(file))));
                }
                Tok::Op("<<") => {
                    it.next();
                }
                Tok::Op(other) => panic!("unsupported operator {other}"),
            }
        }
        let Some(first) = words.first().cloned() else {
            return 0;
        };
        let produced = match first.as_str() {
            "cd" => {
                self.cwd = gob_fs::canonical(&self.cwd.join(&words[1])).expect("cd target");
                return 0;
            }
            "mkdir" => {
                for dir in &words[1..] {
                    std::fs::create_dir_all(self.cwd.join(dir)).expect("mkdir");
                }
                return 0;
            }
            "printf" => printf_text(&words[1]),
            "cat" => heredoc.expect("cat takes a heredoc").to_owned(),
            _ => {
                let (code, stdout) = self.spawn(&words);
                if redirect.is_some() {
                    stdout
                } else {
                    return code;
                }
            }
        };
        match redirect {
            Some((append, file)) => {
                use std::io::Write;
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .write(true)
                    .append(append)
                    .truncate(!append)
                    .open(&file)
                    .expect("open redirect target");
                f.write_all(produced.as_bytes()).expect("write redirect");
            }
            None => self.transcript.push_str(&produced),
        }
        0
    }

    /// Run one logical line: `&&`-joined segments, optionally ending in `|| test $? -eq N`.
    fn line(&mut self, line: &str, heredoc: Option<&str>) {
        let toks = tokenize(line);
        let (body, allowed) = match toks.iter().position(|t| *t == Tok::Op("||")) {
            Some(at) => {
                let code = match &toks[at + 1..] {
                    [Tok::Word(t), Tok::Word(q), Tok::Word(eq), Tok::Word(n)]
                        if t == "test" && q == "$?" && eq == "-eq" =>
                    {
                        n.parse::<i32>().expect("exit code")
                    }
                    other => panic!("unsupported `||` tail {other:?}"),
                };
                (&toks[..at], Some(code))
            }
            None => (&toks[..], None),
        };
        for seg in body.split(|t| *t == Tok::Op("&&")) {
            let code = self.segment(seg, heredoc);
            assert!(
                code == 0 || Some(code) == allowed,
                "doc command failed with {code}: {line}\n--- transcript\n{}",
                self.transcript
            );
        }
    }
}

/// Run the doc `script` command by command in `cwd`, products first on `PATH` and a fixed git identity; panics with the transcript on failure.
// frob:ticket 01MAH8N7MV2FCJGSPVJRVWGQFA
fn run_script(script: &str, cwd: &Path, git_config: &Path) {
    let mut runner = Runner {
        cwd: cwd.to_path_buf(),
        git_config: git_config.to_path_buf(),
        handle: None,
        transcript: String::new(),
    };
    let mut lines = script.lines();
    while let Some(line) = lines.next() {
        if line.trim().is_empty() {
            continue;
        }
        let delim = tokenize(line)
            .iter()
            .position(|t| *t == Tok::Op("<<"))
            .and_then(|at| match tokenize(line).get(at + 1) {
                Some(Tok::Word(w)) => Some(w.clone()),
                _ => None,
            });
        match delim {
            Some(delim) => {
                let mut body = String::new();
                for l in lines.by_ref() {
                    if l == delim {
                        break;
                    }
                    body.push_str(l);
                    body.push('\n');
                }
                runner.line(line, Some(&body));
            }
            None => runner.line(line, None),
        }
    }
}

/// A temp directory holding a git identity file and an empty work area.
fn sandbox() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let config = tmp.path().join("gitconfig");
    std::fs::write(
        &config,
        "[user]\n\tname = Doc Test\n\temail = doc@example.com\n[init]\n\tdefaultBranch = main\n",
    )
    .expect("write gitconfig");
    let work = tmp.path().join("work");
    std::fs::create_dir(&work).expect("mkdir");
    (tmp, config, work)
}

/// Every command in the README runs successfully in a fresh git repository with one commit.
#[test]
fn readme_commands_succeed_in_a_fresh_repository() {
    let readme = std::fs::read_to_string(repo_root().join("README.md")).expect("README");
    let script = prepare(&sh_blocks(&readme));
    assert!(script.contains("frob init"), "README shows frob init");
    let script = without_unbuilt_siblings(script);
    run_in_seeded_repo(&script);
}

/// Run `script` in a sandbox whose work dir is a git repository with one seed commit.
fn run_in_seeded_repo(script: &str) {
    let (_tmp, config, work) = sandbox();
    let setup = "git init -q -b main\nmkdir src\nprintf '// seed\\n' > src/lib.rs\ngit add -A\ngit commit -q -m seed\n";
    run_script(&format!("{setup}{script}"), &work, &config);
}

/// The script minus lines that call a sibling binary a local `-p frob-cli` run did not build.
fn without_unbuilt_siblings(mut script: String) -> String {
    for sibling in ["grimble", "crunk"] {
        if !bin_dir().join(sibling).exists() {
            assert!(
                std::env::var_os("CI").is_none(),
                "{sibling} must be built in CI"
            );
            // A local `-p frob-cli` run does not build the siblings.
            script = script
                .lines()
                .filter(|l| !l.starts_with(sibling))
                .collect::<Vec<_>>()
                .join("\n");
        }
    }
    script
}

/// The quickstart runs end to end, init to land, in a fresh temp repository.
#[test]
fn quickstart_runs_from_init_to_land() {
    let text =
        std::fs::read_to_string(repo_root().join("docs/guides/quickstart.md")).expect("quickstart");
    let script = prepare(&sh_blocks(&text));
    assert!(script.contains("frob land"), "quickstart reaches land");
    let (_tmp, config, work) = sandbox();
    run_script(&script, &work, &config);
}

/// The ticket-branch guide runs end to end: the ledger lands on `frob-tickets` and the worktree comes from the code branch.
// frob:ticket 01M4CTTSAZC93K94KNXH3WVSYM
#[test]
fn ticket_branch_guide_runs_in_a_fresh_repository() {
    let text = std::fs::read_to_string(repo_root().join("docs/guides/ticket-branch.md"))
        .expect("ticket-branch guide");
    let script = prepare(&sh_blocks(&text));
    assert!(
        script.contains("ticket branch init"),
        "guide creates the branch"
    );
    let (_tmp, config, work) = sandbox();
    run_script(&script, &work, &config);
}

/// The grimble guide runs end to end in a fresh repository: init, fmt, a failing check, the fix and a clean check.
// frob:ticket 01M4CTV91FGHN34XM00QQSAJAT
#[test]
fn grimble_guide_runs_in_a_fresh_repository() {
    if !bin_dir().join("grimble").exists() {
        assert!(
            std::env::var_os("CI").is_none(),
            "grimble must be built in CI"
        );
        // A local `-p frob-cli` run does not build the siblings.
        return;
    }
    let text =
        std::fs::read_to_string(repo_root().join("docs/guides/grimble.md")).expect("grimble guide");
    let script = prepare(&sh_blocks(&text));
    assert!(script.contains("grimble init"), "guide initialises grimble");
    let (_tmp, config, work) = sandbox();
    run_script(&script, &work, &config);
}

/// The crunk quickstart runs end to end in an empty directory: init, a failing check, fix, explain and a waiver.
// frob:ticket 01M96B8NK96XGRATNBMTWYHJ20
#[test]
fn crunk_quickstart_runs_in_a_fresh_directory() {
    if !bin_dir().join("crunk").exists() {
        assert!(
            std::env::var_os("CI").is_none(),
            "crunk must be built in CI"
        );
        // A local `-p frob-cli` run does not build the siblings.
        return;
    }
    let text = std::fs::read_to_string(repo_root().join("docs/guides/crunk-quickstart.md"))
        .expect("crunk quickstart");
    let script = prepare(&sh_blocks(&text));
    assert!(script.contains("crunk init"), "guide initialises crunk");
    let (_tmp, config, work) = sandbox();
    run_script(&script, &work, &config);
}

/// GitHub-style slug of a heading.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// Markdown link targets `](target)` in `text`.
fn link_targets(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut rest = line;
        while let Some(i) = rest.find("](") {
            rest = &rest[i + 2..];
            if let Some(j) = rest.find(')') {
                out.push(rest[..j].to_owned());
                rest = &rest[j..];
            }
        }
    }
    out
}

/// Every relative link (and `#anchor`) in the README and the guides points at something that exists.
#[test]
fn every_readme_and_guide_link_resolves() {
    let root = repo_root();
    let mut files = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guides")).expect("guides") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "md") {
            files.push(path);
        }
    }
    let mut broken = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).expect("read");
        for target in link_targets(&text) {
            if target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            let (path_part, anchor) = match target.split_once('#') {
                Some((p, a)) => (p, Some(a)),
                None => (target.as_str(), None),
            };
            let dest = if path_part.is_empty() {
                file.clone()
            } else {
                file.parent().expect("parent").join(path_part)
            };
            if !dest.exists() {
                broken.push(format!("{}: {target}", Shown::of(file)));
                continue;
            }
            if let (Some(anchor), true) = (anchor, dest.is_file())
                && !has_heading(&dest, anchor)
            {
                broken.push(format!("{}: {target} (no such heading)", Shown::of(file)));
            }
        }
    }
    assert!(broken.is_empty(), "broken links:\n{}", broken.join("\n"));
}

/// True when the markdown file at `dest` has a heading whose slug is `anchor`.
fn has_heading(dest: &Path, anchor: &str) -> bool {
    let body = std::fs::read_to_string(dest).expect("read target");
    body.lines()
        .filter_map(|l| l.strip_prefix('#'))
        .any(|h| slug(h.trim_start_matches('#')) == anchor)
}

/// The text of the v1 upgrade guide.
fn upgrade_guide() -> String {
    std::fs::read_to_string(repo_root().join("docs/migration/upgrade-from-v1.md"))
        .expect("upgrade guide")
}

/// The upgrade guide carries a merge recipe that takes main's `tickets/` tree and says what `-X no-renames` does.
// frob:ticket 01M4GK56B7ADTTC87X31CR03NE
#[test]
fn upgrade_guide_has_the_v1_branch_merge_recipe() {
    let text = upgrade_guide();
    for needle in [
        "## Merge v2 main into a v1 branch",
        "git merge --no-commit --no-ff origin/main",
        "git checkout origin/main -- tickets",
        "git diff --quiet origin/main HEAD -- tickets",
        "-X no-renames",
        "rename detection",
        "No ticket data is lost",
    ] {
        assert!(text.contains(needle), "guide lacks {needle}");
    }
}

/// The upgrade guide says 0.532.0 is on `PyPI` and no longer calls it unpublished.
// frob:ticket 01M4GK56B7ADTTC87X31CR03NE
#[test]
fn upgrade_guide_says_0_532_0_is_published() {
    let text = upgrade_guide();
    assert!(
        text.contains("0.532.0 is on PyPI"),
        "states it is published"
    );
    for stale in [
        "not published yet",
        "is published,",
        "once 0.532.0 is published",
    ] {
        assert!(!text.contains(stale), "stale wording: {stale}");
    }
}

/// The upgrade guide maps every v1 `frob.toml` table and the directive rewrites.
// frob:ticket 01M4GK56B7ADTTC87X31CR03NE
#[test]
fn upgrade_guide_maps_every_v1_key_and_directive() {
    let text = upgrade_guide();
    for needle in [
        "## Migrate frob.toml",
        "`check_base` | `[check] base`",
        "`min_frob_version` | removed",
        "`[dup]`",
        "`[arch]`",
        "`[[docblocks.commands]]`",
        "`[[refs.entrypoint]]`",
        "`[gates.severity]`",
        "`[gates.ratchet]`",
        "`[testing]`",
        "`[[test.runner]]`",
        "`[[native]]`",
        "`[profile]`",
        "`[tickets] default_milestone`",
        "`[strata]`",
        "`[vet]`",
        "`[clean]`",
        "`[fuzz] enforce`",
        "`[release] dev_version_bump`",
        "frob:accept RULE because=",
        "frob:defer RULE because=",
        "The `frob:tests` direction flips",
    ] {
        assert!(text.contains(needle), "guide lacks {needle}");
    }
}
