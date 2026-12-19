//! `serve`: the MCP tool list and calls are generated from verb metadata.

use std::io::Cursor;

use gob_cli::clap::{Arg, ArgAction, ArgMatches};
use gob_cli::{Cli, CliError, Command, Context, Outcome, Payload};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize, JsonSchema)]
struct Seen {
    name: String,
    loud: bool,
    tags: Vec<String>,
}

/// Read a thing.
#[derive(Debug, Default, Command)]
#[command(
    verb = "thing peek",
    product = "dummy",
    idempotent = true,
    read_only,
    exits(ok, usage)
)]
struct Peek {
    name: String,
    loud: bool,
    tags: Vec<String>,
}

impl Command for Peek {
    type Data = Seen;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd.arg(Arg::new("name").required(true).help("What to read"))
            .arg(Arg::new("loud").long("loud").action(ArgAction::SetTrue))
            .arg(Arg::new("tag").long("tag").action(ArgAction::Append))
            .arg(Arg::new("fix").long("fix").action(ArgAction::SetTrue))
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self {
            name: m.get_one::<String>("name").cloned().unwrap_or_default(),
            loud: m.get_flag("loud"),
            tags: m
                .get_many::<String>("tag")
                .into_iter()
                .flatten()
                .cloned()
                .collect(),
        })
    }

    fn run(&self, _: &Context) -> Outcome<Seen> {
        Ok(Payload::new(Seen {
            name: self.name.clone(),
            loud: self.loud,
            tags: self.tags.clone(),
        }))
    }
}

/// Change a thing.
#[derive(Debug, Default, Command)]
#[command(verb = "thing poke", product = "dummy", exits(ok, usage))]
struct Poke;

impl Command for Poke {
    type Data = ();
    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }
    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

/// What the dummy `check` saw.
#[derive(Serialize, JsonSchema)]
struct Checked {
    skip_tools: bool,
    ticket: Option<String>,
}

/// A read-only verb named like `frob check`: it has a mutating flag and a tool-stage flag.
#[derive(Debug, Default, Command)]
#[command(
    verb = "check",
    product = "dummy",
    idempotent = true,
    read_only,
    exits(ok, usage)
)]
struct DummyCheck {
    skip_tools: bool,
    ticket: Option<String>,
}

impl Command for DummyCheck {
    type Data = Checked;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        cmd.arg(Arg::new("only").long("only").action(ArgAction::Append))
            .arg(Arg::new("ticket").long("ticket"))
            .arg(Arg::new("widen").long("widen").action(ArgAction::SetTrue))
            .arg(
                Arg::new("skip_tools")
                    .long("skip-tools")
                    .action(ArgAction::SetTrue),
            )
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self {
            skip_tools: m.get_flag("skip_tools"),
            ticket: m.get_one::<String>("ticket").cloned(),
        })
    }

    fn run(&self, _: &Context) -> Outcome<Checked> {
        Ok(Payload::new(Checked {
            skip_tools: self.skip_tools,
            ticket: self.ticket.clone(),
        }))
    }
}

/// A read-only `check` of a product with no tool stages, so it has no `--skip-tools`.
#[derive(Debug, Default, Command)]
#[command(
    verb = "check",
    product = "plain",
    idempotent = true,
    read_only,
    exits(ok, usage)
)]
struct PlainCheck;

impl Command for PlainCheck {
    type Data = ();
    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }
    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

/// A read-only verb named like `frob agent hook`, which reads the process stdin.
#[derive(Debug, Default, Command)]
#[command(
    verb = "agent hook",
    product = "dummy",
    idempotent = true,
    read_only,
    exits(ok, usage)
)]
struct DummyHook;

impl Command for DummyHook {
    type Data = ();
    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }
    fn run(&self, _: &Context) -> Outcome<()> {
        Ok(Payload::new(()))
    }
}

/// A read-only verb that panics, to prove a panic stays inside its own call.
#[derive(Debug, Default, Command)]
#[command(
    verb = "thing boom",
    product = "dummy",
    idempotent = true,
    read_only,
    exits(ok, usage)
)]
struct Boom;

impl Command for Boom {
    type Data = ();
    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }
    fn run(&self, _: &Context) -> Outcome<()> {
        panic!("boom");
    }
}

