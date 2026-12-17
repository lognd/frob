rem Each line is scanned alone; `& rem expect P` names a path one of its uses must have.
echo %USERPROFILE% & rem expect bat.%var%
echo !HOME! & rem expect bat.%var%
echo %PATH:;=,% & rem expect bat.%var%
if defined CI echo ci & rem expect bat.%var%
if "%BUILD_TYPE%"=="release" echo r & rem expect bat.%var%
set & rem expect bat.%var%
set PY & rem expect bat.%var%
path & rem expect bat.%var%
set NAME=value & rem expect bat.set
set "QUOTED=a b" & rem expect bat.set
set /a COUNT=COUNT+1 & rem expect bat.set
set /p ANSWER=Continue? & rem expect bat.set
setx JAVA_HOME C:\jdk & rem expect bat.setx
path C:\tools;%PATH% & rem expect bat.path
cd /d C:\work & rem expect bat.cd
cd.. & rem expect bat.cd
chdir src & rem expect bat.chdir
pushd \\server\share & rem expect bat.pushd
popd & rem expect bat.popd
