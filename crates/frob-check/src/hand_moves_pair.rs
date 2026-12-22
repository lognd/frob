//! Pairing a deleted file with an added one by content (REFAC001); pure, no I/O.

use std::collections::BTreeMap;

// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y

/// Files git saw gone, new, or renamed between the base and the working tree.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Changes {
    /// Paths only in the base.
    pub deleted: Vec<String>,
    /// Paths only in the working tree.
    pub added: Vec<String>,
    /// `(from, to, pure)` for the renames git detected itself; `pure` is a score of 100.
    pub renamed: Vec<(String, String, bool)>,
}

/// A deleted file matched to an added one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pair {
    pub from: String,
    pub to: String,
    /// Byte-identical content.
    pub pure: bool,
}

/// A whole-file or whole-directory move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Moved {
    pub from: String,
    pub to: String,
    pub pure: bool,
    pub files: usize,
}

/// Parse `git diff -M --name-status -z` output.
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
pub(crate) fn parse_name_status(out: &str) -> Changes {
    let mut changes = Changes::default();
    let mut fields = out.split('\0').filter(|f| !f.is_empty());
    while let Some(status) = fields.next() {
        match status.chars().next() {
            Some('D') => changes.deleted.extend(fields.next().map(str::to_owned)),
            Some('A') => changes.added.extend(fields.next().map(str::to_owned)),
            Some('R') => {
                if let (Some(from), Some(to)) = (fields.next(), fields.next()) {
                    let pure = status[1..].parse::<u32>() == Ok(100);
                    changes.renamed.push((from.to_owned(), to.to_owned(), pure));
                }
            }
            Some('C') => {
                fields.next();
                fields.next();
            }
            _ => {
                fields.next();
            }
        }
    }
    changes
}

/// How alike two files are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Likeness {
    Identical,
    Near,
    Apart,
}

/// Identical bytes, mostly the same lines (60 percent or more of the longer file), or neither.
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
pub(crate) fn likeness(a: &[u8], b: &[u8]) -> Likeness {
    if a == b {
        return Likeness::Identical;
    }
    let (la, lb) = (line_counts(a), line_counts(b));
    let (ta, tb): (usize, usize) = (la.values().sum(), lb.values().sum());
    let shared: usize = la
        .iter()
        .map(|(line, n)| (*n).min(lb.get(line).copied().unwrap_or(0)))
        .sum();
    if ta.max(tb) > 0 && shared * 10 >= ta.max(tb) * 6 {
        Likeness::Near
    } else {
        Likeness::Apart
    }
}

/// Each distinct non-blank line and how many times it occurs.
fn line_counts(bytes: &[u8]) -> BTreeMap<&[u8], usize> {
    let mut counts = BTreeMap::new();
    for line in bytes.split(|b| *b == b'\n') {
        if !line.iter().all(u8::is_ascii_whitespace) {
            *counts.entry(line).or_insert(0) += 1;
        }
    }
    counts
}

/// Match each deleted file to the added file it most resembles, one to one, identical content first.
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
pub(crate) fn pair(deleted: &[(String, Vec<u8>)], added: &[(String, Vec<u8>)]) -> Vec<Pair> {
    let mut taken = vec![false; added.len()];
    let mut out = Vec::new();
    for wanted in [Likeness::Identical, Likeness::Near] {
        for (from, old) in deleted {
            if out.iter().any(|p: &Pair| &p.from == from) {
                continue;
            }
            let hit = added
                .iter()
                .enumerate()
                .find(|(i, (_, new))| !taken[*i] && likeness(old, new) == wanted);
            if let Some((i, (to, _))) = hit {
                taken[i] = true;
                out.push(Pair {
                    from: from.clone(),
                    to: to.clone(),
                    pure: wanted == Likeness::Identical,
                });
            }
        }
    }
    out.sort_by(|a, b| a.from.cmp(&b.from));
    out
}

