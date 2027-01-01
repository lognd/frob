//! The clap root: global flags, verb registration, dispatch and exit codes.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Arg, ArgAction, ArgMatches};
use gob_diagnostics::{ColorChoice, ExitCode, is_tty};
use gob_rules::Audience;

use crate::command::{Command, Registered};
use crate::context::{ColorMode, Context, FormatChoice};
use crate::crumbs::{Crumbs, GroupDoc, with_epilogue};
use crate::env::Env;
use crate::error::CliError;
use crate::next_command::{Example, FailureCrumbs, close_enough, example_command};
use crate::render::{self, Execution};
use crate::schema_cmd::SchemaCmd;
use crate::serve::ServeCmd;

/// Register every verb type listed on `cli`, in order: `register_verbs!(cli, a::A, b::B)` is
/// `cli.register::<a::A>().register::<b::B>()`, so a product's verb table reads as a list.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
#[macro_export]
macro_rules! register_verbs {
    ($cli:expr, $($verb:ty),+ $(,)?) => {
        $cli$(.register::<$verb>())+
    };
}

/// A product's command-line root: global flags plus its registered verbs.
#[derive(Clone)]
pub struct Cli {
    pub(crate) product: &'static str,
    pub(crate) version: &'static str,
    pub(crate) verbs: Vec<Registered>,
    // frob:ticket 01M40FXV09GYGBH9YZZANDZXZ4
    guard: Option<Guard>,
    // frob:ticket 01M3ZX87VKDKC0N65NH77EBEJP
    presenter: Option<Presenter>,
    // frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
    pub(crate) groups: Vec<GroupDoc>,
}

/// A product's text-only presentation hooks; they add lines and never change an outcome or exit code.
#[derive(Clone, Copy)]
pub struct Presenter {
    /// A one-line next step for a successful verb: `(dotted verb, envelope data, context)`.
    pub next_step: fn(&str, &serde_json::Value, &Context) -> Option<String>,
    /// Extra help lines after a failure or unknown verb: `(working directory)`.
    pub failure_help: fn(&Path) -> Option<String>,
}

/// A product's precondition check, run after parsing and before a verb: `(verb path, context)`.
pub type Guard = fn(&str, &Context) -> Result<(), CliError>;

impl std::fmt::Debug for Cli {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cli")
            .field("product", &self.product)
            .field(
                "verbs",
                &self.verbs.iter().map(|v| v.meta.verb).collect::<Vec<_>>(),
            )
            .finish_non_exhaustive()
    }
}

impl Cli {
    /// A root for `product` with the built-in `schema` verb registered.
    pub fn new(product: &'static str, version: &'static str) -> Self {
        tracing::debug!(product, version, "cli root created");
        Self {
            product,
            version,
            verbs: Vec::new(),
            guard: None,
            presenter: None,
            groups: Vec::new(),
        }
        .register::<SchemaCmd>()
        .register::<ServeCmd>()
    }

    /// Run `guard` before every verb (not `--schema`); an `Err` stops the verb and is rendered.
    #[must_use]
    pub fn with_guard(mut self, guard: Guard) -> Self {
        self.guard = Some(guard);
        self
    }

    /// Add text-only presentation lines from `presenter` (JSON output is never touched).
    #[must_use]
    pub fn with_presenter(mut self, presenter: Presenter) -> Self {
        self.presenter = Some(presenter);
        self
    }

    // frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
    /// Describe verb groups (`ticket`, `ticket triage`): their one-liner and `--help` breadcrumbs.
    #[must_use]
    pub fn with_groups(mut self, groups: &[GroupDoc]) -> Self {
        self.groups.extend_from_slice(groups);
        self
    }

    /// Register verb `C` under the path declared in its metadata.
    #[must_use]
    pub fn register<C: Command>(mut self) -> Self {
        let verb = Registered::of::<C>();
        tracing::debug!(verb = verb.meta.verb, "verb registered");
        self.verbs.push(verb);
        self
    }

