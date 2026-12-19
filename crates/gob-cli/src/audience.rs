//! Who reads the output: an AI agent or a human, detected from the environment.

use gob_rules::Audience;

// frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
/// Environment variables an agent harness sets; any non-empty value marks an agent.
///
/// `GOB_AGENT` is the explicit switch shared by frob, grimble and crunk (`FROB_AGENT` is its older
/// frob-only name); `AI_AGENT` is set by some harnesses. Agent mode prints no prose and no
/// interactive step: errors become one `code, next command, topic` line.
pub const AGENT_MARKERS: [&str; 10] = [
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CODEX_SANDBOX",
    "CODEX_CI",
    "GEMINI_CLI",
    "CURSOR_AGENT",
    "OPENCODE",
    "AI_AGENT",
    "GOB_AGENT",
    "FROB_AGENT",
];

// frob:ticket 01M63B7F02SKSJCQG7TMXQ4HW5
/// The audience given `lookup` for environment variables: an agent when any marker is non-empty, else a human.
///
/// A terminal is never consulted: a piped human is still a human.
pub(crate) fn detect_audience(lookup: impl Fn(&str) -> Option<String>) -> Audience {
    let hit = AGENT_MARKERS
        .iter()
        .find(|k| lookup(k).is_some_and(|v| !v.trim().is_empty()));
    let audience = if hit.is_some() {
        Audience::Agent
    } else {
        Audience::Human
    };
    tracing::debug!(?audience, marker = ?hit, "audience detected");
    audience
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| (*v).to_owned())
        }
    }

    // frob:tests crates/gob-cli/src/audience.rs::detect_audience
    #[test]
    fn no_marker_is_human() {
        assert_eq!(detect_audience(env(&[])), Audience::Human);
    }

    // frob:tests crates/gob-cli/src/audience.rs::detect_audience
    #[test]
    fn each_marker_selects_agent() {
        for m in AGENT_MARKERS {
            assert_eq!(detect_audience(env(&[(m, "1")])), Audience::Agent, "{m}");
        }
    }

    // frob:tests crates/gob-cli/src/audience.rs::detect_audience
    #[test]
    fn empty_marker_is_human() {
        assert_eq!(
            detect_audience(env(&[("CLAUDECODE", " ")])),
            Audience::Human
        );
    }
}
