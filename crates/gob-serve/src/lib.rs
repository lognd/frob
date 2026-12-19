//! Shared MCP transport plumbing: the per-launch token (D29), JSON-RPC 2.0 dispatch and a
//! newline-delimited line transport.
//!
//! A product supplies a [`Tools`] implementation (a fixed list of read-only tools) and a
//! [`Token`]; [`Server`] does everything else. Every request that carries an `id` must present
//! the token in `params._meta.token`; a request without it, with an empty one or with a wrong
//! one is refused with [`CODE_UNAUTHORIZED`] before the method is even looked at, so an
//! unauthenticated peer learns nothing (not the tool list, not whether a tool exists).
//! Notifications get no reply, authenticated or not. The token is compared in constant time and
//! is never written to a log: [`Token`] has no `Display` and a redacted `Debug`.
//!
//! Security boundary: the one exception to the token is [`Server::over_stdio`] with no token, for
//! a session (served only by [`Server::serve_stdio`], which owns the process's stdin and stdout;
//! [`Server::serve`] refuses a tokenless server) whose stdin and stdout are a private pipe to the process that launched the server
//! (an MCP harness). Nobody else can write to that pipe, so a token adds nothing there, and a
//! standard MCP client has no way to send one. A server bound to a network listener (HTTP, a
//! socket) must always be built with [`Server::new`], which has no tokenless form.
//!
//! The server is read-only by construction: it dispatches only names that [`Tools::list`]
//! returned, every listing is annotated `readOnlyHint`, and [`Tools::call`] takes `&self`.
//! The core stays synchronous; the transport blocks on its input, so an idle server uses no CPU.

// frob:ticket 01M3Z714XYJEHXHNWXKVXAYFQJ

use std::fmt;
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use serde_json::{Map, Value, json};
use subtle::ConstantTimeEq;

/// JSON-RPC code for a request whose token is missing, empty or wrong.
pub const CODE_UNAUTHORIZED: i64 = -32001;
/// JSON-RPC code for malformed JSON.
pub const CODE_PARSE: i64 = -32700;
/// JSON-RPC code for a request that is not a single JSON-RPC request object.
pub const CODE_INVALID_REQUEST: i64 = -32600;
/// JSON-RPC code for a method the server does not implement.
pub const CODE_METHOD_NOT_FOUND: i64 = -32601;
/// JSON-RPC code for bad parameters, including an unknown tool name.
pub const CODE_INVALID_PARAMS: i64 = -32602;

/// MCP protocol revision announced when the client does not name a supported one.
pub const DEFAULT_PROTOCOL: &str = "2025-06-18";
/// Protocol revisions this server speaks, newest first.
const SUPPORTED_PROTOCOLS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];
/// Longest request line the transport buffers, in bytes; a longer line is refused and skipped.
pub const MAX_LINE_BYTES: usize = 1 << 20;
/// Longest tool result text returned, in bytes; more is cut and says so.
pub const MAX_OUTPUT_BYTES: usize = 4 << 20;
/// JSON-RPC code for an internal error, including a tool that panicked.
pub const CODE_INTERNAL: i64 = -32603;
/// How long a tool call may run before [`Server::with_call_timeout`] gives up on it; a launcher
/// that wants a bound passes this or its own.
pub const DEFAULT_CALL_TIMEOUT: Duration = Duration::from_secs(300);
/// Most timed-out tool calls that may still be running at once; past this every call is refused
/// until one finishes, so a hung tool cannot pile up threads.
const MAX_ABANDONED_CALLS: usize = 4;
/// Random bytes in a generated token (rendered as twice as many hex digits).
const TOKEN_BYTES: usize = 32;
/// Environment variable a harness sets to choose the token of a stdio session itself.
pub const TOKEN_ENV: &str = "GOB_SERVE_TOKEN";

/// Why the plumbing failed.
#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    /// The operating system gave no randomness for the token.
    #[error("no randomness available for the launch token: {0}")]
    Entropy(String),
    /// Reading a request or writing a reply failed.
    #[error("mcp transport i/o failed: {0}")]
    Io(#[from] std::io::Error),
    /// A tokenless stdio server was asked to serve a caller-supplied transport.
    #[error("a tokenless stdio server serves only the process's own stdin and stdout")]
    TokenlessTransport,
}

