rem Each line is scanned alone; `& rem expect P` names a path one of its uses must have.
copy a.txt b.txt & rem expect bat.copy
COPY /Y a.txt b.txt & rem expect bat.copy
xcopy /e /i src dst & rem expect bat.xcopy
C:\Windows\System32\xcopy.exe src dst & rem expect bat.xcopy
robocopy src dst /mir & rem expect bat.robocopy
move a.txt b.txt & rem expect bat.move
del /q /f build\*.obj & rem expect bat.del
erase old.log & rem expect bat.erase
ren a.txt b.txt & rem expect bat.ren
rename a.txt b.txt & rem expect bat.rename
rmdir /s /q build & rem expect bat.rmdir
rd /s /q build & rem expect bat.rd
mkdir out\bin & rem expect bat.mkdir
md out & rem expect bat.md
mklink /d link target & rem expect bat.mklink
attrib +r a.txt & rem expect bat.attrib
icacls d /grant Users:F & rem expect bat.icacls
takeown /f d & rem expect bat.takeown
tar -xf a.tar & rem expect bat.tar
expand a.cab -F:* out & rem expect bat.expand
assoc .xyz=XyzFile & rem expect bat.assoc
echo hi > out.txt & rem expect bat.>
echo hi >> out.txt & rem expect bat.>
dir 2> errors.log & rem expect bat.>
reg add HKCU\Software\X /v a /d 1 /f & rem expect bat.reg-write
reg delete HKCU\Software\X /f & rem expect bat.reg-write
reg import settings.reg & rem expect bat.reg-write
net user bob secret /add & rem expect bat.net-config
net localgroup admins bob /add & rem expect bat.net-config
certutil -decode in.b64 out.exe & rem expect bat.certutil
msiexec /i app.msi /qn & rem expect bat.msiexec
