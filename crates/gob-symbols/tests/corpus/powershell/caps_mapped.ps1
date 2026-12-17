# Each line is scanned alone; `# expect P` names a path its uses must include.
Invoke-Expression $s # expect ps.Invoke-Expression
Add-Type -TypeDefinition $code # expect ps.Add-Type
Invoke-History 3 # expect ps.Invoke-History
Invoke-Command -ScriptBlock $sb # expect ps.Invoke-Command
[ScriptBlock]::Create($s) # expect ps.dotnet/code.eval
$ExecutionContext.InvokeCommand.InvokeScript($s) # expect ps.dotnet/code.eval
Start-Process notepad # expect ps.Start-Process
Start-Job { Get-Date } # expect ps.Start-Job
& git status # expect ps.native-program
git status # expect ps.native-program
[System.Diagnostics.Process]::Start('x') # expect ps.dotnet/process.spawn
Invoke-WebRequest -Uri http://x # expect ps.Invoke-WebRequest
Invoke-RestMethod http://x # expect ps.Invoke-RestMethod
Invoke-Command -ComputerName h { Get-Date } # expect ps.remote-session
curl.exe http://x # expect ps.native-net
$w = New-Object System.Net.WebClient # expect ps.dotnet/net.connect
$l = [System.Net.Sockets.TcpListener]::new(80) # expect ps.dotnet/net.listen
Remove-Item x # expect ps.Remove-Item
Set-Content f 1 # expect ps.Set-Content
'a' | Out-File o.txt # expect ps.Out-File
New-Item -ItemType Directory d # expect ps.New-Item
Copy-Item a b # expect ps.Copy-Item
Move-Item a b # expect ps.Move-Item
[IO.File]::WriteAllText('p', 'x') # expect ps.dotnet/fs.write
${c:\a.txt} = 'x' # expect ps.drive-variable=
Get-Content f # expect ps.Get-Content
Get-ChildItem . # expect ps.Get-ChildItem
. ./lib.ps1 # expect ps.dot-source
[System.IO.File]::ReadAllText('p') # expect ps.dotnet/fs.read
$t = ${c:\a.txt} # expect ps.drive-variable
$h = $env:HOME # expect ps.$env
$p = ${env:USERPROFILE} # expect ps.$env
Write-Host "x $env:PATH" # expect ps.$env
Get-ChildItem env: # expect ps.env:read
[Environment]::GetEnvironmentVariable('X') # expect ps.dotnet/env.read
$env:FOO = '1' # expect ps.$env=
Remove-Item env:FOO # expect ps.env:write
Set-Location C:/x # expect ps.Set-Location
[Environment]::SetEnvironmentVariable('X', '1') # expect ps.dotnet/env.write
bash -c 'curl http://x' # expect sh.curl
pwsh -Command 'Remove-Item x' # expect ps.Remove-Item
powershell -EncodedCommand SQBFAFgA # expect unbounded-effect/arbitrary-execution
