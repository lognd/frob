//! The page checker for tutorial topics: frontmatter, fence rules, budgets, graph, names and status.
//!
//! Locks a, b and e of docs/design/shared/tutorial.md section 4a. This module judges the text;
//! the product tests supply the registries ([`Known`]) and run each example fence with the real
//! tool, so a page can be wrong in neither way.
// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use std::collections::{BTreeMap, BTreeSet};

use crate::tutorial_page::{Fence, Page, Status, fences, normalize, parse_page, tokens};

/// Token budget of a topic page.
pub const TOPIC_TOKENS: usize = 600;
/// Token budget of the cheat sheet.
pub const CHEAT_TOKENS: usize = 700;
/// Token budget of the menu.
pub const MENU_TOKENS: usize = 250;
/// Longest body of a topic page, in lines.
pub const TOPIC_LINES: usize = 40;
/// Most `sh no-run` fences a product may ship; a test fails if the count passes it.
pub const NO_RUN_CEILING: usize = 0;

/// The fence languages a page may use.
const LANGS: [&str; 3] = ["grmb", "sh", "text"];

/// What a product knows: the registries a page is checked against.
#[derive(Debug, Clone, Default)]
pub struct Known {
    /// The product command name (`grimble`).
    pub product: String,
    /// Every leaf verb path with the long flags it accepts (`Cli::verb_flags`).
    pub verbs: BTreeMap<String, BTreeSet<String>>,
    /// Rule ids that have a page.
    pub rules: BTreeSet<String>,
    /// The vocabulary: reserved words, planning words and any other bare word a page may name.
    pub words: BTreeSet<String>,
    /// Words, ids, verbs and flags known to be unbuilt (`docs/tutorial/planned-words.txt`).
    pub planned: BTreeSet<String>,
    /// The text of every command, flag and rule page, for lock d (`cli_definitions` plus `rule:ID`).
    pub defs: BTreeMap<String, String>,
}

/// One defect found in a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The topic id.
    pub topic: String,
    /// 1-based line in the topic file (1 when the defect is about the whole page).
    pub line: usize,
    /// The check that failed (`TUT040`).
    pub code: &'static str,
    /// What is wrong and how to fix it.
    pub message: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}:{}: {} {}",
            self.topic, self.line, self.code, self.message
        )
    }
}

/// The outcome of checking a topic set.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// Every defect, in page then line order.
    pub problems: Vec<Problem>,
    /// Per topic, the names it uses (`cmd:`, `flag:`, `rule:`, `word:` keys), built or planned.
    pub uses: BTreeMap<String, BTreeSet<String>>,
    /// Per topic, the computed status and the planned words behind it.
    pub status: BTreeMap<String, (Status, Vec<String>)>,
    /// Count of `sh no-run` fences across the set.
    pub no_run: usize,
}

impl Report {
    /// The defects as one text per line, empty when the set is clean.
    pub fn render(&self) -> String {
        self.problems
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

struct Sink<'a> {
    topic: &'a str,
    out: &'a mut Vec<Problem>,
}

impl Sink<'_> {
    fn add(&mut self, line: usize, code: &'static str, message: impl Into<String>) {
        self.out.push(Problem {
            topic: self.topic.to_owned(),
            line,
            code,
            message: message.into(),
        });
    }
}

/// The names a page uses, split into those the registries know and those the planned list excuses.
#[derive(Debug, Default)]
struct Names {
    built: BTreeSet<String>,
    planned: BTreeSet<String>,
}

/// True when `word` looks like a rule id: 2 to 8 capitals then three digits.
fn is_rule_id(word: &str) -> bool {
    let letters = word.chars().take_while(char::is_ascii_uppercase).count();
    (2..=8).contains(&letters)
        && word.len() == letters + 3
        && word[letters..].chars().all(|c| c.is_ascii_digit())
}

/// Every rule id written in `line`.
fn rule_ids(line: &str) -> Vec<String> {
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| is_rule_id(w))
        .map(str::to_owned)
        .collect()
}

