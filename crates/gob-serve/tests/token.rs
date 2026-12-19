//! The per-launch token gate and JSON-RPC edge cases of `gob-serve`.

// frob:ticket 01M3Z714XYJEHXHNWXKVXAYFQJ

use gob_serve::{
    CODE_INTERNAL, CODE_INVALID_PARAMS, CODE_INVALID_REQUEST, CODE_PARSE, CODE_UNAUTHORIZED, Line,
    MAX_LINE_BYTES, Server, Token, ToolSpec, Tools, clip_text, negotiate_protocol, read_line,
};
use serde_json::{Map, Value, json};

const TOKEN: &str = "placeholder-launch-token";

struct Echo;

impl Tools for Echo {
    fn list(&self) -> Vec<ToolSpec> {
        vec![ToolSpec {
            name: "echo".to_owned(),
            description: "Echo.".to_owned(),
            input_schema: json!({ "type": "object" }),
        }]
    }

    fn call(&self, _name: &str, arguments: &Map<String, Value>) -> Result<Value, String> {
        Ok(Value::Object(arguments.clone()))
    }
}

fn server() -> Server<Echo> {
    Server::new("t", "0", Token::from_value(TOKEN).expect("token"), Echo)
}

/// `params` with the `_meta.token` field set when a token is given.
fn with_token(params: &Value, token: Option<&str>) -> Value {
    let mut params = params.clone();
    if let Some(t) = token {
        params["_meta"] = json!({ "token": t });
    }
    params
}

fn ask(method: &str, token: Option<&str>, params: &Value) -> Value {
    let params = with_token(params, token);
    let line = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    server().handle_line(&line.to_string()).expect("a reply")
}

// frob:tests crates/gob-serve/src/lib.rs::Token.verify
#[test]
fn missing_empty_and_wrong_tokens_are_refused_for_every_method() {
    for method in ["initialize", "ping", "tools/list", "tools/call", "nope"] {
        for token in [
            None,
            Some(""),
            Some("wrong"),
            Some("placeholder-launch-token-x"),
        ] {
            let reply = ask(method, token, &json!({}));
            assert_eq!(
                reply["error"]["code"], CODE_UNAUTHORIZED,
                "{method} {token:?}"
            );
            assert!(reply.get("result").is_none());
        }
    }
    let reply = ask("tools/list", Some(TOKEN), &json!({}));
    assert_eq!(reply["result"]["tools"][0]["name"], "echo");
}

// frob:tests crates/gob-serve/src/lib.rs::Token.from_value
#[test]
fn an_empty_token_cannot_be_configured_and_never_matches() {
    assert!(Token::from_value("").is_none());
    let token = Token::from_value("x").expect("token");
    assert!(!token.verify(""));
    assert!(token.verify("x"));
}

// frob:tests crates/gob-serve/src/lib.rs::Token.generate
#[test]
fn generated_tokens_are_long_hex_unique_and_redacted_in_debug() {
    let a = Token::generate().expect("a");
    let b = Token::generate().expect("b");
    assert_eq!(a.expose().len(), 64);
    assert!(a.expose().bytes().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a.expose(), b.expose());
    assert!(!format!("{a:?}").contains(a.expose()));
}

// frob:tests crates/gob-serve/src/lib.rs::Server.handle_line
#[test]
fn notifications_get_no_reply_and_malformed_input_gets_an_error() {
    let s = server();
    let note = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    assert!(s.handle_line(&note.to_string()).is_none());
    let reply = s.handle_line("{not json").expect("reply");
    assert_eq!(reply["error"]["code"], -32700);
    let reply = s.handle_line("[1,2]").expect("reply");
    assert_eq!(reply["error"]["code"], -32600);
}

// frob:tests crates/gob-serve/src/lib.rs::Server.handle_line
// frob:tests crates/gob-serve/src/lib.rs::Tools.list
// frob:tests crates/gob-serve/src/lib.rs::Tools.call
#[test]
fn unknown_tool_and_bad_arguments_are_invalid_params() {
    let reply = ask("tools/call", Some(TOKEN), &json!({ "name": "rm" }));
    assert_eq!(reply["error"]["code"], CODE_INVALID_PARAMS);
}

