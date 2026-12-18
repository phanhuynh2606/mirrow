@echo off
rem Mirrow in diagnostic mode: starts Mirrow.exe and opens its log folder.
chcp 65001 >nul
rem The app folder: this script sits there in a packaged copy, or in
rem ZenshiroDev\tooling\windows\scripts in a source checkout.
set "ROOT=%~dp0"
if not exist "%ROOT%Mirrow.exe" if not exist "%ROOT%Start ZenLink.bat" set "ROOT=%~dp0..\..\..\..\"
pushd "%ROOT%"
set "ROOT=%CD%\"
if exist "%ROOT%Mirrow.exe" (
    start "" "%ROOT%Mirrow.exe" %*
) else (
    call "%ROOT%Start ZenLink.bat"
)
start "" explorer.exe "%LOCALAPPDATA%\ZenLink-Next\logs"
popd
