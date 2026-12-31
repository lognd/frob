//! The tables the PowerShell capability scanner ([`crate::powershell_uses`]) reads: built-in
//! aliases, the cmdlets it maps (to an atom, or to no effect), and the .NET types whose static
//! members and constructors it maps.
//!
//! A use path is `ps.` plus the canonical cmdlet name (`ps.Remove-Item`) or a fixed stand-in
//! (`ps.native-program`, `ps.$env`, `ps.dotnet/net.connect`). The per-atom arrays below are the
//! capability vocabulary (`crate::capvocab` registers them for the `powershell` language); every
//! cmdlet in them, plus [`NO_EFFECT`] and [`SPECIAL`], is a command the scanner knows. A command it
//! does not know is reported as an unbounded effect, never dropped.

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14

/// Evaluates code the analysis cannot see: arbitrary execution, never acceptable.
pub(crate) const CODE_EVAL: &[&str] = &[
    "ps.Invoke-Expression",
    "ps.Add-Type",
    "ps.Invoke-Command",
    "ps.Invoke-History",
    "ps.dotnet/code.eval",
];

/// Starts another program, script or job.
pub(crate) const PROCESS_SPAWN: &[&str] = &[
    "ps.Start-Process",
    "ps.Start-Job",
    "ps.Invoke-Item",
    "ps.native-program",
    "ps.&",
    "ps.dotnet/process.spawn",
];

/// Opens an outbound connection or sends a request.
pub(crate) const NET_CONNECT: &[&str] = &[
    "ps.Invoke-WebRequest",
    "ps.Invoke-RestMethod",
    "ps.Start-BitsTransfer",
    "ps.Test-Connection",
    "ps.Test-NetConnection",
    "ps.Send-MailMessage",
    "ps.Resolve-DnsName",
    "ps.New-PSSession",
    "ps.Enter-PSSession",
    "ps.remote-session",
    "ps.native-net",
    "ps.dotnet/net.connect",
];

/// Binds a socket or starts a server.
pub(crate) const NET_LISTEN: &[&str] = &["ps.dotnet/net.listen"];

/// Reads file content, listings or metadata.
pub(crate) const FS_READ: &[&str] = &[
    "ps.Get-Content",
    "ps.Get-ChildItem",
    "ps.Get-Item",
    "ps.Get-ItemProperty",
    "ps.Get-ItemPropertyValue",
    "ps.Test-Path",
    "ps.Resolve-Path",
    "ps.Convert-Path",
    "ps.Import-Csv",
    "ps.Import-Clixml",
    "ps.Import-PowerShellDataFile",
    "ps.Get-FileHash",
    "ps.Select-String",
    "ps.Get-Acl",
    "ps.dot-source",
    "ps.drive-variable",
    "ps.dotnet/fs.read",
];

/// Creates, modifies, renames or removes files and directories.
pub(crate) const FS_WRITE: &[&str] = &[
    "ps.Remove-Item",
    "ps.Set-Content",
    "ps.Add-Content",
    "ps.Clear-Content",
    "ps.Out-File",
    "ps.New-Item",
    "ps.Copy-Item",
    "ps.Move-Item",
    "ps.Rename-Item",
    "ps.Set-Item",
    "ps.Clear-Item",
    "ps.Set-ItemProperty",
    "ps.New-ItemProperty",
    "ps.Remove-ItemProperty",
    "ps.Rename-ItemProperty",
    "ps.Copy-ItemProperty",
    "ps.Move-ItemProperty",
    "ps.Export-Csv",
    "ps.Export-Clixml",
    "ps.Tee-Object",
    "ps.Expand-Archive",
    "ps.Compress-Archive",
    "ps.Set-Acl",
    "ps.Start-Transcript",
    "ps.New-TemporaryFile",
    "ps.drive-variable=",
    "ps.dotnet/fs.write",
];

/// Reads environment variables.
pub(crate) const ENV_READ: &[&str] = &["ps.$env", "ps.env:read", "ps.dotnet/env.read"];

/// Sets environment variables or changes the working directory.
pub(crate) const ENV_WRITE: &[&str] = &[
    "ps.$env=",
    "ps.env:write",
    "ps.Set-Location",
    "ps.Push-Location",
    "ps.Pop-Location",
    "ps.dotnet/env.write",
];