/// The per-launch secret every request must present.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// A fresh random token (64 hex digits) for this launch.
    ///
    /// # Errors
    ///
    /// [`ServeError::Entropy`] when the OS random source fails.
    // frob:ticket 01M9PY4HN4ZR3XNS7K08P8497P
    pub fn generate() -> Result<Self, ServeError> {
        let mut bytes = [0u8; TOKEN_BYTES];
        getrandom::fill(&mut bytes).map_err(|e| ServeError::Entropy(e.to_string()))?;
        let hex = gob_text::hex_lower(&bytes);
        tracing::debug!("launch token generated");
        Ok(Self(hex))
    }

    /// A token from a known value (tests, or a launcher that supplies one); `None` when empty,
    /// because an empty token would let an empty presentation through.
    pub fn from_value(value: &str) -> Option<Self> {
        (!value.is_empty()).then(|| Self(value.to_owned()))
    }

    /// The secret text, for handing to the one legitimate client; never log it.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// True when `presented` equals this token, compared in constant time; empty never matches.
    pub fn verify(&self, presented: &str) -> bool {
        !presented.is_empty() && bool::from(self.0.as_bytes().ct_eq(presented.as_bytes()))
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(<redacted>)")
    }
}

/// One tool as listed to the client.
#[derive(Debug, Clone)]
pub struct ToolSpec {
    /// Tool name, the key of `tools/call`.
    pub name: String,
    /// One-line description.
    pub description: String,
    /// JSON Schema of the arguments object.
    pub input_schema: Value,
}

impl ToolSpec {
    /// The MCP `tools/list` entry, always annotated read-only and idempotent.
    fn as_listing(&self) -> Value {
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": self.input_schema,
            "annotations": { "readOnlyHint": true, "idempotentHint": true },
        })
    }
}

/// The product's read-only tools.
pub trait Tools {
    /// Every tool on offer; only these names are ever dispatched.
    fn list(&self) -> Vec<ToolSpec>;

    /// Run the named tool, returning its JSON result, or a message when the call itself failed.
    ///
    /// # Errors
    ///
    /// The failure text, reported to the client as a tool error.
    fn call(&self, name: &str, arguments: &Map<String, Value>) -> Result<Value, String>;
}

/// Who may talk to a [`Server`].
enum Gate {
    /// Every request must present this token.
    Token(Token),
    /// No token: only for stdio, a private pipe to the launching process (see the crate docs).
    StdioPipe,
}

/// An MCP server over a [`Tools`] set, guarded by a [`Token`] (or, on stdio only, by the pipe).
pub struct Server<T: Tools> {
    name: String,
    version: String,
    gate: Gate,
    instructions: String,
    tools: Arc<T>,
    deadline: Option<Deadline>,
}

/// What a tool call under a deadline came to.
enum Bounded {
    /// The tool answered (or failed) in time.
    Done(Result<Value, String>),
    /// The tool panicked; the payload is re-raised on the serving thread.
    Panicked(Box<dyn std::any::Any + Send>),
    /// The tool did not answer in time; it keeps running detached.
    TimedOut(Duration),
    /// Too many earlier timed-out calls are still running.
    Busy,
}

/// Runs one tool call on its own thread and waits for it at most the stored time.
type Runner = Box<dyn Fn(String, Map<String, Value>) -> Bounded + Send + Sync>;

struct Deadline {
    run: Runner,
}

/// Run `name` on a fresh thread, waiting at most `limit`; an unfinished call is abandoned because
/// a thread cannot be cancelled. `running` counts call threads alive, so on entry (calls are
/// served one at a time) it is exactly the abandoned ones.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn run_bounded<T: Tools + Send + Sync + 'static>(
    tools: &Arc<T>,
    running: &Arc<AtomicUsize>,
    limit: Duration,
    name: String,
    arguments: Map<String, Value>,
) -> Bounded {
    if running.load(Ordering::SeqCst) >= MAX_ABANDONED_CALLS {
        return Bounded::Busy;
    }
    let (tx, rx) = mpsc::channel();
    running.fetch_add(1, Ordering::SeqCst);
    let spawned = spawn_call(tools, running, tx, name, arguments);
    if let Err(e) = spawned {
        running.fetch_sub(1, Ordering::SeqCst);
        return Bounded::Done(Err(format!("cannot start the tool call: {e}")));
    }
    match rx.recv_timeout(limit) {
        Ok(Ok(result)) => Bounded::Done(result),
        Ok(Err(payload)) => Bounded::Panicked(payload),
        Err(_) => Bounded::TimedOut(limit),
    }
}

