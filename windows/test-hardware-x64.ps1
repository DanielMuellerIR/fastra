[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$PortableZip,
    [string]$SetupZip,
    [string]$ExpectedVersion,
    [string]$ReportPath = 'windows-x64-hardware-report.json'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Get-PeMachine([string]$Path) {
    $bytes = [IO.File]::ReadAllBytes($Path)
    if ($bytes.Length -lt 0x40 -or $bytes[0] -ne 0x4D -or $bytes[1] -ne 0x5A) {
        throw "Kein gültiges PE-Binary: $Path"
    }
    $offset = [BitConverter]::ToInt32($bytes, 0x3C)
    if ($offset -lt 0 -or ($offset + 6) -gt $bytes.Length) {
        throw "Ungültiger PE-Header-Offset: $Path"
    }
    $machine = [BitConverter]::ToUInt16($bytes, $offset + 4)
    return ('0x{0:X4}' -f $machine)
}

function Invoke-CleanPath([string]$Exe, [string]$ArgString, [int]$TimeoutSec = 30) {
    $psi = [Diagnostics.ProcessStartInfo]::new($Exe, $ArgString)
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.CreateNoWindow = $true
    $psi.EnvironmentVariables['PATH'] = "$env:SystemRoot\System32;$env:SystemRoot"
    $proc = [Diagnostics.Process]::Start($psi)
    try {
        $stdoutTask = $proc.StandardOutput.ReadToEndAsync()
        $stderrTask = $proc.StandardError.ReadToEndAsync()
        if (!$proc.WaitForExit($TimeoutSec * 1000)) {
            try { $proc.Kill() } catch {}
            throw "Zeitüberschreitung ($TimeoutSec s) bei $Exe"
        }
        $null = $stdoutTask.Wait(5000)
        $null = $stderrTask.Wait(5000)
        return [ordered]@{
            exitCode = $proc.ExitCode
            stdout   = $stdoutTask.Result.Trim()
            stderr   = $stderrTask.Result.Trim()
        }
    } finally {
        $proc.Dispose()
    }
}

$osBuild = [Environment]::OSVersion.Version.Build
$cpuArchCode = (Get-CimInstance -ClassName Win32_Processor | Select-Object -First 1).Architecture
# Win32_Processor.Architecture: 9 = x64 (AMD64), 12 = ARM64
$nativeArch = switch ($cpuArchCode) {
    9  { 'AMD64' }
    12 { 'ARM64' }
    default { "ArchCode-$cpuArchCode" }
}
$isNativeX64 = ($cpuArchCode -eq 9)
$isWin11 = ($osBuild -ge 22000)

$work = Join-Path $env:TEMP ("fastra-hw-x64-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Force -Path $work | Out-Null

$report = [ordered]@{
    timestampUtc    = [DateTime]::UtcNow.ToString('o')
    osVersion       = [Environment]::OSVersion.VersionString
    osBuild         = $osBuild
    isWindows11     = $isWin11
    processorArch   = $nativeArch
    nativeX64       = $isNativeX64
    portableZip     = (Resolve-Path -LiteralPath $PortableZip).Path
    checks          = [ordered]@{}
}

try {
    if (!$isNativeX64) {
        throw "Native x64-Hardware erforderlich (gefunden: $nativeArch). Emulierte Läufe gelten nicht als native x64-Abnahme."
    }
    if (!$isWin11) {
        throw "Windows 11 (Build >= 22000) erforderlich (gefunden: Build $osBuild)."
    }

    $portableDir = Join-Path $work 'portable'
    Expand-Archive -LiteralPath $PortableZip -DestinationPath $portableDir -Force

    $appExe = Get-ChildItem -Path $portableDir -Filter 'fastra-app.exe' -Recurse | Select-Object -First 1
    $launcherExe = Get-ChildItem -Path $portableDir -Filter 'Fastra.exe' -Recurse | Select-Object -First 1
    if (!$appExe -or !$launcherExe) {
        throw 'Fastra.exe oder fastra-app.exe im Portable-ZIP nicht gefunden.'
    }

    $bundleJsonPath = Join-Path $appExe.DirectoryName 'bundle.json'
    if (!$ExpectedVersion -and (Test-Path -LiteralPath $bundleJsonPath)) {
        $ExpectedVersion = (Get-Content -LiteralPath $bundleJsonPath -Raw | ConvertFrom-Json).version
    }
    $expectedBanner = if ($ExpectedVersion) { "Fastra $ExpectedVersion" } else { $null }

    $report.checks.peMachines = [ordered]@{
        launcher = Get-PeMachine $launcherExe.FullName
        app      = Get-PeMachine $appExe.FullName
    }
    if ($report.checks.peMachines.launcher -ne '0x8664' -or $report.checks.peMachines.app -ne '0x8664') {
        throw "Erwartet x64 (0x8664), gefunden: $($report.checks.peMachines | ConvertTo-Json -Compress)"
    }

    $report.checks.launcherVersion = Invoke-CleanPath $launcherExe.FullName '--version'
    $report.checks.appVersion = Invoke-CleanPath $appExe.FullName '--version'
    if ($report.checks.launcherVersion.exitCode -ne 0 -or $report.checks.appVersion.exitCode -ne 0) {
        throw 'Clean-PATH --version fehlgeschlagen.'
    }
    if ($expectedBanner -and ($report.checks.launcherVersion.stdout -cne $expectedBanner -or $report.checks.appVersion.stdout -cne $expectedBanner)) {
        throw "Unerwartete Versionsausgabe (erwartet '$expectedBanner')."
    }

    $report.checks.appSelftest = Invoke-CleanPath $launcherExe.FullName '--selftest' 60
    if ($report.checks.appSelftest.exitCode -ne 0 -or $report.checks.appSelftest.stdout -notmatch 'FASTRA_WINDOWS_NATIVE_SELFTEST_OK') {
        throw "Nativer GTK-/Font-/HWND-Selbsttest fehlgeschlagen: $($report.checks.appSelftest | ConvertTo-Json -Compress)"
    }

    foreach ($helperName in @('fastra-control.exe', 'fastra-diff.exe', 'fastra-4d-worker.exe', 'fastra-git-commit-hook.exe')) {
        $helperPath = Join-Path $appExe.DirectoryName $helperName
        if (!(Test-Path -LiteralPath $helperPath)) {
            throw "Hilfsprogramm fehlt im Bundle: $helperName"
        }
        $m = Get-PeMachine $helperPath
        $report.checks[$helperName] = $m
        if ($m -ne '0x8664') {
            throw "Falsche Architektur für $helperName ($m statt 0x8664)."
        }
    }

    # Optional: Helfer-Prüfung (md-clip.exe, poormans-text.exe)
    $mdClipCandidates = @(
        $env:FASTRA_MD_CLIP,
        (Join-Path $env:LOCALAPPDATA 'Programs\md-clip\md-clip.exe'),
        (Join-Path $env:USERPROFILE 'bin\md-clip.exe')
    ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) }
    $report.checks.mdClipFound = (@($mdClipCandidates).Count -gt 0)

    $pmtKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\PoorMansText'
    $pmtFound = $false
    if (Test-Path -LiteralPath $pmtKey) {
        $loc = (Get-ItemProperty -LiteralPath $pmtKey -ErrorAction SilentlyContinue).InstallLocation
        if ($loc -and (Test-Path -LiteralPath (Join-Path $loc 'poormans-text.exe'))) {
            $pmtFound = $true
        }
    }
    $report.checks.poormansTextFound = $pmtFound

    # Optional: Installer- + App-Paths- + Deinstallationsprüfung
    if ($SetupZip) {
        $existingInstall = Join-Path $env:LOCALAPPDATA 'Fastra'
        $existingAppPaths = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\Fastra.exe'
        $hasExistingInstall = (Test-Path -LiteralPath (Join-Path $existingInstall 'Fastra.exe')) `
            -or (Test-Path -LiteralPath (Join-Path $existingInstall 'current-version.txt')) `
            -or (Test-Path -LiteralPath $existingAppPaths)
        if ($hasExistingInstall) {
            throw "Bestehende Fastra-Installation gefunden ($existingInstall). Abbruch zum Schutz des Bestands (Setup-Lebenszyklustest nur auf sauberem Benutzerprofil ausführen)."
        }
        $setupDir = Join-Path $work 'setup'
        Expand-Archive -LiteralPath $SetupZip -DestinationPath $setupDir -Force
        # Die CMD-Einstiege gehören zum Paket. Der direkte PS1-Aufruf würde
        # den Wechsel von PowerShell 7 zu Windows PowerShell nicht prüfen.
        $installScript = Join-Path $setupDir 'install.cmd'
        if (!(Test-Path -LiteralPath $installScript)) {
            throw "install.cmd fehlt im Setup-ZIP: $SetupZip"
        }
        # Eine leere Eingabe beendet auch das pause im Fehlerfall.
        '' | & $installScript
        if ($LASTEXITCODE -ne 0) { throw "install.cmd meldete Exitcode $LASTEXITCODE." }
        $appPaths = Get-ItemProperty -LiteralPath $existingAppPaths -ErrorAction Stop
        $installedExe = $appPaths.'(default)'
        $instVer = Invoke-CleanPath $installedExe '--version'
        $uninstallScript = Join-Path (Split-Path -Parent $installedExe) 'uninstall.cmd'
        '' | & $uninstallScript
        if ($LASTEXITCODE -ne 0) { throw "uninstall.cmd meldete Exitcode $LASTEXITCODE." }
        $stillPresent = Test-Path -LiteralPath $existingAppPaths
        $report.checks.installerLifecycle = [ordered]@{
            appPathsRegistered = [bool]$installedExe
            installedVersion   = $instVer
            cleanlyUninstalled = (!$stillPresent)
        }
        if ($instVer.exitCode -ne 0 -or ($expectedBanner -and $instVer.stdout -cne $expectedBanner) -or $stillPresent) {
            throw 'Installer-/Deinstallationsprüfung fehlgeschlagen.'
        }
    }

    $report.status = 'PASS'
} catch {
    $report.status = 'FAIL'
    $report.error = $_.Exception.Message
    throw
} finally {
    $json = $report | ConvertTo-Json -Depth 6
    [IO.File]::WriteAllText($ReportPath, $json, [Text.UTF8Encoding]::new($false))
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Output "PASS: Native x64-Hardwareprüfung auf Windows 11 (Build $osBuild) abgeschlossen -> $ReportPath"
