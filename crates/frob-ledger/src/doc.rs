//! The `ticket.md` document: TOML frontmatter between `+++` fences, then markdown.

use std::fmt::Write as _;

use crate::error::{LedgerError, Result};
use crate::model::{Frontmatter, Ticket, normalize_body};

const FENCE: &str = "+++";

/// True when some physical line of `text` would close the frontmatter.
fn has_fence_line(text: &str) -> bool {
    text.split_inclusive('\n').any(|l| l.trim_end() == FENCE)
}

/// `s` as a single-line TOML basic string (every control character escaped).
fn basic_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                write!(out, "\\u{:04X}", u32::from(c)).ok();
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// frob:ticket 01M92B47Q96K6YXR2TZ4S86GQN
/// Replace every string in `v` that holds a fence line by a unique placeholder, recording the real text.
fn hide_fence_strings(v: &mut toml::Value, prefix: &str, hidden: &mut Vec<String>) {
    match v {
        toml::Value::String(s) if has_fence_line(s) => {
            let ph = format!("{prefix}{}", hidden.len());
            hidden.push(std::mem::replace(s, ph));
        }
        toml::Value::Array(a) => a
            .iter_mut()
            .for_each(|x| hide_fence_strings(x, prefix, hidden)),
        toml::Value::Table(t) => t
            .iter_mut()
            .map(|(_, v)| v)
            .for_each(|x| hide_fence_strings(x, prefix, hidden)),
        _ => {}
    }
}

// frob:ticket 01M92B47Q96K6YXR2TZ4S86GQN
/// A placeholder prefix that `front` does not contain: the base plus one more `x` than any run in `front`.
fn unused_prefix(front: &str) -> String {
    const BASE: &str = "frob-fence-";
    let longest = front
        .match_indices(BASE)
        .map(|(at, _)| {
            front[at + BASE.len()..]
                .bytes()
                .take_while(|b| *b == b'x')
                .count()
        })
        .max()
        .unwrap_or(0);
    format!("{BASE}{}", "x".repeat(longest + 1))
}

// frob:ticket 01M92B47Q96K6YXR2TZ4S86GQN
/// `out` with each quoted placeholder (`"<prefix><n>"`) swapped for `hidden[n]` as a single-line string, in one pass.
fn restore_hidden(out: &str, prefix: &str, hidden: &[String]) -> String {
    let needle = format!("\"{prefix}");
    let mut res = String::with_capacity(out.len());
    let mut rest = out;
    while let Some(at) = rest.find(&needle) {
        res.push_str(&rest[..at]);
        let tail = &rest[at + needle.len()..];
        let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
        let real = tail[digits..]
            .starts_with('"')
            .then(|| tail[..digits].parse::<usize>().ok())
            .flatten()
            .and_then(|n| hidden.get(n));
        if let Some(real) = real {
            res.push_str(&basic_string(real));
            rest = &tail[digits + 1..];
        } else {
            res.push_str(&needle);
            rest = tail;
        }
    }
    res.push_str(rest);
    res
}

// frob:ticket 01M92B47Q96K6YXR2TZ4S86GQN
/// Rewrite `front` so no line equals the fence: strings holding one become single-line escaped strings.
fn escape_fence_lines(front: &str) -> Option<String> {
    let mut table: toml::Table = toml::from_str(front).ok()?;
    let prefix = unused_prefix(front);
    let mut hidden = Vec::new();
    for (_, v) in &mut table {
        hide_fence_strings(v, &prefix, &mut hidden);
    }
    let out = restore_hidden(&toml::to_string(&table).ok()?, &prefix, &hidden);
    tracing::debug!("escaped fence-equal lines in ticket frontmatter strings");
    Some(out)
}

/// Join TOML `front` and markdown `body` into a fenced document (the shape of every ledger object file).
///
/// A frontmatter line equal to the fence (inside a multi-line string) is escaped away, so the
/// closing fence is always the first fence line and every field round-trips.
pub fn fenced(front: &str, body: &str) -> String {
    let escaped;
    let front = if has_fence_line(front) {
        match escape_fence_lines(front) {
            Some(e) if !has_fence_line(&e) => {
                escaped = e;
                escaped.as_str()
            }
            _ => {
                tracing::error!("frontmatter holds a fence line that could not be escaped");
                front
            }
        }
    } else {
        front
    };
    let mut out = String::with_capacity(front.len() + body.len() + 16);
    out.push_str(FENCE);
    out.push('\n');
    out.push_str(front);
    if !front.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(FENCE);
    out.push('\n');
    let body = normalize_body(body);
    if !body.is_empty() {
        out.push('\n');
        out.push_str(&body);
        out.push('\n');
    }
    out
}

/// Split a fenced document into its TOML frontmatter text and normalized body; `label` names it in errors.
///
/// # Errors
///
/// [`LedgerError::Malformed`] for a missing opening or closing fence.
pub fn split_fenced<'a>(label: &str, text: &'a str) -> Result<(&'a str, String)> {
    let bad = |m: &str| LedgerError::malformed(label, m);
    let rest = text
        .strip_prefix("+++\n")
        .or_else(|| text.strip_prefix("+++\r\n"))
        .ok_or_else(|| bad("missing opening `+++` fence on the first line"))?;
    let mut offset = 0;
    let mut close = None;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == FENCE {
            close = Some((offset, offset + line.len()));
            break;
        }
        offset += line.len();
    }
    let (front_end, body_start) = close.ok_or_else(|| bad("missing closing `+++` fence"))?;
    Ok((&rest[..front_end], normalize_body(&rest[body_start..])))
}

