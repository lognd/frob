//! The Unity acquire/release pair table: the data behind `PAIR001`, so a new acquire is a table row.

/// How a release is tied to its acquire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tie {
    /// `target += handler` paired by a `-=` of the same target and handler.
    Event,
    /// Same receiver, same first argument (and same type arguments when both name them).
    Handler,
    /// Same receiver, any arguments.
    Receiver,
    /// The release names the handle the acquire returned.
    HandleArg,
}

/// How an acquire is recognised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// `target += handler`.
    Event,
    /// A call of one of `names`, on `receiver` when given.
    Method {
        /// The required receiver text (`Addressables`), or any receiver.
        receiver: Option<&'static str>,
        /// The acquiring method names, type arguments ignored.
        names: &'static [&'static str],
    },
}

/// One Unity acquire and the release that pairs it.
#[derive(Debug, Clone, Copy)]
pub struct Pair {
    /// Stable pair id, reported on every site.
    pub id: &'static str,
    /// The acquire.
    pub start: Start,
    /// Release method names, type arguments ignored (empty for events, which use `-=`).
    pub release: &'static [&'static str],
    /// Methods that release every acquire on the same receiver (`RemoveAllListeners`).
    pub clears: &'static [&'static str],
    /// How the release is tied to the acquire.
    pub tie: Tie,
    /// A type-name fragment the receiver's declared type must carry to be certain.
    pub type_hint: Option<&'static str>,
}

/// Methods in which an acquire is made.
pub(super) const SETUP_ROOTS: &[&str] = &["Awake", "OnEnable", "Start"];

/// Methods in which a release must be made.
pub(super) const TEARDOWN_ROOTS: &[&str] = &["OnDisable", "OnDestroy"];

/// Event names that are subscriptions even when declared in another file.
pub(super) const KNOWN_EVENTS: &[&str] = &[
    "performed",
    "started",
    "canceled",
    "sceneLoaded",
    "sceneUnloaded",
    "activeSceneChanged",
    "onClick",
    "onValueChanged",
    "onSubmit",
    "onEndEdit",
    "logMessageReceived",
    "applicationFocusChanged",
    "Completed",
];

/// Receiver-name fragments that make an untyped `Enable()` look like an input action.
pub(super) const ACTION_NAME_HINTS: &[&str] = &["action", "input", "control"];

/// The Unity acquire/release table (the Unity vocabulary of PAIR001).
pub const PAIRS: &[Pair] = &[
    Pair {
        id: "event-subscription",
        start: Start::Event,
        release: &[],
        clears: &[],
        tie: Tie::Event,
        type_hint: None,
    },
    Pair {
        id: "register-callback",
        start: Start::Method {
            receiver: None,
            names: &["RegisterCallback", "RegisterValueChangedCallback"],
        },
        release: &["UnregisterCallback", "UnregisterValueChangedCallback"],
        clears: &[],
        tie: Tie::Handler,
        type_hint: None,
    },
    Pair {
        id: "unity-event-listener",
        start: Start::Method {
            receiver: None,
            names: &["AddListener"],
        },
        release: &["RemoveListener"],
        clears: &["RemoveAllListeners"],
        tie: Tie::Handler,
        type_hint: None,
    },
    Pair {
        id: "input-action-enable",
        start: Start::Method {
            receiver: None,
            names: &["Enable"],
        },
        release: &["Disable"],
        clears: &[],
        tie: Tie::Receiver,
        type_hint: Some("InputAction"),
    },
    Pair {
        id: "addressables-handle",
        start: Start::Method {
            receiver: Some("Addressables"),
            names: &["LoadAssetAsync", "LoadAssetsAsync", "LoadSceneAsync"],
        },
        release: &["Release", "UnloadSceneAsync"],
        clears: &[],
        tie: Tie::HandleArg,
        type_hint: None,
    },
    Pair {
        id: "addressables-instance",
        start: Start::Method {
            receiver: Some("Addressables"),
            names: &["InstantiateAsync"],
        },
        release: &["ReleaseInstance", "Release"],
        clears: &[],
        tie: Tie::Receiver,
        type_hint: None,
    },
];