/// Held by a test while its `thing hang` calls must stay unfinished.
static GATE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A read-only verb that waits on [`GATE`], to prove a hung call cannot wedge the session.
#[derive(Debug, Default, Command)]
#[command(
    verb = "thing hang",
    product = "dummy",
    idempotent = true,
    read_only,
    exits(ok, usage)
)]
struct Hang;

impl Command for Hang {
    type Data = ();
    fn from_matches(_: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }
    fn run(&self, _: &Context) -> Outcome<()> {
        drop(GATE.lock());
        Ok(Payload::new(()))
    }
}

/// Send `n` hanging calls then a ping under a 1 ms limit and return the replies.
fn hang_session(n: u64) -> Vec<Value> {
    let mut lines: Vec<String> = (1..=n)
        .map(|id| {
            json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":"dummy_thing_hang"}})
                .to_string()
        })
        .collect();
    lines.push(json!({"jsonrpc":"2.0","id":99,"method":"ping"}).to_string());
    let mut out = Vec::new();
    Cli::new("dummy", "1.2.3")
        .register::<Hang>()
        .serve_mcp_bounded(
            Cursor::new(lines.join(
                "
",
            )),
            &mut out,
            &std::env::temp_dir(),
            std::time::Duration::from_millis(1),
        )
        .expect("serve ends at EOF");
    String::from_utf8(out)
        .expect("utf8")
        .lines()
        .map(|l| serde_json::from_str(l).expect("reply is JSON"))
        .collect()
}

fn cli() -> Cli {
    Cli::new("dummy", "1.2.3")
        .register::<Peek>()
        .register::<Poke>()
        .register::<DummyCheck>()
        .register::<DummyHook>()
        .register::<Boom>()
}

/// Run `raw` bytes through the server and return the parsed replies.
fn talk_bytes(raw: &[u8]) -> Vec<Value> {
    let mut out = Vec::new();
    cli()
        .serve_mcp(Cursor::new(raw.to_vec()), &mut out, &std::env::temp_dir())
        .expect("serve ends at EOF");
    String::from_utf8(out)
        .expect("utf8")
        .lines()
        .map(|l| serde_json::from_str(l).expect("reply is JSON"))
        .collect()
}

/// Send `requests` (one JSON value per line) and return the parsed replies.
fn talk(requests: &[Value]) -> Vec<Value> {
    let input = requests
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    let mut out = Vec::new();
    let cwd = std::env::temp_dir();
    cli()
        .serve_mcp(Cursor::new(input), &mut out, &cwd)
        .expect("serve ends at EOF");
    String::from_utf8(out)
        .expect("utf8")
        .lines()
        .map(|l| serde_json::from_str(l).expect("reply is JSON"))
        .collect()
}

fn call(name: &str, arguments: &Value) -> Value {
    let replies = talk(&[json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })]);
    replies.into_iter().next().expect("one reply")
}

#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn lists_every_read_only_verb_with_the_verb_input_schema() {
    let replies = talk(&[json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})]);
    let tools = replies[0]["result"]["tools"].as_array().expect("tools");
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "dummy_check",
            "dummy_schema",
            "dummy_thing_boom",
            "dummy_thing_peek"
        ]
    );
    let peek = &tools[3]["inputSchema"];
    assert_eq!(peek["required"], json!(["name"]));
    assert_eq!(peek["additionalProperties"], json!(false));
    assert_eq!(peek["properties"]["name"]["type"], "string");
    assert_eq!(peek["properties"]["name"]["description"], "What to read");
    assert_eq!(peek["properties"]["loud"]["type"], "boolean");
    assert_eq!(peek["properties"]["tag"]["type"], "array");
}

#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn a_mutating_verb_is_absent_and_uncallable() {
    let replies = talk(&[json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})]);
    let text = replies[0].to_string();
    assert!(!text.contains("dummy_thing_poke"), "{text}");
}

#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn a_mutating_verb_is_absent_and_uncallable_part_2() {
    let reply = call("dummy_thing_poke", &json!({}));
    assert_eq!(reply["error"]["code"], -32602, "{reply}");
}

