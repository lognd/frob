//! The success `next_command` of frob verbs: what to run after `init`, a new ticket, a ticket list,
//! the board, `status`, `stats` and `refresh`, and the step an empty state names.
//!
//! Each command here is a real frob verb with flags it accepts (`next_steps` tests check them
//! against the registered CLI), so the `next:` line never points at nothing
//! (docs/design/shared/discoverability.md section 5 rule 3, slice DS7).
// frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6

use gob_diagnostics::RemedyCommand;

/// The command that creates a first ticket: what an empty ticket list, doable list or board names.
pub(crate) fn ticket_new() -> RemedyCommand {
    RemedyCommand::new("frob", "ticket new")
        .flag("title", "<title>")
        .flag("type", "task")
        .flag("acceptance", "<criterion>")
        .switch("standalone")
        .flag("reason", "<why>")
}

/// After `init`: run the gate once to see what the repository needs.
pub(crate) fn after_init() -> RemedyCommand {
    RemedyCommand::new("frob", "check")
}

/// After `ticket new`: start a ticket that is ready (`todo`, nothing blocking it), else list what is.
pub(crate) fn after_ticket_new(handle: &str, ready: bool) -> RemedyCommand {
    if ready {
        RemedyCommand::new("frob", "work").arg(handle)
    } else {
        RemedyCommand::new("frob", "ticket list").switch("doable")
    }
}

/// After `ticket list`: create a ticket when nothing matched, else show the `first` ticket listed;
/// a view with no rows to name (`--tree`, a page past the end) points at the doable list.
pub(crate) fn after_list(first: Option<&str>, empty: bool) -> RemedyCommand {
    match first {
        _ if empty => ticket_new(),
        Some(h) => RemedyCommand::new("frob", "ticket show").arg(h),
        None => RemedyCommand::new("frob", "ticket list").switch("doable"),
    }
}

/// After `ticket list --doable`: start the first doable ticket, or create one when none is doable.
pub(crate) fn after_doable(first: Option<&str>) -> RemedyCommand {
    first.map_or_else(ticket_new, |h| RemedyCommand::new("frob", "work").arg(h))
}

/// After `board show`: pick work from the doable list, or create a first ticket on an empty board.
pub(crate) fn after_board(empty: bool) -> RemedyCommand {
    if empty {
        ticket_new()
    } else {
        RemedyCommand::new("frob", "ticket list").switch("doable")
    }
}

/// After `status`: ask what to do next.
pub(crate) fn after_status() -> RemedyCommand {
    RemedyCommand::new("frob", "next")
}

/// After `stats`: plan the current or next open cycle, or open one when there is none to plan.
pub(crate) fn after_stats(plannable: bool) -> RemedyCommand {
    if plannable {
        RemedyCommand::new("frob", "cycle plan")
    } else {
        RemedyCommand::new("frob", "cycle new")
            .flag("start", "<date>")
            .flag("goal", "<goal>")
    }
}

/// After `refresh`: read the repository status the refresh updated.
pub(crate) fn after_refresh() -> RemedyCommand {
    RemedyCommand::new("frob", "status")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Assert `command` names a real frob verb path with flags that verb accepts.
    fn assert_real(command: &RemedyCommand) {
        assert_eq!(
            crate::cli().check_remedy(command),
            Ok(()),
            "{}",
            command.render()
        );
    }

    // frob:tests crates/frob/src/next_steps.rs::ticket_new
    #[test]
    fn the_empty_state_step_is_a_real_ticket_new() {
        assert_real(&ticket_new());
    }

    // frob:tests crates/frob/src/next_steps.rs::after_init
    #[test]
    fn init_is_followed_by_check() {
        assert_eq!(after_init().render(), "frob check");
    }

    // frob:tests crates/frob/src/next_steps.rs::after_ticket_new
    #[test]
    fn a_ready_new_ticket_is_worked_on() {
        assert_eq!(after_ticket_new("~AB", true).render(), "frob work ~AB");
    }

    // frob:tests crates/frob/src/next_steps.rs::after_ticket_new
    #[test]
    fn a_new_ticket_that_is_not_ready_points_at_doable() {
        assert_eq!(
            after_ticket_new("~AB", false).render(),
            "frob ticket list --doable"
        );
    }

    // frob:tests crates/frob/src/next_steps.rs::after_list
    #[test]
    fn a_list_names_its_first_ticket() {
        assert_eq!(
            after_list(Some("~AB"), false).render(),
            "frob ticket show ~AB"
        );
    }

    // frob:tests crates/frob/src/next_steps.rs::after_list
    #[test]
    fn an_empty_list_names_ticket_new() {
        assert_eq!(after_list(None, true).verb_path(), "ticket new");
    }

    // frob:tests crates/frob/src/next_steps.rs::after_list
    #[test]
    fn a_list_with_no_rows_to_name_points_at_doable() {
        assert_eq!(
            after_list(None, false).render(),
            "frob ticket list --doable"
        );
    }

    // frob:tests crates/frob/src/next_steps.rs::after_doable
    #[test]
    fn doable_names_work_on_its_first_ticket() {
        assert_eq!(after_doable(Some("~AB")).render(), "frob work ~AB");
    }

    // frob:tests crates/frob/src/next_steps.rs::after_doable
    #[test]
    fn an_empty_doable_names_ticket_new() {
        assert_eq!(after_doable(None).verb_path(), "ticket new");
    }

    // frob:tests crates/frob/src/next_steps.rs::after_board
    #[test]
    fn an_empty_board_names_ticket_new() {
        assert_eq!(after_board(true).verb_path(), "ticket new");
    }

    // frob:tests crates/frob/src/next_steps.rs::after_board
    #[test]
    fn a_full_board_names_doable() {
        assert_eq!(after_board(false).render(), "frob ticket list --doable");
    }

    // frob:tests crates/frob/src/next_steps.rs::after_status
    #[test]
    fn status_is_followed_by_next() {
        assert_eq!(after_status().render(), "frob next");
    }

    // frob:tests crates/frob/src/next_steps.rs::after_stats
    #[test]
    fn stats_without_a_cycle_names_a_real_cycle_new() {
        assert_real(&after_stats(false));
    }

    // frob:tests crates/frob/src/next_steps.rs::after_stats
    #[test]
    fn stats_with_cycles_names_cycle_plan() {
        assert_eq!(after_stats(true).render(), "frob cycle plan");
    }

    // frob:tests crates/frob/src/next_steps.rs::after_refresh
    #[test]
    fn refresh_is_followed_by_status() {
        assert_eq!(after_refresh().render(), "frob status");
    }
}
