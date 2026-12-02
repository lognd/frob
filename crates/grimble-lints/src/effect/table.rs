//! The effect-hook acquire/cleanup pair table: the data behind `PAIR001`, so a new acquire is a table row.

/// How the release is tied to its acquire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tie {
    /// A release call whose argument names the handle the acquire returned (`clearInterval(id)`).
    HandleArg,
    /// `removeEventListener` on the same target with the same type and handler, or an abort.
    Listener,
    /// An abort of the controller whose signal was passed, or a flag set in the cleanup.
    Request,
    /// The returned handle called, or a release method on the handle or the same receiver.
    Handle,
}

/// How an effect-started acquire is recognised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// A call whose callee text is exactly this (`setInterval`).
    Call(&'static str),
    /// A method call of this name (`addEventListener`).
    Method(&'static str),
    /// `new Ctor(..)` (`IntersectionObserver`).
    New(&'static str),
}

/// One effect-started acquire and the release that pairs it.
#[derive(Debug, Clone, Copy)]
pub struct Pair {
    /// Stable pair id, reported on every site.
    pub id: &'static str,
    /// The acquire.
    pub start: Start,
    /// Release callee texts (`HandleArg`) or method names (the other ties).
    pub release: &'static [&'static str],
    /// How the release is tied to the acquire.
    pub tie: Tie,
}

/// Hooks whose first argument is an effect callback.
pub(super) const EFFECT_HOOKS: &[&str] = &["useEffect", "useLayoutEffect", "useInsertionEffect"];

/// The effect-started acquire/release table (the React vocabulary of PAIR001).
pub const PAIRS: &[Pair] = &[
    Pair {
        id: "set-interval",
        start: Start::Call("setInterval"),
        release: &["clearInterval"],
        tie: Tie::HandleArg,
    },
    Pair {
        id: "set-timeout",
        start: Start::Call("setTimeout"),
        release: &["clearTimeout"],
        tie: Tie::HandleArg,
    },
    Pair {
        id: "animation-frame",
        start: Start::Call("requestAnimationFrame"),
        release: &["cancelAnimationFrame"],
        tie: Tie::HandleArg,
    },
    Pair {
        id: "add-event-listener",
        start: Start::Method("addEventListener"),
        release: &["removeEventListener"],
        tie: Tie::Listener,
    },
    Pair {
        id: "fetch",
        start: Start::Call("fetch"),
        release: &["abort"],
        tie: Tie::Request,
    },
    Pair {
        id: "subscribe",
        start: Start::Method("subscribe"),
        release: &["unsubscribe"],
        tie: Tie::Handle,
    },
    Pair {
        id: "add-listener",
        start: Start::Method("addListener"),
        release: &["removeListener"],
        tie: Tie::Handle,
    },
    Pair {
        id: "intersection-observer",
        start: Start::New("IntersectionObserver"),
        release: &["disconnect", "unobserve"],
        tie: Tie::Handle,
    },
    Pair {
        id: "resize-observer",
        start: Start::New("ResizeObserver"),
        release: &["disconnect", "unobserve"],
        tie: Tie::Handle,
    },
    Pair {
        id: "mutation-observer",
        start: Start::New("MutationObserver"),
        release: &["disconnect"],
        tie: Tie::Handle,
    },
    Pair {
        id: "web-socket",
        start: Start::New("WebSocket"),
        release: &["close"],
        tie: Tie::Handle,
    },
    Pair {
        id: "event-source",
        start: Start::New("EventSource"),
        release: &["close"],
        tie: Tie::Handle,
    },
];
