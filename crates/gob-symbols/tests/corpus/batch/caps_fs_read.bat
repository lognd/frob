rem Each line is scanned alone; `& rem expect P` names a path one of its uses must have.
type notes.txt & rem expect bat.type
dir /b *.log & rem expect bat.dir
dir/s & rem expect bat.dir
more readme.txt & rem expect bat.more
find "x" a.txt & rem expect bat.find
findstr /i error build.log & rem expect bat.findstr
fc a.txt b.txt & rem expect bat.fc
comp a.bin b.bin & rem expect bat.comp
tree /f & rem expect bat.tree
where git & rem expect bat.where
sort names.txt & rem expect bat.sort
sort < names.txt & rem expect bat.<
if exist build\out.dll echo ok & rem expect bat.if-exist
if not exist "C:\x y\z" echo missing & rem expect bat.if-exist
for %%f in (*.txt) do echo %%f & rem expect bat.for-glob
for /r src %%f in (*.c) do echo %%f & rem expect bat.for-walk
for /f "tokens=1,2 delims==" %%a in (config.ini) do echo %%a & rem expect bat.for-file
for /f "usebackq" %%a in ("my list.txt") do echo %%a & rem expect bat.for-file
reg query HKLM\Software\Vendor /v Path & rem expect bat.reg-read
REG COMPARE HKCU\A HKCU\B & rem expect bat.reg-read