/// Cmdlets the scanner knows to have none of the detected effects (output, formatting, pipeline
/// plumbing, values, waiting).
pub(crate) const NO_EFFECT: &[&str] = &[
    "Write-Host",
    "Write-Output",
    "Write-Verbose",
    "Write-Debug",
    "Write-Warning",
    "Write-Error",
    "Write-Information",
    "Write-Progress",
    "Where-Object",
    "Select-Object",
    "Sort-Object",
    "Group-Object",
    "Measure-Object",
    "Compare-Object",
    "Get-Unique",
    "Get-Member",
    "Get-Date",
    "New-TimeSpan",
    "Get-Random",
    "Start-Sleep",
    "Format-Table",
    "Format-List",
    "Format-Wide",
    "Out-String",
    "Out-Null",
    "Out-Host",
    "Out-Default",
    "ConvertTo-Json",
    "ConvertFrom-Json",
    "ConvertTo-Csv",
    "ConvertFrom-Csv",
    "ConvertFrom-StringData",
    "ConvertTo-SecureString",
    "Join-Path",
    "Split-Path",
    "Join-String",
    "Get-Variable",
    "Set-Variable",
    "New-Variable",
    "Remove-Variable",
    "Clear-Variable",
    "Set-StrictMode",
    "Get-Command",
    "Get-Location",
    "Get-Host",
    "Get-Process",
    "Get-Service",
    "Get-Help",
    "Get-Alias",
    "Get-Module",
    "Get-PSDrive",
    "Get-Culture",
    "Get-PSCallStack",
    "Get-Job",
    "Wait-Job",
    "Receive-Job",
    "Remove-Job",
    "Clear-Host",
    "Read-Host",
    "Export-ModuleMember",
    "Test-Json",
];

/// Cmdlets with their own handling in the scanner; each emits its own use or poison.
pub(crate) const SPECIAL: &[&str] = &[
    "New-Object",
    "Set-Alias",
    "New-Alias",
    "ForEach-Object",
    "Import-Module",
];

/// Built-in aliases (Windows PowerShell 5.1 and the common `mkdir` / `md` functions), lowercase,
/// to their cmdlet.
pub(crate) const ALIASES: &[(&str, &str)] = &[
    ("iex", "Invoke-Expression"),
    ("icm", "Invoke-Command"),
    ("iwr", "Invoke-WebRequest"),
    ("curl", "Invoke-WebRequest"),
    ("wget", "Invoke-WebRequest"),
    ("irm", "Invoke-RestMethod"),
    ("ni", "New-Item"),
    ("md", "New-Item"),
    ("mkdir", "New-Item"),
    ("rm", "Remove-Item"),
    ("del", "Remove-Item"),
    ("ri", "Remove-Item"),
    ("erase", "Remove-Item"),
    ("rd", "Remove-Item"),
    ("rmdir", "Remove-Item"),
    ("cat", "Get-Content"),
    ("gc", "Get-Content"),
    ("type", "Get-Content"),
    ("ls", "Get-ChildItem"),
    ("dir", "Get-ChildItem"),
    ("gci", "Get-ChildItem"),
    ("gi", "Get-Item"),
    ("gp", "Get-ItemProperty"),
    ("gpv", "Get-ItemPropertyValue"),
    ("rvpa", "Resolve-Path"),
    ("sc", "Set-Content"),
    ("ac", "Add-Content"),
    ("clc", "Clear-Content"),
    ("cp", "Copy-Item"),
    ("copy", "Copy-Item"),
    ("cpi", "Copy-Item"),
    ("mv", "Move-Item"),
    ("move", "Move-Item"),
    ("mi", "Move-Item"),
    ("ren", "Rename-Item"),
    ("rni", "Rename-Item"),
    ("si", "Set-Item"),
    ("cli", "Clear-Item"),
    ("sp", "Set-ItemProperty"),
    ("rp", "Remove-ItemProperty"),
    ("cpp", "Copy-ItemProperty"),
    ("mp", "Move-ItemProperty"),
    ("rnp", "Rename-ItemProperty"),
    ("epcsv", "Export-Csv"),
    ("ipcsv", "Import-Csv"),
    ("tee", "Tee-Object"),
    ("start", "Start-Process"),
    ("saps", "Start-Process"),
    ("sajb", "Start-Job"),
    ("ii", "Invoke-Item"),
    ("r", "Invoke-History"),
    ("ihy", "Invoke-History"),
    ("cd", "Set-Location"),
    ("chdir", "Set-Location"),
    ("sl", "Set-Location"),
    ("pushd", "Push-Location"),
    ("popd", "Pop-Location"),
    ("pwd", "Get-Location"),
    ("gl", "Get-Location"),
    ("echo", "Write-Output"),
    ("write", "Write-Output"),
    ("%", "ForEach-Object"),
    ("foreach", "ForEach-Object"),
    ("?", "Where-Object"),
    ("where", "Where-Object"),
    ("select", "Select-Object"),
    ("sort", "Sort-Object"),
    ("group", "Group-Object"),
    ("measure", "Measure-Object"),
    ("compare", "Compare-Object"),
    ("diff", "Compare-Object"),
    ("gu", "Get-Unique"),
    ("ft", "Format-Table"),
    ("fl", "Format-List"),
    ("fw", "Format-Wide"),
    ("gm", "Get-Member"),
    ("gcm", "Get-Command"),
    ("gv", "Get-Variable"),
    ("sv", "Set-Variable"),
    ("set", "Set-Variable"),
    ("nv", "New-Variable"),
    ("rv", "Remove-Variable"),
    ("clv", "Clear-Variable"),
    ("gal", "Get-Alias"),
    ("sal", "Set-Alias"),
    ("nal", "New-Alias"),
    ("ipmo", "Import-Module"),
    ("gmo", "Get-Module"),
    ("ps", "Get-Process"),
    ("gps", "Get-Process"),
    ("gsv", "Get-Service"),
    ("gdr", "Get-PSDrive"),
    ("gjb", "Get-Job"),
    ("wjb", "Wait-Job"),
    ("rcjb", "Receive-Job"),
    ("rjb", "Remove-Job"),
    ("sleep", "Start-Sleep"),
    ("cls", "Clear-Host"),
    ("clear", "Clear-Host"),
];

