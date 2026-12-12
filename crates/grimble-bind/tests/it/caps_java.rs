//! CAP001 for Java: the effects a Java file reaches through imports, static imports, fully
//! qualified names and typed or `var` locals are reported against the shared core-effects
//! vocabulary, resolved from the tree-sitter parse and never from spelled text.

// frob:ticket 01M9NB5AM1WQ7KAAWBXZQFJQ5Y
// frob:ticket 01M9NB59N9V28GDHEKZGHVQG3Y

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind_java(text: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("src/A.java"), text).unwrap();
    let model = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/**\";\n}\n";
    std::fs::write(dir.path().join("design/model.grmb"), model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let files = ModelFiles::new().with_file("design/model.grmb", model.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &files,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// The anchors of the CAP001 findings of a Java class whose method body is `body`.
fn atoms(imports: &str, body: &str) -> Vec<String> {
    let src = format!(
        "{imports}\nclass A {{\n  void f(String c) throws Exception {{\n    {body}\n  }}\n}}\n"
    );
    let mut v: Vec<String> = bind_java(&src)
        .findings
        .iter()
        .filter(|f| f.rule == "CAP001")
        .map(|f| f.anchor.trim_start_matches("cap/node/a/").to_owned())
        .collect();
    v.sort();
    v.dedup();
    v
}

fn assert_atom(imports: &str, body: &str, atom: &str) {
    let found = atoms(imports, body);
    assert!(found.iter().any(|a| a == atom), "{body}: {found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_nio_files_read_through_an_import_is_an_fs_read() {
    assert_atom(
        "import java.nio.file.Files; import java.nio.file.Path;",
        "Files.readAllBytes(Path.of(c));",
        "fs.read",
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_fully_qualified_files_delete_is_an_fs_write() {
    assert_atom(
        "",
        "java.nio.file.Files.delete(java.nio.file.Path.of(c));",
        "fs.write",
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_wildcard_import_resolves_a_file_stream() {
    assert_atom("import java.io.*;", "new FileInputStream(c);", "fs.read");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_process_builder_start_is_a_process_spawn() {
    assert_atom("", "new ProcessBuilder(c).start();", "process.spawn");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_var_alias_of_the_runtime_still_spawns() {
    assert_atom(
        "",
        "var rt = Runtime.getRuntime(); rt.exec(c);",
        "process.spawn",
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_socket_connects_and_a_server_socket_listens() {
    assert_atom(
        "import java.net.Socket;",
        "new Socket(c, 80);",
        "net.connect",
    );
    assert_atom(
        "import java.net.ServerSocket;",
        "new ServerSocket(80);",
        "net.listen",
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_static_import_of_getenv_reads_the_environment() {
    assert_atom(
        "import static java.lang.System.getenv;",
        "getenv(c);",
        "env.read",
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn system_load_library_is_an_ffi_use() {
    assert_atom("", "System.loadLibrary(c);", "ffi");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_script_engine_eval_is_code_evaluation() {
    assert_atom(
        "import javax.script.ScriptEngine;",
        "new Object() { void g(ScriptEngine e) throws Exception { e.eval(c); } };",
        "code.eval/receiver", // a spelled eval is never certain (resolved_only), so it is a May use
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn the_panama_linker_is_an_ffi_use() {
    assert_atom(
        "import java.lang.foreign.Linker;",
        "Linker.nativeLinker();",
        "ffi",
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn system_exit_is_an_exit() {
    assert_atom("", "System.exit(1);", "exit");
}

// frob:ticket 01M9P4T5DVK86TGHDZY61YE5SR
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn jndi_lookup_is_a_net_connect() {
    assert_atom(
        "import javax.naming.InitialContext;",
        "new InitialContext().lookup(c);",
        "net.connect",
    );
}

// frob:ticket 01M9P4T5DVK86TGHDZY61YE5SR
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn socket_channel_open_and_driver_manager_are_net_connects() {
    assert_atom(
        "import java.nio.channels.SocketChannel;",
        "SocketChannel.open();",
        "net.connect",
    );
    assert_atom(
        "import java.sql.DriverManager;",
        "DriverManager.getConnection(c);",
        "net.connect",
    );
}

// frob:ticket 01M9P4T5DVK86TGHDZY61YE5SR
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn uri_to_url_open_connection_is_a_net_connect() {
    assert_atom(
        "import java.net.URI;",
        "URI.create(c).toURL().openConnection();",
        "net.connect",
    );
}

// frob:ticket 01M9P4T5DVK86TGHDZY61YE5SR
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn zip_file_desktop_open_and_deserialization_are_attributed() {
    assert_atom(
        "import java.util.zip.ZipFile;",
        "new ZipFile(c);",
        "fs.read",
    );
    assert_atom(
        "import java.awt.Desktop; import java.io.File;",
        "Desktop.getDesktop().open(new File(c));",
        "process.spawn",
    );
    assert_atom(
        "import java.io.ObjectInputStream;",
        "ObjectInputStream in = new ObjectInputStream(null); in.readObject();",
        "code.eval/receiver", // a spelled eval is never certain, so it is a May use
    );
}

// frob:ticket 01M9P4T5DVK86TGHDZY61YE5SR
// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_local_driver_manager_reaches_nothing() {
    let found = atoms(
        "class DriverManager { static void getConnection(String s) {} }",
        "DriverManager.getConnection(c);",
    );
    assert!(found.is_empty(), "{found:?}");
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_local_type_named_files_reaches_nothing() {
    let found = atoms(
        "class Files { static void delete(String s) {} }",
        "Files.delete(c);",
    );
    assert!(found.is_empty(), "{found:?}");
}
