//! Breadcrumbs: the `Next:`, `Learn:` and `Example:` lines that end a verb's `--help`.
//!
//! Every verb declares them in `#[command(next = "...", topic = "...", example = "...")]` and every
//! verb group in a [`GroupDoc`] its product registers, so an agent that knows only `--help` can
//! follow the trail (docs/design/shared/discoverability.md section 5, rule 2, slice DS5).
// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D

/// The three registry fields that point a reader from one verb to the next.
///
/// Commands are written without the product word (`check --ticket <ticket>`); the epilogue adds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Crumbs {
    /// The command usually run after this one (`next` for a verb that ends a flow).
    pub next: Option<&'static str>,
    /// The tutorial topic id that teaches this verb (`tickets`).
    pub topic: Option<&'static str>,
    /// One typical invocation (`ticket show <ticket>`).
    pub example: Option<&'static str>,
}

impl Crumbs {
    /// No breadcrumbs declared.
    pub const NONE: Self = Self {
        next: None,
        topic: None,
        example: None,
    };

    /// The `--help` epilogue for `product`: one line per declared field, `None` when none is.
    pub fn epilogue(&self, product: &str) -> Option<String> {
        let lines: Vec<String> = [
            self.next.map(|n| format!("Next: {product} {n}")),
            self.topic.map(|t| format!("Learn: {product} tutorial {t}")),
            self.example.map(|e| format!("Example: {product} {e}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

/// A verb group's own help: the word that only holds deeper verbs (`ticket`) is not a type, so its
/// product registers this with [`Cli::with_groups`](crate::Cli::with_groups).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupDoc {
    /// The group's verb path (`ticket triage`).
    pub path: &'static str,
    /// The one-liner: when to reach for the group, naming its most common child.
    pub summary: &'static str,
    /// Where to go from the group page.
    pub crumbs: Crumbs,
}

impl GroupDoc {
    /// A group row with all three breadcrumbs: `next`, `topic`, `example` (commands without the product word).
    pub const fn new(
        path: &'static str,
        summary: &'static str,
        next: &'static str,
        topic: &'static str,
        example: &'static str,
    ) -> Self {
        Self {
            path,
            summary,
            crumbs: Crumbs {
                next: Some(next),
                topic: Some(topic),
                example: Some(example),
            },
        }
    }
}

/// Append `crumbs`' epilogue for `product` to `cmd`'s after-help, after any text already there.
pub(crate) fn with_epilogue(cmd: clap::Command, product: &str, crumbs: &Crumbs) -> clap::Command {
    let Some(lines) = crumbs.epilogue(product) else {
        return cmd;
    };
    let text = match cmd.get_after_help() {
        Some(existing) => format!("{existing}\n\n{lines}"),
        None => lines,
    };
    cmd.after_help(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_epilogue_prefixes_each_line_with_the_product() {
        let crumbs = Crumbs {
            next: Some("check --ticket <ticket>"),
            topic: Some("tickets"),
            example: Some("ticket show <ticket>"),
        };
        assert_eq!(
            crumbs.epilogue("frob").as_deref(),
            Some(
                "Next: frob check --ticket <ticket>\nLearn: frob tutorial tickets\nExample: frob ticket show <ticket>"
            )
        );
    }

    #[test]
    fn no_crumbs_means_no_epilogue() {
        assert_eq!(Crumbs::NONE.epilogue("frob"), None);
    }

    #[test]
    fn the_epilogue_follows_existing_after_help() {
        let crumbs = Crumbs {
            next: Some("next"),
            ..Crumbs::NONE
        };
        let cmd = with_epilogue(
            clap::Command::new("x").after_help("Coverage: all"),
            "p",
            &crumbs,
        );
        assert_eq!(
            cmd.get_after_help().map(ToString::to_string).as_deref(),
            Some("Coverage: all\n\nNext: p next")
        );
    }
}