/// Native programs whose run is also an outbound connection.
pub(crate) const NATIVE_NET: &[&str] = &[
    "curl",
    "wget",
    "ssh",
    "scp",
    "sftp",
    "nc",
    "ncat",
    "netcat",
    "telnet",
    "ftp",
    "bitsadmin",
];

/// The cmdlet `name` names, alias followed, in its canonical spelling; `None` when unknown.
pub(crate) fn canonical_cmdlet(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    if let Some((_, to)) = ALIASES.iter().find(|(a, _)| *a == lower) {
        return Some(to);
    }
    known_cmdlet(name)
}

/// The canonical spelling of a cmdlet the scanner knows, ignoring case; aliases not followed.
pub(crate) fn known_cmdlet(name: &str) -> Option<&'static str> {
    effect_cmdlets()
        .chain(NO_EFFECT.iter().copied())
        .chain(SPECIAL.iter().copied())
        // a cmdlet is `Verb-Noun`; the lowercase entries are stand-ins, not commands
        .find(|c| c.starts_with(|ch: char| ch.is_ascii_uppercase()) && c.eq_ignore_ascii_case(name))
}

/// The cmdlets that carry an effect atom, without the `ps.` prefix.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn effect_cmdlets() -> impl Iterator<Item = &'static str> {
    [
        CODE_EVAL,
        PROCESS_SPAWN,
        NET_CONNECT,
        FS_READ,
        FS_WRITE,
        ENV_READ,
        ENV_WRITE,
    ]
    .into_iter()
    .flatten()
    .filter_map(|p| p.strip_prefix("ps."))
}

/// What a .NET type member does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Member {
    /// One of the detected atoms.
    Atom(&'static str),
    /// None of the detected effects.
    NoEffect,
}

/// One row of the .NET type table: a canonical type (lowercase, no `System.` prefix), a lowercase
/// member-name prefix (empty for every member, `new` for a constructor) and what it does. The
/// first row matching both wins.
type TypeRow = (&'static str, &'static str, Member);

use Member::{Atom, NoEffect};

/// .NET types with effects, by member.
const TYPE_ROWS: &[TypeRow] = &[
    ("environment", "getenvironmentvariable", Atom("env.read")),
    (
        "environment",
        "expandenvironmentvariables",
        Atom("env.read"),
    ),
    ("environment", "setenvironmentvariable", Atom("env.write")),
    ("environment", "", NoEffect),
    ("io.file", "openread", Atom("fs.read")),
    ("io.file", "opentext", Atom("fs.read")),
    ("io.file", "read", Atom("fs.read")),
    ("io.file", "exists", Atom("fs.read")),
    ("io.file", "get", Atom("fs.read")),
    ("io.file", "", Atom("fs.write")),
    ("io.directory", "exists", Atom("fs.read")),
    ("io.directory", "get", Atom("fs.read")),
    ("io.directory", "enumerate", Atom("fs.read")),
    ("io.directory", "", Atom("fs.write")),
    ("io.fileinfo", "", Atom("fs.read")),
    ("io.directoryinfo", "", Atom("fs.read")),
    ("io.streamreader", "", Atom("fs.read")),
    ("io.streamwriter", "", Atom("fs.write")),
    ("io.filestream", "", Atom("fs.write")),
    ("io.path", "gettempfilename", Atom("fs.write")),
    ("io.path", "", NoEffect),
    ("net.webclient", "", Atom("net.connect")),
    ("net.webrequest", "", Atom("net.connect")),
    ("net.httpwebrequest", "", Atom("net.connect")),
    ("net.http.httpclient", "", Atom("net.connect")),
    ("net.sockets.tcpclient", "", Atom("net.connect")),
    ("net.sockets.udpclient", "", Atom("net.connect")),
    ("net.sockets.socket", "", Atom("net.connect")),
    ("net.dns", "", Atom("net.connect")),
    ("net.mail.smtpclient", "", Atom("net.connect")),
    ("net.networkinformation.ping", "", Atom("net.connect")),
    ("net.sockets.tcplistener", "", Atom("net.listen")),
    ("net.httplistener", "", Atom("net.listen")),
    ("diagnostics.process", "start", Atom("process.spawn")),
    ("diagnostics.process", "getprocess", NoEffect),
    ("diagnostics.process", "getcurrentprocess", NoEffect),
    ("diagnostics.processstartinfo", "", Atom("process.spawn")),
    (
        "management.automation.scriptblock",
        "create",
        Atom("code.eval"),
    ),
    ("scriptblock", "create", Atom("code.eval")),
    (
        "management.automation.powershell",
        "create",
        Atom("code.eval"),
    ),
    ("powershell", "create", Atom("code.eval")),
    ("reflection.assembly", "load", Atom("code.eval")),
];

