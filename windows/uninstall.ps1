[CmdletBinding()]
param([switch]$CloseRunning, [string]$TestRoot)

. "$PSScriptRoot/install-common.ps1" -TestRoot $TestRoot -UninstallFrom $PSScriptRoot

function Get-InstalledProcesses {
    $prefix = $InstallRoot.TrimEnd('\') + '\'
    $programs = @('Fastra', 'fastra-app', 'fastra-control', 'fastra-diff', 'fastra-4d-worker', 'fastra-git-commit-hook', 'gdbus')
    foreach ($process in Get-Process -Name $programs -ErrorAction SilentlyContinue) {
        try { $path = $process.Path }
        catch { $path = $null }
        if ($path -and $path.StartsWith($prefix, [StringComparison]::OrdinalIgnoreCase)) { $process }
    }
}

# Das eigene Arbeitsverzeichnis darf das Entfernen des Ordners nicht blockieren.
Set-Location -LiteralPath (Split-Path -Parent $InstallRoot)
[Environment]::CurrentDirectory = (Get-Location).Path

Invoke-InstallLock {
    $statePath = Assert-InstallPath $OwnedMarker
    if (![IO.File]::Exists($statePath)) { throw "No managed Fastra installation in $InstallRoot." }
    $state = Read-InstallState $statePath

    $running = @(Get-InstalledProcesses)
    if ($CloseRunning) {
        foreach ($process in $running) {
            if ($process.Name -ne 'gdbus' -and !$process.HasExited) { $null = $process.CloseMainWindow() }
        }
        foreach ($process in $running) { if ($process.Name -ne 'gdbus') { $null = $process.WaitForExit(3000) } }
        $running = @(Get-InstalledProcesses)
    }
    # GLib beendet seinen Sitzungsbus kurz nach der letzten Verbindung.
    # Auch andere Anwendungen können ihn nutzen. Daher nur warten.
    if ($running.Count -gt 0 -and !($running | Where-Object Name -ne 'gdbus')) {
        foreach ($process in $running) { $null = $process.WaitForExit(5000) }
        $running = @(Get-InstalledProcesses)
        if ($running | Where-Object Name -eq 'gdbus') {
            throw 'The local session bus is still in use. / Der lokale Sitzungsbus wird noch verwendet.'
        }
    }
    if ($running.Count -gt 0) {
        throw 'Close Fastra and finish any save dialogs before uninstalling. / Fastra und alle Speicherdialoge vor der Deinstallation schliessen.'
    }

    $pointer = Assert-InstallPath 'current-version.txt'
    $disabledPointer = Assert-InstallPath '.fastra-uninstall-version'
    $resumedUninstall = [IO.File]::Exists($disabledPointer)
    $activeVersion = $null
    $activeVersionTouched = $false
    $versions = Assert-InstallPath 'versions'
    $launcher = Join-Path $InstallRoot 'Fastra.exe'
    $pointerHash = Get-PlainFileHash $pointer
    if ([IO.File]::Exists($pointer)) {
        if ($resumedUninstall) { throw 'Both Fastra version pointers exist. Resolve the conflict before uninstalling.' }
        if ($state.legacy -and $pointerHash) {
            $legacyVersion = [IO.File]::ReadAllText($pointer).Trim()
            Assert-Version $legacyVersion
            if ([IO.File]::Exists((Assert-InstallPath "versions/$legacyVersion/$VersionMarker"))) {
                $state.rootFiles['current-version.txt'] = @($pointerHash)
            }
        }
        $null = Assert-OwnedDestination 'current-version.txt' $pointer $state
        $null = Assert-OwnedDestination '.fastra-uninstall-version' $disabledPointer $state
        $state.rootFiles['.fastra-uninstall-version'] = @($pointerHash)
        Save-InstallState $statePath $state
        [IO.File]::Move($pointer, $disabledPointer)
    }
    try {
        if ([IO.File]::Exists($disabledPointer)) {
            $null = Assert-OwnedDestination '.fastra-uninstall-version' $disabledPointer $state
            $activeVersion = [IO.File]::ReadAllText($disabledPointer).Trim()
            Assert-Version $activeVersion
        }
        # Deckt einen Start zwischen der ersten Prozesspruefung und
        # dem Deaktivieren des Launchers ab.
        if (@(Get-InstalledProcesses).Count -gt 0) { throw 'Fastra is still running.' }

        if ([IO.Directory]::Exists($versions)) {
            # Inaktive Versionen zuerst, damit die aktive bei einem frühen Fehler startbar bleibt.
            $directories = Get-ChildItem -LiteralPath $versions -Directory -Force |
                Sort-Object -Property { $_.Name -ceq $activeVersion }
            foreach ($directory in $directories) {
                if ($directory.Name -cnotmatch '\A[0-9]+\.[0-9]+\.[0-9]+\z') { continue }
                $version = $directory.Name
                Assert-Version $version
                $journal = Assert-InstallPath "versions/$version/$VersionMarker"
                if (![IO.File]::Exists($journal)) { continue }
                $contents = Read-Json $journal
                $parents = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
                $isActive = $version -ceq $activeVersion
                if ($isActive) {
                    # Erst die EXE entfernen, damit ein Abbruch keine startbare Version vortäuscht.
                    $activeExe = Assert-InstallPath "versions/$version/fastra-app.exe"
                    if ([IO.File]::Exists($activeExe)) {
                        $hash = (Get-FileHash -LiteralPath $activeExe).Hash
                        if (!($contents.files | Where-Object { $_.path -ieq 'fastra-app.exe' -and $_.sha256 -ceq $hash })) {
                            throw "Fastra cannot verify ownership of $activeExe."
                        }
                        [IO.File]::Delete($activeExe)
                        $activeVersionTouched = $true
                    }
                }
                foreach ($entry in $contents.files) {
                    $path = Assert-InstallPath "versions/$version/$($entry.path)"
                    if ([IO.File]::Exists($path) -and (Get-FileHash -LiteralPath $path).Hash -ceq $entry.sha256) {
                        [IO.File]::Delete($path)
                        if ($isActive) { $activeVersionTouched = $true }
                    }
                    $parent = Split-Path -Parent $path
                    while ($parent -ine $versions) {
                        $null = $parents.Add($parent)
                        $parent = Split-Path -Parent $parent
                    }
                }
                [IO.File]::Delete($journal)
                if ($isActive) { $activeVersionTouched = $true }
                foreach ($parent in ($parents | Sort-Object -Property Length -Descending)) {
                    Remove-EmptyDirectory $parent
                }
            }
            Remove-EmptyDirectory $versions
        }

        # Nur die registrierte Installation dieses Benutzers entfernen.
        Remove-OwnedRegistryKey $AppPathsKey 'AppPaths' $launcher
        Remove-OwnedRegistryKey $UninstallKey 'Uninstall' $launcher
        Remove-OwnedFile 'Fastra.lnk' $Shortcut $state
        foreach ($file in @('Fastra.exe', 'Fastra.exe.old', 'uninstall.ps1', 'uninstall.cmd', 'install-common.ps1')) {
            Remove-OwnedFile $file (Join-Path $InstallRoot $file) $state
        }
        Remove-OwnedFile '.fastra-uninstall-version' $disabledPointer $state
        [IO.File]::Delete($statePath)
        Remove-EmptyDirectory $InstallRoot
    } catch {
        if ((-not $resumedUninstall) -and (-not $activeVersionTouched)) {
            $disabledHash = Get-PlainFileHash $disabledPointer
            if ($disabledHash -and $disabledHash -cin $state.rootFiles['.fastra-uninstall-version'] -and
                ![IO.File]::Exists($pointer) -and $activeVersion -and
                [IO.File]::Exists((Assert-InstallPath "versions/$activeVersion/fastra-app.exe"))) {
                [IO.File]::Move($disabledPointer, $pointer)
            }
        }
        throw
    }
    Write-Host 'Fastra uninstalled / deinstalliert.'
}
