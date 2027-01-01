//! The SQL `GRANT` allow-row reader (design-guarantees.md 9, language-v2.md L19).
//!
//! A pure reader: text in, rows and opaque statements out. A statement it cannot read exactly (a
//! template, a privilege the table has no row for, a grantee it cannot name) is returned as
//! opaque, never skipped, so the verdict above it can fail closed.

// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E

/// Who a grant is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Principal {
    /// A named role, user or group.
    Role(String),
    /// `PUBLIC`: everyone.
    Public,
}

/// One allow row: a principal and what it may do with the node's database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantRow {
    /// The 1-based line of the `GRANT` word.
    pub line: usize,
    /// The grantee.
    pub principal: Principal,
    /// The actions include a read (`SELECT`, `ALL`).
    pub read: bool,
    /// The actions include a write (`INSERT`, `UPDATE`, `DELETE`, `TRUNCATE`, `ALL`).
    pub write: bool,
}

/// A statement the reader cannot decide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opaque {
    /// The 1-based line of the `GRANT` word.
    pub line: usize,
    /// Why it is not decided.
    pub why: String,
}

/// What a file holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    /// The decided rows.
    pub rows: Vec<GrantRow>,
    /// The statements that are not decided.
    pub opaque: Vec<Opaque>,
}

/// Markers of a templated statement: the value is not in the file.
const TEMPLATE: [&str; 5] = ["${", "{{", "{%", "%(", "%s"];

/// The text with `--` line comments blanked (newlines kept, so lines still count).
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn strip_comments(text: &str) -> String {
    text.lines()
        .map(|l| l.find("--").map_or(l, |i| &l[..i]))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The decided privilege flags of one privilege name, or the text of an unknown one.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn privilege(name: &str) -> Result<(bool, bool), String> {
    match name.to_ascii_uppercase().as_str() {
        "SELECT" => Ok((true, false)),
        "INSERT" | "UPDATE" | "DELETE" | "TRUNCATE" => Ok((false, true)),
        "ALL" | "ALL PRIVILEGES" => Ok((true, true)),
        _ => Err(format!("privilege `{name}` has no row in the reader")),
    }
}

/// The grantee a name spells.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn grantee(raw: &str) -> Result<Principal, String> {
    let word = raw.trim();
    let word = ["GROUP ", "ROLE ", "USER "]
        .iter()
        .find(|p| word.len() > p.len() && word[..p.len()].eq_ignore_ascii_case(p))
        .map_or(word, |p| word[p.len()..].trim());
    if word.eq_ignore_ascii_case("public") {
        return Ok(Principal::Public);
    }
    let name = word.trim_matches('"');
    let plain = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if !plain
        || name.eq_ignore_ascii_case("current_user")
        || name.eq_ignore_ascii_case("session_user")
    {
        return Err(format!("grantee `{raw}` is not a plain role name"));
    }
    Ok(Principal::Role(name.to_owned()))
}

/// The text between `from` and the first of `ends` (ASCII case-blind, whole words), with the rest.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn split_word<'a>(s: &'a str, word: &str) -> Option<(&'a str, &'a str)> {
    let upper = s.to_ascii_uppercase();
    let pat = format!(" {word} ");
    let i = upper.find(&pat)?;
    Some((&s[..i], &s[i + pat.len()..]))
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// The combined (read, write) flags of a comma-separated privilege list, or the first unknown one.
fn privileges(privs: &str) -> Result<(bool, bool), String> {
    let (mut read, mut write) = (false, false);
    for p in privs.split(',') {
        let (r, w) = privilege(p.trim())?;
        (read, write) = (read || r, write || w);
    }
    Ok((read, write))
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// The privilege list and the grantee list of a whitespace-flattened `GRANT` statement, or why it has none.
fn grant_parts(flat: &str) -> Result<(String, String), String> {
    let body = flat[5..].trim();
    let padded = format!(" {body}");
    let Some((privs, rest)) = split_word(&padded, "ON") else {
        return Err("no `ON` object (a role grant)".to_owned());
    };
    let rest_padded = format!(" {rest}");
    let Some((_, to)) = split_word(&rest_padded, "TO") else {
        return Err("no `TO` grantee".to_owned());
    };
    let to = to
        .to_ascii_uppercase()
        .find(" WITH ")
        .map_or(to, |i| &to[..i]);
    Ok((privs.to_owned(), to.to_owned()))
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// One row per grantee of `to` with the `read` and `write` flags; a grantee it cannot read is opaque.
fn grant_rows(to: &str, line: usize, (read, write): (bool, bool), out: &mut Parsed) {
    for g in to.split(',') {
        match grantee(g) {
            Ok(principal) => out.rows.push(GrantRow {
                line,
                principal,
                read,
                write,
            }),
            Err(why) => out.opaque.push(Opaque { line, why }),
        }
    }
}

/// Read one `GRANT` statement (without its `;`).
// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
fn read_grant(stmt: &str, line: usize, out: &mut Parsed) {
    let flat = stmt.split_whitespace().collect::<Vec<_>>().join(" ");
    let decided = if TEMPLATE.iter().any(|t| flat.contains(t)) {
        Err("the statement is templated".to_owned())
    } else {
        grant_parts(&flat).and_then(|(privs, to)| Ok((privileges(&privs)?, to)))
    };
    match decided {
        Ok((access, to)) => grant_rows(&to, line, access, out),
        Err(why) => out.opaque.push(Opaque { line, why }),
    }
}

/// Read every `GRANT` statement of a SQL file; other statements are not allow rows.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
pub fn parse(text: &str) -> Parsed {
    let text = strip_comments(text);
    let mut out = Parsed::default();
    let mut line = 1;
    for stmt in text.split(';') {
        let lead = stmt.len() - stmt.trim_start().len();
        let at = line + stmt[..lead].matches('\n').count();
        let t = stmt.trim();
        if t.len() > 5
            && t[..5].eq_ignore_ascii_case("grant")
            && t.as_bytes()[5].is_ascii_whitespace()
        {
            read_grant(t, at, &mut out);
        }
        line += stmt.matches('\n').count();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
    #[test]
    fn a_select_grant_to_a_role_is_a_read_row() {
        let p = parse("-- c\nGRANT SELECT ON TABLE t TO api;");
        assert_eq!(
            p.rows,
            vec![GrantRow {
                line: 2,
                principal: Principal::Role("api".into()),
                read: true,
                write: false
            }]
        );
        assert!(p.opaque.is_empty());
    }

    // frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
    #[test]
    fn insert_is_a_write_and_public_is_everyone() {
        let p = parse("grant insert, select on t to public;");
        assert_eq!(p.rows.len(), 1);
        assert!(p.rows[0].write && p.rows[0].read);
        assert_eq!(p.rows[0].principal, Principal::Public);
    }

    // frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
    #[test]
    fn a_template_or_unknown_privilege_is_opaque() {
        let p =
            parse("GRANT SELECT ON t TO ${role};\nGRANT REFERENCES ON t TO a;\nGRANT admin TO a;");
        assert!(p.rows.is_empty());
        assert_eq!(p.opaque.len(), 3);
        assert_eq!(p.opaque[1].line, 2);
    }

    // frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
    #[test]
    fn other_statements_are_not_rows() {
        assert_eq!(parse("CREATE TABLE t (id int);"), Parsed::default());
    }
}