    /// Parse `args` (the program name is added for you), run, write the result, return the exit code.
    pub fn run<I, T>(&self, args: I) -> i32
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let exec = self.execute(args, None, true);
        if let Some(cwd) = &exec.serve_cwd {
            tracing::info!(product = self.product, cwd = ?cwd, "serve: MCP over stdio");
            let stdin = std::io::stdin();
            // frob:accept LOG001 because="the MCP stdio transport owns stdout as its wire protocol"
            let mut stdout = std::io::stdout();
            return match self.serve_mcp(stdin.lock(), &mut stdout, cwd) {
                Ok(()) => 0,
                Err(e) => {
                    tracing::error!(error = %e, "serve: transport failed");
                    ExitCode::Internal.code()
                }
            };
        }
        render::emit(&exec);
        exec.exit
    }

    // frob:ticket 01M4118NGH127F6DGVGS4GVE49
    /// Check a structured remedy against this CLI: its verb path must exist and accept every flag it names.
    ///
    /// # Errors
    /// Names the unknown verb path or the flag the verb does not accept.
    pub fn check_remedy(&self, command: &gob_diagnostics::RemedyCommand) -> Result<(), String> {
        let table = self.verb_flags();
        let path = command.verb_path();
        let Some(flags) = table.get(&path) else {
            let group = format!("{path} ");
            return if table.keys().any(|k| k.starts_with(&group)) {
                Ok(())
            } else {
                Err(format!("`{path}` is not a verb path"))
            };
        };
        match command.flags.iter().find(|f| !flags.contains(&f.name)) {
            Some(f) => Err(format!("`{path}` has no flag --{}", f.name)),
            None => Ok(()),
        }
    }

    // frob:ticket 01M40YQZF4422S88TN6992AN0Q
    /// Every verb path with the long flags it accepts (its own plus the global ones).
    ///
    /// Lets tests and doc checks verify that a quoted `product verb --flag` exists.
    pub fn verb_flags(
        &self,
    ) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
        let root = self.build(false);
        let globals: std::collections::BTreeSet<String> = root
            .get_arguments()
            .filter_map(|a| a.get_long().map(str::to_owned))
            .chain(["schema", "help", "version"].map(str::to_owned))
            .collect();
        let mut out = std::collections::BTreeMap::new();
        let mut stack: Vec<(String, &clap::Command)> = vec![(String::new(), &root)];
        while let Some((path, cmd)) = stack.pop() {
            let subs: Vec<_> = cmd.get_subcommands().collect();
            if subs.is_empty() {
                let mut flags = globals.clone();
                flags.extend(
                    cmd.get_arguments()
                        .filter_map(|a| a.get_long().map(str::to_owned)),
                );
                out.insert(path, flags);
                continue;
            }
            // A word that is both a verb and the head of deeper verbs (`refresh`, `refresh status`).
            if !path.is_empty() && !cmd.is_subcommand_required_set() {
                let mut flags = globals.clone();
                flags.extend(
                    cmd.get_arguments()
                        .filter_map(|a| a.get_long().map(str::to_owned)),
                );
                out.insert(path.clone(), flags);
            }
            for sub in subs {
                let next = if path.is_empty() {
                    sub.get_name().to_owned()
                } else {
                    format!("{path} {}", sub.get_name())
                };
                stack.push((next, sub));
            }
        }
        tracing::debug!(verbs = out.len(), "verb flag table built");
        out
    }

    /// Report a failure that happened before dispatch (exit 4) and return the code.
    pub fn fail_startup(&self, error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> i32 {
        let argv: Vec<OsString> = std::env::args_os().collect();
        let err = CliError::internal(error);
        let crumbs = self.failure_crumbs(None, &err);
        let exec = render::failure(None, &err, sniff_json(&argv), &crumbs);
        render::emit(&exec);
        exec.exit
    }

    fn global_args() -> Vec<Arg> {
        vec![
            Arg::new("format")
                .long("format")
                .value_name("FORMAT")
                .value_parser(clap::value_parser!(FormatChoice))
                .default_value("auto")
                .global(true)
                .help("Output format: json, text, md (markdown; refused on verbs without a markdown view), or auto (json when stdout is not a terminal)"),
            Arg::new("json")
                .long("json")
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Alias of --format json"),
            Arg::new("text")
                .long("text")
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Alias of --format text"),
            Arg::new("quiet")
                .short('q')
                .long("quiet")
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Suppress text output on success"),
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .action(ArgAction::Count)
                .global(true)
                .help("More logging on stderr (-v info, -vv debug, -vvv trace)"),
            Arg::new("color")
                .long("color")
                .value_name("WHEN")
                .value_parser(clap::value_parser!(ColorMode))
                .default_value("auto")
                .global(true)
                .help("Color text output: auto, always, never"),
            Arg::new("cwd")
                .long("cwd")
                .value_name("DIR")
                .value_parser(clap::value_parser!(PathBuf))
                .global(true)
                .help("Run as if started in DIR"),
            Arg::new("schema")
                .long("schema")
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Print the JSON schema of the verb's data and exit"),
        ]
    }

    // frob:ticket 01MA5YTNGJPHQR5WKTQJJZXYB8
    /// Build the clap tree: global flags, one nested subcommand per verb-path word.
    ///
    /// `relaxed` drops every verb argument's `required`, so `--schema` can be
    /// answered without the verb's positionals. The top-level help ends with the front-door lines.
    pub(crate) fn build(&self, relaxed: bool) -> clap::Command {
        let mut root = clap::Command::new(self.product)
            .version(self.version)
            .bin_name(self.product)
            .infer_long_args(false)
            .infer_subcommands(false)
            .subcommand_required(true)
            .arg_required_else_help(true)
            .after_help(help_epilogue(self.product))
            .args(Self::global_args());
        let mut tree = Node::default();
        for v in &self.verbs {
            tree.insert(v.meta.verb, v);
        }
        let shape = Shape {
            product: self.product,
            groups: &self.groups,
            relaxed,
        };
        for (name, node) in tree.children {
            root = root.subcommand(node.command(name, name, &shape));
        }
        root
    }

    /// The full pipeline without touching process streams.
    ///
    /// `default_cwd` replaces the process directory when `--cwd` is absent;
    /// `log` installs the global tracing subscriber (off for in-process tests).
    pub(crate) fn execute<I, T>(&self, args: I, default_cwd: Option<&Path>, log: bool) -> Execution
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        self.execute_with_env(args, default_cwd, log, Env::process())
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:ticket 01MAFYPJJSFAR40ZEHM7R8JQG5
    /// [`Cli::execute`] with an explicit [`Env`] (the process environment plus overrides).
    pub(crate) fn execute_with_env<I, T>(
        &self,
        args: I,
        default_cwd: Option<&Path>,
        log: bool,
        env: Env,
    ) -> Execution
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let mut full: Vec<OsString> = vec![OsString::from(self.product)];
        full.extend(args.into_iter().map(Into::into));
        let relaxed = wants_schema(&full);
        if let Some(negated) = crate::negate::split(&self.build(relaxed), &full) {
            tracing::debug!("negated flags: validating, then dropping them");
            let agent = crate::audience::detect_audience(|k| env.get(k)) == Audience::Agent;
            if let Err(e) = self.build(relaxed).try_get_matches_from(&negated.validate)
                && crate::negate::is_flag_error(e.kind())
            {
                return self.parse_failure(&e, &negated.validate, agent);
            }
            full = negated.effective;
        }
        let matches = match self.build(relaxed).try_get_matches_from(&full) {
            Ok(m) => m,
            Err(e) => {
                // A usage error already lists the valid values; generic next-command help adds nothing.
                let agent = crate::audience::detect_audience(|k| env.get(k)) == Audience::Agent;
                return self.parse_failure(&e, &full, agent);
            }
        };
        let (path, leaf) = leaf_of(&matches);
        let ctx = match self.context(leaf, default_cwd, log, env) {
            Ok(c) => c,
            Err(err) => {
                let crumbs = self.failure_crumbs(Some(&path), &err);
                return render::failure(None, &err, sniff_json(&full), &crumbs);
            }
        };
        let Some(verb) = self.verbs.iter().find(|v| v.meta.verb == path) else {
            let err = CliError::internal(format!("verb `{path}` parsed but not registered"));
            return render::failure(None, &err, ctx.json, &self.failure_crumbs(None, &err));
        };
        let dotted = path.replace(' ', ".");
        if path == ServeCmd::VERB && !leaf.get_flag("schema") {
            tracing::debug!(cwd = ?ctx.cwd, "serve requested");
            return Execution::serving(ctx.cwd.clone());
        }
        if leaf.get_flag("schema") {
            let text = serde_json::to_string_pretty(&(verb.schema)()).unwrap_or_default();
            return Execution::out(format!("{text}\n"));
        }
        if ctx.markdown() && !verb.meta.markdown {
            let supported = crate::meta::markdown_verbs(self.product);
            tracing::debug!(verb = %path, "--format md refused: no markdown view");
            let err = CliError::Usage(format!(
                "`{path}` has no markdown view; --format md is supported by: {}",
                if supported.is_empty() {
                    "no verb".to_owned()
                } else {
                    supported.join(", ")
                }
            ));
            return render::failure(
                Some(&dotted),
                &err,
                false,
                &self.failure_crumbs(Some(&path), &err),
            );
        }
        let span = tracing::info_span!("cli.verb", verb = %dotted);
        let _enter = span.enter();
        if let Some(guard) = self.guard
            && let Err(err) = guard(&path, &ctx)
        {
            tracing::debug!(error = %err, "guard refused the verb");
            return self.fail((&dotted, &path), &err, &ctx);
        }
        let mut exec = self.run_verb(verb, leaf, &ctx, &dotted);
        if let Some(note) = verb.meta.deprecation_note(self.product) {
            tracing::debug!(verb = %path, "deprecated alias used");
            exec.stderr.insert_str(0, &format!("{note}\n"));
        }
        exec
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    /// Run `verb` and render its outcome: the success view plus the presenter's next step, or the failure.
    fn run_verb(
        &self,
        verb: &Registered,
        leaf: &ArgMatches,
        ctx: &Context,
        dotted: &str,
    ) -> Execution {
        match (verb.run)(leaf, ctx) {
            Ok(erased) => {
                tracing::debug!(
                    findings = erased.findings.len(),
                    already = erased.already,
                    "verb ok"
                );
                // frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
                // A verb that names its own next command prints it; the presenter's line would repeat it.
                let step = self
                    .presenter
                    .filter(|_| !ctx.json && !ctx.quiet && !ctx.markdown())
                    .filter(|_| erased.next_command.is_none())
                    .and_then(|p| (p.next_step)(dotted, &erased.data, ctx));
                let mut exec =
                    render::success(dotted, erased, ctx.json, ctx.quiet, ctx.color, ctx.audience);
                if let Some(line) = step {
                    tracing::debug!(%line, "next step appended");
                    render::append_line(&mut exec.stdout, &line);
                }
                exec
            }
            Err(err) => {
                tracing::debug!(error = %err, "verb failed");
                let mut exec = self.fail((dotted, verb.meta.verb), &err, ctx);
                if !ctx.json && ctx.audience == Audience::Human && wants_failure_help(&err) {
                    self.add_failure_help(&mut exec, &ctx.cwd);
                }
                exec
            }
        }
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
    /// Render a verb's failure: the agent line in agent text mode, else the usual envelope or text.
    ///
    /// `verb` is the `(dotted name, verb path)` pair: the envelope names the first, crumbs use the second.
    fn fail(&self, verb: (&str, &str), err: &CliError, ctx: &Context) -> Execution {
        let crumbs = self.failure_crumbs(Some(verb.1), err);
        if !ctx.json && ctx.audience == Audience::Agent {
            return render::agent_failure(self.product, err, &crumbs);
        }
        render::failure(Some(verb.0), err, ctx.json, &crumbs)
    }

    // frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
    /// What a failure of the verb (or verb group) at `path` is rendered with: the product's `next`
    /// as the fill-in command, and for a usage error the path's registry example.
    fn failure_crumbs(&self, path: Option<&str>, err: &CliError) -> FailureCrumbs {
        let fallback = self
            .verbs
            .iter()
            .any(|v| v.meta.verb == "next")
            .then(|| gob_diagnostics::RemedyCommand::new(self.product, "next"));
        let example = path
            .filter(|_| render::is_usage(err))
            .and_then(|p| self.example_of(p));
        FailureCrumbs { fallback, example }
    }

    // frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
    /// The registry example of the verb or verb group at `path`, with the product word, and its structure.
    pub(crate) fn example_of(&self, path: &str) -> Option<Example> {
        let text = self.crumbs_of(path)?.example?;
        let command = example_command(&self.build(false), self.product, text);
        Some(Example {
            text: format!("{} {text}", self.product),
            command,
        })
    }

    /// The breadcrumbs declared for the verb at `path`, else for the verb group there.
    pub(crate) fn crumbs_of(&self, path: &str) -> Option<Crumbs> {
        self.verbs
            .iter()
            .find(|v| v.meta.verb == path)
            .map(|v| v.meta.crumbs)
            .or_else(|| {
                self.groups
                    .iter()
                    .find(|g| g.path == path)
                    .map(|g| g.crumbs)
            })
    }

    /// Append the presenter's failure help to a text failure's stderr.
    fn add_failure_help(&self, exec: &mut Execution, cwd: &Path) {
        if let Some(help) = self.presenter.and_then(|p| (p.failure_help)(cwd)) {
            tracing::debug!("failure help appended");
            render::append_line(&mut exec.stderr, &help);
        }
    }

    /// Resolve global flags into a [`Context`] and install logging.
    fn context(
        &self,
        leaf: &ArgMatches,
        default_cwd: Option<&Path>,
        log: bool,
        env: Env,
    ) -> Result<Context, CliError> {
        let format = match (leaf.get_flag("json"), leaf.get_flag("text")) {
            (true, true) => {
                return Err(CliError::Usage("--json and --text conflict".to_owned()));
            }
            (true, false) => FormatChoice::Json,
            (false, true) => FormatChoice::Text,
            (false, false) => leaf
                .get_one::<FormatChoice>("format")
                .copied()
                .unwrap_or(FormatChoice::Auto),
        };
        let json = match format {
            FormatChoice::Json => true,
            FormatChoice::Text | FormatChoice::Md => false,
            // frob:defer LOG001 because="tty probe only; no bytes are written" ticket=01M79PWQP03T5YH7QVM72KW077
            FormatChoice::Auto => !is_tty(&std::io::stdout()),
        };
        let color = match leaf
            .get_one::<ColorMode>("color")
            .copied()
            .unwrap_or(ColorMode::Auto)
        {
            ColorMode::Always => ColorChoice::Always,
            ColorMode::Never => ColorChoice::Never,
            ColorMode::Auto => {
                // frob:defer LOG001 because="tty probe only; no bytes are written" ticket=01M79PWQP03T5YH7QVM72KW077
                if is_tty(&std::io::stdout()) && env.get_os("NO_COLOR").is_none() {
                    ColorChoice::Always
                } else {
                    ColorChoice::Never
                }
            }
        };
        let verbosity = leaf.get_count("verbose");
        let cwd = resolve_cwd(leaf.get_one::<PathBuf>("cwd"), default_cwd)?;
        if log {
            match gob_log::init(self.product, verbosity, json) {
                Ok(()) => {}
                Err(gob_log::InitError::AlreadyInitialized(_)) => {
                    tracing::debug!("logging already initialised");
                }
                Err(e) => return Err(CliError::Usage(e.to_string())),
            }
        }
        let dry_run = leaf
            .try_get_one::<bool>("dry_run")
            .ok()
            .flatten()
            .copied()
            .unwrap_or(false);
        Ok(Context {
            cwd,
            color,
            json,
            format: match (format, json) {
                (FormatChoice::Md, _) => FormatChoice::Md,
                (_, true) => FormatChoice::Json,
                (_, false) => FormatChoice::Text,
            },
            verbosity,
            quiet: leaf.get_flag("quiet"),
            dry_run,
            audience: crate::audience::detect_audience(|k| env.get(k)),
            clock: std::sync::Arc::new(gob_time::SystemClock::pin()),
            env,
        })
    }

    // frob:ticket 01M5XCVMQBQWARH7HT8RYHA0KY
    /// The subcommands of the verb group an unrecognized word was typed under (clap omits them).
    fn group_subcommands(&self, e: &clap::Error, argv: &[OsString]) -> Vec<String> {
        if e.kind() != ErrorKind::InvalidSubcommand {
            return Vec::new();
        }
        let root = self.build(false);
        let group = deepest_command(&root, argv);
        group
            .get_subcommands()
            .filter(|c| !c.is_hide_set())
            .map(|c| c.get_name().to_owned())
            .collect()
    }

    // frob:ticket 01M9PM3ZDMK2YPHXKFNX5RYPRY
    /// The long options of the verb an unexpected argument was typed under (clap lists none).
    fn valid_options(&self, e: &clap::Error, argv: &[OsString]) -> Vec<String> {
        if e.kind() != ErrorKind::UnknownArgument {
            return Vec::new();
        }
        let root = self.build(false);
        deepest_command(&root, argv)
            .get_arguments()
            .filter(|a| !a.is_hide_set() && !a.is_global_set())
            .filter_map(|a| a.get_long().map(|l| format!("--{l}")))
            .collect()
    }

    // frob:ticket 01MA5YTNGJPHQR5WKTQJJZXYB8
    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
    /// Map a clap parse error: help/version succeed, everything else is usage.
    ///
    /// A bare `<product>` (no verb) is the front door: its remedy is `<product> next`, and the text
    /// view adds the `start here` and `learn` lines instead of the full verb list.
    ///
    /// With `agent` set a text failure is the agent line ([`render::agent_failure`]).
    pub(crate) fn parse_failure(
        &self,
        e: &clap::Error,
        argv: &[OsString],
        agent: bool,
    ) -> Execution {
        if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) {
            return Execution::out(e.to_string());
        }
        let root = self.build(false);
        if is_front_door(e, &root, argv) {
            return self.front_door_failure(argv, agent);
        }
        let path = deepest(&root, argv).1.join(" ");
        let (message, remedy, command) = usage_parts(
            e,
            (self.product, &path),
            &self.group_subcommands(e, argv),
            &self.valid_options(e, argv),
        );
        tracing::debug!(kind = ?e.kind(), "usage error");
        let mut err = gob_diagnostics::Refusal::new(
            "E-USAGE",
            gob_diagnostics::RefusalClass::UsageError,
            message,
        );
        if let Some(c) = command {
            let (c, text) = descend_to_leaf(&root, c);
            err = err.with_command(c).with_remedy(text);
        } else if let Some(r) = remedy {
            err = err.with_remedy(r);
        }
        let json = sniff_json(argv);
        let err = CliError::Refusal(err);
        let crumbs = self.failure_crumbs((!path.is_empty()).then_some(path.as_str()), &err);
        if agent && !json {
            return render::agent_failure(self.product, &err, &crumbs);
        }
        render::failure(None, &err, json, &crumbs)
    }

    // frob:ticket 01MA5YTNGJPHQR5WKTQJJZXYB8
    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    /// The refusal for a bare `<product>`: exit 2, remedy `<product> next`, and in text the front-door lines.
    fn front_door_failure(&self, argv: &[OsString], agent: bool) -> Execution {
        let err = gob_diagnostics::Refusal::new(
            "E-USAGE",
            gob_diagnostics::RefusalClass::UsageError,
            format!(
                "a subcommand is required (`{} --help` lists them)",
                self.product
            ),
        )
        .with_command(gob_diagnostics::RemedyCommand::new(self.product, "next"));
        tracing::debug!(product = self.product, "front door: no verb given");
        let json = sniff_json(argv);
        let err = CliError::Refusal(err);
        if agent && !json {
            return render::agent_failure(self.product, &err, &FailureCrumbs::NONE);
        }
        let mut exec = render::failure(None, &err, json, &FailureCrumbs::NONE);
        if !json {
            render::append_line(&mut exec.stderr, &front_door_lines(self.product));
        }
        exec
    }
}