// frob:tests crates/gob-serve/src/lib.rs::Server.handle_line
// frob:tests crates/gob-serve/src/lib.rs::Tools.list
// frob:tests crates/gob-serve/src/lib.rs::Tools.call
#[test]
fn unknown_tool_and_bad_arguments_are_invalid_params_part_2() {
    let reply = ask(
        "tools/call",
        Some(TOKEN),
        &json!({ "name": "echo", "arguments": [1] }),
    );
    assert_eq!(reply["error"]["code"], CODE_INVALID_PARAMS);
}

// frob:tests crates/gob-serve/src/lib.rs::Server.handle_line
// frob:tests crates/gob-serve/src/lib.rs::Tools.list
// frob:tests crates/gob-serve/src/lib.rs::Tools.call
#[test]
fn unknown_tool_and_bad_arguments_are_invalid_params_part_3() {
    let reply = ask(
        "tools/call",
        Some(TOKEN),
        &json!({ "name": "echo", "arguments": { "a": 1 } }),
    );
    assert_eq!(reply["result"]["isError"], false);
}

// frob:tests crates/gob-serve/src/lib.rs::Server.handle_line
// frob:tests crates/gob-serve/src/lib.rs::Tools.list
// frob:tests crates/gob-serve/src/lib.rs::Tools.call
#[test]
fn unknown_tool_and_bad_arguments_are_invalid_params_part_4() {
    let listing = ask("tools/list", Some(TOKEN), &json!({}));
    assert_eq!(
        listing["result"]["tools"][0]["annotations"]["readOnlyHint"],
        true
    );
}

// frob:tests crates/gob-serve/src/lib.rs::Server.serve
#[test]
fn serve_answers_each_line_and_stops_at_eof() {
    let input = format!(
        "{}\n\n{}\n",
        json!({"jsonrpc":"2.0","id":1,"method":"ping","params":{"_meta":{"token":TOKEN}}}),
        json!({"jsonrpc":"2.0","id":2,"method":"ping"}),
    );
    let mut out = Vec::new();
    server().serve(input.as_bytes(), &mut out).expect("serve");
    let lines: Vec<Value> = String::from_utf8(out)
        .expect("utf8")
        .lines()
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].get("result").is_some());
    assert_eq!(lines[1]["error"]["code"], CODE_UNAUTHORIZED);
}

struct Boom;

impl Tools for Boom {
    fn list(&self) -> Vec<ToolSpec> {
        vec![ToolSpec {
            name: "boom".to_owned(),
            description: "Panics.".to_owned(),
            input_schema: json!({ "type": "object" }),
        }]
    }

