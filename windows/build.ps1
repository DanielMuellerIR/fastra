[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('arm64', 'x64')][string]$Arch,
    [string]$MsysRoot = 'C:\msys64',
    [string]$Runtime,
    [string]$Output = 'windows/out/bin',
    [string]$TargetDir = 'windows/out/cargo'
)

. "$PSScriptRoot/common.ps1"
Push-Location (Split-Path -Parent $PSScriptRoot)
$previousEnvironment = @{}
try {
    $metadata = Get-FastraMetadata
    if (!$Runtime) { $Runtime = "windows/out/runtime/$Arch" }
    $runtimePath = (Resolve-Path -LiteralPath $Runtime).Path
    $prefix = Join-Path $MsysRoot $(if ($Arch -eq 'arm64') { 'clangarm64' } else { 'clang64' })
    $target = if ($Arch -eq 'arm64') { 'aarch64-pc-windows-gnullvm' } else { 'x86_64-pc-windows-gnullvm' }
    $manifest = Get-Content -LiteralPath "$runtimePath/runtime-manifest.json" -Raw | ConvertFrom-Json
    if ($manifest.inputs.arch -cne $Arch) { throw 'Runtime architecture mismatch.' }

    $envValues = @{
        Path = "$prefix/bin;$MsysRoot/usr/bin;$env:Path"
        PKG_CONFIG_PATH = "$runtimePath/sdk/lib/pkgconfig;$prefix/lib/pkgconfig"
        PKG_CONFIG_LIBDIR = "$prefix/lib/pkgconfig"
        PKG_CONFIG = "$prefix/bin/pkg-config.exe"
        PKG_CONFIG_ALLOW_CROSS = '1'
        PKG_CONFIG_SYSROOT_DIR = $null
        CC = 'clang'
        CXX = 'clang++'
        FASTRA_VERSION = $metadata.Version
        FASTRA_VERSION_DATE = $metadata.Date
    }
    $envValues['CARGO_TARGET_' + $target.Replace('-', '_').ToUpperInvariant() + '_LINKER'] = "$prefix/bin/clang.exe"
    foreach ($name in $envValues.Keys) {
        $previousEnvironment[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
        [Environment]::SetEnvironmentVariable($name, $envValues[$name], 'Process')
    }

    $cargo = (Get-Command cargo.exe -CommandType Application | Select-Object -First 1).Source
    $targetPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($TargetDir)
    $flags = @('build', '--locked', '--release', '--target', $target, '--target-dir', $targetPath)
    # Cargo vereinigt Features pro Aufruf. Nur die App braucht die statischen
    # Grammatiken für die Syntaxfaltung.
    Invoke-Native $cargo ($flags + @('-p', 'fastra-linux', '--bin', 'fastra-linux'))
    Invoke-Native $cargo ($flags + @(
        '-p', 'fastra-control', '-p', 'fastra-diff-helper',
        '-p', 'fastra-four-d-runtime', '-p', 'fastra-git',
        '--bin', 'fastra-control', '--bin', 'fastra-diff',
        '--bin', 'fastra-4d-worker', '--bin', 'fastra-git-commit-hook'
    ))
    $previousEncodedRustflags = [Environment]::GetEnvironmentVariable('CARGO_ENCODED_RUSTFLAGS', 'Process')
    try {
        # Cargo bevorzugt CARGO_ENCODED_RUSTFLAGS auch dann, wenn PowerShell
        # beim Setzen auf $null eine leere Variable statt keiner Variable hinterlässt.
        $env:CARGO_ENCODED_RUSTFLAGS = "-C$([char]0x1f)target-feature=+crt-static"
        Invoke-Native $cargo ($flags + @('--manifest-path', 'crates/fastra-win-launcher/Cargo.toml'))
    } finally {
        if ($null -eq $previousEncodedRustflags) {
            Remove-Item Env:CARGO_ENCODED_RUSTFLAGS -ErrorAction SilentlyContinue
        } else {
            [Environment]::SetEnvironmentVariable('CARGO_ENCODED_RUSTFLAGS', $previousEncodedRustflags, 'Process')
        }
    }
    $destination = Join-Path $Output $Arch
    New-Item -ItemType Directory -Force -Path $destination | Out-Null
    $binaries = @{
        'fastra-linux.exe' = 'fastra-app.exe'
        'fastra-control.exe' = 'fastra-control.exe'
        'fastra-diff.exe' = 'fastra-diff.exe'
        'fastra-4d-worker.exe' = 'fastra-4d-worker.exe'
        'fastra-git-commit-hook.exe' = 'fastra-git-commit-hook.exe'
        'fastra-win-launcher.exe' = 'Fastra.exe'
    }
    foreach ($binary in $binaries.Keys) {
        Copy-Item -LiteralPath "$targetPath/$target/release/$binary" -Destination (Join-Path $destination $binaries[$binary])
    }
    $stamp = @{ version = $metadata.Version; date = $metadata.Date; arch = $Arch }
    [IO.File]::WriteAllText(
        (Join-Path (Resolve-Path -LiteralPath $destination).Path 'build.json'),
        ($stamp | ConvertTo-Json -Compress)
    )
    Write-Output $destination
} finally {
    foreach ($name in $previousEnvironment.Keys) {
        [Environment]::SetEnvironmentVariable($name, $previousEnvironment[$name], 'Process')
    }
    Pop-Location
}
