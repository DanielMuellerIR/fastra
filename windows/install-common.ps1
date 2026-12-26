param([string]$TestRoot, [string]$UninstallFrom)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$InstallRoot = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Fastra'
$Programs = [Environment]::GetFolderPath('Programs')
$Shortcut = Join-Path $Programs 'Fastra.lnk'
$AppPathsKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\Fastra.exe'
$UninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Fastra'
$OwnedMarker = '.fastra-install.json'
$VersionMarker = '.fastra-files.json'
$TestRootPattern = '\AFastraTest-[0-9A-Za-z-]+\z'

if ($TestRoot) {
    $TestRoot = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($TestRoot).TrimEnd('\')
}
if ($UninstallFrom) {
    $scriptRoot = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($UninstallFrom).TrimEnd('\')
    $boundToScriptRoot = (Split-Path -Leaf $scriptRoot) -cmatch $TestRootPattern
    if (!$boundToScriptRoot) {
        foreach ($marker in @($OwnedMarker, 'current-version.txt', '.fastra-uninstall-version')) {
            if (Test-Path -LiteralPath (Join-Path $scriptRoot $marker)) {
                $boundToScriptRoot = $true
                break
            }
        }
    }
    if ($boundToScriptRoot) {
        if ($TestRoot -and ![string]::Equals($TestRoot, $scriptRoot, [StringComparison]::OrdinalIgnoreCase)) {
            throw 'TestRoot must match the directory containing the installed uninstaller.'
        }
        # Außerhalb des Produktionsordners gelten auch die isolierten Registry- und Verknüpfungspfade.
        if (![string]::Equals($InstallRoot, $scriptRoot, [StringComparison]::OrdinalIgnoreCase)) {
            $TestRoot = $scriptRoot
        }
    }
}
if ($TestRoot) {
    $testName = Split-Path -Leaf $TestRoot
    if ($testName -cnotmatch $TestRootPattern) {
        throw 'Use an isolated test directory named FastraTest-<id>.'
    }
    $InstallRoot = $TestRoot
    $Programs = $TestRoot
    $Shortcut = Join-Path $Programs 'Fastra.lnk'
    $AppPathsKey = "HKCU:\Software\$testName-AppPaths"
    $UninstallKey = "HKCU:\Software\$testName-Uninstall"
}

function Assert-Version([string]$Version) {
    if ($Version.Length -gt 64 -or $Version -cnotmatch '\A[0-9]+\.[0-9]+\.[0-9]+\z') {
        throw 'Invalid Fastra version. / Ungueltige Fastra-Version.'
    }
}

function Assert-PlainPath([string]$Path) {
    $item = Get-Item -LiteralPath $Path -Force -ErrorAction SilentlyContinue
    if ($null -ne $item -and ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Unexpected reparse point: $Path"
    }
}

function Assert-InstallPath([string]$Relative) {
    $parts = $Relative.Split('/')
    if ($Relative -cnotmatch '\A[^/\\:*?"<>|\x00-\x1f]+(?:/[^/\\:*?"<>|\x00-\x1f]+)*\z') {
        throw "Invalid package path: $Relative"
    }
    $path = $InstallRoot
    foreach ($part in $parts) {
        if ($part -match '[. ]$|\A(?:CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\.|\z)') {
            throw "Invalid package path: $Relative"
        }
        $path = Join-Path $path $part
        Assert-PlainPath $path
    }
    return $path
}

function Invoke-InstallLock([scriptblock]$Action) {
    $sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    $mutex = [Threading.Mutex]::new($false, "Global\Fastra.Install.$sid")
    $locked = $false
    try {
        try { $locked = $mutex.WaitOne([TimeSpan]::FromSeconds(10)) }
        catch [Threading.AbandonedMutexException] { $locked = $true }
        if (!$locked) { throw 'Another Fastra install or uninstall is running.' }
        Assert-PlainPath $InstallRoot
        & $Action
    } finally {
        if ($locked) { $mutex.ReleaseMutex() }
        $mutex.Dispose()
    }
}

function Set-AtomicFile([string]$Destination, [string]$Source) {
    Assert-PlainPath $Destination
    if ([IO.File]::Exists($Destination)) {
        [IO.File]::Replace($Source, $Destination, [NullString]::Value)
    } else {
        [IO.File]::Move($Source, $Destination)
    }
}

function Write-AtomicText([string]$Destination, [string]$Text) {
    $temporary = Join-Path (Split-Path -Parent $Destination) ('.fastra-' + [Guid]::NewGuid().ToString('N'))
    try {
        [IO.File]::WriteAllText($temporary, $Text, [Text.UTF8Encoding]::new($false))
        Set-AtomicFile $Destination $temporary
    } finally {
        if ([IO.File]::Exists($temporary)) { [IO.File]::Delete($temporary) }
    }
}

function Read-Json([string]$Path) {
    return (Get-Content -LiteralPath $Path -Raw -Encoding UTF8 | ConvertFrom-Json)
}

function Remove-EmptyDirectory([string]$Path) {
    if ([IO.Directory]::Exists($Path) -and @([IO.Directory]::EnumerateFileSystemEntries($Path)).Count -eq 0) {
        [IO.Directory]::Delete($Path)
    }
}

function Read-InstallState([string]$Path) {
    $data = Read-Json $Path
    if ($data.arch -cnotin @('arm64', 'x64')) { throw 'Invalid Fastra installation marker.' }
    $state = @{ product = 'Fastra'; arch = $data.arch; rootFiles = @{}; legacy = $false }
    if ($null -eq $data.PSObject.Properties['product'] -and @($data.PSObject.Properties).Count -eq 1) {
        # Alte Marker bestaetigen die Installation, enthalten aber keine Dateihashes.
        $state.legacy = $true
        return $state
    }
    if ($data.product -cne 'Fastra') { throw 'Invalid Fastra installation marker.' }
    foreach ($entry in $data.rootFiles.PSObject.Properties) {
        $digests = @($entry.Value)
        if ($digests.Count -eq 0 -or $digests.Count -gt 2 -or
            @($digests | Where-Object { $_ -cnotmatch '\A[0-9A-F]{64}\z' }).Count -ne 0) {
            throw "Invalid Fastra installation hash: $($entry.Name)"
        }
        $state.rootFiles[$entry.Name] = $digests
    }
    return $state
}

function Save-InstallState([string]$Path, [hashtable]$State) {
    $json = @{ product = $State.product; arch = $State.arch; rootFiles = $State.rootFiles }
    Write-AtomicText $Path ($json | ConvertTo-Json -Depth 4 -Compress)
}

function Get-PlainFileHash([string]$Path) {
    $item = Get-Item -LiteralPath $Path -Force -ErrorAction SilentlyContinue
    if ($null -eq $item -or $item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        return $null
    }
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
}

function Assert-OwnedDestination([string]$Name, [string]$Path, [hashtable]$State, [string]$Incoming = '') {
    Assert-PlainPath $Path
    if ([IO.Directory]::Exists($Path)) { throw "A directory occupies the Fastra destination: $Path" }
    if (![IO.File]::Exists($Path)) { return }
    $hash = Get-PlainFileHash $Path
    if ($hash -and ($hash -cin $State.rootFiles[$Name] -or ($State.legacy -and $hash -ceq $Incoming))) {
        return $hash
    }
    throw "Fastra cannot verify ownership of $Path. Move the file aside before retrying. / Eigentum ungeklaert. Datei vor einem erneuten Versuch verschieben."
}

function Set-OwnedFile([string]$Name, [string]$Destination, [string]$Source,
                       [string]$StatePath, [hashtable]$State, [string]$Backup = '') {
    $incoming = Get-PlainFileHash $Source
    if (!$incoming) { throw "Missing Fastra package file: $Source" }
    $previous = Assert-OwnedDestination $Name $Destination $State $incoming
    if ($Backup -and [IO.File]::Exists($Backup)) {
        $null = Assert-OwnedDestination 'Fastra.exe.old' $Backup $State
        if (!$previous) {
            # Ein unterbrochener Launcher-Austausch kann nur die Sicherung hinterlassen.
            [IO.File]::Move($Backup, $Destination)
            $previous = Assert-OwnedDestination $Name $Destination $State $incoming
        } else {
            [IO.File]::Delete($Backup)
        }
    }
    # Beide Hashes sind bei Abbruch ueberpruefbar. Vor dem Austausch wird auch
    # der erwartete Hash des zurueckbehaltenen Launchers festgeschrieben.
    $State.rootFiles[$Name] = @($incoming)
    if ($previous -and $previous -cne $incoming) {
        $State.rootFiles[$Name] += $previous
        if ($Backup) { $State.rootFiles['Fastra.exe.old'] = @($previous) }
    }
    Save-InstallState $StatePath $State
    if ($previous -cne $incoming) {
        if (!$previous) {
            [IO.File]::Move($Source, $Destination)
        } elseif ($Backup) {
            try {
                [IO.File]::Replace($Source, $Destination, $Backup)
            } catch {
                if (![IO.File]::Exists($Destination) -and
                    (Get-PlainFileHash $Backup) -ceq $previous) {
                    [IO.File]::Move($Backup, $Destination)
                }
                throw "Launcher update failed. Close Fastra and retry the installer. Backup if present: $Backup. $($_.Exception.Message)"
            }
        } else {
            [IO.File]::Replace($Source, $Destination, [NullString]::Value)
        }
    }
    $State.rootFiles[$Name] = @($incoming)
    Save-InstallState $StatePath $State
}

function Remove-OwnedFile([string]$Name, [string]$Path, [hashtable]$State) {
    $hash = Get-PlainFileHash $Path
    if ($hash -and $hash -cin $State.rootFiles[$Name]) { [IO.File]::Delete($Path) }
}

function Test-RegistryPath($Value, [string]$Expected) {
    if ($Value -isnot [string] -or $Value -notmatch '\A(?:[A-Z]:[\\/]|[\\/]{2})') { return $false }
    try {
        $actualPath = [IO.Path]::GetFullPath($Value).TrimEnd('\', '/')
        $expectedPath = [IO.Path]::GetFullPath($Expected).TrimEnd('\', '/')
        return [string]::Equals($actualPath, $expectedPath, [StringComparison]::OrdinalIgnoreCase)
    } catch {
        return $false
    }
}

function Test-OwnedRegistryKey($Item, [string]$Kind, [string]$Launcher, [switch]$ForInstall) {
    if ($ForInstall -and $Item.SubKeyCount -ne 0) { return $false }
    $options = [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames
    if ($Kind -eq 'AppPaths') {
        $target = $Item.GetValue('', $null, $options)
        $path = $Item.GetValue('Path', $null, $options)
        return (($ForInstall -and ($null -eq $target -or $target -ceq '')) -or
                (Test-RegistryPath $target $Launcher)) -and
               ($null -eq $path -or (Test-RegistryPath $path $InstallRoot))
    }
    $name = $Item.GetValue('DisplayName', $null, $options)
    $publisher = $Item.GetValue('Publisher', $null, $options)
    return (Test-RegistryPath ($Item.GetValue('InstallLocation', $null, $options)) $InstallRoot) -and
           ($null -eq $name -or ($name -is [string] -and $name -ceq 'Fastra')) -and
           ($null -eq $publisher -or ($publisher -is [string] -and $publisher -cin @('Fastra', 'Daniel Mueller')))
}

function Assert-OwnedRegistryKey([string]$Key, [string]$Kind, [string]$Launcher) {
    if (!(Test-Path -LiteralPath $Key)) { return }
    $item = Get-Item -LiteralPath $Key
    try {
        if (!(Test-OwnedRegistryKey $item $Kind $Launcher -ForInstall)) {
            throw "Fastra cannot verify ownership of registry key ${Key}. / Registry-Schluessel gehoert nicht eindeutig zu Fastra."
        }
    } finally {
        $item.Dispose()
    }
}

function Remove-OwnedRegistryKey([string]$Key, [string]$Kind, [string]$Launcher) {
    if (!(Test-Path -LiteralPath $Key)) { return }
    $item = Get-Item -LiteralPath $Key
    try {
        if (!(Test-OwnedRegistryKey $item $Kind $Launcher)) { return }
        $subkey = $item.Name.Substring('HKEY_CURRENT_USER\'.Length)
    } finally {
        $item.Dispose()
    }

    # Der Besitznachweis bleibt bis zum letzten Wert für einen erneuten Versuch erhalten.
    $names = if ($Kind -eq 'AppPaths') {
        @('Path', '')
    } else {
        @('DisplayName', 'DisplayVersion', 'Publisher', 'DisplayIcon', 'UninstallString',
          'NoModify', 'NoRepair', 'InstallLocation')
    }
    $writable = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($subkey, $true)
    if ($null -eq $writable) { return }
    try {
        foreach ($name in $names) {
            if ($name -in $writable.GetValueNames()) {
                $writable.DeleteValue($name, $false)
            }
        }
        $empty = ($writable.SubKeyCount -eq 0 -and $writable.ValueCount -eq 0)
    } finally {
        $writable.Dispose()
    }
    if ($empty) {
        # DeleteSubKey lehnt auch einen inzwischen hinzugekommenen Unterschlüssel ab.
        [Microsoft.Win32.Registry]::CurrentUser.DeleteSubKey($subkey, $false)
    }
}
