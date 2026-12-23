//! C and C++ coverage: gcov (`.gcov` text and `--json-format` JSON), `llvm-cov export` JSON and lcov `.info`, read into the shared lcov model.
//!
//! Every reader fails closed: a report that is malformed, of an unknown format or version,
//! or that names no measured line is a [`CoverageError::Unparseable`], never an empty or
//! fully covered report. Where one line is reported more than once (template
//! instantiations, several translation units) the highest hit count wins, like the lcov merge.
//!
//! Reports are found in `.frob/coverage/raw/cpp/` (where the plan runs `gcov` over the `.gcda`
//! files under the repository) and in `.frob/coverage/import/cpp/` (drop an `llvm-cov export`
//! JSON, a gcov JSON or an lcov file there when the build is not gcov-driven).

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use gob_exec::Program;

use super::{CoverageError, CoveragePlan, CoverageProvider, REPORT_DIR};
use crate::record::Provider;
use crate::workspace::Workspace;

/// The C and C++ coverage provider (gcov, llvm-cov export JSON or lcov, read as lcov).
#[derive(Debug, Clone, Copy, Default)]
pub struct CppCoverage;

/// The language name recorded for C and C++.
pub const LANGUAGE: &str = "cpp";

/// Where a hand-made report (llvm-cov export, gcov JSON, lcov) is dropped, relative to the repository root.
pub const IMPORT_DIR: &str = ".frob/coverage/import/cpp";

/// Directories never searched for C or C++ tests or `.gcda` files.
const SKIPPED: &[&str] = &[".git", ".frob", "node_modules", "target", "third_party"];

/// Headers that mark a C++ source file as a test.
const TEST_HEADERS: &[&str] = &[
    "<gtest/gtest.h>",
    "<gmock/gmock.h>",
    "<catch2/",
    "\"catch.hpp\"",
    "<catch.hpp>",
    "doctest/doctest.h",
    "<doctest.h>",
    "<boost/test",
];

/// Line and branch hit counts of one source file, keyed as the lcov model keys them.
#[derive(Debug, Default)]
struct FileHits {
    lines: BTreeMap<u64, u64>,
    branches: BTreeMap<(u64, u64, u64), u64>,
}

/// Per-file hits of one report, rendered to lcov at the end.
#[derive(Debug, Default)]
struct Report {
    files: BTreeMap<String, FileHits>,
}

fn bad(msg: impl Into<String>) -> CoverageError {
    CoverageError::Unparseable(msg.into())
}

impl Report {
    // frob:ticket 01MAF11P8B6QB96FGKJQP3G580
    /// Record `hits` for `line` of `file`; the highest count wins.
    fn line(&mut self, file: &str, line: u64, hits: u64) {
        let slot = self
            .files
            .entry(file.to_owned())
            .or_default()
            .lines
            .entry(line)
            .or_default();
        *slot = (*slot).max(hits);
    }

    // frob:ticket 01MAF11P8B6QB96FGKJQP3G580
    /// Record a branch outcome with `taken` executions.
    fn branch(&mut self, file: &str, key: (u64, u64, u64), taken: u64) {
        let slot = self
            .files
            .entry(file.to_owned())
            .or_default()
            .branches
            .entry(key)
            .or_default();
        *slot = (*slot).max(taken);
    }

