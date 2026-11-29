//! The built-in `serve` verb: a read-only MCP server generated from verb metadata.
//!
//! Every live verb declared `#[command(read_only)]` becomes one MCP tool whose input schema is
//! derived from the verb's own clap arguments and whose result is the same JSON envelope the CLI
//! prints, so there is no second API to keep in sync (cli.md, "frob serve"). Mutating verbs are
//! never listed and the write flags of read-only verbs (`--fix`, `--dry-run`) are not exposed.
//! The transport is newline-delimited JSON-RPC 2.0 on stdin and stdout; EOF on stdin ends the
//! server, and between requests it blocks on stdin, so an idle server uses no CPU.

// frob:ticket 01M44AZ69FG7NFQFNAWMQ1NM4Q
// frob:ticket 01M8MR0JWR5J3HAR4YVGCTCC5T
// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH

use std::ffi::OsString;
use std::io::{BufRead, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use clap::{Arg, ArgAction, ArgMatches};
use gob_serve::{
    CODE_INTERNAL, CODE_INVALID_REQUEST, CODE_PARSE, Line, MAX_LINE_BYTES, MAX_OUTPUT_BYTES,
    check_envelope, clip_text, negotiate_protocol, read_line,
};
use serde_json::{Map, Value, json};

use crate::cli::Cli;
use crate::command::Command;
use crate::context::Context;
use crate::error::{CliError, Outcome};

/// Largest repeat count a `Count` flag accepts (`-vvv` style); a bigger one would only allocate argv.
const MAX_COUNT: u64 = 16;

/// Most values one repeated argument may carry.
const MAX_MANY: usize = 256;

/// Verbs never offered as tools even though they are `read_only`: `agent hook` reads the hook
/// payload from the process stdin, which the serve loop itself holds, and records telemetry.
const EXCLUDED_VERBS: &[&str] = &["agent hook"];

/// Verbs whose arguments are an allow-list (clap ids) instead of "everything not hidden".
///
/// `check` is declared `read_only`, but `--ticket` and `--widen` move leases and heartbeats,
/// `--allow-concurrent` overrides the worktree lock, `--base`/`--quick` only matter with
/// `--ticket`, and `--trust-from` lets the caller choose which ref is trusted.
const ARG_ALLOW: &[(&str, &[&str])] = &[(
    "check",
    &["only", "fail_on", "explain", "teach", "timing", "profile"],
)];

/// Flags always added to a verb's argv, whatever the caller sent: `check` never runs the
/// `[[check.tool]]` stages (arbitrary configured commands) from a tool call.
const FORCED_ARGS: &[(&str, &[&str])] = &[("check", &["--skip-tools"])];

/// Argument ids that are never exposed to a tool call: global flags, clap built-ins and write flags.
const HIDDEN_ARGS: &[&str] = &[
    "format", "json", "text", "quiet", "verbose", "color", "cwd", "schema", "help", "version",
    "dry_run", "fix",
];

/// Serve the read-only verbs of this product as MCP tools over stdin and stdout.
#[derive(Debug, Clone, Copy, Default, crate::Command)]
#[command(verb = "serve", product = "any", exits(ok, usage, internal))]
pub struct ServeCmd;

impl ServeCmd {
    /// The verb path the root intercepts to start the MCP loop.
    pub(crate) const VERB: &'static str = "serve";
}

/// `serve` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ServeArgs {
    #[arg(long, help = "Speak MCP over stdio (the default and only transport)")]
    mcp: bool,
}

impl Command for ServeCmd {
    type Data = ();

    fn configure(cmd: clap::Command) -> clap::Command {
        crate::augment::<ServeArgs>(cmd)
    }

    fn from_matches(matches: &ArgMatches) -> Result<Self, CliError> {
        crate::parse::<ServeArgs>(matches)?;
        Ok(Self)
    }

    fn run(&self, _ctx: &Context) -> Outcome<()> {
        Err(CliError::internal(
            "serve is started by the root, not run as a buffered verb",
        ))
    }
}

/// Why the MCP transport stopped.
#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    /// Reading a request or writing a reply failed.
    #[error("mcp transport i/o failed: {0}")]
    Io(#[from] std::io::Error),
}