#[test]
// frob:ticket 01M9NNF125911XS90V8EZY8WB3
// frob:tests crates/gob-cli/src/serve.rs::unknown_tool
fn an_unknown_tool_says_serve_is_read_only_and_lists_the_tools() {
    let reply = call("dummy_thing_poke", &json!({}));
    let message = reply["error"]["message"].as_str().expect("message");
    assert!(message.contains("serve is read-only"), "{message}");
    assert!(message.contains("command line"), "{message}");
    assert!(message.contains("dummy_thing_peek"), "{message}");
}

#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn write_flags_are_not_exposed() {
    let replies = talk(&[json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})]);
    let props = &replies[0]["result"]["tools"][3]["inputSchema"]["properties"];
    assert!(props.get("fix").is_none(), "{props}");
}

#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn write_flags_are_not_exposed_part_2() {
    let reply = call("dummy_thing_peek", &json!({"name": "a", "fix": true}));
    assert_eq!(reply["error"]["code"], -32602, "{reply}");
}

#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn a_call_returns_the_cli_envelope() {
    let reply = call(
        "dummy_thing_peek",
        &json!({"name": "-dash", "loud": true, "tag": ["x", "y"]}),
    );
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    let env: Value = serde_json::from_str(text).expect("envelope");
    assert_eq!(env["ok"], true);
    assert_eq!(env["verb"], "thing.peek");
    assert_eq!(
        env["data"],
        json!({"name": "-dash", "loud": true, "tags": ["x", "y"]})
    );
}

#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn a_usage_failure_is_an_error_result_with_the_envelope() {
    let reply = call("dummy_thing_peek", &json!({}));
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    let env: Value = serde_json::from_str(text).expect("envelope");
    assert_eq!(env["ok"], false);
    assert_eq!(env["error"]["code"], "E-USAGE");
}

#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn the_handshake_and_notifications_follow_mcp() {
    let replies = talk(&[
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"ping"}),
        json!({"jsonrpc":"2.0","id":3,"method":"nope"}),
    ]);
    assert_eq!(replies.len(), 3, "a notification gets no reply");
    assert_eq!(replies[0]["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "dummy");
    assert_eq!(replies[1]["result"], json!({}));
    assert_eq!(replies[2]["error"]["code"], -32601);
}

// frob:ticket 01MA5Z14BW21CHE88V079BX05T
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn a_product_without_next_or_tutorial_tools_gets_no_instructions() {
    let replies = talk(&[json!({"jsonrpc":"2.0","id":1,"method":"initialize"})]);
    assert!(
        replies[0]["result"].get("instructions").is_none(),
        "{replies:?}"
    );
}

#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn garbage_gets_a_parse_error() {
    let mut out = Vec::new();
    cli()
        .serve_mcp(Cursor::new("not json\n"), &mut out, &std::env::temp_dir())
        .expect("serve");
    let reply: Value = serde_json::from_slice(&out).expect("json");
    assert_eq!(reply["error"]["code"], -32700);
}

// frob:ticket 01M8MR0JWR5J3HAR4YVGCTCC5T
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn a_stdin_reading_verb_is_not_listed() {
    let replies = talk(&[json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})]);
    let text = replies[0].to_string();
    assert!(!text.contains("dummy_agent_hook"), "{text}");
}

// frob:ticket 01M8MR0JWR5J3HAR4YVGCTCC5T
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn a_stdin_reading_verb_cannot_be_called() {
    let reply = call("dummy_agent_hook", &json!({}));
    assert_eq!(reply["error"]["code"], -32602, "{reply}");
}

// frob:ticket 01M8MR0JWR5J3HAR4YVGCTCC5T
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn check_exposes_only_allow_listed_flags() {
    let replies = talk(&[json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})]);
    let check = &replies[0]["result"]["tools"][0];
    assert_eq!(check["name"], "dummy_check");
    let props = check["inputSchema"]["properties"].as_object().unwrap();
    assert!(props.contains_key("only"), "{props:?}");
    for hidden in ["ticket", "widen", "skip-tools"] {
        assert!(!props.contains_key(hidden), "{hidden} leaked: {props:?}");
    }
}