/// What a call thread sends back: the tool's answer, or the payload of its panic.
type CallOutcome = std::thread::Result<Result<Value, String>>;

/// Start the thread that runs `name` and sends its outcome on `tx`; the thread decrements
/// `running` when it ends, whether or not anyone still waits for it.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn spawn_call<T: Tools + Send + Sync + 'static>(
    tools: &Arc<T>,
    running: &Arc<AtomicUsize>,
    tx: mpsc::Sender<CallOutcome>,
    name: String,
    arguments: Map<String, Value>,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    let (tools, alive) = (Arc::clone(tools), Arc::clone(running));
    std::thread::Builder::new()
        .name("gob-serve-call".to_owned())
        .spawn(move || {
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                tools.call(&name, &arguments)
            }));
            // A send fails only when the caller already gave up on this call.
            tx.send(out).ok();
            alive.fetch_sub(1, Ordering::SeqCst);
        })
}

impl<T: Tools> Server<T> {
    /// A server announcing `name` and `version`, serving `tools` to whoever holds `token`; the
    /// only constructor for a server on a network listener.
    pub fn new(name: &str, version: &str, token: Token, tools: T) -> Self {
        Self::gated(name, version, Gate::Token(token), tools)
    }

    /// A server for a stdio session a harness launched: `token` when the harness chose one
    /// (from [`TOKEN_ENV`]), else no token at all.
    ///
    /// Security: the tokenless form is sound only because stdin and stdout are a private pipe
    /// to the launching process. Never hand this server a network listener; use [`Server::new`].
    // frob:ticket 01MA5Z14BW21CHE88V079BX05T
    // frob:ticket 01MA6VZ6TP348W9FBQP9ATNHTF
    pub fn over_stdio(name: &str, version: &str, token: Option<Token>, tools: T) -> Self {
        let gate = token.map_or(Gate::StdioPipe, Gate::Token);
        Self::gated(name, version, gate, tools)
    }

    fn gated(name: &str, version: &str, gate: Gate, tools: T) -> Self {
        Self {
            name: name.to_owned(),
            version: version.to_owned(),
            gate,
            instructions: String::new(),
            tools: Arc::new(tools),
            deadline: None,
        }
    }

    /// Answer `initialize` with `text` as the MCP `instructions`: where an agent starts.
    // frob:ticket 01MA5Z14BW21CHE88V079BX05T
    #[must_use]
    pub fn with_instructions(mut self, text: &str) -> Self {
        text.clone_into(&mut self.instructions);
        self
    }

    /// True when the gate lets a request presenting `presented` through.
    fn admits(&self, presented: &str) -> bool {
        match &self.gate {
            Gate::Token(token) => token.verify(presented),
            Gate::StdioPipe => true,
        }
    }

    /// Serve newline-delimited JSON-RPC from `input` to `out` until EOF.
    ///
    /// # Errors
    ///
    /// [`ServeError::TokenlessTransport`] for a server built by [`Server::over_stdio`] with no
    /// token (use [`Server::serve_stdio`]), [`ServeError::Io`] when reading a request or writing
    /// a reply fails.
    // frob:ticket 01MA6VZ6TP348W9FBQP9ATNHTF
    pub fn serve<R: BufRead, W: Write>(&self, input: R, out: &mut W) -> Result<(), ServeError> {
        if matches!(self.gate, Gate::StdioPipe) {
            return Err(ServeError::TokenlessTransport);
        }
        self.run(input, out)
    }