/// How one argument is passed on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Flag,
    Count,
    One,
    Many,
}

/// One tool input property and how to turn it back into argv.
#[derive(Debug, Clone)]
struct Param {
    key: String,
    long: Option<String>,
    short: Option<char>,
    index: Option<usize>,
    shape: Shape,
    required: bool,
    schema: Value,
}

/// One MCP tool: a read-only verb with its argv mapping.
#[derive(Debug, Clone)]
struct Tool {
    name: String,
    verb: &'static str,
    summary: &'static str,
    params: Vec<Param>,
    forced: &'static [&'static str],
}

impl Tool {
    /// The MCP `tools/list` entry; the input schema is the verb's argument schema.
    fn listing(&self) -> Value {
        let properties: Map<String, Value> = self
            .params
            .iter()
            .map(|p| (p.key.clone(), p.schema.clone()))
            .collect();
        let required: Vec<&str> = self
            .params
            .iter()
            .filter(|p| p.required)
            .map(|p| p.key.as_str())
            .collect();
        json!({
            "name": self.name,
            "description": self.summary,
            "inputSchema": {
                "type": "object",
                "properties": properties,
                "required": required,
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": true, "idempotentHint": true },
        })
    }
}

/// The tool name of a verb: product and verb words joined by underscores.
fn tool_name(product: &str, verb: &str) -> String {
    format!("{product}_{}", verb.replace([' ', '-'], "_"))
}

/// How an argument is named: (schema key, long flag, short flag, positional index).
fn identity_of(arg: &Arg) -> (String, Option<String>, Option<char>, Option<usize>) {
    let long = arg.get_long().map(str::to_owned);
    let short = arg.get_short();
    let positional = long.is_none() && short.is_none();
    let key = long.clone().unwrap_or_else(|| arg.get_id().to_string());
    let index = positional.then(|| arg.get_index().unwrap_or(usize::MAX));
    (key, long, short, index)
}

/// The JSON Schema property for one clap argument, plus the way it is passed.
fn param_of(arg: &Arg) -> Param {
    let shape = match arg.get_action() {
        ArgAction::SetTrue | ArgAction::SetFalse => Shape::Flag,
        ArgAction::Count => Shape::Count,
        ArgAction::Append => Shape::Many,
        _ if arg.get_num_args().is_some_and(|r| r.max_values() > 1) => Shape::Many,
        _ => Shape::One,
    };
    let (key, long, short, index) = identity_of(arg);
    let mut scalar = Map::new();
    scalar.insert("type".into(), json!("string"));
    let values: Vec<String> = arg
        .get_possible_values()
        .iter()
        .filter(|v| !v.is_hide_set())
        .map(|v| v.get_name().to_owned())
        .collect();
    if !values.is_empty() {
        scalar.insert("enum".into(), json!(values));
    }
    let mut schema = match shape {
        Shape::Flag => json!({ "type": "boolean" }),
        Shape::Count => json!({ "type": "integer", "minimum": 0, "maximum": MAX_COUNT }),
        Shape::One => Value::Object(scalar),
        Shape::Many => json!({ "type": "array", "items": Value::Object(scalar) }),
    };
    if let (Some(help), Some(obj)) = (arg.get_help(), schema.as_object_mut()) {
        obj.insert("description".into(), json!(help.to_string()));
    }
    Param {
        key,
        long,
        short,
        index,
        shape,
        required: arg.is_required_set(),
        schema,
    }
}

/// Find the clap command of `verb` (words separated by spaces) under `root`.
fn find_leaf<'a>(root: &'a clap::Command, verb: &str) -> Option<&'a clap::Command> {
    verb.split(' ').try_fold(root, |cmd, word| {
        cmd.get_subcommands().find(|c| c.get_name() == word)
    })
}

/// Render a scalar JSON value as one argv word.
fn word(key: &str, v: &Value) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s.clone()),
        Value::Number(n) => Ok(n.to_string()),
        Value::Bool(b) => Ok(b.to_string()),
        _ => Err(format!(
            "argument `{key}` must be a string, number or boolean"
        )),
    }
}

