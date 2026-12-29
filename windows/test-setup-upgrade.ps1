[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$PreviousSetup,
    [Parameter(Mandatory)][string]$NewSetup,
    [switch]$LegacyUpdate
)

# Nur ausgepackte Setup-Verzeichnisse verwenden. Die Testinstallation hat
# eigene Registry-Schlüssel und eine Verknüpfung unterhalb von TestRoot.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ("FastraTest-" + [guid]::NewGuid().ToString('N'))
$monitor = $null
$app = $null
$failure = $null
$legacy = "$root-legacy"
try {
    & (Join-Path $PreviousSetup 'install.ps1') -TestRoot $root
    $oldVersion = [IO.File]::ReadAllText("$root/current-version.txt").Trim()
    $upgrade = $NewSetup
    $scripts = @('install-common.ps1', 'uninstall.ps1', 'uninstall.cmd')
    if ($LegacyUpdate) {
        # Zustand nach einem alten In-App-Update herstellen. Der neue
        # Programmordner ist aktiv, die Skripte stammen aus dem alten Setup.
        $null = New-Item -ItemType Directory -Path $legacy
        foreach ($name in 'setup.json', 'payload.zip', 'install.ps1') {
            Copy-Item -LiteralPath "$NewSetup/$name" -Destination $legacy
        }
        foreach ($name in $scripts) {
            Copy-Item -LiteralPath "$PreviousSetup/$name" -Destination $legacy
        }
        $upgrade = $legacy
    }
    & (Join-Path $upgrade 'install.ps1') -TestRoot $root
    $version = (Get-Content -Raw -LiteralPath (Join-Path $NewSetup 'setup.json') | ConvertFrom-Json).version
    $pointer = Join-Path $root 'current-version.txt'
    $editor = Join-Path $root "versions/$version/fastra-app.exe"
    if ($LegacyUpdate) {
        if ((Get-FileHash "$root/uninstall.ps1").Hash -ceq (Get-FileHash "$NewSetup/uninstall.ps1").Hash) {
            throw 'Test requires an older uninstaller.'
        }
        # Dieselbe isolierte Pipe für beide Versionen. Die alte Instanz
        # muss die Übergabe annehmen, ohne selbst die Reparatur zu kennen.
        $info = [Diagnostics.ProcessStartInfo]::new("$root/versions/$oldVersion/fastra-app.exe")
        $info.UseShellExecute = $false
        $info.EnvironmentVariables['FASTRA_WINDOWS_UPDATE_ROOT'] = $root
        $info.EnvironmentVariables['FASTRA_WINDOWS_UPDATE_FEED'] = "$legacy/offline.json"
        $info.EnvironmentVariables['FASTRA_WINDOWS_TEST_NAMESPACE'] = [guid]::NewGuid().ToString('N')
        foreach ($kind in 'CONFIG', 'DATA', 'CACHE', 'STATE') {
            $info.EnvironmentVariables["XDG_${kind}_HOME"] = Join-Path $legacy $kind
        }
        $app = [Diagnostics.Process]::Start($info)
        $deadline = [DateTime]::UtcNow.AddSeconds(60)
        do {
            Start-Sleep -Milliseconds 100
            $app.Refresh()
            if ($app.HasExited) { throw "Editor exited: $($app.ExitCode)" }
            if ([DateTime]::UtcNow -gt $deadline) { throw 'Editor window missing.' }
        } until ($app.MainWindowHandle -ne [IntPtr]::Zero -and $app.MainWindowTitle -eq 'Fastra')
        $sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
        $mutex = [Threading.Mutex]::new($false, "Global\Fastra.Install.$sid")
        $locked = $false
        try {
            $locked = $mutex.WaitOne(0)
            if (!$locked) { throw 'Another installation is running.' }
            $info.FileName = $editor
            $forward = [Diagnostics.Process]::Start($info)
            try {
                if (!$forward.WaitForExit(9000) -or $forward.ExitCode -ne 0) {
                    throw 'The updated editor did not promptly forward the request.'
                }
            } finally {
                if (!$forward.HasExited) { $forward.Kill(); $forward.WaitForExit() }
                $forward.Dispose()
            }
            # Die frühere einmalige Wartefrist von zehn Sekunden überschreiten.
            Start-Sleep -Seconds 12
        } finally {
            if ($locked) { $mutex.ReleaseMutex() }
            $mutex.Dispose()
        }
        $deadline = [DateTime]::UtcNow.AddSeconds(30)
        do {
            Start-Sleep -Milliseconds 100
            if ([DateTime]::UtcNow -gt $deadline) { throw 'Background repair did not finish.' }
            $pending = @($scripts | Where-Object {
                (Get-FileHash "$root/$_").Hash -cne (Get-FileHash "$NewSetup/$_").Hash
            })
        } until ($pending.Count -eq 0)
        if (!$app.CloseMainWindow() -or !$app.WaitForExit(15000) -or $app.ExitCode -ne 0) {
            throw 'Editor did not close normally.'
        }
    }
    foreach ($name in $scripts) {
        if ((Get-FileHash -LiteralPath "$root/$name").Hash -cne (Get-FileHash -LiteralPath "$NewSetup/$name").Hash) {
            throw "Outdated script after setup: $name"
        }
    }
    $monitor = Start-Process -FilePath "$root/versions/$version/gdbus.exe" -PassThru -NoNewWindow `
        -ArgumentList 'monitor --session --dest org.freedesktop.DBus'
    if ($monitor.WaitForExit(1000)) { throw 'Session monitor failed to start.' }
    try {
        & "$root/uninstall.ps1" -TestRoot $root
        throw 'Uninstall succeeded while the session bus was in use.'
    } catch {
        if ($_.Exception.Message -notlike '*session bus is still in use*') { throw }
    }
    if ($monitor.HasExited -or !(Test-Path -LiteralPath $editor -PathType Leaf) -or
        [IO.File]::ReadAllText($pointer).Trim() -cne $version) {
        throw 'Blocked uninstall changed the active installation or closed the monitor.'
    }
} catch {
    $failure = $_
    throw
} finally {
    try {
        # Nur den von dieser Probe gestarteten Editor beenden.
        if ($app) {
            try {
                if (!$app.HasExited) {
                    $app.Kill()
                    if (!$app.WaitForExit(15000)) { throw 'Test editor did not exit after termination.' }
                }
            } finally {
                $app.Dispose()
            }
        }
        if ($monitor) {
            if (!$monitor.HasExited) { $monitor.Kill(); $monitor.WaitForExit() }
            $monitor.Dispose()
        }
        try {
            if (Test-Path -LiteralPath "$root/uninstall.ps1") {
                & "$root/uninstall.ps1" -TestRoot $root
            }
        } finally {
            if ($LegacyUpdate -and (Test-Path -LiteralPath $legacy)) {
                Remove-Item -LiteralPath $legacy -Recurse -Force
            }
        }
    } catch {
        if (!$failure) { throw }
        Write-Warning "Test cleanup failed: $($_.Exception.Message)"
    }
}
if (Test-Path -LiteralPath $root) { throw 'Test installation still present.' }
Write-Output "PASS setup upgrade to $version and uninstall with busy session bus"