/// .NET types (lowercase, no `System.` prefix) whose members have none of the detected effects.
const NO_EFFECT_TYPES: &[&str] = &[
    "math",
    "string",
    "char",
    "convert",
    "text.encoding",
    "text.stringbuilder",
    "text.regularexpressions.regex",
    "regex",
    "datetime",
    "datetimeoffset",
    "timespan",
    "guid",
    "int",
    "int16",
    "int32",
    "int64",
    "uint32",
    "uint64",
    "long",
    "double",
    "single",
    "float",
    "decimal",
    "byte",
    "bool",
    "boolean",
    "version",
    "uri",
    "array",
    "bitconverter",
    "enum",
    "object",
    "psobject",
    "pscustomobject",
    "management.automation.psobject",
    "management.automation.pscustomobject",
    "hashtable",
    "ordered",
    "collections.hashtable",
    "collections.arraylist",
    "collections.generic.list",
    "collections.generic.dictionary",
    "collections.generic.hashset",
    "collections.generic.queue",
    "collections.generic.stack",
    "collections.specialized.ordereddictionary",
    "linq.enumerable",
    "globalization.cultureinfo",
    "console",
    "xml",
    "net.ipaddress",
    "io.memorystream",
    "io.stringreader",
    "io.stringwriter",
    "security.securestring",
    "management.automation.pscredential",
    "pscredential",
];

/// The canonical form of a written .NET type: lowercase, without a `System.` prefix, generic
/// arguments and array brackets.
pub(crate) fn canonical_type(written: &str) -> String {
    let lower = written.trim().to_ascii_lowercase();
    let base = lower.split(['[', ',', '`']).next().unwrap_or(&lower).trim();
    base.strip_prefix("system.").unwrap_or(base).to_owned()
}

/// What member `member` (any case; `new` for a constructor) of the written type `ty` does;
/// `None` when the scanner does not map the type or that member of it.
pub(crate) fn type_member(ty: &str, member: &str) -> Option<Member> {
    let ty = canonical_type(ty);
    if NO_EFFECT_TYPES.contains(&ty.as_str()) {
        return Some(NoEffect);
    }
    let member = member.to_ascii_lowercase();
    TYPE_ROWS
        .iter()
        .find(|(t, m, _)| *t == ty && member.starts_with(m))
        .map(|(_, _, what)| *what)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_alias_names_a_known_cmdlet() {
        for (alias, to) in ALIASES {
            assert_eq!(known_cmdlet(to), Some(*to), "{alias} -> {to}");
        }
    }

    #[test]
    fn cmdlets_and_aliases_resolve_ignoring_case() {
        assert_eq!(canonical_cmdlet("IEX"), Some("Invoke-Expression"));
        assert_eq!(canonical_cmdlet("remove-ITEM"), Some("Remove-Item"));
        assert_eq!(canonical_cmdlet("Gci"), Some("Get-ChildItem"));
        assert_eq!(canonical_cmdlet("Frob-Widget"), None);
        assert_eq!(canonical_cmdlet("native-program"), None);
    }

    #[test]
    fn types_map_by_member_and_unknown_ones_do_not() {
        assert_eq!(
            type_member("System.IO.File", "ReadAllText"),
            Some(Atom("fs.read"))
        );
        assert_eq!(
            type_member("IO.File", "WriteAllText"),
            Some(Atom("fs.write"))
        );
        assert_eq!(
            type_member("System.Collections.Generic.List[string]", "new"),
            Some(NoEffect)
        );
        assert_eq!(
            type_member("Net.WebClient", "new"),
            Some(Atom("net.connect"))
        );
        assert_eq!(type_member("System.Diagnostics.Process", "Kill"), None);
        assert_eq!(type_member("Some.Unknown.Type", "Foo"), None);
    }
}
