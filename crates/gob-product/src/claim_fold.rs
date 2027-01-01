//! Folding the member findings of one `where` claim into one text block (claim-compaction.md 4.5, D2).
//!
//! A `where` claim lowers to one member per pair, so one bad edge can refute dozens of members and one degraded
//! fact can leave dozens undecided. The JSON document keeps every member; the text view prints one block per
//! (claim, root edge) for refuted members and per (claim, reason) for undecided ones. The decisions here are pure
//! functions over finding rows; `lines_of` in `check.rs` is the only effect that prints them.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::Value;

/// The most member names a folded block lists before `...`.
const SHOWN: usize = 5;

/// What makes members one block.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    /// Refuted members of one claim that share the root edge that breaks them.
    Root {
        parent: String,
        rule: String,
        root: String,
    },
    /// Undecided members of one claim that share a reason (and the gate's required reason).
    Reason {
        parent: String,
        rule: String,
        reason: String,
        required: String,
    },
}

// frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
/// One folded block: where it prints, what it says and the member names it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// Index in the finding array of the first member; the block prints in its place.
    pub first: usize,
    /// `file:line:col: ` of the claim, or empty.
    pub place: String,
    /// `error` or `unresolved`.
    pub severity: String,
    /// The rule id every member shares.
    pub rule: String,
    /// The block text after the place: a header line and indented detail lines.
    pub text: String,
}

/// The string field `k` of a finding row, when it is a non-empty string.
fn field<'a>(f: &'a Value, k: &str) -> Option<&'a str> {
    f[k].as_str().filter(|s| !s.is_empty())
}

// frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
/// The claim name in a parent anchor: `claim/crate_fence` gives `crate_fence`.
fn claim_name(parent: &str) -> &str {
    parent.strip_prefix("claim/").unwrap_or(parent)
}

// frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
/// The reason an undecided member gives, with the member's own nodes taken out so members that share a cause compare equal.
pub fn reason_of(message: &str) -> String {
    // "`never X depends on Y` (note): why" and "(note) why"
    let after_note = |s: &str| {
        s.find(')')
            .map(|i| s[i + 1..].trim_start_matches(':').trim().to_owned())
    };
    let why = if message.starts_with("`never ") {
        message
            .find("` (")
            .and_then(|i| after_note(&message[i + 2..]))
    } else if message.starts_with('(') {
        after_note(message)
    } else {
        None
    };
    let why = why.unwrap_or_else(|| message.to_owned());
    // "no declared flow path from `X` to `Y`, but ..." names the pair; the cause is what follows.
    if why.starts_with("no declared flow path from `")
        && let Some(i) = why.find("`, but ")
    {
        return format!("no declared flow path is known, but {}", &why[i + 7..]);
    }
    // "`X depends on Y`: an operand ..." names the pair too.
    if why.starts_with('`')
        && let Some(i) = why.find("`: ")
    {
        return why[i + 3..].to_owned();
    }
    why
}

/// The key a member row folds under, or `None` when it is no member or has nothing to fold on.
fn key_of(f: &Value) -> Option<Key> {
    let parent = field(f, "parent")?.to_owned();
    let rule = field(f, "rule")?.to_owned();
    match field(f, "severity")? {
        "error" => Some(Key::Root {
            parent,
            rule,
            root: field(f, "root")?.to_owned(),
        }),
        "unresolved" => Some(Key::Reason {
            parent,
            rule,
            reason: reason_of(field(f, "message")?),
            required: f["required"].to_string(),
        }),
        _ => None,
    }
}

// frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
/// The `file:line:col: ` of a row, as much of it as it has.
fn place_of(f: &Value) -> String {
    match (field(f, "file"), f["line"].as_u64(), f["column"].as_u64()) {
        (Some(file), Some(l), Some(c)) => format!("{file}:{l}:{c}: "),
        (Some(file), _, _) => format!("{file}: "),
        _ => String::new(),
    }
}

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
/// The member name `C[X, Y]` of a member finding: the row's `anchor` when it has one, else the pair read from the
/// message, which starts "`never X depends on Y`" (or "flows to"). `None` when neither names a pair.
#[must_use]
pub fn member_name(parent: &str, anchor: Option<&str>, message: &str) -> Option<String> {
    if let Some(a) = anchor.filter(|a| a.contains('[')) {
        return Some(a.strip_prefix("claim/").unwrap_or(a).to_owned());
    }
    let sentence = message.strip_prefix("`never ")?.split('`').next()?;
    let (x, y) = sentence
        .split_once(" depends on ")
        .or_else(|| sentence.split_once(" flows to "))?;
    Some(format!("{}[{x}, {y}]", claim_name(parent)))
}

/// `a, b, c, d, e, ... (N; --json lists all)`.
fn listed(names: &[String]) -> String {
    let head = names
        .iter()
        .take(SHOWN)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if names.len() > SHOWN {
        format!("{head}, ... ({}; --json lists all)", names.len())
    } else {
        format!("{head} (--json lists all)")
    }
}

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
/// The block text of one folded group of member rows.
fn block(key: &Key, members: &[&Value]) -> String {
    let parent = match key {
        Key::Root { parent, .. } | Key::Reason { parent, .. } => parent.as_str(),
    };
    let names: Vec<String> = members
        .iter()
        .filter_map(|m| member_name(parent, field(m, "anchor"), field(m, "message")?))
        .collect();
    let n = members.len();
    match key {
        Key::Root {
            parent, root, rule, ..
        } => format!(
            "claim {}: {n} members refuted by 1 edge\n  root    {root}\n  breaks  {}\n  or      accept one member: accept {rule} on {} owner= until= because=\n  see     `grimble explain claim {}`; `--json` lists every member with its `parent` and `root`",
            claim_name(parent),
            listed(&names),
            names.first().map_or("C[X, Y]", String::as_str),
            claim_name(parent)
        ),
        Key::Reason { parent, reason, .. } => format!(
            "claim {}: {n} members undecided: {reason}\n  members {}\n  see     `grimble explain claim {}`; `--json` lists every member with its `parent`",
            claim_name(parent),
            listed(&names),
            claim_name(parent)
        ),
    }
}

// frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
/// The blocks that stand for two or more member rows of one claim, and the indices of every row a block absorbs
/// (its first member included; that row prints as the block).
pub fn fold(findings: &[Value]) -> (Vec<Group>, HashSet<usize>) {
    let mut by_key: BTreeMap<Key, Vec<usize>> = BTreeMap::new();
    for (i, f) in findings.iter().enumerate() {
        if let Some(k) = key_of(f) {
            by_key.entry(k).or_default().push(i);
        }
    }
    let mut groups = Vec::new();
    let mut absorbed = HashSet::new();
    for (key, at) in by_key.into_iter().filter(|(_, at)| at.len() > 1) {
        let members: Vec<&Value> = at.iter().map(|&i| &findings[i]).collect();
        let head = members[0];
        groups.push(Group {
            first: at[0],
            place: place_of(head),
            severity: field(head, "severity").unwrap_or_default().to_owned(),
            rule: field(head, "rule").unwrap_or_default().to_owned(),
            text: block(&key, &members),
        });
        absorbed.extend(at);
    }
    (groups, absorbed)
}

// frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
/// The groups by the index where they print.
pub fn by_first(groups: Vec<Group>) -> HashMap<usize, Group> {
    groups.into_iter().map(|g| (g.first, g)).collect()
}