// frob:ticket 01M8MR0JWR5J3HAR4YVGCTCC5T
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn check_refuses_flags_outside_the_allow_list() {
    for refused in ["ticket", "widen"] {
        let reply = call("dummy_check", &json!({ refused: "x" }));
        assert_eq!(reply["error"]["code"], -32602, "{reply}");
    }
}

// frob:ticket 01M9NMGBZ5P1QAF803MGXF50YB
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn a_check_without_tool_stages_is_not_given_skip_tools() {
    let mut out = Vec::new();
    let request = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "plain_check", "arguments": {} }
    });
    Cli::new("plain", "1.2.3")
        .register::<PlainCheck>()
        .serve_mcp(
            Cursor::new(request.to_string()),
            &mut out,
            &std::env::temp_dir(),
        )
        .expect("serve ends at EOF");
    let reply: Value = serde_json::from_slice(&out).expect("reply is JSON");
    assert!(reply.get("error").is_none(), "{reply}");
    assert_ne!(reply["result"]["isError"], true, "{reply}");
}

// frob:ticket 01M8MR0JWR5J3HAR4YVGCTCC5T
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn check_forces_skip_tools() {
    let reply = call("dummy_check", &json!({"only": ["a"]}));
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    let env: Value = serde_json::from_str(text).expect("envelope");
    assert_eq!(env["data"]["skip_tools"], true, "{env}");
    assert_eq!(env["data"]["ticket"], Value::Null);
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn invalid_utf8_and_overlong_lines_do_not_end_the_session() {
    let mut raw = vec![0xff, 0xfe, b'\n'];
    raw.extend(std::iter::repeat_n(b'a', (1 << 20) + 10));
    raw.push(b'\n');
    raw.extend_from_slice(br#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#);
    raw.push(b'\n');
    let replies = talk_bytes(&raw);
    assert_eq!(replies.len(), 3, "{replies:?}");
    assert_eq!(replies[0]["error"]["code"], -32700);
    assert_eq!(replies[1]["error"]["code"], -32600);
    assert_eq!(replies[2]["result"], json!({}));
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn malformed_requests_get_the_right_codes() {
    let replies = talk(&[
        json!([1, 2]),
        json!({"jsonrpc":"1.0","id":1,"method":"ping"}),
        json!({"jsonrpc":"2.0","id":{"a":1},"method":"ping"}),
        json!({"jsonrpc":"2.0","id":2}),
        json!({"jsonrpc":"2.0","id":3,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"dummy_thing_peek","arguments":[]}}),
    ]);
    assert_eq!(replies[0]["error"]["code"], -32600);
    assert_eq!(replies[1]["error"]["code"], -32600);
    assert_eq!(replies[2]["error"]["code"], -32600);
    assert_eq!(replies[3]["error"]["code"], -32600);
    assert_eq!(replies[4]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(replies[5]["error"]["code"], -32602);
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp
fn a_panicking_verb_is_an_internal_error_and_the_session_continues() {
    let replies = talk(&[
        json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"dummy_thing_boom"}}),
        json!({"jsonrpc":"2.0","id":2,"method":"ping"}),
    ]);
    assert_eq!(replies[0]["error"]["code"], -32603, "{replies:?}");
    assert_eq!(replies[1]["result"], json!({}));
}

/// `hang_session(n)` run while holding the gate, so no other hanging session overlaps it.
fn gated_hang_session(n: u64) -> Vec<Value> {
    let held = GATE.lock().expect("gate");
    let replies = hang_session(n);
    drop(held);
    replies
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp_bounded
fn a_call_past_its_limit_is_a_tool_error() {
    let replies = gated_hang_session(1);
    assert_eq!(replies[0]["result"]["isError"], true, "{replies:?}");
    assert!(
        replies[0]["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|t| t.contains("abandoned")),
        "{replies:?}"
    );
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp_bounded
fn the_session_continues_after_a_call_past_its_limit() {
    let replies = gated_hang_session(1);
    assert_eq!(replies[1]["result"], json!({}));
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
#[test]
// frob:tests crates/gob-cli/src/serve.rs::Cli.serve_mcp_bounded
fn calls_are_refused_while_too_many_abandoned_calls_still_run() {
    let replies = gated_hang_session(5);
    assert!(
        replies[4]["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|t| t.contains("still running")),
        "{replies:?}"
    );
}
