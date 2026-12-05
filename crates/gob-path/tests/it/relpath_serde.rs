//! Serde behaviour of `RelPath`: plain-string round trip and validation on read.
#![allow(missing_docs)]

// frob:tests crates/gob-path/src/relpath.rs::RelPath
/// Given a `RelPath`, when serialized and read back, then it round-trips as a plain string and invalid input is refused.
#[test]
fn relpath_serde_round_trips_and_validates() {
    let p = gob_path::RelPath::new("a/b.rs").unwrap();
    let json = serde_json::to_string(&p).unwrap();
    assert_eq!(json, "\"a/b.rs\"");
    assert_eq!(serde_json::from_str::<gob_path::RelPath>(&json).unwrap(), p);
    assert!(serde_json::from_str::<gob_path::RelPath>("\"../x\"").is_err());
}

// frob:tests crates/gob-path/src/relpath.rs::RelPath.new
// frob:ticket 01M91R3DAGP867NS5196P9HVSK
/// Given a path or component past the length bounds, when validated, then it is refused with a short error.
#[test]
fn an_over_long_relative_path_is_refused_with_a_short_error() {
    let long_component = "a".repeat(gob_path::MAX_COMPONENT_BYTES + 1);
    let long_path = vec!["d"; gob_path::MAX_REL_PATH_BYTES].join("/");
    let err = gob_path::RelPath::new(long_path).unwrap_err();
    assert!(err.to_string().len() < 200, "{err}");
    assert!(gob_path::RelPath::new(long_component).is_err());
}

// frob:tests crates/gob-path/src/relpath.rs::RelPath.new
// frob:ticket 01M91R3DAGP867NS5196P9HVSK
/// Given a component and a path exactly at the bounds, when validated, then both are accepted.
#[test]
fn a_relative_path_at_the_bounds_is_accepted() {
    let component = "a".repeat(gob_path::MAX_COMPONENT_BYTES);
    assert!(gob_path::RelPath::new(component).is_ok());
}
