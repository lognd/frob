//! The JSON view of a load-time error (comptime.md 6.3: the same fields as keys).

// frob:ticket 01MBAGMJFXEEH3M4B271Y49SF0

use serde_json::{Map, Value, json};

use super::{Label, LoadTimeError};

/// Labels whose every line is kept as an array element.
fn is_list(label: Label) -> bool {
    matches!(label, Label::Fix | Label::Or | Label::And | Label::Blocks)
}

/// The object: the fixed fields, then one key per label used, then `frames`.
pub(super) fn object(e: &LoadTimeError) -> Value {
    let mut m = Map::new();
    m.insert("code".into(), json!(e.code));
    m.insert("severity".into(), json!("error"));
    m.insert("file".into(), json!(e.file));
    m.insert("line".into(), json!(e.line));
    m.insert("column".into(), json!(e.column));
    m.insert(
        "anchor".into(),
        json!(format!("{}:{}:{}", e.file, e.line, e.column)),
    );
    m.insert("message".into(), json!(e.statement));
    for line in e.ordered() {
        put(&mut m, line.label, &line.text);
    }
    frames(&mut m, e);
    sort_blocks(&mut m);
    m.insert("see".into(), json!(format!("frob explain {}", e.code)));
    Value::Object(m)
}

/// Add one line's text under its label's key.
fn put(m: &mut Map<String, Value>, label: Label, text: &str) {
    if matches!(label, Label::In | Label::Via) {
        return;
    }
    let key = label.word().to_owned();
    if is_list(label) {
        let list = m.entry(key).or_insert_with(|| json!([]));
        if let Some(a) = list.as_array_mut() {
            a.push(json!(text));
        }
    } else if let Some(Value::String(old)) = m.get_mut(&key) {
        old.push('\n');
        old.push_str(text);
    } else {
        m.insert(key, json!(text));
    }
}

/// Every evaluation frame, innermost first, unfolded.
fn frames(m: &mut Map<String, Value>, e: &LoadTimeError) {
    let all: Vec<Value> = e
        .ordered()
        .into_iter()
        .filter(|l| matches!(l.label, Label::In | Label::Via))
        .map(|l| json!(l.text))
        .collect();
    if !all.is_empty() {
        m.insert("frames".into(), Value::Array(all));
    }
}

/// `blocks` is sorted and lists each item once, as the text view does (R6); the text folds it, JSON does not.
fn sort_blocks(m: &mut Map<String, Value>) {
    let Some(Value::Array(a)) = m.get_mut("blocks") else {
        return;
    };
    a.sort_by_key(|v| v.as_str().unwrap_or_default().to_owned());
    a.dedup();
}
