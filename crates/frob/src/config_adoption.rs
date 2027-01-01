//! `frob config sync --adoption-level N`: declare the `[adoption]` level in `frob.toml` (slice AD5 of
//! docs/design/shared/adoption.md). Raising is free; lowering is refused, because a lowered level
//! needs the independent approval path the design reserves for it.

// frob:ticket 01MADE8JC5B31NJWBWS34NMNEN

use std::path::Path;

use gob_cli::CliError;

/// The `frob.toml` text with `[adoption] level = <level>`, replacing a lower declared level.
// frob:ticket 01MADE8JC5B31NJWBWS34NMNEN
fn with_level(text: &str, level: u8) -> String {
    let line = format!("level = {level}");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let Some(header) = lines.iter().position(|l| l.trim() == "[adoption]") else {
        let mut out = text.to_owned();
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str("[adoption]\n");
        out.push_str(&line);
        out.push('\n');
        return out;
    };
    let end = lines[header + 1..]
        .iter()
        .position(|l| l.trim_start().starts_with('['))
        .map_or(lines.len(), |p| header + 1 + p);
    let existing = (header + 1..end).find(|&i| {
        let t = lines[i].trim_start();
        t.strip_prefix("level")
            .is_some_and(|rest| rest.trim_start().starts_with('='))
    });
    match existing {
        Some(i) => lines[i] = line,
        None => lines.insert(header + 1, line),
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Refuse a level above what this frob evaluates.
// frob:ticket 01MADNF99KGBHJJ05CEFNQ5DC7
fn check_evaluable(level: u8) -> Result<(), CliError> {
    let max = frob_check::ladder::MAX_LEVEL;
    if level > max {
        return Err(CliError::Usage(format!(
            "--adoption-level {level} needs predicates this frob does not evaluate yet (highest: {max}); run `frob config sync --adoption-level {max}`, or `frob tutorial ratchet` for what each level means"
        )));
    }
    Ok(())
}

/// The `[adoption] level` already declared in a `frob.toml` text, if any.
// frob:ticket 01MADNF99KGBHJJ05CEFNQ5DC7
fn declared_level(text: &str) -> Result<Option<i64>, CliError> {
    let table: toml::Table = toml::from_str(text)
        .map_err(|e| CliError::Usage(format!("frob.toml does not parse: {e}")))?;
    Ok(table
        .get("adoption")
        .and_then(|a| a.get("level"))
        .and_then(toml::Value::as_integer))
}

/// Write `[adoption] level = <level>` into `<root>/frob.toml`.
///
/// Refuses a level above what this frob evaluates (the declared level must never claim more than is
/// checked) and a level lower than the one already declared.
// frob:ticket 01MADNF99KGBHJJ05CEFNQ5DC7
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
pub(crate) fn declare(root: &Path, level: u8, dry_run: bool) -> Result<bool, CliError> {
    check_evaluable(level)?;
    let path = root.join("frob.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    if !needs_declaring(&text, level)? {
        return Ok(false);
    }
    if !dry_run {
        write_level(&path, &text, level)?;
    }
    tracing::info!(level, dry_run, "adoption level declared");
    Ok(true)
}

/// Whether `text` must change to declare `level`; a declared level above it is refused, an equal one needs nothing.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn needs_declaring(text: &str, level: u8) -> Result<bool, CliError> {
    let Some(d) = declared_level(text)? else {
        return Ok(true);
    };
    if d > i64::from(level) {
        return Err(CliError::Usage(format!(
            "frob.toml declares [adoption] level = {d}; --adoption-level {level} would lower it, which needs a reviewed approval (frob tutorial ratchet)"
        )));
    }
    Ok(d != i64::from(level))
}

/// Write `text` with `[adoption] level = <level>` into `path`.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn write_level(path: &Path, text: &str, level: u8) -> Result<(), CliError> {
    std::fs::write(path, with_level(text, level))
        .map_err(|e| CliError::Usage(format!("cannot write frob.toml: {e}")))
}

/// Declare `level` only when `frob.toml` declares none: the `init` default, which never overrides or lowers
/// what the owner wrote.
// frob:ticket 01MADRJ4P8JT1P0Y4TCX9PQVK6
pub(crate) fn declare_if_absent(root: &Path, level: u8, dry_run: bool) -> Result<bool, CliError> {
    let text = std::fs::read_to_string(root.join("frob.toml")).unwrap_or_default();
    if declared_level(&text)?.is_some() {
        return Ok(false);
    }
    declare(root, level, dry_run)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/config_adoption.rs::with_level
    #[test]
    fn appends_a_table_when_none_exists() {
        assert_eq!(
            with_level("[check]\nbase = \"main\"\n", 1),
            "[check]\nbase = \"main\"\n\n[adoption]\nlevel = 1\n"
        );
    }

    // frob:tests crates/frob/src/config_adoption.rs::with_level
    #[test]
    fn replaces_a_lower_level_and_keeps_other_keys() {
        let got = with_level("[adoption]\nlevel = 0\n[check]\nbase = \"m\"\n", 2);
        assert_eq!(got, "[adoption]\nlevel = 2\n[check]\nbase = \"m\"\n");
    }

    // frob:tests crates/frob/src/config_adoption.rs::with_level
    #[test]
    fn inserts_into_an_empty_adoption_table() {
        assert_eq!(with_level("[adoption]\n", 1), "[adoption]\nlevel = 1\n");
    }

    // frob:tests crates/frob/src/config_adoption.rs::declare
    #[test]
    fn a_level_above_the_evaluable_maximum_is_refused() {
        let dir = tempfile::tempdir().expect("tempdir");
        let err = declare(dir.path(), 9, false).expect_err("refused");
        assert!(format!("{err}").contains("frob tutorial ratchet"));
    }
}
