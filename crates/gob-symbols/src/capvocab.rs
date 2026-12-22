//! Capability vocabularies for the TypeScript family (TypeScript, JavaScript, Node, Deno, Bun) and
//! C#: the resolved callee paths that spawn a process, touch the filesystem or network, read the
//! environment or evaluate code (ticket PKW7X2J).
//!
//! Names are the symbolic paths `lookups` resolves through each language's import system, so
//! `import * as cp from "node:child_process"; cp.exec(x)` and `using P = System.Diagnostics.Process;
//! P.Start(x)` both spell `child_process.exec` and `System.Diagnostics.Process.Start`. A `node:`
//! prefix is stripped before matching. Scope: grimble-bind matches these against resolved paths
//! only, never against spelled text, so a local `fs` object names nothing.

// frob:ticket 01M642307T98S89GQ4APKW7X2J
// frob:ticket 01M64230AR8DHJZY9QQS3EC85S
// frob:ticket 01M6422ZVVSTEKVMY0PR269X33
// frob:ticket 01M973TCJ90FQDPJHT1WTY5YN7
// frob:ticket 01M9NKG8EFHYTEVAK5M762WHX2
// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
// frob:ticket 01MAF11STKN75KN4XPHYJDQTYD

use gob_ir::VocabEntry;

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "process.spawn", names: &[
        "child_process.exec", "child_process.execSync", "child_process.execFile",
        "child_process.execFileSync", "child_process.spawn", "child_process.spawnSync",
        "child_process.fork", "Deno.run", "Deno.Command", "Bun.spawn", "Bun.spawnSync",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "fs.read", names: &[
        "fs.readFile", "fs.promises.readFile", "fs/promises.readFile", "fs.readFileSync",
        "fs.promises.readFileSync", "fs/promises.readFileSync", "fs.readdir",
        "fs.promises.readdir", "fs/promises.readdir", "fs.readdirSync",
        "fs.promises.readdirSync", "fs/promises.readdirSync", "fs.readlink",
        "fs.promises.readlink", "fs/promises.readlink", "fs.readlinkSync",
        "fs.promises.readlinkSync", "fs/promises.readlinkSync", "fs.stat", "fs.promises.stat",
        "fs/promises.stat", "fs.statSync", "fs.promises.statSync", "fs/promises.statSync",
        "fs.lstat", "fs.promises.lstat", "fs/promises.lstat", "fs.lstatSync",
        "fs.promises.lstatSync", "fs/promises.lstatSync", "fs.access", "fs.promises.access",
        "fs/promises.access", "fs.accessSync", "fs.promises.accessSync",
        "fs/promises.accessSync", "fs.exists", "fs.promises.exists", "fs/promises.exists",
        "fs.existsSync", "fs.promises.existsSync", "fs/promises.existsSync", "fs.open",
        "fs.promises.open", "fs/promises.open", "fs.openSync", "fs.promises.openSync",
        "fs/promises.openSync", "fs.opendir", "fs.promises.opendir", "fs/promises.opendir",
        "fs.opendirSync", "fs.promises.opendirSync", "fs/promises.opendirSync",
        "fs.createReadStream", "fs.promises.createReadStream", "fs/promises.createReadStream",
        "fs.realpath", "fs.promises.realpath", "fs/promises.realpath", "fs.realpathSync",
        "fs.promises.realpathSync", "fs/promises.realpathSync", "fs.readv", "fs.promises.readv",
        "fs/promises.readv", "fs.readvSync", "fs.promises.readvSync", "fs/promises.readvSync",
        "fs.watch", "fs.promises.watch", "fs/promises.watch", "fs.watchFile",
        "fs.promises.watchFile", "fs/promises.watchFile", "fs.glob", "fs.promises.glob",
        "fs/promises.glob", "fs.globSync", "fs.promises.globSync", "fs/promises.globSync",
        "Deno.readTextFile", "Deno.readFile", "Deno.readDir", "Deno.stat", "Deno.lstat",
        "Deno.open", "Deno.readLink", "Deno.realPath", "Bun.file",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "fs.write", names: &[
        "fs.writeFile", "fs.promises.writeFile", "fs/promises.writeFile", "fs.writeFileSync",
        "fs.promises.writeFileSync", "fs/promises.writeFileSync", "fs.appendFile",
        "fs.promises.appendFile", "fs/promises.appendFile", "fs.appendFileSync",
        "fs.promises.appendFileSync", "fs/promises.appendFileSync", "fs.mkdir",
        "fs.promises.mkdir", "fs/promises.mkdir", "fs.mkdirSync", "fs.promises.mkdirSync",
        "fs/promises.mkdirSync", "fs.mkdtemp", "fs.promises.mkdtemp", "fs/promises.mkdtemp",
        "fs.mkdtempSync", "fs.promises.mkdtempSync", "fs/promises.mkdtempSync", "fs.rm",
        "fs.promises.rm", "fs/promises.rm", "fs.rmSync", "fs.promises.rmSync",
        "fs/promises.rmSync", "fs.rmdir", "fs.promises.rmdir", "fs/promises.rmdir",
        "fs.rmdirSync", "fs.promises.rmdirSync", "fs/promises.rmdirSync", "fs.unlink",
        "fs.promises.unlink", "fs/promises.unlink", "fs.unlinkSync", "fs.promises.unlinkSync",
        "fs/promises.unlinkSync", "fs.rename", "fs.promises.rename", "fs/promises.rename",
        "fs.renameSync", "fs.promises.renameSync", "fs/promises.renameSync", "fs.copyFile",
        "fs.promises.copyFile", "fs/promises.copyFile", "fs.copyFileSync",
        "fs.promises.copyFileSync", "fs/promises.copyFileSync", "fs.cp", "fs.promises.cp",
        "fs/promises.cp", "fs.cpSync", "fs.promises.cpSync", "fs/promises.cpSync", "fs.chmod",
        "fs.promises.chmod", "fs/promises.chmod", "fs.chmodSync", "fs.promises.chmodSync",
        "fs/promises.chmodSync", "fs.chown", "fs.promises.chown", "fs/promises.chown",
        "fs.chownSync", "fs.promises.chownSync", "fs/promises.chownSync", "fs.truncate",
        "fs.promises.truncate", "fs/promises.truncate", "fs.truncateSync",
        "fs.promises.truncateSync", "fs/promises.truncateSync", "fs.symlink",
        "fs.promises.symlink", "fs/promises.symlink", "fs.symlinkSync",
        "fs.promises.symlinkSync", "fs/promises.symlinkSync", "fs.link", "fs.promises.link",
        "fs/promises.link", "fs.linkSync", "fs.promises.linkSync", "fs/promises.linkSync",
        "fs.utimes", "fs.promises.utimes", "fs/promises.utimes", "fs.utimesSync",
        "fs.promises.utimesSync", "fs/promises.utimesSync", "fs.open", "fs.promises.open",
        "fs/promises.open", "fs.openSync", "fs.promises.openSync", "fs/promises.openSync",
        "fs.createWriteStream", "fs.promises.createWriteStream",
        "fs/promises.createWriteStream", "fs.write", "fs.promises.write", "fs/promises.write",
        "fs.writeSync", "fs.promises.writeSync", "fs/promises.writeSync", "Deno.writeTextFile",
        "Deno.writeFile", "Deno.mkdir", "Deno.remove", "Deno.rename", "Deno.copyFile",
        "Deno.makeTempFile", "Deno.makeTempDir", "Deno.open", "Deno.create", "Bun.write",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "net.connect", names: &[
        "http.request", "http.get", "https.request", "https.get", "http2.connect",
        "net.connect", "net.createConnection", "net.Socket", "tls.connect",
        "dgram.createSocket", "dns.lookup", "dns.resolve", "dns.promises.lookup",
        "dns.promises.resolve", "fetch", "XMLHttpRequest", "WebSocket", "EventSource", "axios",
        "axios.get", "axios.post", "axios.put", "axios.delete", "axios.patch", "axios.request",
        "axios.head", "node-fetch", "got", "got.get", "got.post", "got.put", "got.delete",
        "got.patch", "got.head", "undici.fetch", "undici.request", "Deno.connect",
        "Deno.connectTls", "navigator.sendBeacon", "window.navigator.sendBeacon",
        "globalThis.navigator.sendBeacon", "self.navigator.sendBeacon",
    ] }
}

// frob:ticket 01M9P4T4E34GNJCHY345WVGGZ7
inventory::submit! {
    VocabEntry { lang: "typescript", kind: "net.connect", names: &[
        "location.assign", "location.replace", "document.location.assign",
        "document.location.replace", "RTCPeerConnection",
        "window.open", "globalThis.open", "self.open",
        "window.location.assign", "window.location.replace",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "net.listen", names: &[
        "http.createServer", "https.createServer", "http2.createServer",
        "http2.createSecureServer", "net.createServer", "net.Server", "tls.createServer",
        "dgram.Socket", "Deno.listen", "Deno.listenTls", "Deno.serve", "Bun.serve", "express.listen", "express.Express.listen", "express.Application.listen",
        "Bun.listen",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "clock", names: &[
        "Date.now", "performance.now", "performance.timeOrigin",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "process.env", names: &[
        "process.env", "process.loadEnvFile", "Deno.env.get", "Deno.env.set",
        "Deno.env.toObject", "Deno.env.has", "Deno.env.delete", "Bun.env",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "code.eval", names: &[
        "eval", "Function", "vm.runInThisContext", "vm.runInNewContext", "vm.runInContext",
        "vm.Script", "vm.compileFunction",
    ] }
}

// frob:ticket 01MAF11STKN75KN4XPHYJDQTYD
// Standard streams: `process.stdin` and friends, the console writers and Deno's stream handles. `readline.createInterface`
// over `process.stdin` is read through that `process.stdin` reference; `fs.readSync(0)` and `fs.writeSync(1 | 2)` are
// spelled as these paths by `lookups` when the descriptor is a literal.
inventory::submit! {
    VocabEntry { lang: "typescript", kind: "stdio.read", names: &[
        "process.stdin", "process.stdin.*", "Deno.stdin", "Deno.stdin.*", "Bun.stdin", "Bun.stdin.*",
        "process.openStdin",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "stdio.write", names: &[
        "process.stdout", "process.stdout.*", "process.stderr", "process.stderr.*",
        "Deno.stdout", "Deno.stdout.*", "Deno.stderr", "Deno.stderr.*",
        "console.log", "console.error", "console.warn", "console.info", "console.debug",
        "console.trace", "console.table", "console.dir", "console.dirxml", "console.assert",
        "console.group", "console.groupCollapsed", "console.groupEnd", "console.count",
        "console.countReset", "console.time", "console.timeEnd", "console.timeLog",
    ] }
}

// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
// Concurrent activity: a worker thread (Node `worker_threads`, the Web/Deno `Worker`).
inventory::submit! {
    VocabEntry { lang: "typescript", kind: "thread", names: &[
        "worker_threads.Worker", "Worker", "SharedWorker", "window.Worker", "globalThis.Worker",
        "self.Worker",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "process.spawn", names: &[
        "System.Diagnostics.Process.Start", "System.Diagnostics.Process",
        "System.Diagnostics.ProcessStartInfo",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "fs.read", names: &[
        "System.IO.File.ReadAllText", "System.IO.File.ReadAllBytes",
        "System.IO.File.ReadAllLines", "System.IO.File.ReadLines",
        "System.IO.File.ReadAllTextAsync", "System.IO.File.ReadAllBytesAsync",
        "System.IO.File.ReadAllLinesAsync", "System.IO.File.OpenRead",
        "System.IO.File.OpenText", "System.IO.File.Open", "System.IO.File.Exists",
        "System.IO.File.GetAttributes", "System.IO.File.GetLastWriteTime",
        "System.IO.Directory.GetFiles", "System.IO.Directory.GetDirectories",
        "System.IO.Directory.GetFileSystemEntries", "System.IO.Directory.EnumerateFiles",
        "System.IO.Directory.EnumerateDirectories",
        "System.IO.Directory.EnumerateFileSystemEntries", "System.IO.Directory.Exists",
        "System.IO.FileStream", "System.IO.StreamReader", "System.IO.FileInfo",
        "System.IO.DirectoryInfo",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "fs.write", names: &[
        "System.IO.File.WriteAllText", "System.IO.File.WriteAllBytes",
        "System.IO.File.WriteAllLines", "System.IO.File.WriteAllTextAsync",
        "System.IO.File.WriteAllBytesAsync", "System.IO.File.WriteAllLinesAsync",
        "System.IO.File.AppendAllText", "System.IO.File.AppendAllLines",
        "System.IO.File.AppendAllTextAsync", "System.IO.File.AppendText",
        "System.IO.File.Create", "System.IO.File.CreateText", "System.IO.File.Open",
        "System.IO.File.OpenWrite", "System.IO.File.Delete", "System.IO.File.Copy",
        "System.IO.File.Move", "System.IO.File.Replace", "System.IO.File.SetAttributes",
        "System.IO.Directory.CreateDirectory", "System.IO.Directory.Delete",
        "System.IO.Directory.Move", "System.IO.FileStream", "System.IO.StreamWriter",
        "System.IO.FileInfo", "System.IO.DirectoryInfo", "System.IO.Path.GetTempFileName",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "net.connect", names: &[
        "System.Net.Http.HttpClient", "System.Net.WebClient", "System.Net.WebRequest.Create",
        "System.Net.WebRequest.CreateHttp", "System.Net.HttpWebRequest",
        "System.Net.Sockets.TcpClient", "System.Net.Sockets.UdpClient",
        "System.Net.Sockets.Socket", "System.Net.WebSockets.ClientWebSocket",
        "System.Net.Dns.GetHostEntry", "System.Net.Dns.GetHostAddresses",
        "System.Net.Dns.GetHostEntryAsync", "System.Net.Dns.GetHostAddressesAsync",
        "System.Net.Mail.SmtpClient", "System.Net.Http.HttpClient.GetAsync",
        "System.Net.Http.HttpClient.GetStringAsync",
        "System.Net.Http.HttpClient.GetByteArrayAsync",
        "System.Net.Http.HttpClient.GetStreamAsync", "System.Net.Http.HttpClient.PostAsync",
        "System.Net.Http.HttpClient.PutAsync", "System.Net.Http.HttpClient.DeleteAsync",
        "System.Net.Http.HttpClient.PatchAsync", "System.Net.Http.HttpClient.SendAsync",
        "System.Net.Http.HttpClient.Send", "System.Net.WebClient.DownloadString",
        "System.Net.WebClient.DownloadStringAsync", "System.Net.WebClient.DownloadData",
        "System.Net.WebClient.DownloadFile", "System.Net.WebClient.DownloadFileAsync",
        "System.Net.WebClient.UploadString", "System.Net.WebClient.UploadData",
        "System.Net.WebClient.UploadFile", "System.Net.WebClient.OpenRead",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "net.listen", names: &[
        "System.Net.Sockets.TcpListener", "System.Net.Sockets.Socket",
        "System.Net.HttpListener",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "process.env", names: &[
        "System.Environment.GetEnvironmentVariable",
        "System.Environment.GetEnvironmentVariables",
        "System.Environment.SetEnvironmentVariable",
        "System.Environment.ExpandEnvironmentVariables",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "code.eval", names: &[
        "System.Reflection.Assembly.Load", "System.Reflection.Assembly.LoadFrom",
        "System.Reflection.Assembly.LoadFile",
        "Microsoft.CodeAnalysis.CSharp.Scripting.CSharpScript.EvaluateAsync",
        "Microsoft.CodeAnalysis.CSharp.Scripting.CSharpScript.RunAsync",
        "Microsoft.CodeAnalysis.CSharp.Scripting.CSharpScript.Create",
        "System.CodeDom.Compiler.CodeDomProvider.CompileAssemblyFromSource",
    ] }
}

// WebClient and web-socket members, archive extraction and runtime compilation or assembly loading
// (ticket 01M9P4T5X2T7QV50N9HGF0PADE).
inventory::submit! {
    VocabEntry { lang: "csharp", kind: "net.connect", names: &[
        "System.Net.WebClient.*", "System.Net.WebSockets.ClientWebSocket.*",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "fs.write", names: &[
        "System.IO.Compression.ZipFile.ExtractToDirectory",
        "System.IO.Compression.ZipFile.CreateFromDirectory",
        "System.IO.Compression.ZipFileExtensions.ExtractToDirectory",
        "System.IO.Compression.ZipFileExtensions.ExtractToFile",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "fs.read", names: &[
        "System.IO.Compression.ZipFile.OpenRead", "System.IO.Compression.ZipFile.Open",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "csharp", kind: "code.eval", names: &[
        "System.AppDomain.Load", "System.AppDomain.CurrentDomain.Load",
        "System.AppDomain.ExecuteAssembly", "System.AppDomain.CurrentDomain.ExecuteAssembly",
        "System.Reflection.Assembly.UnsafeLoadFrom",
        "System.Runtime.Loader.AssemblyLoadContext.LoadFromAssemblyPath",
        "System.Runtime.Loader.AssemblyLoadContext.LoadFromStream",
        "System.CodeDom.Compiler.CodeDomProvider.CompileAssemblyFromFile",
        "System.CodeDom.Compiler.CodeDomProvider.CompileAssemblyFromDom",
        "Microsoft.CSharp.CSharpCodeProvider.*",
        "Microsoft.CodeAnalysis.CSharp.Scripting.CSharpScript.*",
    ] }
}

// Native interop and dynamic loading, ticket S3EC85S. A trailing `.*` names every member.
inventory::submit! {
    VocabEntry { lang: "csharp", kind: "ffi", names: &[
        "System.Runtime.InteropServices.DllImport",
        "System.Runtime.InteropServices.DllImportAttribute",
        "System.Runtime.InteropServices.LibraryImport",
        "System.Runtime.InteropServices.LibraryImportAttribute",
        "System.Runtime.InteropServices.NativeLibrary.*",
        "System.Runtime.InteropServices.Marshal.GetDelegateForFunctionPointer",
        "System.Runtime.InteropServices.Marshal.GetFunctionPointerForDelegate",
        "System.Runtime.InteropServices.Marshal.PrelinkAll",
        "System.Runtime.InteropServices.Marshal.Prelink",
    ] }
}

// Java, ticket 01M64VBRFWT0EKCG800ANRZDTE. Names are fully qualified; a trailing `.*` names every member.
inventory::submit! {
    VocabEntry { lang: "java", kind: "process.spawn", names: &[
        "java.lang.ProcessBuilder", "java.lang.ProcessBuilder.start",
        "java.lang.Runtime.exec", "java.lang.Runtime.getRuntime.exec",
        // reflection starts from the class literal (ticket 01M68B54QSJ9VSZ6S1SZYJNFX1)
        "java.lang.Runtime.class", "java.lang.ProcessBuilder.class",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "java", kind: "fs.read", names: &[
        "java.io.FileInputStream", "java.io.FileReader", "java.io.RandomAccessFile",
        "java.io.File.list", "java.io.File.listFiles", "java.io.File.exists",
        "java.io.File.length", "java.io.File.isFile", "java.io.File.isDirectory",
        "java.nio.file.Files.readAllBytes", "java.nio.file.Files.readString",
        "java.nio.file.Files.readAllLines", "java.nio.file.Files.lines",
        "java.nio.file.Files.newInputStream", "java.nio.file.Files.newBufferedReader",
        "java.nio.file.Files.list", "java.nio.file.Files.walk", "java.nio.file.Files.find",
        "java.nio.file.Files.exists", "java.nio.file.Files.size",
        "java.nio.file.Files.newDirectoryStream",
        // metadata, attribute and channel reads (ticket 01M9NB5AM1WQ7KAAWBXZQFJQ5Y)
        "java.nio.file.Files.newByteChannel", "java.nio.file.Files.readAttributes",
        "java.nio.file.Files.isDirectory", "java.nio.file.Files.isRegularFile",
        "java.nio.file.Files.isReadable", "java.nio.file.Files.notExists",
        "java.nio.file.Files.getLastModifiedTime", "java.nio.file.Files.readSymbolicLink",
        "java.nio.file.Files.walkFileTree", "java.nio.file.Files.isSameFile",
        "java.nio.channels.FileChannel.open", "java.io.File.canRead", "java.io.File.lastModified",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "java", kind: "fs.write", names: &[
        "java.io.FileOutputStream", "java.io.FileWriter", "java.io.File.delete",
        "java.io.File.createNewFile", "java.io.File.mkdir", "java.io.File.mkdirs",
        "java.io.File.renameTo", "java.io.File.createTempFile",
        "java.nio.file.Files.write", "java.nio.file.Files.writeString",
        "java.nio.file.Files.newOutputStream", "java.nio.file.Files.newBufferedWriter",
        "java.nio.file.Files.delete", "java.nio.file.Files.deleteIfExists",
        "java.nio.file.Files.copy", "java.nio.file.Files.move",
        "java.nio.file.Files.createFile", "java.nio.file.Files.createDirectory",
        "java.nio.file.Files.createDirectories", "java.nio.file.Files.createTempFile",
        "java.nio.file.Files.createTempDirectory", "java.nio.file.Files.createSymbolicLink",
        // links, attributes and channel writes (ticket 01M9NB5AM1WQ7KAAWBXZQFJQ5Y)
        "java.nio.file.Files.createLink", "java.nio.file.Files.setAttribute",
        "java.nio.file.Files.setLastModifiedTime", "java.nio.file.Files.setPosixFilePermissions",
        "java.nio.file.Files.setOwner", "java.nio.channels.FileChannel.open",
        "java.io.File.setReadable", "java.io.File.setWritable", "java.io.File.setExecutable",
        "java.io.File.setLastModified", "java.io.File.deleteOnExit",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "java", kind: "net.connect", names: &[
        "java.net.Socket", "java.net.URL.openConnection", "java.net.URL.openStream",
        "java.net.HttpURLConnection", "java.net.URLConnection",
        "java.net.http.HttpClient", "java.net.http.HttpClient.newHttpClient",
        "java.net.http.HttpClient.newBuilder", "java.net.http.HttpClient.send",
        "java.net.http.HttpClient.sendAsync", "java.net.InetAddress.getByName",
        "java.net.InetAddress.getAllByName", "java.nio.channels.SocketChannel",
        // async and datagram channels, URL content and web sockets (ticket 01M9NB5AM1WQ7KAAWBXZQFJQ5Y)
        "java.nio.channels.AsynchronousSocketChannel", "java.nio.channels.DatagramChannel",
        "java.net.URL.getContent", "java.net.http.HttpClient.newWebSocketBuilder",
        "javax.net.SocketFactory.createSocket", "javax.net.ssl.SSLSocketFactory.createSocket",
        // JNDI lookups, channel `open` factories, JDBC connections and `URI.toURL()` connections
        // (ticket 01M9P4T5DVK86TGHDZY61YE5SR)
        "javax.naming.InitialContext.lookup", "javax.naming.Context.lookup",
        "javax.naming.directory.InitialDirContext.lookup",
        "java.nio.channels.SocketChannel.open", "java.nio.channels.AsynchronousSocketChannel.open",
        "java.nio.channels.DatagramChannel.open",
        "java.sql.DriverManager.getConnection", "javax.sql.DataSource.getConnection",
        "java.net.URI.toURL.openConnection", "java.net.URI.toURL.openStream",
        "java.net.URI.toURL.getContent", "java.net.URI.create.toURL.openConnection",
        "java.net.URI.create.toURL.openStream", "java.net.URI.create.toURL.getContent",
    ] }
}

// Archive reads, open-with-desktop launches and object deserialization
// (ticket 01M9P4T5DVK86TGHDZY61YE5SR).
inventory::submit! {
    VocabEntry { lang: "java", kind: "fs.read", names: &[
        "java.util.zip.ZipFile", "java.util.jar.JarFile", "java.util.zip.ZipFile.getInputStream",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "java", kind: "process.spawn", names: &[
        "java.awt.Desktop.open", "java.awt.Desktop.browse", "java.awt.Desktop.edit",
        "java.awt.Desktop.print", "java.awt.Desktop.mail",
        "java.awt.Desktop.getDesktop.open", "java.awt.Desktop.getDesktop.browse",
        "java.awt.Desktop.getDesktop.edit", "java.awt.Desktop.getDesktop.print",
        "java.awt.Desktop.getDesktop.mail",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "java", kind: "code.eval", names: &[
        "java.io.ObjectInputStream.readObject", "java.io.ObjectInputStream.readUnshared",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "java", kind: "net.listen", names: &[
        "java.net.ServerSocket", "java.net.DatagramSocket",
        "java.nio.channels.ServerSocketChannel", "java.net.MulticastSocket",
        "java.nio.channels.AsynchronousServerSocketChannel", "java.nio.channels.DatagramChannel",
        "javax.net.ServerSocketFactory.createServerSocket",
        "javax.net.ssl.SSLServerSocketFactory.createServerSocket",
    ] }
}

// Process exit (ticket 01M9NB5AM1WQ7KAAWBXZQFJQ5Y).
inventory::submit! {
    VocabEntry { lang: "java", kind: "exit", names: &[
        "java.lang.System.exit", "java.lang.Runtime.exit", "java.lang.Runtime.halt",
        "java.lang.Runtime.getRuntime.exit", "java.lang.Runtime.getRuntime.halt",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "java", kind: "process.env", names: &[
        "java.lang.System.getenv", "java.lang.System.getProperty",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "java", kind: "ffi", names: &[
        "java.lang.System.load", "java.lang.System.loadLibrary",
        "java.lang.Runtime.load", "java.lang.Runtime.loadLibrary",
        "java.lang.Runtime.getRuntime.load", "java.lang.Runtime.getRuntime.loadLibrary",
        "java.lang.System.class",
        // the foreign function and memory API (Panama) loads and calls native code (ticket 01M9NB5AM1WQ7KAAWBXZQFJQ5Y)
        "java.lang.foreign.Linker.*", "java.lang.foreign.SymbolLookup.libraryLookup",
        "java.lang.foreign.SymbolLookup.loaderLookup",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "java", kind: "code.eval", names: &[
        "java.lang.Class.forName", "java.lang.ClassLoader", "java.lang.ClassLoader.*",
        "java.lang.ClassLoader.loadClass", "java.lang.ClassLoader.defineClass",
        "java.lang.reflect.Method.invoke", "java.lang.reflect.Constructor.newInstance",
        "java.net.URLClassLoader",
        "java.lang.ClassLoader.class", "java.net.URLClassLoader.class",
        "java.lang.reflect.Method.class", "java.lang.reflect.Constructor.class",
        // method-handle reflection: a Lookup resolves any member by name (ticket 01M68B54TJ3MNW1AHNQEV1AJCV)
        "java.lang.invoke.MethodHandles.lookup.*", "java.lang.invoke.MethodHandles.publicLookup.*",
        "java.lang.invoke.MethodHandles.privateLookupIn.*", "java.lang.invoke.MethodHandles.Lookup.*",
        "java.lang.invoke.MethodHandles.lookup.in.*",
        // script engines and runtime compilation evaluate source text (ticket 01M9NB5AM1WQ7KAAWBXZQFJQ5Y)
        "javax.script.ScriptEngine.eval", "javax.script.Compilable.compile",
        "javax.script.ScriptEngineManager.getEngineByName",
        "javax.script.ScriptEngineManager.getEngineByExtension",
        "javax.script.ScriptEngineManager.getEngineByMimeType",
        "javax.tools.JavaCompiler.run", "javax.tools.JavaCompiler.getTask",
        "javax.tools.ToolProvider.getSystemJavaCompiler", "jdk.jshell.JShell.eval",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "typescript", kind: "ffi", names: &[
        "process.dlopen", "process.binding", "process._linkedBinding", "Deno.dlopen",
        "Deno.UnsafeFnPointer", "Deno.UnsafePointer", "Bun.FFI.*", "bun:ffi.*",
    ] }
}

// Python process, network, environment, native-library, deserialization and archive entry points
// (ticket 01M6422ZVVSTEKVMY0PR269X33, audit cases p15 to p19 and p25). These union with the base
// Python vocabulary in grimble-model; a name is the import-resolved path, never spelled text.
inventory::submit! {
    VocabEntry { lang: "python", kind: "process.spawn", names: &[
        "os.execl", "os.execle", "os.execlp", "os.execlpe", "os.execve", "os.execvp",
        "os.execvpe", "os.spawnl", "os.spawnle", "os.spawnlp", "os.spawnlpe", "os.spawnv",
        concat!("os.spawn", "ve"), // split: the typos checker reads the word as a misspelling
        "os.spawnvp", "os.spawnvpe", "os.posix_spawn", "os.posix_spawnp",
        "os.startfile", "os.fork", "os.forkpty", "pty.spawn", "pty.fork",
        "asyncio.create_subprocess_exec", "asyncio.create_subprocess_shell",
        "asyncio.subprocess.create_subprocess_exec",
        "asyncio.subprocess.create_subprocess_shell", "subprocess.getoutput",
        "subprocess.getstatusoutput",
    ] }
}

// Process control and worker processes: signalling an arbitrary pid and forking a worker are
// process uses; hostname lookup, XML-RPC and telnet reach the network; a log file handler opens a
// file (ticket 01M9P4T3DR1581J8QVRGRYXPJS).
// frob:ticket 01M9P4T3DR1581J8QVRGRYXPJS
inventory::submit! {
    VocabEntry { lang: "python", kind: "process.spawn", names: &[
        "os.kill", "os.killpg", "multiprocessing.Process", "multiprocessing.Pool",
        "multiprocessing.pool.Pool", "multiprocessing.context.Process",
        "concurrent.futures.ProcessPoolExecutor",
        "concurrent.futures.process.ProcessPoolExecutor",
    ] }
}

// frob:ticket 01M9P4T3DR1581J8QVRGRYXPJS
inventory::submit! {
    VocabEntry { lang: "python", kind: "net.connect", names: &[
        "socket.gethostbyname", "socket.gethostbyname_ex", "socket.gethostbyaddr",
        "socket.getaddrinfo", "xmlrpc.client.ServerProxy", "xmlrpc.client.Server",
        "telnetlib.Telnet",
    ] }
}

// frob:ticket 01M9P4T3DR1581J8QVRGRYXPJS
inventory::submit! {
    VocabEntry { lang: "python", kind: "fs.write", names: &[
        "logging.FileHandler", "logging.handlers.RotatingFileHandler",
        "logging.handlers.TimedRotatingFileHandler", "logging.handlers.WatchedFileHandler",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "python", kind: "net.connect", names: &[
        "http.client.HTTPConnection", "http.client.HTTPSConnection", "urllib3.PoolManager",
        "urllib3.ProxyManager", "urllib3.HTTPConnectionPool", "urllib3.HTTPSConnectionPool",
        "urllib3.connection_from_url", "urllib3.proxy_from_url", "urllib3.request",
        "urllib3.poolmanager.PoolManager", "urllib3.connectionpool.HTTPConnectionPool",
        "urllib3.connectionpool.HTTPSConnectionPool", "httpx.get", "httpx.post", "httpx.put",
        "httpx.patch", "httpx.delete", "httpx.head", "httpx.options", "httpx.request",
        "httpx.stream", "httpx.Client", "httpx.AsyncClient", "smtplib.SMTP", "smtplib.SMTP_SSL",
        "smtplib.LMTP", "ftplib.FTP", "ftplib.FTP_TLS", "asyncio.open_connection",
        "asyncio.open_unix_connection", "asyncio.streams.open_connection",
        "asyncio.streams.open_unix_connection", "urllib.request.urlretrieve",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "python", kind: "net.listen", names: &[
        "asyncio.start_server", "asyncio.start_unix_server", "asyncio.streams.start_server",
        "asyncio.streams.start_unix_server",
    ] }
}

// `os.environ` is read by subscript, iteration and method alike: a reference to it, or a call
// under it, is the use.
inventory::submit! {
    VocabEntry { lang: "python", kind: "process.env", names: &[
        "os.environ", "os.environb", "os.getenvb", "os.unsetenv",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "python", kind: "ffi", names: &[
        "ctypes.CDLL", "ctypes.PyDLL", "ctypes.WinDLL", "ctypes.OleDLL", "ctypes.LibraryLoader",
        "ctypes.cdll", "ctypes.windll", "ctypes.oledll", "ctypes.pydll", "ctypes.cdll.*",
        "ctypes.windll.*", "ctypes.oledll.*", "ctypes.pydll.*",
        "ctypes.util.find_library", "ctypes.util.find_msvcrt", "ctypes.pythonapi",
        "_ctypes.dlopen",
    ] }
}

// Loading a pickle runs the code its stream names, so every loader is a code.eval use.
inventory::submit! {
    VocabEntry { lang: "python", kind: "code.eval", names: &[
        "pickle.load", "pickle.loads", "pickle.Unpickler", "_pickle.load", "_pickle.loads",
        "_pickle.Unpickler", "marshal.load", "marshal.loads", "shelve.open", "dill.load",
        "dill.loads", "cloudpickle.load", "cloudpickle.loads",
    ] }
}

// Archive extraction writes the member paths the archive names (zip-slip), and opening reads.
inventory::submit! {
    VocabEntry { lang: "python", kind: "fs.write", names: &[
        "shutil.unpack_archive", "tarfile.TarFile.extractall", "tarfile.TarFile.extract",
        "zipfile.ZipFile.extractall", "zipfile.ZipFile.extract",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "python", kind: "fs.read", names: &[
        "tarfile.open", "tarfile.TarFile", "zipfile.ZipFile", "shutil.unpack_archive",
    ] }
}

// Go: os/exec, os, net, net/http and plugin members, named by `<import path>.<member>` as
// `go_uses` resolves them (ticket 01M64VBRCNYQ3WC895EYXR6GME, audit case g01).
// frob:ticket 01M64VBRCNYQ3WC895EYXR6GME
inventory::submit! {
    VocabEntry { lang: "go", kind: "process.spawn", names: &[
        "os/exec.Command", "os/exec.CommandContext", "os/exec.Cmd", "os.StartProcess",
        "os.FindProcess", "syscall.Exec", "syscall.ForkExec",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "go", kind: "fs.read", names: &[
        "os.Open", "os.OpenFile", "os.ReadFile", "os.ReadDir", "os.Stat", "os.Lstat",
        "os.Readlink", "os.DirFS", "io/ioutil.ReadFile", "io/ioutil.ReadDir",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "go", kind: "fs.write", names: &[
        "os.Create", "os.CreateTemp", "os.OpenFile", "os.WriteFile", "os.Remove",
        "os.RemoveAll", "os.Rename", "os.Mkdir", "os.MkdirAll", "os.MkdirTemp", "os.Chmod",
        "os.Chown", "os.Truncate", "os.Symlink", "os.Link", "io/ioutil.WriteFile",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "go", kind: "net.connect", names: &[
        "net.Dial", "net.DialTimeout", "net.DialTCP", "net.DialUDP", "net.DialIP",
        "net.DialUnix", "net.Dialer", "net.LookupHost", "net.LookupAddr", "net.LookupIP",
        "net.LookupCNAME", "net.LookupMX", "net.LookupTXT", "net.ResolveTCPAddr",
        "net/http.Get", "net/http.Post", "net/http.PostForm", "net/http.Head",
        "net/http.NewRequest", "net/http.NewRequestWithContext", "net/http.Client",
        "net/http.DefaultClient", "net/http.DefaultClient.Do", "net/http.DefaultClient.Get",
        "net/http.DefaultClient.Post", "net/http.DefaultClient.Head",
        "net/http.DefaultClient.PostForm", "net/http.DefaultTransport", "net/http.Transport",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "go", kind: "net.listen", names: &[
        "net.Listen", "net.ListenTCP", "net.ListenUDP", "net.ListenPacket", "net.ListenIP",
        "net.ListenUnix", "net.ListenConfig", "net/http.ListenAndServe",
        "net/http.ListenAndServeTLS", "net/http.Serve", "net/http.ServeTLS",
        "net/http.Server", "net/http.ServeFile", "net/http.FileServer",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "go", kind: "process.env", names: &[
        "os.Getenv", "os.LookupEnv", "os.Environ", "os.ExpandEnv", "os.Setenv",
        "os.Unsetenv", "os.Clearenv",
    ] }
}

inventory::submit! {
    VocabEntry { lang: "go", kind: "ffi", names: &["plugin.Open", "plugin.Plugin", "plugin.Symbol"] }
}

// Go gaps: cgo's pseudo-package `C` (an `import "C"` call reaches any native function, and the
// libc process starters are spelled out), golang.org/x/sys/unix process replacement, net/rpc
// clients and zip archive opening (ticket 01M9P4T4YB641MJW16BH31VQ9J). `filepath.Walk` and
// `template.ParseFiles` stay out of vocabulary, as judged earlier.
// frob:ticket 01M9P4T4YB641MJW16BH31VQ9J
inventory::submit! {
    VocabEntry { lang: "go", kind: "process.spawn", names: &[
        "C.system", "C.popen", "C.execl", "C.execle", "C.execlp", "C.execv", "C.execve",
        "C.execvp", "C.execvpe", "C.fexecve", "C.posix_spawn", "C.posix_spawnp",
        "golang.org/x/sys/unix.Exec", "golang.org/x/sys/unix.ForkExec",
    ] }
}

// frob:ticket 01M9P4T4YB641MJW16BH31VQ9J
inventory::submit! {
    VocabEntry { lang: "go", kind: "ffi", names: &["C.*"] }
}

// frob:ticket 01M9P4T4YB641MJW16BH31VQ9J
inventory::submit! {
    VocabEntry { lang: "go", kind: "net.connect", names: &[
        "net/rpc.Dial", "net/rpc.DialHTTP", "net/rpc.DialHTTPPath", "net/rpc.NewClient",
        "net/rpc/jsonrpc.Dial", "net/rpc/jsonrpc.NewClient",
    ] }
}

// frob:ticket 01M9P4T4YB641MJW16BH31VQ9J
inventory::submit! {
    VocabEntry { lang: "go", kind: "fs.read", names: &["archive/zip.OpenReader"] }
}

// Go reflection: a method looked up by name and called is dynamic dispatch by a computed name
// (ticket 01M68811YBPN99TW7VD4RA3JAJ); `go_uses` types `reflect.ValueOf(v)` as `reflect.Value`.
// frob:ticket 01M68811YBPN99TW7VD4RA3JAJ
inventory::submit! {
    VocabEntry { lang: "go", kind: "code.eval", names: &[
        "reflect.Value.MethodByName", "reflect.Value.Method", "reflect.Value.Call",
        "reflect.Value.CallSlice", "reflect.Type.MethodByName", "reflect.Type.Method",
    ] }
}

// frob:ticket 01M64VBRHX20P2EJGQ2S1VG0FG
/// Registers one vocabulary class for C and for C++ alike (they share the libc paths).
macro_rules! c_vocab {
    ($kind:literal, [$($name:literal),* $(,)?]) => {
        inventory::submit! {
            VocabEntry { lang: "c", kind: $kind, names: &[$($name),*] }
        }
        inventory::submit! {
            VocabEntry { lang: "cpp", kind: $kind, names: &[$($name),*] }
        }
    };
}

c_vocab!(
    "process.spawn",
    [
        "stdlib.h.system",
        "stdio.h.popen",
        "unistd.h.execl",
        "unistd.h.execlp",
        "unistd.h.execle",
        "unistd.h.execv",
        "unistd.h.execvp",
        "unistd.h.execve",
        "unistd.h.execvpe",
        "unistd.h.fexecve",
        "spawn.h.posix_spawn",
        "spawn.h.posix_spawnp",
    ]
);
c_vocab!(
    "fs.read",
    [
        "stdio.h.fopen",
        "stdio.h.freopen",
        "fcntl.h.open",
        "fcntl.h.openat",
        "dirent.h.opendir",
    ]
);
c_vocab!(
    "fs.write",
    [
        "stdio.h.fopen",
        "stdio.h.freopen",
        "fcntl.h.open",
        "fcntl.h.openat",
        "fcntl.h.creat",
        "stdio.h.remove",
        "stdio.h.rename",
        "unistd.h.unlink",
        "sys/stat.h.mkdir",
    ]
);
c_vocab!(
    "net.connect",
    [
        "sys/socket.h.socket",
        "sys/socket.h.connect",
        "netdb.h.getaddrinfo",
        "netdb.h.gethostbyname",
    ]
);
c_vocab!(
    "net.listen",
    [
        "sys/socket.h.bind",
        "sys/socket.h.listen",
        "sys/socket.h.accept",
    ]
);
c_vocab!("process.env", ["stdlib.h.getenv", "stdlib.h.secure_getenv"]);
c_vocab!("ffi", ["dlfcn.h.dlopen", "dlfcn.h.dlsym"]);

// frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG
// `system` and `popen` hand a string to the shell, which evaluates it as a program: that is `code.eval` as well as
// `process.spawn` (`exec*` run a named program without interpreting a string, so they are only `process.spawn`).
// `dlopen` stays `ffi`. `unsafe`: inline `asm`, the setjmp family and a cast to a pointer to a volatile type are
// found by syntax or header; `reinterpret_cast` exists in C++ alone. The pseudo-paths `asm`, `volatile_pointer_cast`
// and `reinterpret_cast` are emitted by `c_uses` for those nodes. Memory unsafety that has no spelling (pointer
// arithmetic, a plain cast, an unchecked index) is inherent to the language and not detected.
c_vocab!("code.eval", ["stdlib.h.system", "stdio.h.popen"]);
c_vocab!(
    "unsafe",
    [
        "asm",
        "volatile_pointer_cast",
        "setjmp.h.setjmp",
        "setjmp.h.longjmp",
        "setjmp.h.sigsetjmp",
        "setjmp.h.siglongjmp",
    ]
);

// frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG
inventory::submit! {
    VocabEntry { lang: "cpp", kind: "unsafe", names: &["reinterpret_cast"] }
}

// clock, rng, exit, stdio, env.write and thread for C and C++ (ticket 01MAF11KE2J4J001N2C9YDPNGP).
// `std::` objects and types (`cout`, `thread`) and the `std::chrono` clocks exist only in C++.
// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
/// Registers one vocabulary class for C++ alone.
macro_rules! cpp_vocab {
    ($kind:literal, [$($name:literal),* $(,)?]) => {
        inventory::submit! {
            VocabEntry { lang: "cpp", kind: $kind, names: &[$($name),*] }
        }
    };
}

c_vocab!(
    "clock",
    [
        "time.h.time",
        "time.h.clock",
        "time.h.clock_gettime",
        "sys/time.h.gettimeofday",
        "time.h.nanosleep",
        "unistd.h.sleep",
        "unistd.h.usleep",
    ]
);
cpp_vocab!(
    "clock",
    [
        "chrono.system_clock.now",
        "chrono.steady_clock.now",
        "chrono.high_resolution_clock.now",
        "thread.this_thread.sleep_for",
        "thread.this_thread.sleep_until",
    ]
);
c_vocab!(
    "rng",
    [
        "stdlib.h.rand",
        "stdlib.h.srand",
        "stdlib.h.random",
        "stdlib.h.srandom",
        "stdlib.h.rand_r",
        "stdlib.h.drand48",
        "stdlib.h.lrand48",
        "stdlib.h.arc4random",
        "stdlib.h.arc4random_buf",
        "sys/random.h.getrandom",
        "unistd.h.getentropy",
    ]
);
cpp_vocab!("rng", ["random.random_device"]);
c_vocab!(
    "exit",
    [
        "stdlib.h.exit",
        "stdlib.h.abort",
        "stdlib.h._Exit",
        "stdlib.h.quick_exit",
        "unistd.h._exit",
    ]
);
cpp_vocab!("exit", ["exception.terminate"]);
c_vocab!(
    "stdio.write",
    [
        "stdio.h.printf",
        "stdio.h.puts",
        "stdio.h.putchar",
        "stdio.h.vprintf",
        "stdio.h.perror",
        "stdio.h.fprintf",
        "stdio.h.vfprintf",
        "stdio.h.fputs",
        "stdio.h.fputc",
        "stdio.h.putc",
        "stdio.h.fwrite",
    ]
);
cpp_vocab!(
    "stdio.write",
    [
        "iostream.cout",
        "iostream.cerr",
        "iostream.clog",
        "iostream.wcout",
        "iostream.wcerr",
        "iostream.wclog",
    ]
);
c_vocab!(
    "stdio.read",
    [
        "stdio.h.scanf",
        "stdio.h.vscanf",
        "stdio.h.getchar",
        "stdio.h.gets",
        "stdio.h.fgets",
        "stdio.h.fgetc",
        "stdio.h.getc",
        "stdio.h.fscanf",
        "stdio.h.vfscanf",
        "stdio.h.fread",
        "stdio.h.getline",
    ]
);
cpp_vocab!("stdio.read", ["iostream.cin", "iostream.wcin"]);
c_vocab!(
    "env.write",
    [
        "stdlib.h.setenv",
        "stdlib.h.putenv",
        "stdlib.h.unsetenv",
        "stdlib.h.clearenv",
        "unistd.h.chdir",
        "unistd.h.fchdir",
    ]
);
c_vocab!(
    "thread",
    ["pthread.h.pthread_create", "threads.h.thrd_create"]
);
cpp_vocab!(
    "thread",
    ["thread.thread", "thread.jthread", "future.async"]
);

// Shell command words (ticket 01M64VBRKZE3BBSQNX21PKHMPA); `shell_uses` spells them `sh.<cmd>`.
// Every shell a script can spawn is `process.spawn` (ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ).
// frob:ticket 01M64VBRKZE3BBSQNX21PKHMPA
// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
inventory::submit! {
    VocabEntry { lang: "shell", kind: "process.spawn", names: &[
        "sh.bash", "sh.sh", "sh.zsh", "sh.dash", "sh.ksh", "sh.exec", "sh.xargs", "sh.sudo",
        "sh.nohup", "sh.ash", "sh.mksh", "sh.fish", "sh.csh", "sh.tcsh", "sh.pwsh",
        "sh.powershell", "sh.cmd",
    ] }
}
inventory::submit! {
    VocabEntry { lang: "shell", kind: "fs.read", names: &[
        "sh.cat", "sh.head", "sh.tail", "sh.less", "sh.more", "sh.source", "sh..",
    ] }
}
inventory::submit! {
    VocabEntry { lang: "shell", kind: "fs.write", names: &[
        "sh.rm", "sh.mv", "sh.cp", "sh.tee", "sh.touch", "sh.mkdir", "sh.rmdir", "sh.chmod",
        "sh.chown", "sh.dd", "sh.ln",
    ] }
}
inventory::submit! {
    VocabEntry { lang: "shell", kind: "net.connect", names: &[
        "sh.curl", "sh.wget", "sh.nc", "sh.ncat", "sh.netcat", "sh.ssh", "sh.scp", "sh.telnet",
        "sh.ftp",
    ] }
}
inventory::submit! {
    VocabEntry { lang: "shell", kind: "process.env", names: &["sh.env", "sh.printenv"] }
}
inventory::submit! {
    VocabEntry { lang: "shell", kind: "code.eval", names: &["sh.eval"] }
}

// PowerShell command, variable and .NET uses (ticket 01MA0EK0F7MTRYY6PHKJJFRS14);
// `powershell_uses` spells them `ps.<Cmdlet>` or a `ps.` stand-in (`crate::powershell_vocab`).
// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
inventory::submit! {
    VocabEntry { lang: "powershell", kind: "code.eval", names: crate::powershell_vocab::CODE_EVAL }
}
inventory::submit! {
    VocabEntry { lang: "powershell", kind: "process.spawn", names: crate::powershell_vocab::PROCESS_SPAWN }
}
inventory::submit! {
    VocabEntry { lang: "powershell", kind: "net.connect", names: crate::powershell_vocab::NET_CONNECT }
}
inventory::submit! {
    VocabEntry { lang: "powershell", kind: "net.listen", names: crate::powershell_vocab::NET_LISTEN }
}
inventory::submit! {
    VocabEntry { lang: "powershell", kind: "fs.read", names: crate::powershell_vocab::FS_READ }
}
inventory::submit! {
    VocabEntry { lang: "powershell", kind: "fs.write", names: crate::powershell_vocab::FS_WRITE }
}
inventory::submit! {
    VocabEntry { lang: "powershell", kind: "env.read", names: crate::powershell_vocab::ENV_READ }
}
inventory::submit! {
    VocabEntry { lang: "powershell", kind: "env.write", names: crate::powershell_vocab::ENV_WRITE }
}

// Batch (cmd.exe) command, redirection and variable uses (ticket 01MA1338J7JJFF79BJ63K9ATQF);
// `batch_uses` spells them `bat.<command>` or a `bat.` stand-in (`crate::batch_vocab`).
// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
inventory::submit! {
    VocabEntry { lang: "batch", kind: "process.spawn", names: crate::batch_vocab::PROCESS_SPAWN }
}
inventory::submit! {
    VocabEntry { lang: "batch", kind: "net.connect", names: crate::batch_vocab::NET_CONNECT }
}
inventory::submit! {
    VocabEntry { lang: "batch", kind: "fs.read", names: crate::batch_vocab::FS_READ }
}
inventory::submit! {
    VocabEntry { lang: "batch", kind: "fs.write", names: crate::batch_vocab::FS_WRITE }
}
inventory::submit! {
    VocabEntry { lang: "batch", kind: "env.read", names: crate::batch_vocab::ENV_READ }
}
inventory::submit! {
    VocabEntry { lang: "batch", kind: "env.write", names: crate::batch_vocab::ENV_WRITE }
}
