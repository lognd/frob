//! `sql_call_args`: the call arguments a database driver detector reads, Java included (ticket
//! 01MA1314Z8KXX4PBHG5NJSE7JV). Only plain string literals and `+` of them fold.

// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV

use gob_symbols::{ArgValue, call_args, sql_call_args};

/// `(callee, first argument)` of every call in `src`.
fn firsts(lang: &str, src: &str) -> Vec<(String, Option<ArgValue>)> {
    sql_call_args(lang, src)
        .into_iter()
        .map(|c| (c.callee, c.args.into_iter().next().flatten()))
        .collect()
}

fn first_of(got: &[(String, Option<ArgValue>)], callee: &str) -> Option<ArgValue> {
    got.iter()
        .find(|(c, _)| c == callee)
        .unwrap_or_else(|| panic!("no call {callee}: {got:?}"))
        .1
        .clone()
}

// frob:tests crates/gob-symbols/src/call_args.rs::sql_call_args
#[test]
fn java_string_literals_fold_and_everything_else_does_not() {
    let src = "class A { void f(java.sql.Connection conn, String t) throws Exception {\n\
        conn.createStatement().executeQuery(\"SELECT 1\");\n\
        st.execute(\"DELETE FROM \" + \"t\");\n\
        st.execute(\"SELECT * FROM \" + t);\n\
        st.execute(q);\n\
        st.execute(\"a\\nb\");\n\
        conn.prepareStatement((\"SELECT 2\"));\n\
    } }\n";
    let got = firsts("java", src);
    assert_eq!(
        first_of(&got, "conn.createStatement().executeQuery"),
        Some(ArgValue::Str("SELECT 1".into()))
    );
    assert_eq!(
        first_of(&got, "conn.createStatement"),
        None,
        "the inner call has no argument"
    );
    let executes: Vec<_> = got.iter().filter(|(c, _)| c == "st.execute").collect();
    assert_eq!(executes.len(), 4, "{got:?}");
    assert_eq!(executes[0].1, Some(ArgValue::Str("DELETE FROM t".into())));
    assert_eq!(
        executes[1].1,
        Some(ArgValue::Prefix("SELECT * FROM ".into()))
    );
    assert_eq!(executes[2].1, None);
    assert_eq!(executes[3].1, None, "an escape sequence does not fold");
    assert_eq!(
        first_of(&got, "conn.prepareStatement"),
        Some(ArgValue::Str("SELECT 2".into()))
    );
}

// frob:tests crates/gob-symbols/src/call_args.rs::call_args
#[test]
fn plain_call_args_still_skip_java() {
    assert!(call_args("java", "class A { void f() { st.execute(\"x\"); } }").is_empty());
}

// frob:tests crates/gob-symbols/src/call_args.rs::sql_call_args
#[test]
fn go_reads_as_call_args_does() {
    let go = "package m\nfunc f() { db.QueryContext(ctx, \"SELECT 1\") }\n";
    assert_eq!(sql_call_args("go", go), call_args("go", go));
}

// frob:tests crates/gob-symbols/src/call_args.rs::sql_call_args
#[test]
fn typescript_reads_as_call_args_does() {
    let ts = "pool.query(`SELECT ${x}`); db.exec('DELETE FROM t');\n";
    assert_eq!(sql_call_args("typescript", ts), call_args("typescript", ts));
}
