//! Conformance runners (evidence-strength.md 4.2): `[[evidence.runner]]` declarations, and the
//! rule that a looped runner function, not a case directory, is the evidence unit.
//!
//! A declaration names the `cases` glob a runner selects and its `unit`. A runner with an
//! `oracle` is a differential runner and must name what it `compares`; neither key is allowed
//! alone. [`group`] gives every case to the first runner whose glob matches it: all cases of one
//! runner are one [`RunnerItem`]; a stub case never counts; a case no runner selects is returned
//! as uncounted. The oracle reach check is `evidence/oracle.rs`; `frob:verifies` is not built.

// frob:ticket 01MB7651J6TPE5RJY4SCH5YVGF
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:ticket 01MB7AE8EMH8QYGFBM347AVS0A

use gob_walk::{Dialect, Pattern};

/// One `[[evidence.runner]]` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerDecl {
    /// The glob of `expect.toml` paths this runner runs.
    pub cases: String,
    /// The runner function, `path::fn`: the evidence unit.
    pub unit: String,
    /// A second implementation the runner checks against (kind `differential`).
    pub oracle: Option<String>,
    /// What the oracle is compared with; required with `oracle`.
    pub compares: Option<String>,
}

/// The kind a runner's item carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunnerKind {
    /// An example-based runner.
    Test,
    /// A runner with an `oracle` and `compares`.
    Differential,
}

/// Why a runner declaration was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RunnerError {
    /// The text is not TOML, or `[[evidence.runner]]` is not an array of tables.
    #[error("[[evidence.runner]] is unreadable: {0}")]
    Shape(String),
    /// A required key is missing, empty or not a string.
    #[error("[[evidence.runner]] #{index}: `{key}` must be a non-empty string")]
    Key {
        /// Zero-based position of the table.
        index: usize,
        /// The offending key.
        key: &'static str,
    },
    /// A key outside `cases`, `unit`, `oracle`, `compares`.
    #[error("[[evidence.runner]] #{index}: unknown key `{key}` (cases, unit, oracle, compares)")]
    Unknown {
        /// Zero-based position of the table.
        index: usize,
        /// The unknown key.
        key: String,
    },
    /// `oracle` without `compares`, or the reverse.
    #[error("[[evidence.runner]] #{index}: `oracle` and `compares` go together")]
    Pair {
        /// Zero-based position of the table.
        index: usize,
    },
    /// The `cases` glob does not compile.
    #[error("[[evidence.runner]] #{index}: `cases` glob `{glob}` is invalid")]
    Glob {
        /// Zero-based position of the table.
        index: usize,
        /// The glob text.
        glob: String,
    },
}

impl RunnerDecl {
    /// The kind of item this runner gives.
    #[must_use]
    pub fn kind(&self) -> RunnerKind {
        if self.oracle.is_some() {
            RunnerKind::Differential
        } else {
            RunnerKind::Test
        }
    }
}

/// A non-empty string value of `key`, or `None` when the key is absent.
fn opt_str(
    t: &toml::Table,
    index: usize,
    key: &'static str,
) -> Result<Option<String>, RunnerError> {
    match t.get(key) {
        None => Ok(None),
        Some(toml::Value::String(s)) if !s.trim().is_empty() => Ok(Some(s.trim().to_owned())),
        Some(_) => Err(RunnerError::Key { index, key }),
    }
}

/// One declaration from its table.
fn decl(index: usize, t: &toml::Table) -> Result<RunnerDecl, RunnerError> {
    if let Some(k) = t
        .keys()
        .find(|k| !["cases", "unit", "oracle", "compares"].contains(&k.as_str()))
    {
        return Err(RunnerError::Unknown {
            index,
            key: k.clone(),
        });
    }
    let need = |key| opt_str(t, index, key)?.ok_or(RunnerError::Key { index, key });
    let d = RunnerDecl {
        cases: need("cases")?,
        unit: need("unit")?,
        oracle: opt_str(t, index, "oracle")?,
        compares: opt_str(t, index, "compares")?,
    };
    if d.oracle.is_some() != d.compares.is_some() {
        return Err(RunnerError::Pair { index });
    }
    if Pattern::new(&d.cases, Dialect::PathSegments).is_err() {
        return Err(RunnerError::Glob {
            index,
            glob: d.cases,
        });
    }
    Ok(d)
}