/// The words of a shell line up to the first operator, quotes dropped.
fn command_words(line: &str) -> Vec<&str> {
    line.split_whitespace()
        .take_while(|w| !matches!(*w, "|" | "||" | "&&" | ";" | ">" | ">>" | "<" | "2>" | "&"))
        .filter(|w| !w.starts_with(['"', '\'']))
        .collect()
}

struct Checker<'a> {
    known: &'a Known,
    names: Names,
    pending: Vec<(usize, &'static str, String)>,
}

impl Checker<'_> {
    fn note(&mut self, key: String, raw: &str, built: bool) {
        if built {
            self.names.built.insert(key);
        } else if self.known.planned.contains(raw) {
            self.names.planned.insert(raw.to_owned());
        } else {
            self.pending
                .push((0, "TUT040", format!("`{raw}` is not a known name of {}; fix the spelling, or list it in docs/tutorial/planned-words.txt if it is not built yet", self.known.product)));
        }
    }

    fn flag(&mut self, verb: &str, word: &str) {
        let name = word.split('=').next().unwrap_or(word);
        let flags = self.known.verbs.get(verb);
        let found = flags.is_some_and(|f| f.contains(name.trim_start_matches("--")));
        self.note(format!("flag:{verb} {name}"), name, found);
    }

    /// Check one command, the words after the product name.
    fn command(&mut self, words: &[&str]) {
        let mut verb = String::new();
        for n in (1..=words.len().min(4)).rev() {
            let candidate = words[..n].join(" ");
            if self.known.verbs.contains_key(&candidate) {
                verb = candidate;
                break;
            }
        }
        let rest = &words[verb.split_whitespace().count()..];
        if verb.is_empty() {
            let first = words.first().copied().unwrap_or_default();
            if first.starts_with("--") {
                self.global_flag(first);
            } else if !first.is_empty() {
                let path = words.iter().take(2).copied().collect::<Vec<_>>().join(" ");
                let found = self.known.verbs.keys().any(|v| v == first);
                self.note(
                    format!("cmd:{first}"),
                    if found { first } else { &path },
                    found,
                );
            }
            return;
        }
        self.names.built.insert(format!("cmd:{verb}"));
        for w in rest.iter().filter(|w| w.starts_with("--")) {
            self.flag(&verb, w);
        }
    }

    fn global_flag(&mut self, word: &str) {
        let name = word.split('=').next().unwrap_or(word);
        let found = self
            .known
            .verbs
            .values()
            .any(|f| f.contains(name.trim_start_matches("--")));
        self.note(format!("flag:{name}"), name, found);
    }

    /// Check one backtick span.
    fn span(&mut self, span: &str) {
        let span = span.trim();
        let product = format!("{} ", self.known.product);
        if let Some(rest) = span.strip_prefix(&product) {
            let words = command_words(rest);
            self.command(&words);
        } else if span.starts_with("--") && !span.contains(' ') {
            self.global_flag(span);
        } else if is_rule_id(span) {
            // Rule ids are collected for the whole body by `rule_names`.
        } else if !span.is_empty() && span.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            let found = self.known.words.contains(span);
            self.note(format!("word:{span}"), span, found);
        }
    }

    /// Check one line of a `sh` fence.
    fn shell_line(&mut self, line: &str) {
        let line = line.trim_start().trim_start_matches("$ ");
        let product = format!("{} ", self.known.product);
        if let Some(rest) = line.strip_prefix(&product) {
            let words = command_words(rest);
            self.command(&words);
        }
    }

    fn rule(&mut self, id: &str) {
        let found = self.known.rules.contains(id);
        self.note(format!("rule:{id}"), id, found);
    }
}

/// The spans of one prose line (text between single backticks).
fn spans(line: &str) -> Vec<&str> {
    line.split('`').skip(1).step_by(2).collect()
}