// frob:ticket 01MA5YTNGJPHQR5WKTQJJZXYB8
// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
/// The lines that point a newcomer at the entry verb and the tutorial menu; grimble adds the word cheat sheet.
pub(crate) fn front_door_lines(product: &str) -> String {
    let mut lines = format!("start here: {product} next\nlearn: {product} tutorial");
    if product == "grimble" {
        lines.push_str("\nwords: docs/reference/vocabulary.md lists every grimble and GRL word");
    }
    lines
}

// frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
// frob:ticket 01MAFYPJJSFAR40ZEHM7R8JQG5
/// The end of top-level `--help`: the front-door lines and the agent switch.
fn help_epilogue(product: &str) -> String {
    format!(
        "{}\nnegate a flag: `--/flag [VALUE]` is checked like `--flag [VALUE]`, then dropped as if never passed (`--/help` and `--/version` do nothing)\nagent mode: set GOB_AGENT=1 (AI_AGENT and known harnesses also count) for no prose; a text error is then one `code, next command, topic` line",
        front_door_lines(product)
    )
}

// frob:ticket 01MA5YTNGJPHQR5WKTQJJZXYB8
/// True when `e` is a missing verb at the root (a bare `<product>`, flags aside), not inside a verb group.
fn is_front_door(e: &clap::Error, root: &clap::Command, argv: &[OsString]) -> bool {
    matches!(
        e.kind(),
        ErrorKind::MissingSubcommand | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
    ) && std::ptr::eq(deepest_command(root, argv), root)
}

