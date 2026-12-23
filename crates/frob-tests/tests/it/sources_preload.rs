//! `Sources::preload` and `peek` return exactly what the serial `get` returns, whatever the order.
// frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1

use frob_tests::reach::Sources;

// frob:tests crates/frob-tests/src/reach.rs::Sources.preload
// frob:tests crates/frob-tests/src/reach.rs::Sources.peek
#[test]
fn preload_matches_serial_get() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut paths = Vec::new();
    for i in 0..150 {
        let name = format!("f{i:03}.rs");
        let body = if i % 2 == 0 {
            format!("fn a{i}() {{}}\n")
        } else {
            format!("fn a{i}() {{}}\r\nfn b() {{}}\r\n")
        };
        std::fs::write(dir.path().join(&name), body).expect("write");
        paths.push(name);
    }
    paths.push("missing.rs".to_owned());

    let mut serial = Sources::new(dir.path());
    let want: Vec<Option<String>> = paths
        .iter()
        .map(|p| serial.get(p).map(str::to_owned))
        .collect();

    let mut par = Sources::new(dir.path());
    // reversed and duplicated on purpose: order must not matter
    let order: Vec<&str> = paths
        .iter()
        .rev()
        .chain(paths.iter())
        .map(String::as_str)
        .collect();
    par.preload(order);
    let got: Vec<Option<String>> = paths
        .iter()
        .map(|p| par.peek(p).map(str::to_owned))
        .collect();
    assert_eq!(got, want);
    // get after preload agrees too
    let again: Vec<Option<String>> = paths
        .iter()
        .map(|p| par.get(p).map(str::to_owned))
        .collect();
    assert_eq!(again, want);
}
