rem Each line is scanned alone. `& rem expect P` names a path one of its uses must have (a
rem nested shell's script is scanned in place); `& rem arbitrary R` names a reason one of its
rem unbounded-effect/arbitrary-execution uses must contain.
cmd /c "del x & curl https://example.invalid" & rem expect bat.del
cmd /c "del x & curl https://example.invalid" & rem expect bat.curl
cmd.exe /d /s /c "copy a b" & rem expect bat.copy
%COMSPEC% /c rd /s /q build & rem expect bat.rd
powershell -NoProfile -Command "Remove-Item x" & rem expect ps.Remove-Item
pwsh -c "Invoke-WebRequest https://example.invalid" & rem expect ps.Invoke-WebRequest
bash -c "curl https://example.invalid" & rem expect sh.curl
for /f %%a in ('type list.txt') do echo %%a & rem expect bat.type
start "" cmd /c "del x" & rem expect bat.del
cmd /c %SCRIPT% & rem arbitrary built at run time
cmd /c "if exist x" & rem arbitrary does not parse
powershell -Command "Get-Item %TEMP%" & rem arbitrary built at run time
powershell -EncodedCommand SQBFAFgA & rem arbitrary -EncodedCommand
powershell -Command "iex $s" & rem arbitrary Invoke-Expression
for /f %%a in ('%TOOL% list') do echo %%a & rem arbitrary built at run time