/// Walk the body: spans outside fences, `sh` fence lines and every rule id; returns the problem lines.
fn scan_names(
    page: &Page,
    all_fences: &[Fence],
    known: &Known,
) -> (Names, Vec<(usize, &'static str, String)>) {
    let mut ck = Checker {
        known,
        names: Names::default(),
        pending: Vec::new(),
    };
    let mut in_fence = false;
    for (i, line) in page.body.lines().enumerate() {
        let line_no = page.body_line + i;
        let before = ck.pending.len();
        if line.starts_with("```") {
            in_fence = !in_fence;
        } else if !in_fence {
            for span in spans(line) {
                ck.span(span);
            }
        }
        for id in rule_ids(line) {
            ck.rule(&id);
        }
        for p in &mut ck.pending[before..] {
            p.0 = line_no;
        }
    }
    for fence in all_fences.iter().filter(|f| f.lang == "sh") {
        let before = ck.pending.len();
        for line in fence.source.lines() {
            ck.shell_line(line);
        }
        for p in &mut ck.pending[before..] {
            p.0 = fence.line;
        }
    }
    (ck.names, ck.pending)
}

fn check_fences(page: &Page, all: &[Fence], known: &Known, sink: &mut Sink<'_>) -> usize {
    let mut no_run = 0;
    let planned_page = page.front.status == Status::Planned;
    for f in all {
        if !LANGS.contains(&f.lang.as_str()) {
            sink.add(
                f.line,
                "TUT010",
                format!("fence language `{}` is not one of grmb, sh, text", f.lang),
            );
        }
        if f.runnable() && (planned_page || f.in_planned_section()) {
            sink.add(f.line, "TUT013", "a planned page or `planned` section may not hold a runnable fence; show it as ```text");
        }
        match f.lang.as_str() {
            "grmb" => grmb_fence(f, sink),
            "sh" if f.attr("no-run").is_some() => {
                no_run += 1;
                if !f.source.starts_with("# no-run:") {
                    sink.add(
                        f.line,
                        "TUT012",
                        "a `sh no-run` fence starts with a `# no-run: reason` line",
                    );
                }
            }
            "text" if !planned_page && !f.in_planned_section() => text_fence(f, known, sink),
            _ => {}
        }
    }
    no_run
}

fn grmb_fence(f: &Fence, sink: &mut Sink<'_>) {
    match f.attr("expect") {
        Some("clean") => {}
        Some("fire") if f.attr("rule").is_some() => {}
        Some("fire") => sink.add(f.line, "TUT011", "`expect=fire` needs `rule=ID`"),
        _ => sink.add(
            f.line,
            "TUT011",
            "a `grmb` fence says `expect=clean` or `expect=fire rule=ID`",
        ),
    }
}

fn text_fence(f: &Fence, known: &Known, sink: &mut Sink<'_>) {
    let starts_statement = f.source.lines().any(|l| {
        l.split_whitespace()
            .next()
            .is_some_and(|w| known.words.contains(w))
    });
    if starts_statement {
        sink.add(f.line, "TUT014", "a `text` fence in a built page holds a model statement; make it a runnable fence or move it under a `planned` heading");
    }
}

fn check_budget(id: &str, page: &Page, sink: &mut Sink<'_>) {
    let (limit, lines) = match id {
        "menu" => (MENU_TOKENS, usize::MAX),
        "cheat" => (CHEAT_TOKENS, usize::MAX),
        _ => (TOPIC_TOKENS, TOPIC_LINES),
    };
    let used = tokens(page);
    if used > limit {
        sink.add(
            1,
            "TUT020",
            format!("{used} tokens is over the {limit} budget; cut text"),
        );
    }
    let count = page.body.lines().count();
    if count > lines {
        sink.add(
            1,
            "TUT021",
            format!("{count} body lines is over the {lines} line limit"),
        );
    }
}

fn check_front(id: &str, page: &Page, sink: &mut Sink<'_>) {
    if page.front.id != id {
        sink.add(
            1,
            "TUT001",
            format!(
                "frontmatter id `{}` must equal the file name `{id}`",
                page.front.id
            ),
        );
    }
    if id != "menu" && page.front.status != Status::Built && page.front.slice.is_none() {
        sink.add(1, "TUT002", "a planned or partly page names its `slice:`");
    }
}

fn computed_status(names: &Names, has_runnable: bool, declared: Status) -> Status {
    match (names.planned.is_empty(), names.built.is_empty()) {
        (true, _) if declared == Status::Planned && !has_runnable => Status::Planned,
        (true, _) => Status::Built,
        (false, true) => Status::Planned,
        (false, false) => Status::Partly,
    }
}

fn check_status(
    id: &str,
    page: &Page,
    names: &Names,
    all: &[Fence],
    sink: &mut Sink<'_>,
) -> (Status, Vec<String>) {
    let has_runnable = all.iter().any(Fence::runnable);
    let computed = computed_status(names, has_runnable, page.front.status);
    let planned: Vec<String> = names.planned.iter().cloned().collect();
    if id != "menu" && page.front.status != computed {
        sink.add(1, "TUT050", format!("frontmatter says `{}` but the words it uses make it `{}`; the status is derived, fix the page or the planned list", page.front.status.word(), computed.word()));
    } else if id != "menu" && computed == Status::Partly && page.front.planned != planned {
        sink.add(
            1,
            "TUT050",
            format!("`planned:` must list exactly: {}", planned.join(", ")),
        );
    }
    (computed, planned)
}

fn check_graph(pages: &BTreeMap<String, Page>, report: &mut Report) {
    let Some(menu) = pages.get("menu") else {
        report.problems.push(Problem {
            topic: "menu".into(),
            line: 1,
            code: "TUT031",
            message: "the set has no `menu` page".into(),
        });
        return;
    };
    for id in &menu.front.topics {
        if !pages.contains_key(id) {
            report.problems.push(Problem {
                topic: "menu".into(),
                line: 1,
                code: "TUT032",
                message: format!("menu lists `{id}` but no such topic file exists"),
            });
        }
    }
    for (id, page) in pages.iter().filter(|(id, _)| *id != "menu") {
        if !menu.front.topics.contains(id) {
            report.problems.push(Problem {
                topic: id.clone(),
                line: 1,
                code: "TUT031",
                message: "not reachable: the menu does not list it".into(),
            });
        }
        for (next, _) in &page.front.next {
            if !pages.contains_key(next) || next == "menu" {
                report.problems.push(Problem {
                    topic: id.clone(),
                    line: 1,
                    code: "TUT030",
                    message: format!(
                        "next `{next}` is not another topic (the menu is appended for you)"
                    ),
                });
            }
        }
    }
}

/// True when a planned entry now resolves in the registries (so it must leave the list).
fn built_now(entry: &str, known: &Known) -> bool {
    known.words.contains(entry)
        || known.rules.contains(entry)
        || known.verbs.contains_key(entry)
        || (entry.starts_with("--")
            && known
                .verbs
                .values()
                .any(|f| f.contains(entry.trim_start_matches("--"))))
}

/// Check a whole topic set (`(id, markdown)` pairs) against `known`.
pub fn check(files: &[(&str, &str)], known: &Known) -> Report {
    let mut report = Report::default();
    let mut pages = BTreeMap::new();
    for (id, text) in files {
        match parse_page(&normalize(text)) {
            Ok(page) => {
                pages.insert((*id).to_owned(), page);
            }
            Err(e) => report.problems.push(Problem {
                topic: (*id).to_owned(),
                line: 1,
                code: "TUT001",
                message: e,
            }),
        }
    }
    for (id, page) in &pages {
        check_page(id, page, known, &mut report);
    }
    check_graph(&pages, &mut report);
    for entry in known.planned.iter().filter(|e| built_now(e, known)) {
        report.problems.push(Problem {
            topic: "planned-words".into(),
            line: 1,
            code: "TUT051",
            message: format!(
                "`{entry}` is built now; remove it from docs/tutorial/planned-words.txt"
            ),
        });
    }
    report
        .problems
        .sort_by(|a, b| (&a.topic, a.line, a.code).cmp(&(&b.topic, b.line, b.code)));
    report
}

fn check_page(id: &str, page: &Page, known: &Known, report: &mut Report) {
    let all = fences(page);
    let (names, pending) = scan_names(page, &all, known);
    let mut problems = Vec::new();
    let mut sink = Sink {
        topic: id,
        out: &mut problems,
    };
    check_front(id, page, &mut sink);
    check_budget(id, page, &mut sink);
    report.no_run += check_fences(page, &all, known, &mut sink);
    for (line, code, message) in pending {
        sink.add(line, code, message);
    }
    let (status, planned) = check_status(id, page, &names, &all, &mut sink);
    report.problems.extend(problems);
    report.status.insert(id.to_owned(), (status, planned));
    let mut uses = names.built;
    check_defs(id, page, &uses, known, report);
    uses.extend(names.planned.into_iter().map(|p| format!("planned:{p}")));
    report.uses.insert(id.to_owned(), uses);
}

/// Lock d: the page's `defs:` equals the digest of the definitions of the names it uses now.
///
/// A page that names nothing with a definition, or a product with no definition table, is not judged.
// frob:ticket 01MA2PVZP3VY5YXE45S4QGXNXK
fn check_defs(id: &str, page: &Page, uses: &BTreeSet<String>, known: &Known, report: &mut Report) {
    if id == "menu" || known.defs.is_empty() {
        return;
    }
    let keys: Vec<&String> = uses
        .iter()
        .filter(|k| crate::tutorial_defs::lookup(&known.defs, k).is_some())
        .collect();
    if keys.is_empty() {
        return;
    }
    let now = crate::tutorial_defs::defs_digest(&known.defs, keys.iter().copied());
    if page.front.defs.as_deref() == Some(now.as_str()) {
        return;
    }
    let names = keys
        .iter()
        .map(|k| k.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    report.problems.push(Problem {
        topic: id.to_owned(),
        line: 1,
        code: "TUT060",
        message: format!(
            "a command, flag or rule this page uses changed since it was last read (or `defs:` is missing). Read what it says about {names} against `{} <verb> --help` and `{} explain RULE`, fix the page, then set `defs: {now}` in its frontmatter",
            known.product, known.product
        ),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> Known {
        let mut k = Known {
            product: "x".into(),
            ..Known::default()
        };
        k.verbs.insert(
            "check".into(),
            ["json".to_owned(), "text".to_owned()].into(),
        );
        k.rules.insert("CAP001".into());
        k.words.insert("node".into());
        k
    }

    const MENU: &str = "---\nid: menu\ntitle: Menu\ntopic: first\n---\n\nPick.\n";

    fn page(front_extra: &str, body: &str) -> String {
        format!("---\nid: first\ntitle: First\n{front_extra}---\n\n{body}\n")
    }

    fn run(first: &str, k: &Known) -> Report {
        check(&[("menu", MENU), ("first", first)], k)
    }

    fn codes(r: &Report) -> Vec<&'static str> {
        r.problems.iter().map(|p| p.code).collect()
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check
    #[test]
    fn a_good_page_is_clean_and_built() {
        let body = "Why. Run `x check --json` then see `node` and CAP001.\n\n```sh\nx check --text\n```\n\n```grmb expect=clean\nnode a;\n```";
        let r = run(&page("status: built\n", body), &known());
        assert!(r.problems.is_empty(), "{}", r.render());
        assert_eq!(r.status["first"].0, Status::Built);
        assert!(r.uses["first"].contains("flag:check --json"));
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check_defs
    #[test]
    fn touching_a_used_definition_fails_the_page_until_defs_is_updated() {
        let mut k = known();
        k.defs.insert("cmd:check".into(), "runs checks".into());
        k.defs.insert("rule:CAP001".into(), "page one".into());
        let body = "Run `x check` and read CAP001.";
        let missing = run(&page("status: built\n", body), &k);
        assert_eq!(codes(&missing), ["TUT060"], "{}", missing.render());
        let now = crate::tutorial_defs::defs_digest(&k.defs, &missing.uses["first"]);
        let ok = run(&page(&format!("status: built\ndefs: {now}\n"), body), &k);
        assert!(ok.problems.is_empty(), "{}", ok.render());
        k.defs.insert("rule:CAP001".into(), "page two".into());
        let touched = run(&page(&format!("status: built\ndefs: {now}\n"), body), &k);
        assert_eq!(codes(&touched), ["TUT060"], "{}", touched.render());
        assert!(touched.problems[0].message.contains("rule:CAP001"));
        k.defs.insert("rule:CAP002".into(), "unrelated".into());
        k.defs.insert("rule:CAP001".into(), "page one".into());
        let unrelated = run(&page(&format!("status: built\ndefs: {now}\n"), body), &k);
        assert!(unrelated.problems.is_empty(), "{}", unrelated.render());
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check
    #[test]
    fn an_unknown_flag_in_prose_fails() {
        let r = run(&page("status: built\n", "Run `x check --nope`."), &known());
        assert_eq!(codes(&r), ["TUT040"], "{}", r.render());
        assert!(r.problems[0].message.contains("--nope"));
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check
    #[test]
    fn an_unknown_command_rule_and_word_fail() {
        let body = "`x bogus`, `FAKE001` and `nodee`.";
        let r = run(&page("status: built\n", body), &known());
        assert_eq!(codes(&r), ["TUT040", "TUT040", "TUT040"], "{}", r.render());
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check
    #[test]
    fn a_planned_word_forces_the_status_down() {
        let mut k = known();
        k.planned.insert("survives".into());
        let r = run(
            &page("status: built\n", "A `survives` clause and `node`."),
            &k,
        );
        assert_eq!(codes(&r), ["TUT050"], "{}", r.render());
        assert_eq!(r.status["first"].0, Status::Partly);
        let ok = run(
            &page(
                "status: partly\nslice: L12\nplanned: survives\n",
                "A `survives` clause and `node`.",
            ),
            &k,
        );
        assert!(ok.problems.is_empty(), "{}", ok.render());
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check
    #[test]
    fn a_stale_planned_entry_must_leave_the_list() {
        let mut k = known();
        k.planned.insert("node".into());
        let r = run(&page("status: built\n", "Plain."), &k);
        assert_eq!(codes(&r), ["TUT051"], "{}", r.render());
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check_fences
    #[test]
    fn fence_rules_fire() {
        let body = "```grmb\nnode a;\n```\n\n```grmb expect=fire\nnode a;\n```\n\n```sh no-run\nx check\n```\n\n```toml\na=1\n```\n\n```text\nnode a;\n```";
        let r = run(&page("status: built\n", body), &known());
        let mut c = codes(&r);
        c.sort_unstable();
        assert_eq!(
            c,
            ["TUT010", "TUT011", "TUT011", "TUT012", "TUT014"],
            "{}",
            r.render()
        );
        assert_eq!(r.no_run, 1);
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check_fences
    #[test]
    fn a_planned_page_may_not_hold_a_runnable_fence() {
        let r = run(
            &page("status: planned\nslice: L3\n", "```sh\nx check\n```"),
            &known(),
        );
        assert!(codes(&r).contains(&"TUT013"), "{}", r.render());
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check_budget
    #[test]
    fn an_over_budget_page_fails() {
        let long = "word ".repeat(700);
        let r = run(&page("status: built\n", &long), &known());
        assert!(codes(&r).contains(&"TUT020"), "{}", r.render());
    }

    // frob:tests crates/gob-cli/src/tutorial_check.rs::check_graph
    #[test]
    fn graph_defects_fire() {
        let r = run(
            &page("status: built\nnext: ghost | Ghost\n", "Plain."),
            &known(),
        );
        assert_eq!(codes(&r), ["TUT030"], "{}", r.render());
        let lone = check(
            &[
                ("menu", MENU),
                ("first", &page("status: built\n", "x")),
                ("other", "---\nid: other\ntitle: O\n---\n\nx\n"),
            ],
            &known(),
        );
        assert!(codes(&lone).contains(&"TUT031"), "{}", lone.render());
    }
}
