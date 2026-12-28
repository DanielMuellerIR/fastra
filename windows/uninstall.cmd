@echo off
setlocal
rem Aus PowerShell 7 geerbte Module verdecken sonst Get-FileHash in Windows PowerShell.
set "PSModulePath=%SystemRoot%\System32\WindowsPowerShell\v1.0\Modules"
cd /d "%LOCALAPPDATA%"
(
    "%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0uninstall.ps1" %*
    if errorlevel 1 (
        pause
        exit /b 1
    )
    rem Auch "exit /b" sucht die inzwischen geloeschte Datei nach :EOF ab.
    rem Ein leeres goto beendet nur diesen Batch-Kontext. Den Erfolg danach
    rem im Kindprozess melden, ohne das Terminal des Aufrufers zu schliessen.
    (goto) 2>nul & "%SystemRoot%\System32\cmd.exe" /d /c exit 0
)