/// Turn tool arguments into the verb's argv (always `--json`); options first, positionals after `--`.
fn argv_of(tool: &Tool, given: &Map<String, Value>) -> Result<Vec<OsString>, String> {
    let mut argv: Vec<OsString> = tool.verb.split(' ').map(OsString::from).collect();
    argv.push("--json".into());
    argv.extend(tool.forced.iter().map(OsString::from));
    let mut positionals: Vec<(usize, String)> = Vec::new();
    for (key, value) in given {
        let Some(p) = tool.params.iter().find(|p| &p.key == key) else {
            return Err(format!("unknown argument `{key}` for `{}`", tool.name));
        };
        let values: Vec<&Value> = match (p.shape, value) {
            (Shape::Many, Value::Array(items)) if items.len() > MAX_MANY => {
                return Err(format!("`{key}` takes at most {MAX_MANY} values"));
            }
            (Shape::Many, Value::Array(items)) => items.iter().collect(),
            _ => vec![value],
        };
        if let Some(index) = p.index {
            for v in values {
                positionals.push((index, word(key, v)?));
            }
            continue;
        }
        let flag = match (&p.long, p.short) {
            (Some(l), _) => format!("--{l}"),
            (None, Some(s)) => format!("-{s}"),
            (None, None) => unreachable!("a non-positional has a flag name"),
        };
        match p.shape {
            Shape::Flag => {
                if value
                    .as_bool()
                    .ok_or_else(|| format!("`{key}` must be a boolean"))?
                {
                    argv.push(flag.into());
                }
            }
            Shape::Count => {
                let n = value
                    .as_u64()
                    .filter(|n| *n <= MAX_COUNT)
                    .ok_or_else(|| format!("`{key}` must be an integer from 0 to {MAX_COUNT}"))?;
                argv.extend((0..n).map(|_| OsString::from(&flag)));
            }
            Shape::One | Shape::Many => {
                for v in values {
                    let w = word(key, v)?;
                    if p.long.is_some() {
                        argv.push(format!("{flag}={w}").into());
                    } else {
                        argv.extend([OsString::from(&flag), w.into()]);
                    }
                }
            }
        }
    }
    if !positionals.is_empty() {
        positionals.sort_by_key(|(i, _)| *i);
        argv.push("--".into());
        argv.extend(positionals.into_iter().map(|(_, w)| OsString::from(w)));
    }
    Ok(argv)
}