/// The `[evidence] shared` globs of a `grimble.toml` text: units every implementation may use
/// (a logger, a string helper), ignored when comparing what an oracle and its `compares` reach.
/// A missing key, an unreadable file or a non-string entry yields none, so nothing is exempt
/// (fail closed: an overlap is reported rather than hidden).
// frob:ticket 01M9X0DR2MYFTZ6NM2JFKPF7ZV
#[must_use]
pub fn parse_shared(text: &str) -> Vec<String> {
    let Ok(doc) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    doc.get("evidence")
        .and_then(|e| e.get("shared"))
        .and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// The `[evidence] shared` globs of `<root>/grimble.toml`; none when the file is unreadable.
// frob:ticket 01M9X0DR2MYFTZ6NM2JFKPF7ZV
#[must_use]
pub fn load_shared(root: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(root.join("grimble.toml"))
        .map(|t| parse_shared(&t))
        .unwrap_or_default()
}

/// The `[[evidence.runner]]` declarations of a `grimble.toml` text, in file order; none when the
/// table is absent.
///
/// # Errors
///
/// [`RunnerError`] for bad TOML, a table with a missing, empty or unknown key, an `oracle`
/// without `compares` (or the reverse), or an invalid `cases` glob.
pub fn parse_runners(text: &str) -> Result<Vec<RunnerDecl>, RunnerError> {
    let doc: toml::Table = toml::from_str(text).map_err(|e| RunnerError::Shape(e.to_string()))?;
    let Some(runners) = doc.get("evidence").and_then(|e| e.get("runner")) else {
        return Ok(Vec::new());
    };
    let arr = runners
        .as_array()
        .ok_or_else(|| RunnerError::Shape("`evidence.runner` is not an array of tables".into()))?;
    arr.iter()
        .enumerate()
        .map(|(i, v)| {
            let t = v
                .as_table()
                .ok_or_else(|| RunnerError::Shape(format!("entry #{i} is not a table")))?;
            decl(i, t)
        })
        .collect()
}

/// One runner's evidence: the cases it runs, as one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerItem {
    /// The runner function.
    pub unit: String,
    /// `test`, or `differential` with an oracle.
    pub kind: RunnerKind,
    /// The non-stub cases the runner selected, in input order.
    pub cases: Vec<String>,
    /// The runner's `oracle`, for the reach check (VMOD018).
    pub oracle: Option<String>,
    /// What the oracle is compared with; set with `oracle`.
    pub compares: Option<String>,
}

/// The outcome of giving cases to runners.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grouping {
    /// One item per runner that selected at least one non-stub case, in declaration order.
    pub items: Vec<RunnerItem>,
    /// Cases a runner selected that are stubs: never evidence.
    pub stubs: Vec<String>,
    /// Cases no runner selects: never evidence.
    pub unselected: Vec<String>,
}

/// Gives each `(path, is_stub)` case to the first runner whose `cases` glob matches it.
#[must_use]
pub fn group(runners: &[RunnerDecl], cases: &[(String, bool)]) -> Grouping {
    let pats: Vec<Option<Pattern>> = runners
        .iter()
        .map(|r| Pattern::new(&r.cases, Dialect::PathSegments).ok())
        .collect();
    let mut out = Grouping::default();
    let mut per: Vec<Vec<String>> = vec![Vec::new(); runners.len()];
    for (path, stub) in cases {
        let hit = pats
            .iter()
            .position(|p| p.as_ref().is_some_and(|p| p.is_match(path)));
        match (hit, stub) {
            (None, _) => out.unselected.push(path.clone()),
            (Some(_), true) => out.stubs.push(path.clone()),
            (Some(i), false) => per[i].push(path.clone()),
        }
    }
    for (r, cases) in runners.iter().zip(per) {
        if !cases.is_empty() {
            out.items.push(RunnerItem {
                unit: r.unit.clone(),
                kind: r.kind(),
                cases,
                oracle: r.oracle.clone(),
                compares: r.compares.clone(),
            });
        }
    }
    out
}