    fn call(&self, _name: &str, _arguments: &Map<String, Value>) -> Result<Value, String> {
        panic!("boom");
    }
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
// frob:tests crates/gob-serve/src/lib.rs::Server.serve
#[test]
fn bad_bytes_long_lines_bad_envelopes_and_panics_do_not_end_the_session() {
    let server = Server::new("t", "0", Token::from_value(TOKEN).expect("token"), Boom);
    let meta = json!({ "_meta": { "token": TOKEN } });
    let mut raw: Vec<u8> = vec![0xff, b'\n'];
    raw.extend(std::iter::repeat_n(b'x', MAX_LINE_BYTES + 1));
    raw.push(b'\n');
    let lines = [
        json!({"jsonrpc":"1.0","id":1,"method":"ping","params":meta}),
        json!({"jsonrpc":"2.0","id":[1],"method":"ping","params":meta}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"boom","_meta":{"token":TOKEN}}}),
        json!({"jsonrpc":"2.0","id":3,"method":"ping","params":meta}),
    ];
    for l in lines {
        raw.extend(l.to_string().into_bytes());
        raw.push(b'\n');
    }
    let mut out = Vec::new();
    server.serve(raw.as_slice(), &mut out).expect("serve");
    let replies: Vec<Value> = String::from_utf8(out)
        .expect("utf8")
        .lines()
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    let codes: Vec<i64> = replies
        .iter()
        .map(|r| r["error"]["code"].as_i64().unwrap_or(0))
        .collect();
    assert_eq!(
        codes,
        [
            CODE_PARSE,
            CODE_INVALID_REQUEST,
            CODE_INVALID_REQUEST,
            CODE_INVALID_REQUEST,
            CODE_INTERNAL,
            0
        ]
    );
    assert!(replies[5].get("result").is_some());
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
// frob:tests crates/gob-serve/src/lib.rs::read_line
#[test]
fn read_line_bounds_and_classifies_lines() {
    let mut input: &[u8] = b"ab\r\n\n\xc3\n123456\nlast";
    assert_eq!(
        read_line(&mut input, 5).unwrap(),
        Some(Line::Text("ab".into()))
    );
    assert_eq!(
        read_line(&mut input, 5).unwrap(),
        Some(Line::Text(String::new()))
    );
    assert_eq!(read_line(&mut input, 5).unwrap(), Some(Line::Invalid));
    assert_eq!(read_line(&mut input, 5).unwrap(), Some(Line::TooLong));
    assert_eq!(
        read_line(&mut input, 5).unwrap(),
        Some(Line::Text("last".into()))
    );
    assert_eq!(read_line(&mut input, 5).unwrap(), None);
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
// frob:tests crates/gob-serve/src/lib.rs::clip_text
#[test]
fn clip_text_cuts_on_a_character_boundary_and_says_so() {
    assert_eq!(clip_text("abc".into(), 3), "abc");
    let clipped = clip_text("aéb".into(), 2);
    assert!(clipped.starts_with('a'), "{clipped}");
    assert!(clipped.ends_with("[output truncated]"), "{clipped}");
    assert!(!clipped.contains('b'));
}

// frob:ticket 01M8MR0M1XS5S179PFAGZXH0SH
// frob:tests crates/gob-serve/src/lib.rs::negotiate_protocol
#[test]
fn only_supported_protocol_revisions_are_echoed() {
    assert_eq!(negotiate_protocol(Some("2025-03-26")), "2025-03-26");
    assert_eq!(negotiate_protocol(Some("evil")), "2025-06-18");
    assert_eq!(negotiate_protocol(None), "2025-06-18");
}

// frob:tests crates/gob-serve/src/lib.rs::parse_request
#[test]
fn parse_request_splits_a_valid_line() {
    let ok = gob_serve::parse_request(r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#).expect("ok");
    assert_eq!(ok.id, Some(json!(3)));
    assert_eq!(ok.method, "ping");
    assert!(ok.params.is_null());
}

// frob:tests crates/gob-serve/src/lib.rs::parse_request
#[test]
fn parse_request_turns_a_bad_envelope_into_an_error_reply() {
    let bad = gob_serve::parse_request(r#"{"jsonrpc":"1.0","id":4,"method":"ping"}"#)
        .expect_err("bad envelope");
    assert_eq!(bad["error"]["code"], json!(gob_serve::CODE_INVALID_REQUEST));
    assert_eq!(bad["id"], json!(4));
}

/// Serve `input` with a handler that records each line it is handed and answers nothing: the
/// recorded lines and the bytes written back.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn serve_recording(input: Vec<u8>) -> (Vec<String>, Vec<u8>) {
    let mut seen = Vec::new();
    let mut out = Vec::new();
    gob_serve::serve_lines(std::io::Cursor::new(input), &mut out, |l| {
        seen.push(l.to_owned());
        None
    })
    .expect("serve");
    (seen, out)
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/gob-serve/src/lib.rs::serve_lines
#[test]
fn serve_lines_answers_bad_lines_and_keeps_going() {
    let input = b"\xff\xfe\n\n{\"a\":1}\n".to_vec();
    let (seen, out) = serve_recording(input);
    assert_eq!(seen, ["{\"a\":1}"]);
    let reply: Value = serde_json::from_slice(out.split(|b| *b == b'\n').next().unwrap()).unwrap();
    assert_eq!(reply["error"]["code"], json!(gob_serve::CODE_PARSE));
}

struct Sleeper;

impl Tools for Sleeper {
    fn list(&self) -> Vec<ToolSpec> {
        vec![ToolSpec {
            name: "sleep".to_owned(),
            description: "Sleeps.".to_owned(),
            input_schema: json!({ "type": "object" }),
        }]
    }

    fn call(&self, _name: &str, arguments: &Map<String, Value>) -> Result<Value, String> {
        let ms = arguments.get("ms").and_then(Value::as_u64).unwrap_or(0);
        std::thread::sleep(std::time::Duration::from_millis(ms));
        Ok(json!("done"))
    }
}

fn sleep_call(server: &Server<Sleeper>, ms: u64) -> Value {
    let req = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
        "name":"sleep","arguments":{"ms":ms},"_meta":{"token":TOKEN}}});
    server.handle_line(&req.to_string()).expect("reply")
}

