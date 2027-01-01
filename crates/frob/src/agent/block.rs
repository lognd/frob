//! The agent block `frob init --agent` keeps in `AGENTS.md` and `CLAUDE.md`: a few lines telling a
//! future agent session that this repository uses frob and which commands to start with
//! (docs/design/shared/adoption.md section 7, slice DS10 of docs/design/shared/discoverability.md).
//!
//! The block lives between [`BEGIN`] and [`END`]; a rerun replaces only what is between them and an
//! unchanged block writes nothing. Text outside the markers is never touched. A file with a begin
//! marker but no end marker after it is refused untouched, since frob cannot tell where its block ends.

// frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC

use std::path::Path;

use gob_diagnostics::RemedyCommand;

use super::AgentError;
use super::engine::{read_opt, write_atomic};

/// The line that opens the block.
pub const BEGIN: &str = "<!-- frob:agent-begin -->";
/// The line that closes the block.
pub const END: &str = "<!-- frob:agent-end -->";
/// The repository-relative files that carry the block: the shared agent file and Claude Code's.
pub const FILES: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];

/// The block's commands, each with the label it is shown under, in reading order.
pub fn commands() -> Vec<(&'static str, RemedyCommand)> {
    vec![
        (
            "This repo uses frob. Start with",
            RemedyCommand::new("frob", "next").switch("json"),
        ),
        ("Gate", RemedyCommand::new("frob", "check")),
        (
            "Explain a finding or error",
            RemedyCommand::new("frob", "explain").arg("<ID>"),
        ),
        (
            "Pick work",
            RemedyCommand::new("frob", "ticket list").switch("doable"),
        ),
        ("Land", RemedyCommand::new("frob", "land").arg("<ticket>")),
        ("Learn", RemedyCommand::new("frob", "tutorial").arg("first")),
    ]
}

/// The whole block, markers included, without a trailing newline.
pub fn block() -> String {
    let mut lines = vec![BEGIN.to_owned()];
    lines.extend(
        commands()
            .into_iter()
            .map(|(label, c)| format!("{label}: `{}`", c.render())),
    );
    lines.push(END.to_owned());
    lines.join("\n")
}

/// `text` with the block in place: the marked span replaced, or the block appended after a blank line.
///
/// `None` when a begin marker has no end marker after it.
fn splice(text: &str, block: &str) -> Option<String> {
    let Some(start) = text.find(BEGIN) else {
        return Some(appended(text, block));
    };
    let end = start + text[start..].find(END)? + END.len();
    Some(format!("{}{block}{}", &text[..start], &text[end..]))
}

/// `text` followed by `block`, separated by a blank line when `text` has content.
fn appended(text: &str, block: &str) -> String {
    if text.trim().is_empty() {
        return format!("{block}\n");
    }
    let sep = if text.ends_with('\n') { "\n" } else { "\n\n" };
    format!("{text}{sep}{block}\n")
}

/// Write the block into `<root>/<file>` (created when absent); true when the file changed (or would).
///
/// # Errors
/// [`AgentError::Io`] on a read or write failure, [`AgentError::Shape`] for a file that is not UTF-8
/// or whose begin marker has no end marker; such a file is left untouched.
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
pub fn write(root: &Path, file: &str, dry_run: bool) -> Result<bool, AgentError> {
    let path = root.join(file);
    let old = read_opt(&path)?.unwrap_or_default();
    let Some(new) = updated_text(&path, old)? else {
        tracing::debug!(file, "agent block already current");
        return Ok(false);
    };
    if !dry_run {
        write_atomic(&path, new.as_bytes(), false)?;
    }
    tracing::info!(file, dry_run, "agent block written");
    Ok(true)
}

