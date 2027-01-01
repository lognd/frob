//! `rule test|check|word list|word show|fmt|new|why`: the rule verbs frob and grimble both register, as one macro.
//!
//! The verb derive needs a literal `product = "..."`, so the shared source is a macro each product
//! invokes once: [`rule_verbs!`](crate::rule_verbs).

// frob:ticket 01M6EXZE3ARQ1855G1KSNCFGZ5

/// Define the `Rule*` verb structs for one product.
///
/// `$product` is the product name literal; `$render` is `fn(Payload<T>, Vec<String>) -> Payload<T>`
/// attaching the product's text rows (plain `with_rendered`, or colour-decorated).
#[macro_export]
macro_rules! rule_verbs {
    ($product:literal, $render:path, $schema:expr) => {

    use gob_path::Shown;
    use std::fmt::Write as _;
    use std::path::Path;

    use gob_cli::clap::{ArgMatches, Command as ClapCommand};
    use gob_cli::{CliError, Command, Context, Outcome, Payload};
    use $crate::gob_plan::verbs::catalog::{CatalogResult, lookup};
    use $crate::gob_plan::verbs::check::{FileCheck, RuleCost, check_source_with};
    use $crate::gob_plan::verbs::fmt::{Formatted, format_text};
    use $crate::gob_plan::verbs::test::{FileTest, test_file};
    use $crate::gob_plan::verbs::{Diag, discover_rules};
    use schemars::JsonSchema;
    use serde::Serialize;

    /// The rule files to act on: the named paths, else every `.grl` file under the workspace root.
    fn rule_files(
        ctx: &Context,
        paths: &[String],
    ) -> Result<(std::path::PathBuf, Vec<String>), CliError> {
        if paths.is_empty() {
            let root = $crate::workspace::locate_root($product, &ctx.cwd);
            let found = discover_rules(&root, &root)
                .map_err(|e| CliError::internal(format!("cannot search for .grl files: {e}")))?;
            Ok((root, found))
        } else {
            let mut v = paths.to_vec();
            v.sort();
            v.dedup();
            Ok((ctx.cwd.clone(), v))
        }
    }

    fn read_rule(base: &Path, path: &str) -> Result<String, CliError> {
        std::fs::read_to_string(base.join(path))
            .map_err(|e| CliError::Usage(format!("cannot read rule file {path}: {e}")))
    }

    /// The optional positional rule file list shared by the rule verbs.
    #[derive(Debug, Clone, clap::Args)]
    struct PathsArg {
        #[arg(
            num_args = 0..,
            value_name = "PATH",
            help = "Rule files; default every .grl file under the workspace root"
        )]
        paths: Vec<String>,
    }

    fn gate<T: Serialize>(message: String, data: &T) -> CliError {
        match serde_json::to_value(data) {
            Ok(value) => CliError::Gate {
                message,
                data: value,
                warnings: Vec::new(),
            },
            Err(e) => CliError::internal(e),
        }
    }

    // frob:ticket 01M973MDV943D07Y7NKH81A7VV
    fn diag_lines(path: &str, diags: &[Diag]) -> Vec<String> {
        diags
            .iter()
            .flat_map(|d| {
                let head = format!(
                    "{path}:{}:{}: {} {} {}",
                    d.line, d.col, d.severity, d.code, d.message
                );
                std::iter::once(head).chain(d.help.iter().map(|h| format!("    = help: {h}")))
            })
            .collect()
    }

    /// Run the examples of rule files; exits 1 when any example fails.
    #[derive(Debug, Clone, Default, gob_cli::Command)]
    #[command(
        verb = "rule test",
        next = "rule check",
        topic = "menu",
        example = "rule test rules/<id>.grl",
        product = $product,
        idempotent = true,
        exits(ok, negative, refused, usage, internal)
    )]
    pub struct RuleTest {
        paths: Vec<String>,
    }

    /// Output of `rule test`.
    #[derive(Debug, Clone, Serialize, JsonSchema)]
    pub struct RuleTestData {
        /// One entry per rule file, in path order.
        pub files: Vec<FileTest>,
        /// Examples that passed.
        pub passed: usize,
        /// Examples that failed or could not run, plus files that did not compile.
        pub failed: usize,
    }

    /// `RuleTest` flags.
    #[derive(Debug, Clone, clap::Args)]
    #[command(about = None, long_about = None)]
    struct RuleTestArgs {
        #[command(flatten)]
        paths: PathsArg,
    }

    impl Command for RuleTest {
        type Data = RuleTestData;

        fn configure(cmd: ClapCommand) -> ClapCommand {
            gob_cli::augment::<RuleTestArgs>(cmd)
        }

        fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
            let a = gob_cli::parse::<RuleTestArgs>(m)?;
            Ok(Self {
                paths: a.paths.paths,
            })
        }

        // frob:ticket 01M963DHJ1HRNWM1K1YCKW15RP
        fn run(&self, ctx: &Context) -> Outcome<RuleTestData> {
            let (base, paths) = rule_files(ctx, &self.paths)?;
            let (mut files, mut rows) = (Vec::new(), Vec::new());
            let mut first_error: Option<String> = None;
            let (mut passed, mut failed, mut broken) = (0, 0, 0);
            for path in paths {
                let result = test_file(&path, &read_rule(&base, &path)?);
                rows.extend(diag_lines(&path, &result.diagnostics));
                for e in &result.examples {
                    rows.push(e.text());
                    rows.extend(e.diff.lines().map(|l| format!("    {l}")));
                    if e.status == "ok" {
                        passed += 1;
                    } else {
                        failed += 1;
                    }
                }
                if result.diagnostics.iter().any(|d| d.severity == "error") {
                    failed += 1;
                    broken += 1;
                    // The compile error is the cause: lead the summary with it (file:line:col).
                    if let Some(d) = result.diagnostics.iter().find(|d| d.severity == "error") {
                        first_error.get_or_insert(format!(
                            "{path}:{}:{}: {} {}",
                            d.line, d.col, d.code, d.message
                        ));
                    }
                }
                files.push(result);
            }
            let data = RuleTestData {
                files,
                passed,
                failed,
            };
            if failed > 0 {
                let head = match first_error {
                    Some(first) if broken == failed => {
                        format!("{broken} rule file(s) did not compile, first: {first}")
                    }
                    Some(first) => format!(
                        "{} example(s) failed and {broken} rule file(s) did not compile, first: {first}",
                        failed - broken
                    ),
                    None => format!("{failed} example(s) failed"),
                };
                let message = format!("{head}\n{}", rows.join("\n"));
                return Err(gate(message, &data));
            }
            Ok($render(Payload::new(data), rows))
        }
    }

    /// Compile rule files and print each rule's cost class and prefilter; exits 1 on a compile error.
    #[derive(Debug, Clone, Default, gob_cli::Command)]
    #[command(
        verb = "rule check",
        next = "rule test",
        topic = "menu",
        example = "rule check",
        product = $product,
        idempotent = true,
        exits(ok, negative, refused, usage, internal)
    )]
    pub struct RuleCheck {
        paths: Vec<String>,
    }

    /// Output of `rule check`.
    #[derive(Debug, Clone, Serialize, JsonSchema)]
    pub struct RuleCheckData {
        /// One entry per rule file, in path order.
        pub files: Vec<FileCheck>,
    }

    /// `RuleCheck` flags.
    #[derive(Debug, Clone, clap::Args)]
    #[command(about = None, long_about = None)]
    struct RuleCheckArgs {
        #[command(flatten)]
        paths: PathsArg,
    }

    impl Command for RuleCheck {
        type Data = RuleCheckData;

        fn configure(cmd: ClapCommand) -> ClapCommand {
            gob_cli::augment::<RuleCheckArgs>(cmd)
        }

        fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
            let a = gob_cli::parse::<RuleCheckArgs>(m)?;
            Ok(Self {
                paths: a.paths.paths,
            })
        }

        fn run(&self, ctx: &Context) -> Outcome<RuleCheckData> {
            let (base, paths) = rule_files(ctx, &self.paths)?;
            let (mut files, mut rows) = (Vec::new(), Vec::new());
            for path in paths {
                let result = check_source_with(&path, &read_rule(&base, &path)?, $schema);
                rows.extend(diag_lines(&path, &result.diagnostics));
                rows.extend(result.rules.iter().map(RuleCost::text));
                files.push(result);
            }
            let data = RuleCheckData { files };
            if data.files.iter().any(|f| !f.ok()) {
                return Err(gate(
                    format!("rule files do not compile\n{}", rows.join("\n")),
                    &data,
                ));
            }
            Ok($render(Payload::new(data), rows))
        }
    }

    /// List every catalog word (kind, verb and flag) a rule may name.
    #[derive(Debug, Clone, Default, gob_cli::Command)]
    #[command(
        verb = "rule word list",
        next = "rule word show <word>",
        topic = "menu",
        example = "rule word list",
        product = $product,
        idempotent = true,
        exits(ok, negative, usage, internal)
    )]
    pub struct RuleWordList {}

    impl Command for RuleWordList {
        type Data = CatalogResult;

        fn configure(cmd: ClapCommand) -> ClapCommand {
            cmd
        }

        fn from_matches(_m: &ArgMatches) -> Result<Self, CliError> {
            Ok(Self {})
        }

        // frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
        fn run(&self, _ctx: &Context) -> Outcome<CatalogResult> {
            catalog_outcome(None)
        }
    }

    /// Print one catalog word (kind, verb or flag); an unknown word gets a suggestion.
    #[derive(Debug, Clone, Default, gob_cli::Command)]
    #[command(
        verb = "rule word show",
        next = "rule new <id> --from <file:line>",
        topic = "menu",
        example = "rule word show test",
        product = $product,
        idempotent = true,
        exits(ok, negative, usage, internal)
    )]
    pub struct RuleWordShow {
        word: String,
    }

    /// `RuleWordShow` flags.
    #[derive(Debug, Clone, clap::Args)]
    #[command(about = None, long_about = None)]
    struct CatalogArgs {
        #[arg(value_name = "WORD", help = "The word to look up")]
        word: String,
    }

    impl Command for RuleWordShow {
        type Data = CatalogResult;

        fn configure(cmd: ClapCommand) -> ClapCommand {
            gob_cli::augment::<CatalogArgs>(cmd)
        }

        fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
            let a = gob_cli::parse::<CatalogArgs>(m)?;
            Ok(Self { word: a.word })
        }

        // frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
        fn run(&self, _ctx: &Context) -> Outcome<CatalogResult> {
            catalog_outcome(Some(&self.word))
        }
    }

    /// The usage error for a word the catalog does not hold.
    fn unknown_word(word: &str, near: Option<&String>) -> CliError {
        let message = match near {
            Some(near) => format!("unknown catalog word `{word}`; did you mean `{near}`?"),
            None => format!("unknown catalog word `{word}`; run `rule word list` to list the words"),
        };
        CliError::Usage(message)
    }

    /// One text row of a catalog entry: class, word, summary, then its fields.
    fn catalog_row(e: &$crate::gob_plan::verbs::catalog::Entry) -> String {
        let mut row = format!("{:<5} {:<14} {}", e.class, e.word, e.summary);
        for f in &e.fields {
            let _ = write!(row, "\n            .{} ({}) e.g. {}", f.name, f.ty, f.example);
        }
        row
    }

    /// Look the word up (all words for `None`) and render the entries.
    fn catalog_outcome(word: Option<&str>) -> Outcome<CatalogResult> {
        let result = lookup(word);
        if result.entries.is_empty() {
            return Err(unknown_word(word.unwrap_or_default(), result.did_you_mean.as_ref()));
        }
        let rows = result.entries.iter().map(catalog_row).collect();
        Ok($render(Payload::new(result), rows))
    }

    /// Rewrite rule files to the canonical layout; `--check` only reports and exits 1 on a difference.
    #[derive(Debug, Clone, Default, gob_cli::Command)]
    #[command(
        verb = "rule fmt",
        next = "rule check",
        topic = "menu",
        example = "rule fmt --check",
        product = $product,
        idempotent = true,
        exits(ok, negative, refused, usage, internal)
    )]
    pub struct RuleFmt {
        check: bool,
        paths: Vec<String>,
    }

    /// Output of `rule fmt`.
    #[derive(Debug, Clone, Serialize, JsonSchema)]
    pub struct RuleFmtData {
        /// True under `--check` (nothing was written).
        pub check: bool,
        /// Files examined.
        pub files: usize,
        /// Files whose text is not canonical (rewritten unless `--check`).
        pub rewritten: Vec<String>,
        /// Files fmt could not format, with the reason.
        pub skipped: Vec<String>,
    }

    /// `RuleFmt` flags.
    #[derive(Debug, Clone, clap::Args)]
    #[command(about = None, long_about = None)]
    struct FmtArgs {
        #[arg(
            long,
            help = "Report non-canonical files and exit 1 instead of rewriting them"
        )]
        check: bool,
        #[command(flatten)]
        paths: PathsArg,
    }

    impl Command for RuleFmt {
        type Data = RuleFmtData;

        fn configure(cmd: ClapCommand) -> ClapCommand {
            gob_cli::augment::<FmtArgs>(cmd)
        }

        fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
            let a = gob_cli::parse::<FmtArgs>(m)?;
            Ok(Self {
                check: a.check,
                paths: a.paths.paths,
            })
        }

        fn run(&self, ctx: &Context) -> Outcome<RuleFmtData> {
            let (base, paths) = rule_files(ctx, &self.paths)?;
            let mut data = RuleFmtData {
                check: self.check,
                files: paths.len(),
                rewritten: Vec::new(),
                skipped: Vec::new(),
            };
            for path in &paths {
                match format_text(path, &read_rule(&base, path)?) {
                    Formatted::Unchanged => {}
                    Formatted::Skipped(why) => data.skipped.push(format!("{path}: {why}")),
                    Formatted::Changed(text) => {
                        data.rewritten.push(path.clone());
                        if !self.check {
                            std::fs::write(base.join(path), text)
                                .map_err(|e| CliError::internal(format!("cannot write {path}: {e}")))?;
                            tracing::info!(%path, "rule file formatted");
                        }
                    }
                }
            }
            if self.check && (!data.rewritten.is_empty() || !data.skipped.is_empty()) {
                let message = format!(
                    "{} file(s) not canonical, {} file(s) not formattable: {}",
                    data.rewritten.len(),
                    data.skipped.len(),
                    data.rewritten
                        .iter()
                        .chain(&data.skipped)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                return Err(gate(message, &data));
            }
            let skipped = data.skipped.clone();
            let already = data.rewritten.is_empty();
            let mut payload = Payload::new(data).with_already(already);
            payload.warnings = skipped;
            Ok(payload)
        }
    }

    // frob:ticket 01M3ZX7HCQYMTNB9S8ANCZA04W

    /// Scaffold `rules/ID.grl` from the code at `FILE:LINE`; `--dry-run` shows it without writing.
    #[derive(Debug, Clone, Default, gob_cli::Command)]
    #[command(
        verb = "rule new",
        next = "rule test",
        topic = "menu",
        example = "rule new <id> --from src/lib.rs:10 --dry-run",
        product = $product,
        dry_run,
        exits(ok, refused, usage, internal)
    )]
    pub struct RuleNew {
        id: String,
        location: String,
    }

    /// Output of `rule new`.
    #[derive(Debug, Clone, Serialize, JsonSchema)]
    pub struct RuleNewData {
        /// Where the rule file is (or would be, under `--dry-run`), relative to the workspace root.
        pub path: String,
        /// True when the file was written.
        pub written: bool,
        /// The code line the rule was built from.
        pub from: String,
        /// The snippet the rule looks for.
        pub snippet: String,
        /// The scaffolded text.
        pub text: String,
    }

    /// `RuleNew` flags.
    #[derive(Debug, Clone, clap::Args)]
    #[command(about = None, long_about = None)]
    struct NewArgs {
        #[arg(required = true, value_name = "ID", help = "Rule id, such as NOPE001")]
        id: String,
        #[arg(
            long = "from",
            required = true,
            value_name = "FILE:LINE",
            help = "The code to build the rule from"
        )]
        location: String,
    }

    impl Command for RuleNew {
        type Data = RuleNewData;

        fn configure(cmd: ClapCommand) -> ClapCommand {
            gob_cli::augment::<NewArgs>(cmd)
        }

        fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
            let a = gob_cli::parse::<NewArgs>(m)?;
            Ok(Self {
                id: a.id,
                location: a.location,
            })
        }

        fn run(&self, ctx: &Context) -> Outcome<RuleNewData> {
            let usage = |e: $crate::gob_plan::verbs::new::NewError| CliError::Usage(e.to_string());
            let (file, line) = $crate::gob_plan::verbs::new::parse_location(&self.location).map_err(usage)?;
            let source = std::fs::read_to_string(ctx.cwd.join(file))
                .map_err(|e| CliError::Usage(format!("cannot read {file}: {e}")))?;
            let rule = $crate::gob_plan::verbs::new::scaffold(&self.id, file, line, &source).map_err(usage)?;
            let root = $crate::workspace::locate_root($product, &ctx.cwd);
            let target = root.join(&rule.path);
            if !ctx.dry_run {
                if target.exists() {
                    return Err(CliError::Usage(format!("{} already exists", rule.path)));
                }
                if let Some(dir) = target.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| {
                        CliError::internal(format!("cannot create {}: {e}", Shown::of(dir)))
                    })?;
                }
                std::fs::write(&target, &rule.text)
                    .map_err(|e| CliError::internal(format!("cannot write {}: {e}", rule.path)))?;
                tracing::info!(path = %rule.path, "rule scaffolded");
            }
            Ok(Payload::new(RuleNewData {
                path: rule.path,
                written: !ctx.dry_run,
                from: rule.from,
                snippet: rule.snippet,
                text: rule.text,
            }))
        }
    }

    // frob:ticket 01M4PT1A52YR3QV6PYSGNC7N38

    /// Trace rule `ID` at `FILE:LINE`: the candidates there and the first clause that fails.
    #[derive(Debug, Clone, Default, gob_cli::Command)]
    #[command(
        verb = "rule why",
        next = "rule test",
        topic = "menu",
        example = "rule why <id> src/lib.rs:10",
        product = $product,
        idempotent = true,
        exits(ok, usage, internal)
    )]
    pub struct RuleWhy {
        id: String,
        location: String,
    }

    /// `RuleWhy` flags.
    #[derive(Debug, Clone, clap::Args)]
    #[command(about = None, long_about = None)]
    struct WhyArgs {
        #[arg(required = true, value_name = "ID", help = "Rule id, such as NOPE001")]
        id: String,
        #[arg(
            required = true,
            value_name = "FILE:LINE",
            help = "The source location to trace the rule at"
        )]
        location: String,
    }

    impl Command for RuleWhy {
        type Data = $crate::gob_plan::why::Why;

        fn configure(cmd: ClapCommand) -> ClapCommand {
            gob_cli::augment::<WhyArgs>(cmd)
        }

        fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
            let a = gob_cli::parse::<WhyArgs>(m)?;
            Ok(Self {
                id: a.id,
                location: a.location,
            })
        }

        // frob:ticket 01M973MDAPVMZ6FEV1J4TP77KS
        // frob:ticket 01M97F905GVZE5BBHXYAC3ESBJ
        fn run(&self, ctx: &Context) -> Outcome<$crate::gob_plan::why::Why> {
            let (file, line) = $crate::gob_plan::verbs::new::parse_location(&self.location)
                .map_err(|e| CliError::Usage(e.to_string()))?;
            let line = u32::try_from(line)
                .map_err(|_| CliError::Usage(format!("line {line} is out of range")))?;
            let lang = file.rsplit_once('.').map_or("", |(_, ext)| ext);
            let text = std::fs::read_to_string(ctx.cwd.join(file))
                .map_err(|e| CliError::Usage(format!("cannot read {file}: {e}")))?;
            let (base, paths) = rule_files(ctx, &[])?;
            let mut broken: Vec<String> = Vec::new();
            for path in paths {
                let src = read_rule(&base, &path)?;
                match $crate::gob_plan::verbs::why::why_source(&path, &src, &self.id, lang, &text, line) {
                    Err($crate::gob_plan::verbs::why::WhyVerbError::NoRule(_)) => {}
                    // A file that does not parse cannot hide the rule in another file: keep looking.
                    Err($crate::gob_plan::verbs::why::WhyVerbError::Parse) => broken.push(path),
                    Err(e) => return Err(CliError::Usage(format!("{path}: {e}"))),
                    Ok(why) => {
                        tracing::debug!(rule = %self.id, %path, line, "rule why traced");
                        let rows = why.lines();
                        return Ok($render(Payload::new(why), rows));
                    }
                }
            }
            let skipped = if broken.is_empty() {
                String::new()
            } else {
                format!(
                    " (skipped, they do not parse: {}; run `rule check`)",
                    broken.join(", ")
                )
            };
            Err(CliError::Usage(format!(
                "no rule `{}` in any .grl file under the workspace root{skipped}; `rule why` traces GRL rules, so a built-in rule written in Rust (such as PLAN003) or an embedded pack rule has nothing to trace: `explain {}` prints its page",
                self.id, self.id
            )))
        }
    }

    // frob:ticket 01MADYTJKVFXH33RCN8T2D1028

    /// Apply rule `ID`'s machine fixes to `FILE`; `--dry-run` shows the result without writing.
    #[derive(Debug, Clone, Default, gob_cli::Command)]
    #[command(
        verb = "rule fix",
        next = "rule test",
        topic = "menu",
        example = "rule fix <id> src/lib.rs --dry-run",
        product = $product,
        idempotent = true,
        exits(ok, usage, internal)
    )]
    pub struct RuleFix {
        id: String,
        file: String,
        dry_run: bool,
    }

    /// Output of `rule fix`.
    #[derive(Debug, Clone, Serialize, JsonSchema)]
    pub struct RuleFixData {
        /// The file the fixes were applied to.
        pub file: String,
        /// True when nothing was written.
        pub dry_run: bool,
        /// What the fixes produced; `text` is the file after the accepted edits.
        #[serde(flatten)]
        pub result: $crate::gob_plan::verbs::fix::FixResult,
    }

    /// `RuleFix` flags.
    #[derive(Debug, Clone, clap::Args)]
    #[command(about = None, long_about = None)]
    struct FixArgs {
        #[arg(required = true, value_name = "ID", help = "Rule id, such as NOPE001")]
        id: String,
        #[arg(required = true, value_name = "FILE", help = "The source file to fix")]
        file: String,
        #[arg(long, help = "Show the fixed text without writing the file")]
        dry_run: bool,
    }

    impl Command for RuleFix {
        type Data = RuleFixData;

        fn configure(cmd: ClapCommand) -> ClapCommand {
            gob_cli::augment::<FixArgs>(cmd)
        }

        fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
            let a = gob_cli::parse::<FixArgs>(m)?;
            Ok(Self {
                id: a.id,
                file: a.file,
                dry_run: a.dry_run,
            })
        }

        // frob:ticket 01MADYTJKVFXH33RCN8T2D1028
        fn run(&self, ctx: &Context) -> Outcome<RuleFixData> {
            let lang = self.file.rsplit_once('.').map_or("", |(_, ext)| ext);
            let text = std::fs::read_to_string(ctx.cwd.join(&self.file))
                .map_err(|e| CliError::Usage(format!("cannot read {}: {e}", self.file)))?;
            let (base, paths) = rule_files(ctx, &[])?;
            for path in paths {
                let src = read_rule(&base, &path)?;
                match $crate::gob_plan::verbs::fix::fix_rounds(&path, &src, &self.id, lang, &text) {
                    Err($crate::gob_plan::verbs::fix::FixVerbError::NoRule(_)
                        | $crate::gob_plan::verbs::fix::FixVerbError::Parse) => {}
                    Err(e) => return Err(CliError::Usage(format!("{path}: {e}"))),
                    Ok(result) => {
                        if result.changed && !self.dry_run {
                            std::fs::write(ctx.cwd.join(&self.file), &result.text).map_err(|e| {
                                CliError::internal(format!("cannot write {}: {e}", self.file))
                            })?;
                            tracing::info!(file = %self.file, rule = %self.id, "rule fix applied");
                        }
                        let mut rows = vec![format!(
                            "{}: {} fix edit(s) over {} round(s) {}{}",
                            self.file,
                            result.applied,
                            result.rounds,
                            if self.dry_run { "would apply" } else { "applied" },
                            if result.changed { "" } else { " (no change)" }
                        )];
                        rows.extend(result.note.clone());
                        let data = RuleFixData {
                            file: self.file.clone(),
                            dry_run: self.dry_run,
                            result,
                        };
                        return Ok($render(Payload::new(data), rows));
                    }
                }
            }
            Err(CliError::Usage(format!(
                "no rule `{}` with machine fixes in any .grl file that parses under the workspace root; run `rule check` to find broken rule files, or `rule test` to see its examples",
                self.id
            )))
        }
    }
    };
}