// frob:tests crates/gob-serve/src/lib.rs::Server.with_call_timeout
#[test]
fn a_tool_call_past_the_timeout_is_a_tool_error_and_a_quick_one_still_answers() {
    let server = Server::new("t", "0", Token::from_value(TOKEN).expect("token"), Sleeper)
        .with_call_timeout(std::time::Duration::from_millis(100));
    let quick = sleep_call(&server, 0);
    assert_eq!(quick["result"]["isError"], json!(false));
    let slow = sleep_call(&server, 5_000);
    assert_eq!(slow["result"]["isError"], json!(true));
    let text = slow["result"]["content"][0]["text"].as_str().expect("text");
    assert!(text.contains("did not finish"), "{text}");
}

// frob:tests crates/gob-serve/src/lib.rs::Server.with_call_timeout
#[test]
fn a_panic_under_a_timeout_is_still_an_internal_error() {
    let server = Server::new("t", "0", Token::from_value(TOKEN).expect("token"), Boom)
        .with_call_timeout(std::time::Duration::from_secs(5));
    let req = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
        "name":"boom","_meta":{"token":TOKEN}}});
    let reply = server.handle_line(&req.to_string()).expect("reply");
    assert_eq!(reply["error"]["code"], json!(gob_serve::CODE_INTERNAL));
}

// frob:ticket 01MA5Z14BW21CHE88V079BX05T
// frob:tests crates/gob-serve/src/lib.rs::Server.over_stdio
#[test]
fn a_stdio_session_without_a_token_answers_and_with_one_still_gates() {
    let open = Server::over_stdio("t", "0", None, Echo);
    let line = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }).to_string();
    let reply = open.handle_line(&line).expect("reply");
    assert_eq!(reply["result"]["tools"][0]["name"], "echo", "{reply}");

    let gated = Server::over_stdio("t", "0", Token::from_value(TOKEN), Echo);
    let reply = gated.handle_line(&line).expect("reply");
    assert_eq!(reply["error"]["code"], CODE_UNAUTHORIZED, "{reply}");
}

// frob:ticket 01MA5Z14BW21CHE88V079BX05T
// frob:tests crates/gob-serve/src/lib.rs::Server.with_instructions
// frob:tests crates/gob-serve/src/lib.rs::initialize_result
#[test]
fn initialize_carries_the_instructions_only_when_there_are_some() {
    let line = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" }).to_string();
    let plain = Server::over_stdio("t", "0", None, Echo);
    let reply = plain.handle_line(&line).expect("reply");
    assert!(reply["result"].get("instructions").is_none(), "{reply}");
    let told = Server::over_stdio("t", "0", None, Echo).with_instructions("start with `echo`");
    let reply = told.handle_line(&line).expect("reply");
    assert_eq!(reply["result"]["instructions"], "start with `echo`");
    assert_eq!(reply["result"]["serverInfo"]["name"], "t");
}