/// Fold pairs into directory moves where every deleted file under a directory went to one new
/// directory with the same relative name; the rest stay file moves.
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
pub(crate) fn collapse(pairs: &[Pair], deleted: &[String]) -> Vec<Moved> {
    let mut groups: BTreeMap<(&str, &str), Vec<&Pair>> = BTreeMap::new();
    for p in pairs {
        if let (Some((fd, fb)), Some((td, tb))) = (p.from.rsplit_once('/'), p.to.rsplit_once('/'))
            && fb == tb
        {
            groups.entry((fd, td)).or_default().push(p);
        }
    }
    let mut out = Vec::new();
    let mut folded: Vec<&str> = Vec::new();
    for ((fd, td), members) in groups {
        let all_moved = deleted
            .iter()
            .filter(|d| d.strip_prefix(fd).is_some_and(|r| r.starts_with('/')))
            .all(|d| members.iter().any(|m| &m.from == d));
        if members.len() > 1 && all_moved {
            folded.extend(members.iter().map(|m| m.from.as_str()));
            out.push(Moved {
                from: fd.to_owned(),
                to: td.to_owned(),
                pure: members.iter().all(|m| m.pure),
                files: members.len(),
            });
        }
    }
    out.extend(
        pairs
            .iter()
            .filter(|p| !folded.contains(&p.from.as_str()))
            .map(|p| Moved {
                from: p.from.clone(),
                to: p.to.clone(),
                pure: p.pure,
                files: 1,
            }),
    );
    out.sort_by(|a, b| a.from.cmp(&b.from));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, text: &str) -> (String, Vec<u8>) {
        (path.to_owned(), text.as_bytes().to_vec())
    }

    // frob:tests crates/frob-check/src/hand_moves_pair.rs::parse_name_status
    #[test]
    fn name_status_reads_renames_deletes_and_adds() {
        let c = parse_name_status("R100\0a.rs\0b.rs\0D\0c.rs\0A\0d.rs\0R087\0e.rs\0f.rs\0");
        assert_eq!(c.deleted, ["c.rs"]);
        assert_eq!(c.added, ["d.rs"]);
        assert_eq!(
            c.renamed,
            [
                ("a.rs".into(), "b.rs".into(), true),
                ("e.rs".into(), "f.rs".into(), false)
            ]
        );
    }

    // frob:tests crates/frob-check/src/hand_moves_pair.rs::likeness
    #[test]
    fn likeness_tells_identical_from_edited_from_unrelated() {
        let old = b"a\nb\nc\nd\n";
        assert_eq!(likeness(old, old), Likeness::Identical);
        assert_eq!(likeness(old, b"a\nb\nc\nx\n"), Likeness::Near);
        assert_eq!(likeness(old, b"p\nq\nr\ns\n"), Likeness::Apart);
    }

    // frob:tests crates/frob-check/src/hand_moves_pair.rs::pair
    #[test]
    fn pairing_prefers_identical_and_uses_each_new_file_once() {
        let del = [file("a.rs", "one\ntwo\n"), file("b.rs", "x\ny\nz\nw\n")];
        let add = [file("n1.rs", "x\ny\nz\nq\n"), file("n2.rs", "one\ntwo\n")];
        let got = pair(&del, &add);
        assert_eq!(got.len(), 2);
        assert!(got.contains(&Pair {
            from: "a.rs".into(),
            to: "n2.rs".into(),
            pure: true
        }));
        assert!(got.contains(&Pair {
            from: "b.rs".into(),
            to: "n1.rs".into(),
            pure: false
        }));
    }

    // frob:tests crates/frob-check/src/hand_moves_pair.rs::collapse
    #[test]
    fn a_whole_directory_collapses_but_a_partial_one_does_not() {
        let p = |f: &str, t: &str| Pair {
            from: f.into(),
            to: t.into(),
            pure: true,
        };
        let pairs = [p("old/a.rs", "new/a.rs"), p("old/b.rs", "new/b.rs")];
        let whole = collapse(&pairs, &["old/a.rs".into(), "old/b.rs".into()]);
        assert_eq!(
            whole,
            [Moved {
                from: "old".into(),
                to: "new".into(),
                pure: true,
                files: 2
            }]
        );
        let left_behind = collapse(
            &pairs,
            &["old/a.rs".into(), "old/b.rs".into(), "old/c.rs".into()],
        );
        assert_eq!(left_behind.len(), 2);
    }
}
