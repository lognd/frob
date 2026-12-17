# Each line is scanned alone; `# opaque R` names a reason one of its unbounded-effect/opaque-value
# uses must contain.
Frob-Widget -x 1 # opaque does not map
Get-Thing @params # opaque splatted arguments @params
$c = 'rm'; & $c x # opaque built at run time
& "$tool" x # opaque built at run time
& $tool a # opaque built at run time
gci | ForEach-Object Delete # opaque member by name
Import-Module ./m.psm1 # opaque Import-Module
Set-Alias $n Remove-Item # opaque not literal
New-Object -ComObject WScript.Shell # opaque COM object
New-Object $t # opaque type built at run time
New-Object Some.Unknown # opaque does not map
[Some.Unknown]::Run() # opaque does not map
$sb.Invoke() # opaque invoked as code
Start-Process $exe # opaque built at run time
${function:f} = { rm x } # opaque drive path
if ($x { Get-Date } # opaque does not parse