    /// Serve this process's own stdin and stdout until EOF; the only way to serve a tokenless
    /// [`Server::over_stdio`] server, since the pipe is then not a caller-supplied transport.
    ///
    /// # Errors
    ///
    /// [`ServeError::Io`] when reading a request or writing a reply fails.
    // frob:ticket 01MA6VZ6TP348W9FBQP9ATNHTF
    pub fn serve_stdio(&self) -> Result<(), ServeError> {
        let stdin = std::io::stdin();
        // frob:defer LOG001 because="stdout is the MCP wire protocol" ticket=01M79PWQP03T5YH7QVM72KW077
        let mut stdout = std::io::stdout().lock();
        self.run(stdin.lock(), &mut stdout)
    }

    // frob:ticket 01MA6VZ6TP348W9FBQP9ATNHTF
    fn run<R: BufRead, W: Write>(&self, input: R, out: &mut W) -> Result<(), ServeError> {
        tracing::info!(server = %self.name, "mcp server ready");
        serve_lines(input, out, |line| self.handle_line(line))?;
        tracing::info!("mcp server: input closed, exiting");
        Ok(())
    }

    /// The reply to one request line, or `None` for a notification.
    pub fn handle_line(&self, line: &str) -> Option<Value> {
        let request = match parse_request(line) {
            Ok(r) => r,
            Err(reply) => return Some(reply),
        };
        let Request { id, method, params } = request;
        let presented = params
            .pointer("/_meta/token")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !self.admits(presented) {
            tracing::warn!(
                has_token = !presented.is_empty(),
                "mcp: request refused, token missing or wrong"
            );
            return id
                .map(|id| rpc_error(&id, CODE_UNAUTHORIZED, "unauthorized: bad or missing token"));
        }
        let method = method.as_str();
        tracing::debug!(method, "mcp request");
        let id = id?;
        let dispatched = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.dispatch(method, &params)
        }))
        .unwrap_or_else(|_| {
            tracing::error!(method, "mcp: handler panicked");
            Err((CODE_INTERNAL, "internal error: handler panicked".to_owned()))
        });
        match dispatched {
            Ok(result) => Some(json!({ "jsonrpc": "2.0", "id": id, "result": result })),
            Err((code, message)) => Some(rpc_error(&id, code, &message)),
        }
    }

    /// Route an authenticated request to its result or a `(code, message)` error.
    fn dispatch(&self, method: &str, params: &Value) -> Result<Value, (i64, String)> {
        match method {
            "initialize" => Ok(initialize_result(
                params,
                &self.name,
                &self.version,
                &self.instructions,
            )),
            "ping" => Ok(json!({})),
            "tools/list" => {
                let mut listed = Vec::new();
                for spec in self.tools.list() {
                    listed.push(spec.as_listing());
                }
                Ok(json!({ "tools": listed }))
            }
            "tools/call" => self.call(params).map_err(|m| (CODE_INVALID_PARAMS, m)),
            _ => Err((CODE_METHOD_NOT_FOUND, "method not found".to_owned())),
        }
    }

    /// The tool's own result, bounded by the call timeout when one is set.
    fn run_tool(&self, name: &str, arguments: &Map<String, Value>) -> Result<Value, String> {
        let Some(deadline) = &self.deadline else {
            return self.tools.call(name, arguments);
        };
        match (deadline.run)(name.to_owned(), arguments.clone()) {
            Bounded::Done(result) => result,
            Bounded::Panicked(payload) => std::panic::resume_unwind(payload),
            Bounded::TimedOut(limit) => {
                tracing::warn!(tool = name, "mcp: tool call timed out");
                Err(format!(
                    "tool `{name}` did not finish within {} s and was abandoned",
                    limit.as_secs()
                ))
            }
            Bounded::Busy => Err("earlier timed-out tool calls are still running".to_owned()),
        }
    }

    /// Run one `tools/call`; an unlisted name or non-object arguments are invalid params.
    fn call(&self, params: &Value) -> Result<Value, String> {
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .ok_or("tools/call needs a tool name")?;
        if !self.tools.list().iter().any(|t| t.name == name) {
            tracing::warn!(tool = name, "mcp: unknown tool requested");
            return Err(format!("unknown tool `{name}`"));
        }
        let empty = Map::new();
        let arguments = match params.get("arguments") {
            None | Some(Value::Null) => &empty,
            Some(Value::Object(m)) => m,
            Some(_) => return Err("arguments must be an object".to_owned()),
        };
        tracing::info!(tool = name, "mcp tool call");
        let (text, is_error) = match self.run_tool(name, arguments) {
            Ok(v) => (v.to_string(), false),
            Err(message) => (message, true),
        };
        let text = clip_text(text, MAX_OUTPUT_BYTES);
        Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": is_error }))
    }
}

