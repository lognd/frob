//! The PowerShell capability scanner: command, variable and .NET member uses of a script, each
//! resolved to a `ps.` path the `powershell` capability vocabulary names (ticket
//! 01MA0EK0F7MTRYY6PHKJJFRS14). It mirrors the shell scanner ([`crate::shell_uses`]).
//!
//! - A command name is matched ignoring case. A built-in alias (`iex`, `curl`, `rm`, `gci`, ...,
//!   [`crate::powershell_vocab::ALIASES`]) and a literal `Set-Alias` / `New-Alias` the file makes
//!   earlier are followed to their cmdlet; a module-qualified name
//!   (`Microsoft.PowerShell.Utility\Invoke-Expression`) is the cmdlet it qualifies.
//! - A function the file defines shadows the cmdlet of that name once a top-level definition has
//!   run; a use another definition may or may not have shadowed is `maybe`, never dropped.
//! - A path (`./x.ps1`, `C:\t\x.exe`) or a hyphen-less word that is not a known cmdlet is a native
//!   program (`process.spawn`); a shell it spawns carries the effects of its script
//!   ([`crate::shell_uses::spawn_uses`]).
//! - `$env:X` is an environment read, `$env:X = v` a write; `${c:\f}` a file read or write.
//! - `[Type]::Member` and `New-Object Type` map through the .NET type table.
//!
//! Fails closed: an unknown `Verb-Noun` cmdlet, a command name built at run time (`& $c`, `& "$x"`),
//! splatted arguments (`@p`), `ForEach-Object` invoking a member by name, `Import-Module`, an alias
//! built at run time, an unmapped .NET type or member, `.Invoke()` on a value and a statement that
//! does not parse are each an `unbounded-effect/opaque-value` use whose spelling names the reason.
//! `Invoke-Expression`, `Add-Type`, `Invoke-History`, `[ScriptBlock]::Create` and an
//! `Invoke-Command` without a literal script block are `code.eval` (arbitrary execution).
//!
//! Not modelled: methods called on a value (`(Get-Item x).Delete()`) other than the evaluators,
//! commands a dot-sourced file or an imported module defines, and pipeline input binding.

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14

use tree_sitter::Node;

use gob_languages::{Language, ParseLimits, ParseResult, ParsedTree, parse};

use crate::canon::PathUse;
use crate::fold::children;
use crate::powershell_vocab::{self as vocab, Member};
use crate::shell_spawn::POISON_OPAQUE;

/// Longest node text quoted in a reason.
const MAX_QUOTE: usize = 60;

/// Instance members that evaluate a script: `$ExecutionContext.InvokeCommand.InvokeScript(..)`,
/// `[PowerShell]::Create().AddScript(..)`.
const EVAL_MEMBERS: &[&str] = &["invokescript", "newscriptblock", "addscript"];

/// Variable scope qualifiers that name a variable, not a provider drive.
const SCOPES: &[&str] = &[
    "global", "local", "script", "private", "using", "workflow", "variable",
];

/// Parameters of `Invoke-Command` that run the block on another machine.
const REMOTE_PARAMS: &[&str] = &[
    "computername",
    "cn",
    "session",
    "hostname",
    "connectionuri",
    "uri",
    "vmname",
    "vmid",
    "containerid",
];

/// A function definition of the file.
struct FuncDef {
    name: String,
    start: usize,
    top_level: bool,
}

/// A literal `Set-Alias name target` of the file.
struct AliasDef {
    name: String,
    target: String,
    start: usize,
}

/// What a command's name word is.
enum Word {
    /// A literal name.
    Literal(String),
    /// A literal script block (`& { .. }`): its commands are scanned in place.
    Block,
    /// Built at run time.
    Dynamic,
}

/// Whether a function the file defines stands in for a cmdlet at one use.
#[derive(PartialEq, Eq)]
enum Shadow {
    Real,
    Shadowed,
    Maybe,
}

/// Per-file facts and the uses found so far.
struct Cx<'s> {
    src: &'s str,
    funcs: Vec<FuncDef>,
    aliases: Vec<AliasDef>,
    /// How many spawned shell layers enclose this script (0 for the file itself).
    depth: usize,
    out: Vec<PathUse>,
}

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
/// Scans a parsed PowerShell script for capability uses.
pub(crate) fn scan(src: &str, root: Node<'_>) -> Vec<PathUse> {
    scan_at(src, root, 0)
}

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
/// [`scan`] of a script run `depth` spawned shells deep.
fn scan_at(src: &str, root: Node<'_>, depth: usize) -> Vec<PathUse> {
    let mut cx = Cx {
        src,
        funcs: Vec::new(),
        aliases: Vec::new(),
        depth,
        out: Vec::new(),
    };
    cx.collect(root);
    tracing::debug!(
        functions = cx.funcs.len(),
        aliases = cx.aliases.len(),
        depth,
        "powershell: definitions bound"
    );
    cx.visit(root);
    cx.out
}

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
/// The uses of a PowerShell script a spawn runs `depth` layers deep, `None` when it does not parse.
#[must_use]
pub fn script_uses(script: &str, depth: usize) -> Option<Vec<PathUse>> {
    let tree = parse_script(script)?;
    Some(scan_at(&tree.text, tree.root(), depth))
}