/// The deepest command the words of `argv` name, skipping flags (the root when none match).
fn deepest_command<'a>(root: &'a clap::Command, argv: &[OsString]) -> &'a clap::Command {
    deepest(root, argv).0
}

/// [`deepest_command`] and the verb-path words that lead to it (empty for the root).
pub(crate) fn deepest<'a, 'w>(
    root: &'a clap::Command,
    argv: &'w [OsString],
) -> (&'a clap::Command, Vec<&'w str>) {
    let mut group = root;
    let mut path = Vec::new();
    for word in argv.iter().skip(1).filter_map(gob_path::exact_text) {
        match group.find_subcommand(word) {
            Some(next) => {
                group = next;
                path.push(word);
            }
            None if word.starts_with('-') => {}
            None => break,
        }
    }
    (group, path)
}

/// Strings held by a clap context entry, whether it carries one value or a list.
fn context_strings(e: &clap::Error, kind: ContextKind) -> Vec<String> {
    match e.get(kind) {
        Some(ContextValue::Strings(s)) => s.clone(),
        Some(ContextValue::String(s)) => vec![s.clone()],
        Some(ContextValue::StyledStr(s)) => vec![s.to_string()],
        _ => Vec::new(),
    }
}

/// Quote each name as `'name'` and join with commas.
fn quoted(names: &[String]) -> String {
    names
        .iter()
        .map(|n| format!("'{n}'"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Build the one-line usage message and its remedy from clap's structured error, not its rendering.
///
/// `at` is `(product, verb path the typed words reached)`: a suggested verb is placed under that path.
fn usage_parts(
    e: &clap::Error,
    at: (&str, &str),
    group_subs: &[String],
    valid_options: &[String],
) -> (
    String,
    Option<String>,
    Option<gob_diagnostics::RemedyCommand>,
) {
    let message = usage_message(e);
    if let Some(command) = suggested_command(e, at) {
        return (message, Some(command.render()), Some(command));
    }
    (message, hint_remedy(e, group_subs, valid_options), None)
}

// frob:ticket 01MB8XKBNYP2J88TFE0ZXK1HVQ
/// A suggested verb that is itself a group (`rule word`) is no command to run: descend to its first
/// verb (`rule word list`), and return the remedy text naming that command first, then its siblings
/// with their positionals (`frob rule word show WORD`).
fn descend_to_leaf(
    root: &clap::Command,
    mut command: gob_diagnostics::RemedyCommand,
) -> (gob_diagnostics::RemedyCommand, String) {
    let group = command
        .verb
        .iter()
        .try_fold(root, |n, word| n.find_subcommand(word));
    let names: Vec<String> = group
        .into_iter()
        .flat_map(clap::Command::get_subcommands)
        .filter(|c| !c.is_hide_set())
        .map(|c| c.get_name().to_owned())
        .collect();
    let (Some(group), Some(first)) = (group, names.first()) else {
        let text = command.render();
        return (command, text);
    };
    let base = command.verb.join(" ");
    command.verb.push(first.clone());
    let mut text = command.render();
    for name in names.iter().skip(1) {
        let mut sibling =
            gob_diagnostics::RemedyCommand::new(&command.product, &format!("{base} {name}"));
        sibling.args = group
            .find_subcommand(name)
            .into_iter()
            .flat_map(clap::Command::get_positionals)
            .filter(|a| a.is_required_set())
            .map(|a| {
                a.get_value_names()
                    .and_then(|v| v.first())
                    .map_or_else(|| a.get_id().as_str().to_uppercase(), ToString::to_string)
            })
            .collect();
        text = format!("{text}; or `{}`", sibling.render());
    }
    (command, text)
}

// frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// A suggested verb close to the typed word is itself the remedy: the exact command to run instead,
/// under the group it was typed in. A far one (clap offers `export` for `next`) is no remedy.
fn suggested_command(
    e: &clap::Error,
    (product, group): (&str, &str),
) -> Option<gob_diagnostics::RemedyCommand> {
    let best = close_suggestion(e)?;
    let path = if group.is_empty() {
        best
    } else {
        format!("{group} {best}")
    };
    Some(gob_diagnostics::RemedyCommand::new(product, &path))
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The subcommand clap suggests for the mistyped one, when it is close enough to be a remedy.
fn close_suggestion(e: &clap::Error) -> Option<String> {
    // clap lists suggestions by ascending similarity, so the closest one is last.
    let subs = context_strings(e, ContextKind::SuggestedSubcommand);
    let best = subs.last()?;
    let typed = context_strings(e, ContextKind::InvalidSubcommand);
    if !typed.first().is_some_and(|t| close_enough(t, best)) {
        tracing::debug!(suggested = %best, ?typed, "did-you-mean too far; dropped");
        return None;
    }
    Some(best.clone())
}

/// The `;`-joined hints (did-you-mean, usage line, valid subcommands), if any apply.
fn hint_remedy(e: &clap::Error, group_subs: &[String], valid_options: &[String]) -> Option<String> {
    let mut hints = Vec::new();
    let args = context_strings(e, ContextKind::SuggestedArg);
    if let Some(s) = args.last() {
        hints.push(format!("did you mean `{s}`?"));
    }
    let vals = context_strings(e, ContextKind::SuggestedValue);
    if let Some(s) = vals.last() {
        hints.push(format!("did you mean `{s}`?"));
    }
    let mut usage = context_strings(e, ContextKind::Usage);
    if usage.is_empty() {
        usage = e
            .to_string()
            .lines()
            .filter(|l| l.starts_with("Usage:"))
            .map(str::to_owned)
            .collect();
    }
    if let Some(u) = usage.first() {
        let line = u.trim().strip_prefix("Usage:").unwrap_or(u.trim()).trim();
        let first = line.lines().next().unwrap_or(line).trim();
        hints.push(format!("usage: {first}"));
    }
    let mut subcommands = context_strings(e, ContextKind::ValidSubcommand);
    if subcommands.is_empty() {
        subcommands = group_subs.to_vec();
    }
    if !subcommands.is_empty() {
        hints.push(format!("subcommands: {}", subcommands.join(", ")));
    }
    if !valid_options.is_empty() {
        hints.push(format!("valid options: {}", valid_options.join(", ")));
    }
    (!hints.is_empty()).then(|| hints.join("; "))
}

/// The one-line message for a clap usage error, in the product's own wording.
fn usage_message(e: &clap::Error) -> String {
    let arg = context_strings(e, ContextKind::InvalidArg);
    let value = context_strings(e, ContextKind::InvalidValue);
    let valid = context_strings(e, ContextKind::ValidValue);
    let sub = context_strings(e, ContextKind::InvalidSubcommand);
    match e.kind() {
        ErrorKind::MissingRequiredArgument if !arg.is_empty() => {
            format!("missing required arguments: {}", arg.join(", "))
        }
        ErrorKind::MissingSubcommand | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
            "a subcommand is required".to_owned()
        }
        ErrorKind::InvalidSubcommand if !sub.is_empty() => {
            format!("unrecognized subcommand {}", quoted(&sub))
        }
        ErrorKind::UnknownArgument if !arg.is_empty() => {
            format!("unexpected argument {} found", quoted(&arg))
        }
        ErrorKind::InvalidValue | ErrorKind::ValueValidation
            if !arg.is_empty() && !value.is_empty() =>
        {
            let mut m = format!("invalid value {} for '{}'", quoted(&value), arg.join(" "));
            if !valid.is_empty() {
                m = format!("{m}; valid values: {}", valid.join(", "));
            }
            m
        }
        _ => rendered_summary(e),
    }
}

/// Fallback for error kinds without a structured form: the first paragraph of clap's text, on one line.
fn rendered_summary(e: &clap::Error) -> String {
    let full = e.to_string();
    let para: Vec<&str> = full
        .lines()
        .take_while(|l| !l.trim().is_empty())
        .map(str::trim)
        .collect();
    let joined = para.join(" ");
    joined.strip_prefix("error: ").unwrap_or(&joined).to_owned()
}

// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
/// What every node of the clap tree is built with: the product (for epilogues), the group docs
/// and whether verb arguments are relaxed for `--schema`.
struct Shape<'a> {
    product: &'static str,
    groups: &'a [GroupDoc],
    relaxed: bool,
}

/// One word of the verb-path trie; a node is a verb (leaf) or a group of deeper words.
#[derive(Default)]
struct Node<'a> {
    verb: Option<&'a Registered>,
    children: Vec<(&'static str, Node<'a>)>,
}

impl<'a> Node<'a> {
    /// Add `v` under its space-separated path, keeping first-seen order.
    fn insert(&mut self, path: &'static str, v: &'a Registered) {
        let mut node = self;
        for word in path.split(' ') {
            let at = if let Some(i) = node.children.iter().position(|(w, _)| *w == word) {
                i
            } else {
                node.children.push((word, Node::default()));
                node.children.len() - 1
            };
            node = &mut node.children[at].1;
        }
        node.verb = Some(v);
    }

    /// The clap command for this word: a leaf when it is only a verb, else a group; a word that
    /// is both a verb and the head of deeper verbs (`vet` and `vet refresh`) is the verb with
    /// optional subcommands.
    ///
    /// `path` is the node's full verb path (`ticket triage`), which names its [`GroupDoc`].
    // frob:ticket 01MA2PVKNN3GZG47E0KHZ5XPY0
    // frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
    fn command(self, name: &'static str, path: &str, shape: &Shape<'_>) -> clap::Command {
        let mut cmd = match self.verb {
            Some(v) => {
                let leaf = leaf_command(name, v, shape);
                if self.children.is_empty() {
                    return leaf;
                }
                leaf.subcommand_required(false)
            }
            None => group_command(name, path, shape),
        };
        for (child, node) in self.children {
            cmd = cmd.subcommand(node.command(child, &format!("{path} {child}"), shape));
        }
        cmd
    }
}

/// True when argv asks for a schema (a `--schema` before any `--` terminator).
fn wants_schema(argv: &[OsString]) -> bool {
    argv.iter()
        .skip(1)
        .take_while(|a| *a != "--")
        .any(|a| a == "--schema")
}

// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// A group subcommand: its [`GroupDoc`] one-liner and epilogue, or the bare placeholder when none is registered.
fn group_command(name: &'static str, path: &str, shape: &Shape<'_>) -> clap::Command {
    let cmd = group_shell(name);
    match shape.groups.iter().find(|g| g.path == path) {
        Some(doc) => with_epilogue(cmd.about(doc.summary), shape.product, &doc.crumbs),
        None => cmd.about(format!("{name} commands")),
    }
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// A group subcommand that needs a subcommand and shows its help when run bare.
fn group_shell(name: &'static str) -> clap::Command {
    clap::Command::new(name)
        .subcommand_required(true)
        .arg_required_else_help(true)
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// A leaf subcommand with the verb's flags, (if it opts in) `--dry-run`, and its breadcrumb epilogue.
fn leaf_command(name: &'static str, v: &Registered, shape: &Shape<'_>) -> clap::Command {
    let mut cmd = verb_shell(name, v.meta);
    if v.meta.dry_run {
        cmd = cmd.arg(dry_run_arg());
    }
    let cmd = with_epilogue((v.configure)(cmd), shape.product, &v.meta.crumbs);
    if shape.relaxed {
        tracing::debug!(verb = v.meta.verb, "--schema: verb arguments made optional");
        return cmd.mut_args(|a| a.required(false));
    }
    cmd
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The bare subcommand of a verb: its summary, hidden when its spelling is deprecated.
fn verb_shell(name: &'static str, meta: &crate::CommandMeta) -> clap::Command {
    clap::Command::new(name)
        .about(meta.summary)
        .hide(meta.deprecated_form().is_some())
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The `--dry-run` flag a verb opts into.
fn dry_run_arg() -> Arg {
    Arg::new("dry_run")
        .long("dry-run")
        .action(ArgAction::SetTrue)
        .help("Report what would change without changing it")
}

/// Walk to the innermost subcommand; returns its space-joined path and matches.
fn leaf_of(matches: &ArgMatches) -> (String, &ArgMatches) {
    let mut names = Vec::new();
    let mut cur = matches;
    while let Some((name, sub)) = cur.subcommand() {
        names.push(name);
        cur = sub;
    }
    (names.join(" "), cur)
}

/// Absolute working directory from `--cwd`, the test default, or the process.
fn resolve_cwd(flag: Option<&PathBuf>, default_cwd: Option<&Path>) -> Result<PathBuf, CliError> {
    let process_dir = || std::env::current_dir().map_err(CliError::internal);
    let base = match default_cwd {
        Some(d) => d.to_path_buf(),
        None => process_dir()?,
    };
    let cwd = match flag {
        Some(p) if p.is_absolute() => p.clone(),
        Some(p) => base.join(p),
        None => base,
    };
    if cwd.is_dir() {
        Ok(cwd)
    } else {
        Err(CliError::Usage(format!(
            "--cwd {} is not a directory",
            gob_path::Shown::with_home(&cwd, None)
        )))
    }
}

/// Whether a failed verb gets the presenter's generic next-command help: not a usage error and not a
/// refusal that already names its own remedy, because a second, unrelated suggestion buries the first.
// frob:ticket 01M9NNFC68H7WPFMFCDWKX2T3H
fn wants_failure_help(err: &CliError) -> bool {
    match err {
        CliError::Usage(_) => false,
        CliError::Refusal(r) => r.remedy.is_none(),
        // A failing gate that names its own next command needs no generic suggestion beside it (DS15).
        CliError::Findings(f) => f.next_command.is_none(),
        _ => true,
    }
}

/// Best-effort format choice from raw argv, for errors raised before parsing finishes.
fn sniff_json(argv: &[OsString]) -> bool {
    let mut json = None;
    let mut iter = argv.iter().filter_map(gob_path::exact_text);
    while let Some(a) = iter.next() {
        match a {
            "--json" | "--format=json" => json = Some(true),
            "--text" | "--format=text" => json = Some(false),
            "--format" => match iter.next() {
                Some("json") => json = Some(true),
                Some("text") => json = Some(false),
                _ => {}
            },
            _ => {}
        }
    }
    // frob:defer LOG001 because="tty probe only; no bytes are written" ticket=01M79PWQP03T5YH7QVM72KW077
    json.unwrap_or_else(|| !is_tty(&std::io::stdout()))
}

/// Run `cli` in-process with `args` (the program name is added for you) as if started in `cwd`.
///
/// Returns `(exit code, stdout, stderr)` without touching the real streams or
/// installing a log subscriber; output defaults to JSON because the test
/// process's stdout is not a terminal. The run reads as a human's: agent markers the harness
/// running the tests set are hidden ([`run_for_test_with_env`] sets one to test agent mode).
// frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
pub fn run_for_test(cli: &Cli, args: &[&str], cwd: &Path) -> (i32, String, String) {
    let env = Env::process().without_agent_markers();
    let exec = cli.execute_with_env(args.iter().copied(), Some(cwd), false, env);
    (exec.exit, exec.stdout, exec.stderr)
}

/// [`run_for_test`] with the verbs seeing `env` (the process environment plus its overrides) instead of the live process environment alone.
pub fn run_for_test_with_env(
    cli: &Cli,
    args: &[&str],
    cwd: &Path,
    env: Env,
) -> (i32, String, String) {
    let exec = cli.execute_with_env(args.iter().copied(), Some(cwd), false, env);
    (exec.exit, exec.stdout, exec.stderr)
}