impl<T: Tools + Send + Sync + 'static> Server<T> {
    /// Bound every `tools/call` to `limit`: a call still running then is reported to the client as
    /// a tool error and left to finish on a detached thread, so one hung tool cannot wedge the
    /// session. At most a few such abandoned calls are tolerated before calls are refused.
    #[must_use]
    pub fn with_call_timeout(mut self, limit: Duration) -> Self {
        let tools = Arc::clone(&self.tools);
        let running = Arc::new(AtomicUsize::new(0));
        self.deadline = Some(Deadline {
            run: Box::new(move |name, arguments| {
                run_bounded(&tools, &running, limit, name, arguments)
            }),
        });
        self
    }
}

/// Cut `text` to at most `max` bytes on a character boundary, marking the cut.
pub fn clip_text(mut text: String, max: usize) -> String {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text.push_str("\n[output truncated]");
    text
}

/// The protocol revision to answer an `initialize` that asked for `requested`: the same
/// revision when this server speaks it, otherwise the newest one it does.
pub fn negotiate_protocol(requested: Option<&str>) -> &'static str {
    requested
        .and_then(|r| SUPPORTED_PROTOCOLS.iter().copied().find(|s| *s == r))
        .unwrap_or(DEFAULT_PROTOCOL)
}

/// The MCP `initialize` result for server `name` at `version`; `instructions` is left out when empty.
// frob:ticket 01MA5Z14BW21CHE88V079BX05T
pub fn initialize_result(params: &Value, name: &str, version: &str, instructions: &str) -> Value {
    let mut result = json!({
        "protocolVersion": negotiate_protocol(params.get("protocolVersion").and_then(Value::as_str)),
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": name, "version": version },
    });
    if !instructions.is_empty() {
        result["instructions"] = json!(instructions);
    }
    result
}

/// One line of the transport.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    /// A complete line of valid UTF-8, without its newline.
    Text(String),
    /// A line that is not valid UTF-8; it was consumed.
    Invalid,
    /// A line longer than the bound; it was consumed without being buffered.
    TooLong,
}

/// Read the next line from `input`, buffering at most `max` bytes of it; `None` at end of input.
///
/// A line that is too long or not UTF-8 is consumed whole and reported, never an error, so one
/// hostile line cannot end the session.
///
/// # Errors
///
/// The underlying read failure.
pub fn read_line<R: BufRead>(input: &mut R, max: usize) -> std::io::Result<Option<Line>> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut too_long = false;
    let mut any = false;
    loop {
        let buf = match input.fill_buf() {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if buf.is_empty() {
            break;
        }
        any = true;
        let (chunk, found) = match buf.iter().position(|b| *b == b'\n') {
            Some(i) => (&buf[..i], true),
            None => (buf, false),
        };
        if !too_long {
            if bytes.len() + chunk.len() > max {
                too_long = true;
                bytes = Vec::new();
            } else {
                bytes.extend_from_slice(chunk);
            }
        }
        let used = chunk.len() + usize::from(found);
        input.consume(used);
        if found {
            break;
        }
    }
    if !any {
        return Ok(None);
    }
    if too_long {
        return Ok(Some(Line::TooLong));
    }
    Ok(Some(match String::from_utf8(bytes) {
        Ok(text) => Line::Text(text.trim_end_matches('\r').to_owned()),
        Err(_) => Line::Invalid,
    }))
}