/// The tree of a PowerShell script, `None` when it does not parse cleanly.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn parse_script(script: &str) -> Option<ParsedTree> {
    let ParseResult::Parsed(tree) = parse(Language::PowerShell, script, &ParseLimits::default())
    else {
        return None;
    };
    (!tree.root().has_error()).then_some(tree)
}

/// The first `MAX_QUOTE` characters of `s`, whitespace collapsed.
fn quote(s: &str) -> String {
    let flat = s.split_whitespace().collect::<Vec<_>>().join(" ");
    flat.chars().take(MAX_QUOTE).collect()
}

/// True when `n` sits inside a function definition.
fn in_function(n: Node<'_>) -> bool {
    std::iter::successors(n.parent(), Node::parent).any(|p| p.kind() == "function_statement")
}

/// True when the command word is a path to a script or program rather than a command name.
fn is_path(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    name.contains(['/', '\\'])
        || [".ps1", ".exe", ".cmd", ".bat", ".com", ".psm1"]
            .iter()
            .any(|e| lower.ends_with(e))
}

/// The cmdlet a module-qualified name (`Microsoft.PowerShell.Management\Remove-Item`) names.
fn strip_module(name: &str) -> &str {
    match name.rsplit_once('\\') {
        Some((module, cmd))
            if module
                .to_ascii_lowercase()
                .starts_with("microsoft.powershell.")
                && vocab::known_cmdlet(cmd).is_some() =>
        {
            cmd
        }
        _ => name,
    }
}

/// The lowercase parameter name of a `-Name` / `-Name:` word, or `None` for a value.
fn param_name(word: &str) -> Option<String> {
    let p = word.strip_prefix('-')?;
    let p = p.trim_end_matches(':').to_ascii_lowercase();
    (!p.is_empty() && !p.starts_with(|c: char| c.is_ascii_digit())).then_some(p)
}

/// True when the parameter word `word` abbreviates `full` (lowercase) by at least `min` letters.
fn param_is(word: &str, full: &str, min: usize) -> bool {
    param_name(word).is_some_and(|p| p.len() >= min && full.starts_with(&p))
}