/// A JSON-RPC error reply.
fn rpc_error(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

impl Cli {
    /// The MCP tools: one per live read-only verb of this product, sorted by name.
    fn mcp_tools(&self) -> Vec<Tool> {
        let root = self.build(false);
        let mut tools: Vec<Tool> = self
            .verbs
            .iter()
            .filter(|v| {
                v.meta.read_only
                    && !EXCLUDED_VERBS.contains(&v.meta.verb)
                    && v.meta.deprecated.is_none()
                    && (v.meta.product == self.product || v.meta.product == "any")
            })
            .filter_map(|v| {
                let leaf = find_leaf(&root, v.meta.verb)?;
                let allow = ARG_ALLOW
                    .iter()
                    .find(|(verb, _)| *verb == v.meta.verb)
                    .map(|(_, ids)| *ids);
                let forced = FORCED_ARGS
                    .iter()
                    .find(|(verb, _)| *verb == v.meta.verb)
                    .map_or(&[][..], |(_, flags)| *flags);
                let params = leaf
                    .get_arguments()
                    .filter(|a| !HIDDEN_ARGS.contains(&a.get_id().as_str()))
                    .filter(|a| allow.is_none_or(|ids| ids.contains(&a.get_id().as_str())))
                    .map(param_of)
                    .collect();
                Some(Tool {
                    name: tool_name(self.product, v.meta.verb),
                    verb: v.meta.verb,
                    summary: v.meta.summary,
                    params,
                    forced,
                })
            })
            .collect();
        tools.sort_by(|a, b| a.name.cmp(&b.name));
        tracing::debug!(
            tools = tools.len(),
            "mcp tools generated from verb metadata"
        );
        tools
    }

    /// Serve MCP (newline-delimited JSON-RPC) from `input` to `out` until EOF, running tools in `cwd`.
    ///
    /// # Errors
    ///
    /// [`ServeError::Io`] when reading a request or writing a reply fails.
    pub fn serve_mcp<R: BufRead, W: Write>(
        &self,
        input: R,
        out: &mut W,
        cwd: &Path,
    ) -> Result<(), ServeError> {
        let tools = self.mcp_tools();
        tracing::info!(tools = tools.len(), "mcp server ready");
        let mut input = input;
        while let Some(line) = read_line(&mut input, MAX_LINE_BYTES)? {
            let reply = match line {
                Line::Text(text) if text.trim().is_empty() => continue,
                Line::Text(text) => self.mcp_reply(&tools, &text, cwd),
                Line::Invalid => Some(rpc_error(&Value::Null, CODE_PARSE, "request is not UTF-8")),
                Line::TooLong => Some(rpc_error(
                    &Value::Null,
                    CODE_INVALID_REQUEST,
                    "request line too long",
                )),
            };
            if let Some(reply) = reply {
                writeln!(out, "{reply}")?;
                out.flush()?;
            }
        }
        tracing::info!("mcp server: stdin closed, exiting");
        Ok(())
    }

    /// The reply to one request line, or `None` for a notification.
    fn mcp_reply(&self, tools: &[Tool], line: &str, cwd: &Path) -> Option<Value> {
        let Ok(msg) = serde_json::from_str::<Value>(line) else {
            tracing::debug!("mcp: unparseable request");
            return Some(rpc_error(&Value::Null, CODE_PARSE, "parse error"));
        };
        let Some(obj) = msg.as_object() else {
            return Some(rpc_error(
                &Value::Null,
                CODE_INVALID_REQUEST,
                "request must be an object",
            ));
        };
        if let Err(why) = check_envelope(obj) {
            let id = obj.get("id").filter(|i| i.is_string() || i.is_number());
            return Some(rpc_error(
                id.unwrap_or(&Value::Null),
                CODE_INVALID_REQUEST,
                why,
            ));
        }
        let id = obj.get("id").cloned();
        let method = obj
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default();
        tracing::debug!(method, "mcp request");
        let id = id?;
        let params = obj.get("params").cloned().unwrap_or(Value::Null);
        let result = match method {
            "initialize" => json!({
                "protocolVersion": negotiate_protocol(
                    params.get("protocolVersion").and_then(Value::as_str),
                ),
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": self.product, "version": self.version },
            }),
            "ping" => json!({}),
            "tools/list" => json!({ "tools": tools.iter().map(Tool::listing).collect::<Vec<_>>() }),
            "tools/call" => {
                // A panic in one verb must not take the whole session down.
                let called = catch_unwind(AssertUnwindSafe(|| self.mcp_call(tools, &params, cwd)));
                match called {
                    Ok(Ok(v)) => v,
                    Ok(Err(message)) => return Some(rpc_error(&id, -32602, &message)),
                    Err(_) => {
                        tracing::error!("mcp: tool call panicked");
                        return Some(rpc_error(
                            &id,
                            CODE_INTERNAL,
                            "internal error: tool call panicked",
                        ));
                    }
                }
            }
            _ => return Some(rpc_error(&id, -32601, "method not found")),
        };
        Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    /// Run one `tools/call`: the result text is the CLI's JSON envelope for the verb.
    fn mcp_call(&self, tools: &[Tool], params: &Value, cwd: &Path) -> Result<Value, String> {
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .ok_or("tools/call needs a tool name")?;
        let tool = tools
            .iter()
            .find(|t| t.name == name)
            .ok_or_else(|| format!("unknown tool `{name}`"))?;
        let empty = Map::new();
        let given = match params.get("arguments") {
            None | Some(Value::Null) => &empty,
            Some(Value::Object(m)) => m,
            Some(_) => return Err("arguments must be an object".to_owned()),
        };
        let argv = argv_of(tool, given)?;
        tracing::info!(tool = name, "mcp tool call");
        let exec = self.execute(argv, Some(cwd), false);
        let text = if exec.stdout.is_empty() {
            exec.stderr
        } else {
            exec.stdout
        };
        let text = clip_text(text, MAX_OUTPUT_BYTES);
        Ok(json!({
            "content": [{ "type": "text", "text": text.trim_end() }],
            "isError": exec.exit >= 2,
        }))
    }
}