/// Check the JSON-RPC envelope of a request object: `jsonrpc` is `"2.0"`, `method` is a string
/// and `id`, when present, is a string, a number or null. The error is the invalid-request text.
///
/// # Errors
///
/// The reason the envelope is invalid.
pub fn check_envelope(obj: &Map<String, Value>) -> Result<(), &'static str> {
    if obj.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err("jsonrpc must be \"2.0\"");
    }
    if !matches!(
        obj.get("id"),
        None | Some(Value::String(_) | Value::Number(_) | Value::Null)
    ) {
        return Err("id must be a string, a number or null");
    }
    if !obj.get("method").is_some_and(Value::is_string) {
        return Err("method must be a string");
    }
    Ok(())
}

/// One validated JSON-RPC request.
#[derive(Debug)]
pub struct Request {
    /// The request id; `None` for a notification.
    pub id: Option<Value>,
    /// The method name.
    pub method: String,
    /// The `params` value, `null` when absent.
    pub params: Value,
}

/// Parse one request line and check its envelope.
///
/// # Errors
///
/// The ready-to-send JSON-RPC error reply when the line is not valid JSON or not a valid request.
pub fn parse_request(line: &str) -> Result<Request, Value> {
    let Ok(msg) = serde_json::from_str::<Value>(line) else {
        tracing::debug!("mcp: unparseable request");
        return Err(rpc_error(&Value::Null, CODE_PARSE, "parse error"));
    };
    let Some(obj) = msg.as_object() else {
        tracing::debug!("mcp: request is not an object");
        return Err(rpc_error(
            &Value::Null,
            CODE_INVALID_REQUEST,
            "request must be a single object",
        ));
    };
    if let Err(why) = check_envelope(obj) {
        tracing::debug!(why, "mcp: invalid request envelope");
        let id = obj.get("id").filter(|i| i.is_string() || i.is_number());
        return Err(rpc_error(
            id.unwrap_or(&Value::Null),
            CODE_INVALID_REQUEST,
            why,
        ));
    }
    Ok(Request {
        id: obj.get("id").cloned(),
        method: obj
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        params: obj.get("params").cloned().unwrap_or(Value::Null),
    })
}

/// Read newline-delimited requests from `input` until EOF, writing each `handle` reply to `out`.
///
/// A line that is not UTF-8 or is longer than [`MAX_LINE_BYTES`] gets an error reply and the
/// session goes on; blank lines are skipped.
///
/// # Errors
///
/// The underlying read or write failure.
pub fn serve_lines<R: BufRead, W: Write>(
    mut input: R,
    out: &mut W,
    mut handle: impl FnMut(&str) -> Option<Value>,
) -> std::io::Result<()> {
    while let Some(line) = read_line(&mut input, MAX_LINE_BYTES)? {
        let reply = match line {
            Line::Text(text) if text.trim().is_empty() => continue,
            Line::Text(text) => handle(&text),
            Line::Invalid => Some(rpc_error(&Value::Null, CODE_PARSE, "request is not UTF-8")),
            Line::TooLong => Some(rpc_error(
                &Value::Null,
                CODE_INVALID_REQUEST,
                "request line too long",
            )),
        };
        let wire = reply
            .map(|r| {
                format!(
                    "{r}
"
                )
            })
            .unwrap_or_default();
        out.write_all(wire.as_bytes())?;
        out.flush()?;
    }
    Ok(())
}

/// A JSON-RPC error reply.
pub fn rpc_error(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Nothing;
    impl Tools for Nothing {
        fn list(&self) -> Vec<ToolSpec> {
            Vec::new()
        }
        fn call(&self, _: &str, _: &Map<String, Value>) -> Result<Value, String> {
            Err(String::new())
        }
    }

    // frob:ticket 01MA6VZ6TP348W9FBQP9ATNHTF
    // frob:tests crates/gob-serve/src/lib.rs::Server.serve
    #[test]
    fn a_tokenless_stdio_server_refuses_a_caller_supplied_transport() {
        let open = Server::over_stdio("t", "0", None, Nothing);
        let mut out = Vec::new();
        let err = open.serve(&b""[..], &mut out).expect_err("refused");
        assert!(matches!(err, ServeError::TokenlessTransport), "{err}");
        assert!(out.is_empty());
        let gated = Server::over_stdio("t", "0", Token::from_value("x"), Nothing);
        gated
            .serve(&b""[..], &mut out)
            .expect("a token-gated one serves");
    }
}