/// Render a ticket as the text of `ticket.md`.
///
/// # Errors
///
/// [`LedgerError::Malformed`] when the frontmatter cannot be written as TOML.
pub fn render(ticket: &Ticket) -> Result<String> {
    let front = toml::to_string(&ticket.front).map_err(|e| {
        LedgerError::malformed(format!("{}/ticket.md", ticket.front.id), e.to_string())
    })?;
    Ok(fenced(&front, &ticket.body))
}

/// Parse the text of a `ticket.md`; `label` names it in errors.
///
/// # Errors
///
/// [`LedgerError::Malformed`] for a missing fence, bad TOML or an unknown key.
pub fn parse(label: &str, text: &str) -> Result<Ticket> {
    let (front_text, body) = split_fenced(label, text)?;
    let front: Frontmatter =
        toml::from_str(front_text).map_err(|e| LedgerError::malformed(label, e.to_string()))?;
    Ok(Ticket { front, body })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::TicketId;
    use crate::model::{Acceptance, Category, Link, LinkKind, Priority, Stamp, TicketType};

    fn sample() -> Ticket {
        Ticket {
            front: Frontmatter {
                id: TicketId::mint(),
                title: "A \"quoted\" title".into(),
                ty: TicketType::Bug,
                flavour: None,
                category: Category::Todo,
                outcome: None,
                priority: Priority::High,
                class: crate::model::Class::Standard,
                due: None,
                points: None,
                claim_idle_days: None,
                parent: None,
                reporter: "logan".into(),
                assignee: None,
                created: Stamp::from_unix(1_790_000_000),
                updated: Stamp::from_unix(1_790_000_100),
                persona: Some("a\nmultiline persona".into()),
                capability: None,
                outcome_text: None,
                idempotency_key: None,
                aliases: vec![],
                implements: vec![],
                labels: vec!["x".into()],
                scope: vec!["src/**".into()],
                links: vec![Link {
                    kind: LinkKind::Blocks,
                    target: TicketId::mint(),
                }],
                acceptance: vec![Acceptance {
                    text: "works".into(),
                    bound: false,
                }],
            },
            body: "# Heading\n\ntext with +++ inside".into(),
        }
    }

    #[test]
    fn render_parse_round_trip() {
        let t = sample();
        let text = render(&t).expect("render");
        assert!(text.starts_with("+++\n"));
        assert_eq!(parse("t", &text).expect("parse"), t);
    }

    #[test]
    fn fence_lines_in_any_field_round_trip() {
        let mut t = sample();
        t.front.title = "a\n+++\nb".into();
        t.front.persona = Some("+++".into());
        t.front.outcome_text = Some("x\\y\n+++  \r\n\"\"\"\n---".into());
        t.front.acceptance[0].text = "p\n+++\nq".into();
        t.front.labels = vec!["+++".into()];
        let text = render(&t).expect("render");
        assert_eq!(text.lines().filter(|l| l.trim_end() == "+++").count(), 2);
        assert_eq!(parse("t", &text).expect("parse"), t);
    }

    /// Text built from fence-like pieces and arbitrary characters.
    fn nasty() -> impl proptest::strategy::Strategy<Value = String> {
        use proptest::prelude::*;
        let piece = prop_oneof![
            Just("+++".to_owned()),
            Just("\n".to_owned()),
            Just("\r\n".to_owned()),
            Just("---".to_owned()),
            Just("\"\"\"".to_owned()),
            Just("\'\'\'".to_owned()),
            Just("\\".to_owned()),
            Just(" ".to_owned()),
            any::<char>().prop_map(String::from),
        ];
        proptest::collection::vec(piece, 0..12).prop_map(|v| v.concat())
    }

    // frob:tests render
    proptest::proptest! {
        #[test]
        fn arbitrary_field_text_round_trips(
            title in nasty(), persona in nasty(), outcome in nasty(), acc in nasty(), label in nasty(),
        ) {
            let mut t = sample();
            t.front.title = title;
            t.front.persona = Some(persona);
            t.front.outcome_text = Some(outcome);
            t.front.acceptance[0].text = acc;
            t.front.labels = vec![label];
            let text = render(&t).expect("render");
            proptest::prop_assert_eq!(text.lines().filter(|l| l.trim_end() == "+++").count(), 2);
            proptest::prop_assert_eq!(parse("t", &text).expect("parse"), t);
        }
    }

    #[test]
    fn empty_body_has_no_blank_tail() {
        let mut t = sample();
        t.body.clear();
        let text = render(&t).expect("render");
        assert!(text.ends_with("+++\n"));
        assert_eq!(parse("t", &text).expect("parse"), t);
    }

    #[test]
    fn missing_fence_is_malformed() {
        assert!(parse("t", "no fence").is_err());
        assert!(parse("t", "+++\ntitle = 'x'\n").is_err());
    }

    // frob:tests escape_fence_lines
    #[test]
    fn many_fence_strings_escape_in_one_pass_and_round_trip() {
        let mut t = sample();
        t.front.labels = (0..3000)
            .map(|i| {
                format!(
                    "{i}
+++
frob-fence-{i}"
                )
            })
            .collect();
        t.front.scope = vec![
            "frob-fence-xx
+++"
            .into(),
            "\"frob-fence-0\"".into(),
        ];
        let start = std::time::Instant::now();
        let text = render(&t).expect("render");
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
        assert_eq!(text.lines().filter(|l| l.trim_end() == "+++").count(), 2);
        assert_eq!(parse("t", &text).expect("parse"), t);
    }

    // frob:tests unused_prefix
    #[test]
    fn the_prefix_outgrows_every_run_of_x_in_the_front() {
        let front = "a = \"frob-fence-xxx frob-fence-\"";
        assert!(!front.contains(&unused_prefix(front)));
        assert_eq!(unused_prefix("none"), "frob-fence-x");
    }
}