/// The parse of `<root>/grimble.toml`'s `[[evidence.runner]]` table: `None` when the file is
/// unreadable, `Some(Ok(empty))` when the table is absent.
fn read(root: &std::path::Path) -> Option<Result<Vec<RunnerDecl>, RunnerError>> {
    let text = std::fs::read_to_string(root.join("grimble.toml")).ok()?;
    Some(parse_runners(&text))
}

/// The runners of `<root>/grimble.toml`: `None` when the file or the `[[evidence.runner]]` table is
/// absent (case paths count as before), `Some` when declared. An unreadable table is `Some` with no
/// runner, so no case counts: a refused declaration never widens what counts. VMOD026 reports the
/// refusal (VMOD026, `evaluate`).
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
#[must_use]
pub fn load(root: &std::path::Path) -> Option<Vec<RunnerDecl>> {
    match read(root)? {
        Ok(v) if v.is_empty() => None,
        Ok(v) => Some(v),
        Err(err) => {
            tracing::warn!(%err, "[[evidence.runner]] refused; no case counts");
            Some(Vec::new())
        }
    }
}

/// Why VMOD026 has no subject, or `None` when `grimble.toml` declares an `[[evidence.runner]]` table
/// (refused or not: a refused table is the subject the rule reports).
// frob:ticket 01MB75HPDAJYRGMSYN0V5Q24X3
pub(crate) fn vmod026_inapplicable(root: &std::path::Path) -> Option<&'static str> {
    match read(root) {
        Some(Ok(v)) if v.is_empty() => {}
        Some(_) => return None,
        None => {}
    }
    Some("grimble.toml declares no [[evidence.runner]] table to examine")
}

/// VMOD026 `runner-declaration-refused`: a refused `[[evidence.runner]]` table is an error finding,
/// while [`load`] keeps failing closed (no case counts). A present table is the one subject.
// frob:ticket 01MB7AE8EMH8QYGFBM347AVS0A
pub(crate) fn evaluate(root: &std::path::Path, out: &mut crate::eval::Output) {
    out.subjects.entry("VMOD026").or_default();
    let Some(parsed) = read(root) else { return };
    if matches!(&parsed, Ok(v) if v.is_empty()) {
        return;
    }
    out.count("VMOD026", parsed.as_ref().map_or(1, Vec::len));
    if let Err(err) = parsed {
        out.fire(
            "VMOD026",
            gob_rules::Severity::Error,
            format!(
                "{err}; fix the [[evidence.runner]] table in grimble.toml (each table needs non-empty string `cases` (a valid glob) and `unit`, and `oracle` and `compares` together or not at all); until then no case counts as evidence"
            ),
            "grimble.toml",
            Some(("grimble.toml", (0, 0))),
        );
    }
}

/// What the cases a clause covers amount to as evidence.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CaseEvidence {
    /// No case was found at all.
    pub none: bool,
    /// A covered case is a stub.
    pub stubbed: bool,
    /// A covered case is selected by no declared runner (only with runners declared).
    pub unselected: bool,
    /// One item per runner that selected a covered non-stub case; empty with no runners declared.
    pub items: Vec<RunnerItem>,
}

impl CaseEvidence {
    /// True when the cases count: some exist, none is a stub and none is unselected.
    #[must_use]
    pub fn counts(&self) -> bool {
        !self.none && !self.stubbed && !self.unselected
    }
}

/// Judges the `(expect.toml path, is_stub)` cases a clause covers. With `runners` `None` any
/// non-stub case counts as before; with `Some` only the cases a runner selects count, as one item per
/// runner. A differential runner is read as `test` until the oracle reach check exists, so an
/// unchecked `oracle` never widens what counts.
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
#[must_use]
pub fn judge(runners: Option<&[RunnerDecl]>, cases: &[(String, bool)]) -> CaseEvidence {
    let mut out = CaseEvidence {
        none: cases.is_empty(),
        stubbed: cases.iter().any(|(_, s)| *s),
        ..CaseEvidence::default()
    };
    if let Some(runners) = runners {
        let g = group(runners, cases);
        out.unselected = !g.unselected.is_empty();
        out.items = g.items;
    }
    out
}
