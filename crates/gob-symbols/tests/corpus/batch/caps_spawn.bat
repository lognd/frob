rem Each line is scanned alone; `& rem expect P` names a path one of its uses must have.
start "" notepad.exe & rem expect bat.start
start /wait /b setup.exe & rem expect bat.start
git status & rem expect bat.native-program
npm ci & rem expect bat.native-program
python -m pytest & rem expect bat.native-program
tools\build.exe --release & rem expect bat.native-program
"C:\Program Files\App\app.exe" /q & rem expect bat.native-program
"%ProgramFiles%\Git\bin\git.exe" status & rem expect bat.native-program
"%~dp0helper.cmd" arg & rem expect bat.native-program
call other.bat arg & rem expect bat.native-program
call "%~dp0lib\setup.cmd" & rem expect bat.native-program
build.cmd & rem expect bat.native-program
for /f "delims=" %%v in ('git rev-parse HEAD') do set REV=%%v & rem expect bat.for-command
for /f "usebackq delims=" %%v in (`hostname`) do echo %%v & rem expect bat.for-command
net start Spooler & rem expect bat.net-service
net stop Spooler & rem expect bat.net-service
taskkill /f /im app.exe & rem expect bat.taskkill
shutdown /r /t 0 & rem expect bat.shutdown
schtasks /create /tn t /tr x.exe /sc daily & rem expect bat.schtasks
sc start svc & rem expect bat.sc
cscript //nologo job.vbs & rem expect bat.cscript
wscript job.vbs & rem expect bat.wscript
rundll32 user32.dll,LockWorkStation & rem expect bat.rundll32
regsvr32 /s x.dll & rem expect bat.regsvr32
runas /user:admin cmd & rem expect bat.runas
cmd /c exit 0 & rem expect bat.cmd
%COMSPEC% /c exit 0 & rem expect bat.cmd
powershell -NoProfile -File build.ps1 & rem expect bat.powershell
pwsh -File build.ps1 & rem expect bat.pwsh
bash build.sh & rem expect bat.bash
