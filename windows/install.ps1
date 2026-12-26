[CmdletBinding()]
param([string]$TestRoot)

. "$PSScriptRoot/install-common.ps1" -TestRoot $TestRoot
Add-Type -AssemblyName System.IO.Compression.FileSystem

Invoke-InstallLock {
    $setup = Read-Json "$PSScriptRoot/setup.json"
    Assert-Version $setup.version
    $cpu = @(Get-CimInstance Win32_Processor | Select-Object -ExpandProperty Architecture -Unique)
    if (($setup.arch -ceq 'arm64' -and 12 -notin $cpu) -or
        ($setup.arch -ceq 'x64' -and 9 -notin $cpu -and 12 -notin $cpu) -or
        $setup.arch -cnotin @('arm64', 'x64')) {
        throw 'The package architecture is incompatible with this PC. / Paketarchitektur passt nicht zu diesem PC.'
    }
    $versionPath = Assert-InstallPath "versions/$($setup.version)"
    $statePath = Assert-InstallPath $OwnedMarker
    $launcherPath = Assert-InstallPath 'Fastra.exe'
    $pointer = Assert-InstallPath 'current-version.txt'
    if ([IO.File]::Exists((Assert-InstallPath '.portable'))) {
        throw "Move the existing portable Fastra bundle out of $InstallRoot before installing."
    }
    $state = @{ product = 'Fastra'; arch = $setup.arch; rootFiles = @{}; legacy = $false }
    if ([IO.File]::Exists($statePath)) { $state = Read-InstallState $statePath }
    if ($state.arch -cne $setup.arch) {
        throw 'Use an update for the installed Fastra architecture.'
    }
    $backupLauncher = Assert-InstallPath 'Fastra.exe.old'
    $disabledPointer = Assert-InstallPath '.fastra-uninstall-version'
    $null = Assert-OwnedDestination 'Fastra.exe.old' $backupLauncher $state
    if ([IO.File]::Exists($disabledPointer)) { throw 'Finish the previous Fastra uninstall before installing.' }
    $null = Assert-OwnedDestination '.fastra-uninstall-version' $disabledPointer $state
    Assert-OwnedRegistryKey $AppPathsKey 'AppPaths' $launcherPath
    Assert-OwnedRegistryKey $UninstallKey 'Uninstall' $launcherPath
    $payload = Join-Path $PSScriptRoot 'payload.zip'
    $staging = Join-Path $InstallRoot ('.fastra-stage-' + [Guid]::NewGuid().ToString('N'))
    [IO.Directory]::CreateDirectory($staging) | Out-Null
    try {
        # Dieselben Paketbytes werden geprueft und entpackt.
        $stagedZip = Join-Path $staging 'payload.zip'
        Copy-Item -LiteralPath $payload -Destination $stagedZip
        if ((Get-Item -LiteralPath $stagedZip).Length -ne $setup.size -or
            (Get-FileHash -LiteralPath $stagedZip -Algorithm SHA256).Hash -ine $setup.sha256) {
            throw 'Payload verification failed. / Pruefung der Installationsdatei fehlgeschlagen.'
        }
        $archive = [IO.Compression.ZipFile]::OpenRead($stagedZip)
        try {
            $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
            foreach ($entry in $archive.Entries) {
                if ($entry.FullName -ceq 'Fastra.exe') {
                    Assert-InstallPath 'Fastra.exe' | Out-Null
                } elseif ($entry.FullName.StartsWith('version/', [StringComparison]::Ordinal)) {
                    $relative = $entry.FullName.Substring(8)
                    if ($relative -ieq $VersionMarker) { throw 'Reserved installer metadata filename.' }
                    Assert-InstallPath "versions/$($setup.version)/$relative" | Out-Null
                } else {
                    throw "Unexpected payload entry: $($entry.FullName)"
                }
                if (!$seen.Add($entry.FullName)) { throw "Duplicate file: $($entry.FullName)" }
            }
        } finally {
            $archive.Dispose()
        }
        $expanded = Join-Path $staging 'expanded'
        [IO.Compression.ZipFile]::ExtractToDirectory($stagedZip, $expanded)
        $bundle = Read-Json "$expanded/version/bundle.json"
        if ($bundle.version -cne $setup.version -or $bundle.arch -cne $setup.arch -or $bundle.date -cne $setup.date -or
            ![IO.File]::Exists("$expanded/version/fastra-app.exe") -or ![IO.File]::Exists("$expanded/Fastra.exe")) {
            throw 'Payload metadata mismatch.'
        }
        $versionFiles = @(foreach ($entry in $seen) {
            if ($entry.StartsWith('version/', [StringComparison]::Ordinal)) {
                $relative = $entry.Substring(8)
                @{ path = $relative; sha256 = (Get-FileHash -LiteralPath "$expanded/version/$relative").Hash }
            }
        })
        $scripts = @('uninstall.ps1', 'uninstall.cmd', 'install-common.ps1')
        foreach ($script in $scripts) {
            Copy-Item -LiteralPath (Join-Path $PSScriptRoot $script) -Destination (Join-Path $staging $script)
        }
        Assert-PlainPath $Programs
        [IO.Directory]::CreateDirectory($Programs) | Out-Null
        $shell = New-Object -ComObject WScript.Shell
        $linkPath = Join-Path $Programs ('.fastra-' + [Guid]::NewGuid().ToString('N') + '.lnk')
        try {
            $link = $shell.CreateShortcut($linkPath)
            $link.TargetPath = $launcherPath
            $link.WorkingDirectory = $Programs
            $link.Description = 'Fastra'
            $link.Save()
            $pointerSource = Join-Path $staging 'current-version.txt'
            Write-AtomicText $pointerSource ($setup.version + "`n")
            if ($state.legacy -and [IO.File]::Exists($pointer)) {
                # Der alte Verweis ist ueber ein vorhandenes Versionsmanifest belegbar.
                $legacyVersion = [IO.File]::ReadAllText($pointer).Trim()
                Assert-Version $legacyVersion
                if ([IO.File]::Exists((Assert-InstallPath "versions/$legacyVersion/$VersionMarker"))) {
                    $state.rootFiles['current-version.txt'] = @((Get-PlainFileHash $pointer))
                }
            }
            $null = Assert-OwnedDestination 'current-version.txt' $pointer $state (Get-PlainFileHash $pointerSource)
            $null = Assert-OwnedDestination 'Fastra.exe' $launcherPath $state (Get-PlainFileHash "$expanded/Fastra.exe")
            foreach ($script in $scripts) {
                $null = Assert-OwnedDestination $script (Assert-InstallPath $script) $state (Get-PlainFileHash (Join-Path $staging $script))
            }
            $null = Assert-OwnedDestination 'Fastra.lnk' $Shortcut $state (Get-PlainFileHash $linkPath)
            # Uebernehmbare Altdateien gemeinsam erfassen, bevor der erste Eintrag geaendert wird.
            if ($state.legacy) {
                foreach ($name in @('Fastra.exe', 'current-version.txt') + $scripts) {
                    $hash = Get-PlainFileHash (Assert-InstallPath $name)
                    if ($hash) { $state.rootFiles[$name] = @($hash) }
                }
                $hash = Get-PlainFileHash $Shortcut
                if ($hash) { $state.rootFiles['Fastra.lnk'] = @($hash) }
                $state.legacy = $false
                Save-InstallState $statePath $state
            }
            if ([IO.Directory]::Exists($versionPath)) {
                $existing = Read-Json (Assert-InstallPath "versions/$($setup.version)/$VersionMarker")
                if ($existing.payload -cne $setup.sha256) {
                    throw 'This version already exists with different content. Publish a new version.'
                }
                foreach ($file in $versionFiles) {
                    $installed = Assert-InstallPath "versions/$($setup.version)/$($file.path)"
                    if (![IO.File]::Exists($installed) -or (Get-FileHash -LiteralPath $installed).Hash -cne $file.sha256) {
                        throw "Installed version differs from the payload: $($file.path)"
                    }
                }
            } else {
                @{ payload = $setup.sha256; files = $versionFiles } | ConvertTo-Json -Depth 4 |
                    Set-Content -LiteralPath "$expanded/version/$VersionMarker" -Encoding UTF8
                [IO.Directory]::CreateDirectory((Split-Path -Parent $versionPath)) | Out-Null
                [IO.Directory]::Move("$expanded/version", $versionPath)
            }

            Set-OwnedFile 'Fastra.exe' $launcherPath "$expanded/Fastra.exe" $statePath $state $backupLauncher
            foreach ($script in $scripts) {
                Set-OwnedFile $script (Assert-InstallPath $script) (Join-Path $staging $script) $statePath $state
            }
            if (!(Test-Path -LiteralPath $AppPathsKey)) { New-Item -Path $AppPathsKey | Out-Null }
            Set-Item -LiteralPath $AppPathsKey -Value $launcherPath
            # App Paths erweitert bei ShellExecute den PATH des Launchers.
            # Die DLLs sucht Windows im Verzeichnis der gestarteten Versions-EXE.
            New-ItemProperty -LiteralPath $AppPathsKey -Name 'Path' -Value $InstallRoot -PropertyType String -Force | Out-Null
            $uninstaller = Join-Path $InstallRoot 'uninstall.ps1'
            $powershell = Join-Path $PSHOME 'powershell.exe'
            if (![IO.File]::Exists($powershell)) {
                $powershell = Join-Path ([Environment]::SystemDirectory) 'WindowsPowerShell\v1.0\powershell.exe'
            }
            if (!(Test-Path -LiteralPath $UninstallKey)) { New-Item -Path $UninstallKey | Out-Null }
            New-ItemProperty -LiteralPath $UninstallKey -Name InstallLocation -Value $InstallRoot -PropertyType String -Force | Out-Null
            $uninstallCommand = ('"{0}" -NoProfile -ExecutionPolicy Bypass -File "{1}"' -f $powershell, $uninstaller)
            $values = @{
                DisplayName = 'Fastra'; DisplayVersion = $setup.version; Publisher = 'Daniel Mueller'
                DisplayIcon = $launcherPath
                UninstallString = $uninstallCommand
            }
            foreach ($name in $values.Keys) {
                New-ItemProperty -LiteralPath $UninstallKey -Name $name -Value $values[$name] -PropertyType String -Force | Out-Null
            }
            foreach ($name in @('NoModify', 'NoRepair')) {
                New-ItemProperty -LiteralPath $UninstallKey -Name $name -Value 1 -PropertyType DWord -Force | Out-Null
            }

            Set-OwnedFile 'Fastra.lnk' $Shortcut $linkPath $statePath $state
            # Erst das vollstaendige Paket aktivieren. Laufende Versionen
            # behalten ihre Dateien und koennen regulaer beendet werden.
            Set-OwnedFile 'current-version.txt' $pointer $pointerSource $statePath $state
            Write-Host "Fastra $($setup.version) installed / installiert."
        } finally {
            [IO.File]::Delete($linkPath)
        }
    } finally {
        Remove-Item -LiteralPath $staging -Force -Recurse
    }
}