    // frob:ticket 01MAF11P8B6QB96FGKJQP3G580
    /// The lcov text, or an error when no line was measured at all.
    fn into_lcov(self, what: &str) -> Result<String, CoverageError> {
        if self.files.values().all(|f| f.lines.is_empty()) {
            return Err(bad(format!("{what} report names no measured line")));
        }
        let mut out = String::new();
        for (path, f) in &self.files {
            writeln!(out, "SF:{path}").ok();
            for (n, h) in &f.lines {
                writeln!(out, "DA:{n},{h}").ok();
            }
            for ((l, b, k), t) in &f.branches {
                writeln!(out, "BRDA:{l},{b},{k},{t}").ok();
            }
            out.push_str("end_of_record\n");
        }
        Ok(out)
    }
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// A gcov execution count: digits, optionally with a trailing `*` (a line with unexecuted blocks).
fn gcov_count(field: &str) -> Result<Option<u64>, CoverageError> {
    let f = field.trim();
    match f {
        "-" => Ok(None),
        "#####" | "=====" => Ok(Some(0)),
        _ => f
            .trim_end_matches('*')
            .parse::<u64>()
            .map(Some)
            .map_err(|_| bad(format!("gcov count `{f}` is not a number"))),
    }
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// Read one gcov text file (`-b` branch lines are used when present).
///
/// # Errors
///
/// [`CoverageError::Unparseable`] for a missing `Source:` header, a bad count or line number, or no measured line.
pub fn gcov_text_to_lcov(text: &str) -> Result<String, CoverageError> {
    let mut report = Report::default();
    let mut source: Option<String> = None;
    let mut last: Option<u64> = None;
    let mut block = 0_u64;
    let mut branch = 0_u64;
    for raw in text.lines() {
        let trimmed = raw.trim_start();
        if let Some(rest) = trimmed
            .strip_prefix("branch")
            .filter(|r| r.starts_with(' '))
        {
            let (Some(src), Some(line)) = (source.as_deref(), last) else {
                return Err(bad("gcov branch line before any source line"));
            };
            let mut w = rest.split_whitespace();
            let _index: u64 = w
                .next()
                .and_then(|i| i.parse().ok())
                .ok_or_else(|| bad("gcov branch line has no index"))?;
            let taken = match (w.next(), w.next(), w.next()) {
                (Some("taken"), Some(n), _) => n
                    .parse::<u64>()
                    .map_err(|_| bad(format!("gcov branch count `{n}` is not a number")))?,
                (Some("never"), Some("executed"), _) => 0,
                _ => {
                    return Err(bad(format!(
                        "gcov branch line `{trimmed}` is not understood"
                    )));
                }
            };
            report.branch(src, (line, block, branch), taken);
            branch += 1;
            continue;
        }
        if ["function ", "call ", "unconditional "]
            .iter()
            .any(|p| trimmed.starts_with(p))
        {
            continue;
        }
        let mut parts = raw.splitn(3, ':');
        let (Some(count), Some(num), Some(body)) = (parts.next(), parts.next(), parts.next())
        else {
            if trimmed.is_empty() {
                continue;
            }
            return Err(bad(format!("gcov line `{raw}` is not understood")));
        };
        let line: u64 = num
            .trim()
            .parse()
            .map_err(|_| bad(format!("gcov line number `{}` is not a number", num.trim())))?;
        if line == 0 {
            if let Some(src) = body.strip_prefix("Source:") {
                if src.trim().is_empty() {
                    return Err(bad("gcov Source: header is empty"));
                }
                source = Some(src.trim().to_owned());
            }
            continue;
        }
        let Some(src) = source.as_deref() else {
            return Err(bad("gcov source line before the Source: header"));
        };
        last = Some(line);
        block += 1;
        branch = 0;
        if let Some(hits) = gcov_count(count)? {
            report.line(src, line, hits);
        }
    }
    if source.is_none() {
        return Err(bad("gcov file has no Source: header"));
    }
    report.into_lcov("gcov")
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// A non-negative integer field of a JSON object.
fn json_u64(v: &serde_json::Value, key: &str, what: &str) -> Result<u64, CoverageError> {
    v.get(key)
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| {
            bad(format!(
                "{what}: `{key}` is missing or not a non-negative integer"
            ))
        })
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// Read gcov's `--json-format` output (uncompressed).
///
/// # Errors
///
/// [`CoverageError::Unparseable`] for bad JSON, a missing `files` array, a negative or fractional count, or no measured line.
pub fn gcov_json_to_lcov(value: &serde_json::Value) -> Result<String, CoverageError> {
    let files = value
        .get("files")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| bad("gcov JSON has no `files` array"))?;
    let mut report = Report::default();
    for f in files {
        let name = f
            .get("file")
            .and_then(serde_json::Value::as_str)
            .filter(|n| !n.is_empty())
            .ok_or_else(|| bad("gcov JSON file entry has no `file` name"))?;
        let lines = f
            .get("lines")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| bad(format!("gcov JSON file `{name}` has no `lines` array")))?;
        report.files.entry(name.to_owned()).or_default();
        for l in lines {
            let n = json_u64(l, "line_number", name)?;
            let count = json_u64(l, "count", name)?;
            report.line(name, n, count);
            if let Some(bs) = l.get("branches") {
                let bs = bs
                    .as_array()
                    .ok_or_else(|| bad(format!("gcov JSON `{name}` branches is not an array")))?;
                for (i, b) in bs.iter().enumerate() {
                    report.branch(name, (n, 0, i as u64), json_u64(b, "count", name)?);
                }
            }
        }
    }
    report.into_lcov("gcov JSON")
}

/// One llvm-cov segment: `[line, col, count, hasCount, isRegionEntry, isGap]`.
struct Segment {
    line: u64,
    count: u64,
    has_count: bool,
    entry: bool,
    gap: bool,
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// One segment tuple, checked for shape and non-negative numbers.
fn segment(v: &serde_json::Value, file: &str) -> Result<Segment, CoverageError> {
    let a = v
        .as_array()
        .filter(|a| a.len() >= 5)
        .ok_or_else(|| bad(format!("llvm-cov segment in `{file}` is not a tuple")))?;
    let num = |i: usize| {
        a[i].as_u64()
            .ok_or_else(|| bad(format!("llvm-cov segment in `{file}` has a bad number")))
    };
    let flag = |i: usize| {
        a.get(i).map_or(Ok(false), |x| {
            x.as_bool()
                .ok_or_else(|| bad(format!("llvm-cov segment in `{file}` has a bad flag")))
        })
    };
    Ok(Segment {
        line: num(0)?,
        count: num(2)?,
        has_count: flag(3)?,
        entry: flag(4)?,
        gap: flag(5)?,
    })
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// Line counts from one file's segments, mirroring `llvm-cov export -format=lcov`.
fn segment_lines(report: &mut Report, file: &str, segs: &[Segment]) {
    let (Some(first), Some(last)) = (segs.first(), segs.last()) else {
        return;
    };
    let mut wrapped: Option<u64> = None;
    let mut idx = 0;
    for line in first.line..=last.line {
        let start = idx;
        while idx < segs.len() && segs[idx].line == line {
            idx += 1;
        }
        let here = &segs[start..idx];
        let entry_max = here
            .iter()
            .filter(|s| s.has_count && s.entry && !s.gap)
            .map(|s| s.count)
            .max();
        let any_count = here.iter().any(|s| s.has_count && !s.gap);
        if let Some(count) = entry_max.or(wrapped) {
            report.line(file, line, count);
        } else if let Some(c) = here
            .iter()
            .filter(|s| s.has_count)
            .map(|s| s.count)
            .max()
            .filter(|_| any_count)
        {
            report.line(file, line, c);
        }
        if let Some(s) = here.last() {
            wrapped = s.has_count.then_some(s.count);
        }
    }
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// Read `llvm-cov export` JSON (`llvm.coverage.json.export`, major version 2).
///
/// # Errors
///
/// [`CoverageError::Unparseable`] for another `type`, another major version, a malformed segment or branch, or no measured line.
pub fn llvm_cov_to_lcov(value: &serde_json::Value) -> Result<String, CoverageError> {
    let data = llvm_export_data(value)?;
    let mut report = Report::default();
    for entry in data {
        let files = entry
            .get("files")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| bad("llvm-cov data entry has no `files` array"))?;
        for f in files {
            llvm_file(&mut report, f)?;
        }
    }
    report.into_lcov("llvm-cov")
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
/// Check the `llvm-cov export` envelope (type, major version) and return its `data` array.
fn llvm_export_data(value: &serde_json::Value) -> Result<&Vec<serde_json::Value>, CoverageError> {
    if value.get("type").and_then(serde_json::Value::as_str) != Some("llvm.coverage.json.export") {
        return Err(bad("llvm-cov JSON `type` is not llvm.coverage.json.export"));
    }
    let version = value
        .get("version")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| bad("llvm-cov JSON has no `version`"))?;
    if version.split('.').next() != Some("2") {
        return Err(bad(format!(
            "llvm-cov export version `{version}` is not supported (need 2.x)"
        )));
    }
    value
        .get("data")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| bad("llvm-cov JSON has no `data` array"))
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
/// Add one `llvm-cov` file entry's segments (and branches, when present) to `report`.
fn llvm_file(report: &mut Report, f: &serde_json::Value) -> Result<(), CoverageError> {
    let name = f
        .get("filename")
        .and_then(serde_json::Value::as_str)
        .filter(|n| !n.is_empty())
        .ok_or_else(|| bad("llvm-cov file entry has no `filename`"))?;
    let raw = f
        .get("segments")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| bad(format!("llvm-cov file `{name}` has no `segments` array")))?;
    let segs = raw
        .iter()
        .map(|s| segment(s, name))
        .collect::<Result<Vec<_>, _>>()?;
    report.files.entry(name.to_owned()).or_default();
    segment_lines(report, name, &segs);
    if let Some(branches) = f.get("branches") {
        llvm_branches(report, name, branches)?;
    }
    Ok(())
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
/// Add one file's `llvm-cov` branch tuples to `report` as taken and not-taken counts.
fn llvm_branches(
    report: &mut Report,
    name: &str,
    branches: &serde_json::Value,
) -> Result<(), CoverageError> {
    let branches = branches
        .as_array()
        .ok_or_else(|| bad(format!("llvm-cov `{name}` branches is not an array")))?;
    for (i, b) in branches.iter().enumerate() {
        let a = b
            .as_array()
            .filter(|a| a.len() >= 6)
            .ok_or_else(|| bad(format!("llvm-cov branch in `{name}` is not a tuple")))?;
        let n = |k: usize| {
            a[k].as_u64()
                .ok_or_else(|| bad(format!("llvm-cov branch in `{name}` has a bad number")))
        };
        let (line, taken, not_taken) = (n(0)?, n(4)?, n(5)?);
        report.branch(name, (line, i as u64, 0), taken);
        report.branch(name, (line, i as u64, 1), not_taken);
    }
    Ok(())
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// Check an lcov `.info` strictly and return it with `-` branch counts spelled `0`.
///
/// # Errors
///
/// [`CoverageError::Unparseable`] for an unknown record, a malformed `DA`/`BRDA`, a record outside `SF:`..`end_of_record`, an unterminated record, or no measured line.
pub fn lcov_checked(text: &str) -> Result<String, CoverageError> {
    const KNOWN: &[&str] = &[
        "TN:", "SF:", "FN:", "FNDA:", "FNF:", "FNH:", "FNL:", "FNA:", "LF:", "LH:", "BRF:", "BRH:",
        "VER:",
    ];
    let mut out = String::new();
    let mut open = false;
    let mut lines = 0_u64;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("SF:") {
            if open {
                return Err(bad("lcov SF: inside an unterminated record"));
            }
            open = true;
        } else if line == "end_of_record" {
            if !open {
                return Err(bad("lcov end_of_record without SF:"));
            }
            open = false;
        } else if let Some(da) = line.strip_prefix("DA:") {
            let f: Vec<&str> = da.split(',').map(str::trim).collect();
            if !open || f.len() < 2 || f[0].parse::<u64>().is_err() || f[1].parse::<u64>().is_err()
            {
                return Err(bad(format!("lcov record `{line}` is malformed")));
            }
            lines += 1;
        } else if let Some(br) = line.strip_prefix("BRDA:") {
            let f: Vec<&str> = br.split(',').map(str::trim).collect();
            if !open
                || f.len() != 4
                || f[..3].iter().any(|x| x.parse::<u64>().is_err())
                || (f[3] != "-" && f[3].parse::<u64>().is_err())
            {
                return Err(bad(format!("lcov record `{line}` is malformed")));
            }
            writeln!(
                out,
                "BRDA:{},{},{},{}",
                f[0],
                f[1],
                f[2],
                if f[3] == "-" { "0" } else { f[3] }
            )
            .ok();
            continue;
        } else if !(line.starts_with("TN:")
            || line.starts_with("VER:")
            || open && KNOWN.iter().any(|k| line.starts_with(k)))
        {
            return Err(bad(format!("lcov record `{line}` is not understood")));
        }
        out.push_str(line);
        out.push('\n');
    }
    if open {
        return Err(bad("lcov report ends inside a record (no end_of_record)"));
    }
    if lines == 0 {
        return Err(bad("lcov report names no measured line"));
    }
    Ok(out)
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// Detect the format of `bytes` and convert it to lcov text.
///
/// # Errors
///
/// [`CoverageError::Unparseable`] for compressed, unrecognised, ambiguous or malformed input.
pub fn to_lcov_text(bytes: &[u8]) -> Result<String, CoverageError> {
    if bytes.starts_with(&[0x1f, 0x8b]) {
        return Err(bad(
            "report is gzip-compressed; decompress it first (gzip -d)",
        ));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| bad("report is not UTF-8 text"))?;
    let head = text.trim_start();
    if head.starts_with('{') {
        let value: serde_json::Value = serde_json::from_str(text)
            .map_err(|e| bad(format!("report is not valid JSON: {e}")))?;
        return match (value.get("data"), value.get("files")) {
            (Some(_), None) => llvm_cov_to_lcov(&value),
            (None, Some(_)) => gcov_json_to_lcov(&value),
            (Some(_), Some(_)) => Err(bad(
                "JSON has both `data` and `files`: cannot tell llvm-cov export from gcov JSON",
            )),
            (None, None) => Err(bad(
                "JSON is neither llvm-cov export (`data`) nor gcov JSON (`files`)",
            )),
        };
    }
    if head.starts_with("TN:") || head.starts_with("SF:") {
        return lcov_checked(text);
    }
    if text.lines().any(|l| l.contains(":Source:")) {
        return gcov_text_to_lcov(text);
    }
    Err(bad(
        "report is not gcov text, gcov JSON, llvm-cov export JSON or lcov",
    ))
}

// frob:ticket 01MAFPGP4Z7K5JRFB9104R1529
/// Files under `root` with one of `exts` as extension, sorted, outside the directories in `skip`.
fn files_with_ext(root: &Path, skip: &[&str], exts: &[&str]) -> Vec<PathBuf> {
    let mut config = gob_walk::WalkConfig::source_scan(&[]);
    config.skip_dirs = skip.iter().map(|d| (*d).to_owned()).collect();
    let Ok(walked) = gob_walk::walk_paths(root, &config) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = walked
        .files
        .iter()
        .filter(|f| {
            Path::new(&f.path)
                .extension()
                .is_some_and(|x| exts.iter().any(|e| x == *e))
        })
        .map(|f| root.join(&f.path))
        .collect();
    found.sort();
    found
}

/// Report files (`.gcov`, `.json`, `.info`) under `dir`, sorted.
fn report_files(dir: &Path) -> Vec<PathBuf> {
    files_with_ext(dir, &[], &["gcov", "json", "info"])
}

/// The `.gcda` files (so `gcov` has data to read) under `root`, outside skipped directories.
fn gcda_files(root: &Path) -> Vec<PathBuf> {
    files_with_ext(root, SKIPPED, &["gcda"])
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// Whether any C/C++ source includes a known test framework header, or a `CMakeLists.txt` registers tests.
fn any_cpp_test(root: &Path) -> bool {
    gob_walk::any_file(root, &gob_walk::WalkConfig::source_scan(SKIPPED), |rel| {
        let name = rel.rsplit('/').next().unwrap_or_default();
        let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
        if name == "CMakeLists.txt" {
            return crate::pathtext::text_matches(&root.join(rel), |t| {
                t.contains("add_test(")
                    || t.contains("gtest_discover_tests")
                    || t.contains("catch_discover_tests")
            });
        }
        ["c", "cc", "cpp", "cxx", "h", "hh", "hpp", "hxx"].contains(&ext)
            && crate::pathtext::text_matches(&root.join(rel), |t| {
                TEST_HEADERS.iter().any(|h| t.contains(h))
            })
    })
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// Whether a record path lies outside the repository (an absolute path left after normalising).
fn outside_repo(path: &str) -> bool {
    path.starts_with('/') || path.as_bytes().get(1) == Some(&b':')
}

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580
/// `text` without the records whose file lies outside the repository at `root` (system headers, toolchain sources).
fn drop_outside(text: &str, root: &Path) -> String {
    let mut out = String::new();
    let mut record = String::new();
    let mut skip = false;
    for line in text.lines() {
        if let Some(sf) = line.trim().strip_prefix("SF:") {
            skip = outside_repo(&super::lcov::normalize(sf, root));
        }
        record.push_str(line);
        record.push('\n');
        if line.trim() == "end_of_record" {
            if !skip {
                out.push_str(&record);
            }
            record.clear();
            skip = false;
        }
    }
    out
}

impl CoverageProvider for CppCoverage {
    /// C and C++ run their tests through the `command` provider.
    fn provider(&self) -> Provider {
        Provider::Command
    }

    /// The language name `cpp`.
    fn language(&self) -> &'static str {
        LANGUAGE
    }

    /// `gcov` (llvm-cov users drop an export under [`IMPORT_DIR`] instead).
    fn required_tool(&self) -> &'static str {
        "gcov"
    }

    /// True when `gcov` is on `PATH` or a report waits under [`IMPORT_DIR`].
    fn tool_found(&self, root: &Path, _python: &str) -> bool {
        which::which("gcov").is_ok() || !report_files(&root.join(IMPORT_DIR)).is_empty()
    }

    /// True when a C or C++ test framework header or a `CMake` `add_test` is present.
    fn has_tests(&self, root: &Path) -> bool {
        any_cpp_test(root)
    }

    /// `gcov -b -c <every .gcda>` in the raw directory (text output); when there are no `.gcda` files the import directory must hold a report.
    fn plan(
        &self,
        ws: &Workspace,
        _reference: &str,
        out_dir: &Path,
    ) -> Result<CoveragePlan, CoverageError> {
        let gcda = gcda_files(&ws.root);
        let imports = report_files(&ws.root.join(IMPORT_DIR));
        let args = if gcda.is_empty() {
            if imports.is_empty() {
                return Err(CoverageError::NoReport(format!(
                    "no .gcda files under the repository (build with --coverage and run the tests) and no report in {IMPORT_DIR}/"
                )));
            }
            vec!["--version".to_owned()]
        } else {
            let mut a = vec!["-b".to_owned(), "-c".to_owned(), "-p".to_owned()];
            for g in &gcda {
                a.push(
                    gob_path::exact_text(g)
                        .ok_or_else(|| bad("a .gcda path is not unicode"))?
                        .to_owned(),
                );
            }
            a
        };
        tracing::info!(
            gcda = gcda.len(),
            imports = imports.len(),
            "planned cpp coverage"
        );
        Ok(CoveragePlan {
            program: Program::Tool {
                name: "gcov".to_owned(),
            },
            args,
            cwd: out_dir.to_path_buf(),
            env: Vec::new(),
            report: out_dir.to_path_buf(),
        })
    }

    /// Every report under the raw and import directories, converted and joined; any bad file fails the whole read.
    fn to_lcov(&self, ws: &Workspace, plan: &CoveragePlan) -> Result<String, CoverageError> {
        let mut files = report_files(&plan.report);
        files.extend(report_files(&ws.root.join(IMPORT_DIR)));
        if files.is_empty() {
            return Err(CoverageError::NoReport(format!(
                "no gcov, llvm-cov or lcov report in {REPORT_DIR}/raw/cpp or {IMPORT_DIR}"
            )));
        }
        let mut joined = String::new();
        for f in &files {
            let bytes = gob_fs::read_regular_capped_bytes(f, crate::provider::MAX_REPORT_BYTES)
                .ok()
                .flatten()
                .ok_or_else(|| CoverageError::NoReport(gob_path::Shown::of(f).to_string()))?;
            let text = to_lcov_text(&bytes).map_err(|e| match e {
                CoverageError::Unparseable(m) => bad(format!("{}: {m}", gob_path::Shown::of(f))),
                other => other,
            })?;
            joined.push_str(&text);
        }
        let kept = drop_outside(&joined, &ws.root);
        if kept.trim().is_empty() {
            return Err(bad("every record is outside the repository"));
        }
        Ok(kept)
    }
}
