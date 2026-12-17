@echo off
setlocal enabledelayedexpansion
rem Builds the project and publishes the archive.
call :build release || goto :fail
call :publish
goto :eof

:build
if "%~1"=="" (
  echo usage: build CONFIG
  exit /b 1
)
if not exist out mkdir out
msbuild app.sln /p:Configuration=%~1 > out\build.log 2>&1
exit /b %ERRORLEVEL%

:: a comment, not a label
:publish
copy /y out\app.zip "%DEPLOY_DIR%\app.zip" >nul
exit /b 0

:fail
echo build failed 1>&2
exit /b 1
