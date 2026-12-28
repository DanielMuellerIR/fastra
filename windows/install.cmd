@echo off
setlocal
rem Aus PowerShell 7 geerbte Module verdecken sonst Get-FileHash in Windows PowerShell.
set "PSModulePath=%SystemRoot%\System32\WindowsPowerShell\v1.0\Modules"
cd /d "%LOCALAPPDATA%"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" %*
if errorlevel 1 (
    pause
    exit /b 1
)