impl<'s> Cx<'s> {
    fn text(&self, n: Node<'_>) -> &'s str {
        &self.src[n.start_byte()..n.end_byte()]
    }

    /// Records function definitions and literal aliases.
    fn collect(&mut self, root: Node<'_>) {
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            match n.kind() {
                "function_statement" => self.collect_function(n),
                "command" => self.collect_alias(n),
                _ => {}
            }
            stack.extend(children(n));
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    fn collect_function(&mut self, n: Node<'_>) {
        let Some(name) = children(n)
            .into_iter()
            .find(|c| c.kind() == "function_name")
        else {
            return;
        };
        self.funcs.push(FuncDef {
            name: self.text(name).to_ascii_lowercase(),
            start: n.start_byte(),
            top_level: !in_function(n),
        });
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    fn collect_alias(&mut self, n: Node<'_>) {
        let Some(Word::Literal(name)) = self.name_word(n) else {
            return;
        };
        if !matches!(
            vocab::canonical_cmdlet(&name),
            Some("Set-Alias" | "New-Alias")
        ) {
            return;
        }
        if let Some((alias, target)) = self.alias_spec(&Self::args(n)) {
            self.aliases.push(AliasDef {
                name: alias.to_ascii_lowercase(),
                target,
                start: n.start_byte(),
            });
        }
    }

    /// The `(name, target)` of a `Set-Alias` / `New-Alias`, `None` when a word is built at run
    /// time or one is missing.
    fn alias_spec(&self, args: &[Node<'_>]) -> Option<(String, String)> {
        let words = args
            .iter()
            .map(|a| self.literal(*a))
            .collect::<Option<Vec<String>>>()?;
        let (mut name, mut value) = (None, None);
        let mut it = words.into_iter();
        while let Some(w) = it.next() {
            if param_is(&w, "name", 1) {
                name = it.next();
            } else if param_is(&w, "value", 1) {
                value = it.next();
            } else if ["scope", "option", "description"]
                .iter()
                .any(|f| param_is(&w, f, 1))
            {
                it.next();
            } else if param_name(&w).is_none() {
                if name.is_none() {
                    name = Some(w);
                } else if value.is_none() {
                    value = Some(w);
                }
            }
        }
        Some((name?, value?))
    }

    /// Visits every node and maps the ones that can carry an effect.
    fn visit(&mut self, root: Node<'_>) {
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            match n.kind() {
                "ERROR" => self.poison(n, "a PowerShell statement that does not parse".to_owned()),
                "command" => self.command(n),
                "variable" => self.variable(n),
                "invokation_expression" | "member_access" => self.member(n),
                _ if n.is_missing() => {
                    self.poison(n, "a PowerShell statement that does not parse".to_owned());
                }
                _ => {}
            }
            stack.extend(children(n));
        }
    }

    fn emit(&mut self, at: Node<'_>, path: String, spelled: String, maybe: bool) {
        self.push(at, path, spelled, false, maybe);
    }

    fn push(&mut self, at: Node<'_>, path: String, spelled: String, computed: bool, maybe: bool) {
        self.out.push(PathUse {
            offset: at.start_byte(),
            line: u32::try_from(at.start_position().row + 1).unwrap_or(u32::MAX),
            spelled,
            path,
            call: true,
            dynamic: computed,
            external_root: false,
            computed,
            wildcards: Vec::new(),
            maybe,
        });
    }

    /// An `unbounded-effect/opaque-value` use whose spelling is the reason.
    fn poison(&mut self, at: Node<'_>, reason: String) {
        tracing::debug!(at = at.start_byte(), %reason, "powershell: fails closed");
        self.push(at, POISON_OPAQUE.to_owned(), reason, true, false);
    }

    /// The argument and parameter nodes of a command, separators and comments dropped.
    fn args(cmd: Node<'_>) -> Vec<Node<'_>> {
        cmd.child_by_field_name("command_elements")
            .map(|e| {
                children(e)
                    .into_iter()
                    .filter(|c| {
                        c.is_named()
                            && !matches!(
                                c.kind(),
                                "command_argument_sep" | "comment" | "redirection"
                            )
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The text of a word when it is one plain literal (quotes removed), else `None`.
    fn literal(&self, n: Node<'_>) -> Option<String> {
        match n.kind() {
            "generic_token" | "command_parameter" | "integer_literal" | "real_literal" => {
                let t = self.text(n);
                (!t.contains(['$', '`', '@'])).then(|| t.to_owned())
            }
            "array_literal_expression" | "unary_expression" if n.named_child_count() == 1 => {
                self.literal(n.named_child(0)?)
            }
            "string_literal" => self.string_value(n),
            _ => None,
        }
    }

    /// The value of a string literal with no expansion in it.
    fn string_value(&self, n: Node<'_>) -> Option<String> {
        let inner = n.named_child(0)?;
        let t = self.text(inner);
        match inner.kind() {
            "verbatim_string_characters" => {
                Some(t.get(1..t.len().checked_sub(1)?)?.replace("''", "'"))
            }
            "expandable_string_literal" if inner.named_child_count() == 0 && !t.contains('`') => {
                Some(t.get(1..t.len().checked_sub(1)?)?.to_owned())
            }
            _ => None,
        }
    }

    /// What the name word of command `cmd` is.
    fn name_word(&self, cmd: Node<'_>) -> Option<Word> {
        let name = cmd.child_by_field_name("command_name")?;
        Some(self.word_of(name))
    }

    fn word_of(&self, name: Node<'_>) -> Word {
        match name.kind() {
            "command_name" if name.named_child_count() == 0 => {
                let t = self.text(name);
                if t.contains(['$', '`', '"', '\'']) {
                    Word::Dynamic
                } else {
                    Word::Literal(t.to_owned())
                }
            }
            "command_name_expr" => match name.named_child(0) {
                Some(c) if c.kind() == "script_block_expression" => Word::Block,
                Some(c) if c.kind() == "string_literal" => {
                    self.string_value(c).map_or(Word::Dynamic, Word::Literal)
                }
                Some(c) if c.kind() == "command_name" => self.word_of(c),
                _ => Word::Dynamic,
            },
            _ => Word::Dynamic,
        }
    }

    /// The invocation operator (`&` or `.`) of a command, if any.
    fn operator(&self, cmd: Node<'_>) -> Option<String> {
        children(cmd)
            .into_iter()
            .find(|c| c.kind() == "command_invokation_operator")
            .map(|c| self.text(c).trim().to_owned())
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// Maps one command node.
    fn command(&mut self, n: Node<'_>) {
        let args = Self::args(n);
        self.splats(&args);
        let op = self.operator(n);
        match self.name_word(n) {
            None | Some(Word::Block) => {}
            Some(Word::Dynamic) => self.dynamic_command(n, op.as_deref()),
            Some(Word::Literal(name)) => self.named_command(n, op.as_deref(), &name, &args),
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// Splatted arguments (`@params`) hide which parameters a command gets.
    fn splats(&mut self, args: &[Node<'_>]) {
        for a in args {
            let t = self.text(*a);
            if t.starts_with('@') && t[1..].starts_with(|c: char| c.is_alphanumeric() || c == '_') {
                let reason = format!(
                    "splatted arguments {}, which the scanner cannot read",
                    quote(t)
                );
                self.poison(*a, reason);
            }
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// A command whose name is built at run time: a call operator also spawns, opaquely.
    fn dynamic_command(&mut self, n: Node<'_>, op: Option<&str>) {
        let spelled = quote(self.text(n));
        if op == Some("&") {
            self.push(n, "ps.&".to_owned(), spelled.clone(), true, false);
        }
        self.poison(
            n,
            format!("a command whose name is built at run time: {spelled}"),
        );
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// A command with a literal name.
    fn named_command(&mut self, n: Node<'_>, op: Option<&str>, name: &str, args: &[Node<'_>]) {
        if op == Some(".") && is_path(name) {
            self.emit(n, "ps.dot-source".to_owned(), name.to_owned(), false);
            return;
        }
        let name = strip_module(name);
        if is_path(name) {
            self.native(n, name, args);
            return;
        }
        let target = self
            .alias_target(name, n.start_byte())
            .unwrap_or(name)
            .to_owned();
        let Some(cmdlet) = vocab::canonical_cmdlet(&target) else {
            self.unknown(n, name, &target, args);
            return;
        };
        match self.shadow(cmdlet, n) {
            Shadow::Shadowed => tracing::trace!(cmdlet, "powershell: function shadows cmdlet"),
            s => self.cmdlet(n, cmdlet, args, s == Shadow::Maybe),
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// A name that is no known cmdlet: a function of the file, an unknown cmdlet (fails closed) or
    /// a native program.
    fn unknown(&mut self, n: Node<'_>, name: &str, target: &str, args: &[Node<'_>]) {
        let lower = target.to_ascii_lowercase();
        if self.funcs.iter().any(|f| f.name == lower) {
            return;
        }
        if target.contains('-') {
            let reason = format!("{name}, a command the PowerShell scanner does not map");
            self.poison(n, reason);
        } else {
            self.native(n, target, args);
        }
    }

    /// The target of the last literal alias of `name` made before `at`.
    fn alias_target(&self, name: &str, at: usize) -> Option<&str> {
        let lower = name.to_ascii_lowercase();
        self.aliases
            .iter()
            .rev()
            .find(|a| a.name == lower && a.start < at)
            .map(|a| a.target.as_str())
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// Whether a function of the file stands in for `cmdlet` at `at` (see the shell scanner's
    /// rule): a top-level definition before the use shadows it, a top-level use before every
    /// definition is real, anything else may be either.
    fn shadow(&self, cmdlet: &str, at: Node<'_>) -> Shadow {
        let lower = cmdlet.to_ascii_lowercase();
        let defs: Vec<&FuncDef> = self.funcs.iter().filter(|f| f.name == lower).collect();
        if defs.is_empty() {
            return Shadow::Real;
        }
        let start = at.start_byte();
        if defs.iter().any(|d| d.top_level && d.start < start) {
            return Shadow::Shadowed;
        }
        if !in_function(at) && defs.iter().all(|d| d.start > start) {
            Shadow::Real
        } else {
            Shadow::Maybe
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// A known cmdlet: the ones with their own handling, else its `ps.` path.
    fn cmdlet(&mut self, n: Node<'_>, cmdlet: &'static str, args: &[Node<'_>], maybe: bool) {
        match cmdlet {
            "New-Object" => self.new_object(n, args, maybe),
            "Set-Alias" | "New-Alias" => self.alias_command(n, args),
            "ForEach-Object" => self.for_each(n, args),
            "Import-Module" => self.poison(
                n,
                format!(
                    "{}: Import-Module runs module code the scanner does not read",
                    quote(self.text(n))
                ),
            ),
            "Invoke-Command" => self.invoke_command(n, args, maybe),
            "Start-Process" => self.start_process(n, args, maybe),
            _ => {
                let path = self.provider_path(cmdlet, args);
                self.emit(n, path, cmdlet.to_owned(), maybe);
            }
        }
    }

    /// The path of an item cmdlet: an `env:` provider path is an environment use, not a file.
    fn provider_path(&self, cmdlet: &str, args: &[Node<'_>]) -> String {
        let path = format!("ps.{cmdlet}");
        let on_env = args.iter().any(|a| {
            self.literal(*a)
                .is_some_and(|w| w.to_ascii_lowercase().starts_with("env:"))
        });
        if on_env && vocab::FS_READ.contains(&path.as_str()) {
            "ps.env:read".to_owned()
        } else if on_env && vocab::FS_WRITE.contains(&path.as_str()) {
            "ps.env:write".to_owned()
        } else {
            path
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    fn alias_command(&mut self, n: Node<'_>, args: &[Node<'_>]) {
        if self.alias_spec(args).is_none() {
            let reason = format!(
                "{}: an alias whose name or target is not literal",
                quote(self.text(n))
            );
            self.poison(n, reason);
        }
    }

    /// True when `a` is a literal script block argument.
    fn is_block(a: Node<'_>) -> bool {
        let mut at = a;
        while matches!(at.kind(), "array_literal_expression" | "unary_expression")
            && at.named_child_count() == 1
        {
            let Some(c) = at.named_child(0) else { break };
            at = c;
        }
        at.kind() == "script_block_expression"
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// `ForEach-Object` with no script block invokes a member by name on each input.
    fn for_each(&mut self, n: Node<'_>, args: &[Node<'_>]) {
        if !args.iter().any(|a| Self::is_block(*a)) {
            let reason = format!(
                "{}: ForEach-Object invoking a member by name",
                quote(self.text(n))
            );
            self.poison(n, reason);
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// `Invoke-Command`: a literal block is scanned in place (and is a connection when remote);
    /// any other form runs code the scanner cannot see.
    fn invoke_command(&mut self, n: Node<'_>, args: &[Node<'_>], maybe: bool) {
        let words: Vec<String> = args.iter().filter_map(|a| self.literal(*a)).collect();
        if words
            .iter()
            .any(|w| REMOTE_PARAMS.iter().any(|p| param_is(w, p, p.len().min(2))))
        {
            self.emit(
                n,
                "ps.remote-session".to_owned(),
                "Invoke-Command".to_owned(),
                maybe,
            );
        }
        let file = words.iter().any(|w| param_is(w, "filepath", 2));
        if file || !args.iter().any(|a| Self::is_block(*a)) {
            self.emit(
                n,
                "ps.Invoke-Command".to_owned(),
                quote(self.text(n)),
                maybe,
            );
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// `Start-Process`: a spawn, opaque when its program is built at run time.
    fn start_process(&mut self, n: Node<'_>, args: &[Node<'_>], maybe: bool) {
        self.emit(
            n,
            "ps.Start-Process".to_owned(),
            "Start-Process".to_owned(),
            maybe,
        );
        if self
            .value_arg(args, &["filepath", "path"])
            .is_none_or(|a| self.literal(a).is_none())
        {
            let reason = format!(
                "{}: Start-Process of a program built at run time",
                quote(self.text(n))
            );
            self.poison(n, reason);
        }
    }

    /// The value of the first of `params` given, else the first positional argument.
    fn value_arg<'t>(&self, args: &[Node<'t>], params: &[&str]) -> Option<Node<'t>> {
        let named = args.iter().position(|a| {
            self.literal(*a)
                .is_some_and(|w| params.iter().any(|p| param_is(&w, p, 2)))
        });
        match named {
            Some(i) => args.get(i + 1).copied(),
            None => args
                .iter()
                .find(|a| a.kind() != "command_parameter")
                .copied(),
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// `New-Object`: the type's constructor through the type table; a COM object, an unmapped
    /// type and a type built at run time fail closed.
    fn new_object(&mut self, n: Node<'_>, args: &[Node<'_>], maybe: bool) {
        let shown = quote(self.text(n));
        let com = args.iter().any(|a| {
            self.literal(*a)
                .is_some_and(|w| param_is(&w, "comobject", 3))
        });
        if com {
            self.poison(n, format!("{shown}: a COM object the scanner does not map"));
            return;
        }
        let Some(ty) = self
            .value_arg(args, &["typename"])
            .and_then(|a| self.literal(a))
        else {
            self.poison(
                n,
                format!("{shown}: New-Object of a type built at run time"),
            );
            return;
        };
        self.type_use(n, &ty, "new", maybe);
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// The use of member `member` of the written .NET type `ty`.
    fn type_use(&mut self, n: Node<'_>, ty: &str, member: &str, maybe: bool) {
        match vocab::type_member(ty, member) {
            Some(Member::Atom(atom)) => {
                self.emit(n, format!("ps.dotnet/{atom}"), quote(self.text(n)), maybe);
            }
            Some(Member::NoEffect) => {}
            None => {
                let reason = format!("[{ty}]::{member}, a .NET member the scanner does not map");
                self.poison(n, reason);
            }
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// A native program or script run by path: a spawn, a connection for a network client, and
    /// the effects of a shell script it runs.
    fn native(&mut self, n: Node<'_>, program: &str, args: &[Node<'_>]) {
        self.emit(n, "ps.native-program".to_owned(), program.to_owned(), false);
        let base = crate::shell_spawn::base_name(program);
        if vocab::NATIVE_NET.contains(&base.as_str()) {
            self.emit(n, "ps.native-net".to_owned(), program.to_owned(), false);
        }
        let words: Vec<Option<String>> = args.iter().map(|a| self.literal(*a)).collect();
        for u in crate::shell_uses::spawn_uses(program, &words, self.depth) {
            self.out.push(PathUse {
                offset: n.start_byte(),
                line: u32::try_from(n.start_position().row + 1).unwrap_or(u32::MAX),
                spelled: format!("{program}: {}", u.spelled),
                ..u
            });
        }
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// `$env:X` (read or written), a provider drive variable (`${c:\f}`), and a function or alias
    /// defined through its drive.
    fn variable(&mut self, n: Node<'_>) {
        let t = self.text(n);
        let body = t.trim_start_matches('$');
        let body = body
            .strip_prefix('{')
            .and_then(|b| b.strip_suffix('}'))
            .unwrap_or(body);
        let Some((drive, _)) = body.split_once(':') else {
            return;
        };
        let drive = drive.to_ascii_lowercase();
        if t.starts_with('@') || drive.is_empty() || SCOPES.contains(&drive.as_str()) {
            return;
        }
        let written = Self::is_written(n);
        let spelled = t.to_owned();
        match (drive.as_str(), written) {
            ("env", false) => self.emit(n, "ps.$env".to_owned(), spelled, false),
            ("env", true) => self.emit(n, "ps.$env=".to_owned(), spelled, false),
            ("function" | "alias", true) => self.poison(
                n,
                format!(
                    "{spelled}: a command defined through a drive path the scanner does not follow"
                ),
            ),
            ("function" | "alias", false) => {}
            (_, false) => self.emit(n, "ps.drive-variable".to_owned(), spelled, false),
            (_, true) => self.emit(n, "ps.drive-variable=".to_owned(), spelled, false),
        }
    }

    /// True when the variable `n` is the target of an assignment.
    fn is_written(n: Node<'_>) -> bool {
        for p in std::iter::successors(n.parent(), Node::parent) {
            match p.kind() {
                "left_assignment_expression" => return true,
                "assignment_expression" | "pipeline" | "statement_list" | "argument_list" => {
                    return false;
                }
                _ => {}
            }
        }
        false
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    /// `[Type]::Member`, and the members of a value that evaluate a script or invoke a value.
    fn member(&mut self, n: Node<'_>) {
        let kids = children(n);
        let member = kids
            .iter()
            .find(|c| c.kind() == "member_name")
            .map(|c| self.text(*c).to_owned());
        let Some(member) = member else { return };
        let static_type = kids
            .first()
            .filter(|c| c.kind() == "type_literal")
            .filter(|_| kids.iter().any(|c| c.kind() == "::"))
            .and_then(|c| c.named_child(0));
        if let Some(ty) = static_type {
            let ty = self.text(ty).to_owned();
            self.type_use(n, &ty, &member, false);
            return;
        }
        self.value_member(n, &member);
    }

    // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
    fn value_member(&mut self, n: Node<'_>, member: &str) {
        let lower = member.to_ascii_lowercase();
        if n.kind() != "invokation_expression" {
            return;
        }
        if EVAL_MEMBERS.contains(&lower.as_str()) {
            self.emit(
                n,
                "ps.dotnet/code.eval".to_owned(),
                quote(self.text(n)),
                false,
            );
        } else if lower == "invoke" || lower == "invokereturnasis" {
            let reason = format!(
                "{}: a value invoked as code the scanner does not see",
                quote(self.text(n))
            );
            self.poison(n, reason);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::canon::{PathUse, path_uses};
    use crate::shell_spawn::{POISON_ARBITRARY, POISON_OPAQUE};

    fn uses(src: &str) -> Vec<PathUse> {
        path_uses("powershell", src)
    }

    /// The paths of `src`, without the known cmdlets that have no detected effect.
    fn paths(src: &str) -> Vec<String> {
        uses(src)
            .into_iter()
            .map(|u| u.path)
            .filter(|p| {
                !p.strip_prefix("ps.")
                    .is_some_and(|c| crate::powershell_vocab::NO_EFFECT.contains(&c))
            })
            .collect()
    }

    /// The reasons of the opaque-value uses of `src`.
    fn opaque(src: &str) -> Vec<String> {
        uses(src)
            .into_iter()
            .filter(|u| u.path == POISON_OPAQUE)
            .map(|u| u.spelled)
            .collect()
    }

    fn has(src: &str, want: &str) {
        let p = paths(src);
        assert!(p.iter().any(|p| p == want), "{want} in {src:?}: {p:?}");
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn each_cmdlet_maps_to_its_path() {
        for (src, want) in [
            ("Invoke-Expression $s\n", "ps.Invoke-Expression"),
            ("Add-Type -TypeDefinition $c\n", "ps.Add-Type"),
            ("Start-Process notepad\n", "ps.Start-Process"),
            ("Invoke-WebRequest -Uri http://x\n", "ps.Invoke-WebRequest"),
            ("Invoke-RestMethod http://x\n", "ps.Invoke-RestMethod"),
            ("Remove-Item x\n", "ps.Remove-Item"),
            ("Set-Content x 1\n", "ps.Set-Content"),
            ("'a' | Out-File o.txt\n", "ps.Out-File"),
            ("New-Item -ItemType Directory d\n", "ps.New-Item"),
            ("Copy-Item a b\n", "ps.Copy-Item"),
            ("Move-Item a b\n", "ps.Move-Item"),
            ("Get-Content f\n", "ps.Get-Content"),
            ("Get-ChildItem .\n", "ps.Get-ChildItem"),
            ("Set-Location C:/x\n", "ps.Set-Location"),
        ] {
            has(src, want);
        }
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn aliases_and_case_resolve_to_the_cmdlet() {
        for (src, want) in [
            ("iex $s\n", "ps.Invoke-Expression"),
            ("IEX $s\n", "ps.Invoke-Expression"),
            ("curl http://x\n", "ps.Invoke-WebRequest"),
            ("wget http://x\n", "ps.Invoke-WebRequest"),
            ("iwr http://x\n", "ps.Invoke-WebRequest"),
            ("irm http://x\n", "ps.Invoke-RestMethod"),
            ("ni f\n", "ps.New-Item"),
            ("rm f\n", "ps.Remove-Item"),
            ("del f\n", "ps.Remove-Item"),
            ("ri f\n", "ps.Remove-Item"),
            ("cat f\n", "ps.Get-Content"),
            ("gc f\n", "ps.Get-Content"),
            ("ls\n", "ps.Get-ChildItem"),
            ("gci\n", "ps.Get-ChildItem"),
            ("sc f 1\n", "ps.Set-Content"),
            ("remove-ITEM f\n", "ps.Remove-Item"),
            (
                "Microsoft.PowerShell.Utility\\Invoke-Expression $s\n",
                "ps.Invoke-Expression",
            ),
        ] {
            has(src, want);
        }
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn a_literal_alias_of_the_file_is_followed_from_its_definition() {
        let src = "zap f\nSet-Alias zap Remove-Item\nzap f\nNew-Alias -Name fetch -Value iwr\nfetch http://x\n";
        let u = uses(src);
        assert_eq!(
            u.iter().filter(|u| u.path == "ps.Remove-Item").count(),
            1,
            "{u:?}"
        );
        assert!(u.iter().any(|u| u.path == "ps.Invoke-WebRequest"), "{u:?}");
        // the use before the alias is an unknown command, not silently clean
        assert!(
            u.iter()
                .any(|u| u.path == "ps.native-program" && u.spelled == "zap"),
            "{u:?}"
        );
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn env_variables_are_reads_and_writes() {
        has("$h = $env:HOME\n", "ps.$env");
        has("Write-Host \"x $env:PATH\"\n", "ps.$env");
        has("$p = ${env:USERPROFILE}\n", "ps.$env");
        has("$env:FOO = '1'\n", "ps.$env=");
        has("Get-ChildItem env:\n", "ps.env:read");
        has("Remove-Item env:FOO\n", "ps.env:write");
        has("$t = ${c:\\a.txt}\n", "ps.drive-variable");
        has("${c:\\a.txt} = 'x'\n", "ps.drive-variable=");
        let quiet = paths("$global:x = 1\n$y = $script:z\n");
        assert!(quiet.is_empty(), "{quiet:?}");
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn dotnet_members_map_through_the_type_table() {
        has(
            "[Environment]::GetEnvironmentVariable('X')\n",
            "ps.dotnet/env.read",
        );
        has(
            "[System.Environment]::SetEnvironmentVariable('X', 1)\n",
            "ps.dotnet/env.write",
        );
        has("[System.IO.File]::ReadAllText('p')\n", "ps.dotnet/fs.read");
        has("[IO.File]::WriteAllText('p', 'x')\n", "ps.dotnet/fs.write");
        has(
            "$w = New-Object System.Net.WebClient\n",
            "ps.dotnet/net.connect",
        );
        has("$w = [Net.WebClient]::new()\n", "ps.dotnet/net.connect");
        has("[ScriptBlock]::Create($s)\n", "ps.dotnet/code.eval");
        has(
            "$ExecutionContext.InvokeCommand.InvokeScript($s)\n",
            "ps.dotnet/code.eval",
        );
        let quiet = paths(
            "[Math]::Round(1.5)\n$l = New-Object System.Collections.Generic.List[string]\n[Environment]::NewLine\n",
        );
        assert!(quiet.is_empty(), "{quiet:?}");
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn call_operator_and_native_programs_spawn() {
        has("& git status\n", "ps.native-program");
        has("git status\n", "ps.native-program");
        has("& 'C:/tools/x.exe' /q\n", "ps.native-program");
        has("curl.exe http://x\n", "ps.native-net");
        has(". ./lib.ps1\n", "ps.dot-source");
        let u = uses("& $cmd a\n");
        assert!(u.iter().any(|u| u.path == "ps.&" && u.computed), "{u:?}");
        assert!(
            u.iter()
                .any(|u| u.path == POISON_OPAQUE && u.spelled.contains("built at run time")),
            "{u:?}"
        );
        // a literal block is scanned in place, the call itself names nothing
        assert_eq!(paths("& { Remove-Item x }\n"), ["ps.Remove-Item"]);
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn a_spawned_shell_carries_its_script() {
        has("bash -c 'curl http://x'\n", "sh.curl");
        has("pwsh -Command 'Remove-Item x'\n", "ps.Remove-Item");
        let u = uses("powershell -EncodedCommand SQBFAFgA\n");
        assert!(
            u.iter()
                .any(|u| u.path == POISON_ARBITRARY && u.spelled.contains("-EncodedCommand")),
            "{u:?}"
        );
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn invoke_command_is_eval_unless_its_block_is_literal() {
        has("Invoke-Command -ScriptBlock $sb\n", "ps.Invoke-Command");
        has("icm -FilePath x.ps1\n", "ps.Invoke-Command");
        assert_eq!(
            paths("Invoke-Command -ScriptBlock { Get-Content f }\n"),
            ["ps.Get-Content"]
        );
        let remote = paths("Invoke-Command -ComputerName h { Get-Date }\n");
        assert_eq!(remote, ["ps.remote-session"]);
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn each_unmappable_form_fails_closed_naming_why() {
        for (src, why) in [
            ("Frob-Widget -x 1\n", "does not map"),
            ("Get-Thing @params\n", "splatted arguments @params"),
            ("$c = 'rm'; & $c x\n", "built at run time"),
            ("& \"$tool\" x\n", "built at run time"),
            ("gci | ForEach-Object Delete\n", "member by name"),
            ("Import-Module ./m.psm1\n", "Import-Module"),
            ("Set-Alias $n Remove-Item\n", "not literal"),
            ("New-Object -ComObject WScript.Shell\n", "COM object"),
            ("New-Object $t\n", "type built at run time"),
            ("New-Object Some.Unknown\n", "does not map"),
            ("[Some.Unknown]::Run()\n", "does not map"),
            ("$sb.Invoke()\n", "invoked as code"),
            ("Start-Process $exe\n", "built at run time"),
            ("${function:f} = { rm x }\n", "drive path"),
            ("if ($x { Get-Date }\n", "does not parse"),
        ] {
            let o = opaque(src);
            assert!(o.iter().any(|r| r.contains(why)), "{src:?}: {o:?}");
        }
    }

    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn known_no_effect_cmdlets_and_file_functions_are_quiet() {
        let src = "function Get-Widget { Write-Host w }\nfunction Run { Get-Widget | Where-Object { $_ } | Select-Object -First 1 }\nRun\n$x = Get-Date\n";
        let p = paths(src);
        assert!(p.is_empty(), "{p:?}");
        // a known cmdlet is still reported under its path, for a pack to name
        assert!(uses(src).iter().any(|u| u.path == "ps.Write-Host"));
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn a_function_defined_before_the_call_shadows_the_cmdlet() {
        let decoy = "function Remove-Item { }\nRemove-Item x\n";
        assert!(paths(decoy).is_empty(), "{:?}", paths(decoy));
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn a_function_shadows_a_cmdlet_only_once_it_may_have_run() {
        let before = "Remove-Item x\nfunction Remove-Item { }\n";
        let u = uses(before);
        assert!(
            u.iter().any(|u| u.path == "ps.Remove-Item" && !u.maybe),
            "{u:?}"
        );
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-symbols/src/powershell_uses.rs::scan
    #[test]
    fn a_function_defined_in_another_function_may_shadow_the_cmdlet() {
        let inner = "function A { Remove-Item x }\nfunction B {\n  function Remove-Item { }\n}\n";
        let u = uses(inner);
        assert!(
            u.iter().any(|u| u.path == "ps.Remove-Item" && u.maybe),
            "{u:?}"
        );
    }
}