/// The file text with the agent block spliced in; `None` when it already holds the current block.
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
fn updated_text(path: &Path, old: Vec<u8>) -> Result<Option<String>, AgentError> {
    let shape = |detail: &str| AgentError::Shape {
        path: path.to_path_buf(),
        detail: detail.to_owned(),
    };
    let text = String::from_utf8(old).map_err(|_| shape("not UTF-8 text"))?;
    let new = splice(&text, &block())
        .ok_or_else(|| shape(&format!("`{BEGIN}` has no `{END}` after it")))?;
    Ok((new != text).then_some(new))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/agent/block.rs::commands
    #[test]
    fn every_block_command_is_a_real_frob_verb() {
        for (label, c) in commands() {
            assert_eq!(crate::cli().check_remedy(&c), Ok(()), "{label}");
        }
    }

    // frob:tests crates/frob/src/agent/block.rs::block
    #[test]
    fn the_block_opens_with_next_and_is_marked_ascii() {
        let b = block();
        assert!(b.starts_with(BEGIN) && b.ends_with(END));
        assert!(b.contains("Start with: `frob next --json`"), "{b}");
        assert!(b.is_ascii());
    }

    // frob:tests crates/frob/src/agent/block.rs::write
    #[test]
    fn a_missing_file_is_created_holding_only_the_block() {
        let dir = tempfile::tempdir().unwrap();
        assert!(write(dir.path(), "AGENTS.md", false).unwrap());
        let text = std::fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
        assert_eq!(text, format!("{}\n", block()));
    }

    // frob:tests crates/frob/src/agent/block.rs::write
    #[test]
    fn a_rerun_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "AGENTS.md", false).unwrap();
        assert!(!write(dir.path(), "AGENTS.md", false).unwrap());
    }

    // frob:tests crates/frob/src/agent/block.rs::write
    #[test]
    fn an_old_block_is_replaced_and_the_text_around_it_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("CLAUDE.md");
        std::fs::write(&path, format!("# Mine\n\n{BEGIN}\nold\n{END}\n\nafter\n")).unwrap();
        assert!(write(dir.path(), "CLAUDE.md", false).unwrap());
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, format!("# Mine\n\n{}\n\nafter\n", block()));
    }

    // frob:tests crates/frob/src/agent/block.rs::write
    #[test]
    fn user_text_without_a_block_gets_it_appended_after_a_blank_line() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("AGENTS.md");
        std::fs::write(&path, "# Rules\nbe kind").unwrap();
        write(dir.path(), "AGENTS.md", false).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, format!("# Rules\nbe kind\n\n{}\n", block()));
    }

    // frob:tests crates/frob/src/agent/block.rs::write
    #[test]
    fn an_unclosed_block_is_refused_and_the_file_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("AGENTS.md");
        let mine = format!("mine\n{BEGIN}\nno end\n");
        std::fs::write(&path, &mine).unwrap();
        let e = write(dir.path(), "AGENTS.md", false).unwrap_err();
        assert!(matches!(e, AgentError::Shape { .. }), "{e}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), mine);
    }

    // frob:tests crates/frob/src/agent/block.rs::write
    #[test]
    fn a_dry_run_reports_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        assert!(write(dir.path(), "AGENTS.md", true).unwrap());
        assert!(!dir.path().join("AGENTS.md").exists());
    }
}

#[cfg(test)]
mod split_helper_tests {
    use super::*;

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/agent/block.rs::updated_text
    #[test]
    fn a_file_without_the_block_gets_it_spliced_in() {
        assert!(
            updated_text(Path::new("A.md"), b"hello\n".to_vec())
                .unwrap()
                .is_some()
        );
    }

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/agent/block.rs::updated_text
    #[test]
    fn a_file_holding_the_current_block_yields_nothing() {
        let once = updated_text(Path::new("A.md"), Vec::new())
            .unwrap()
            .unwrap();
        assert_eq!(
            updated_text(Path::new("A.md"), once.into_bytes()).unwrap(),
            None
        );
    }

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/agent/block.rs::updated_text
    #[test]
    fn a_file_that_is_not_utf8_is_a_shape_error() {
        assert!(updated_text(Path::new("A.md"), vec![0xff]).is_err());
    }
}
