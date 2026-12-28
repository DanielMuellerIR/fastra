[CmdletBinding()]
param(
    [ValidateSet('arm64', 'x64')][string[]]$Arch = @('arm64', 'x64'),
    [string]$MsysRoot = 'C:\msys64',
    [string]$Binaries = 'windows/out/bin',
    [string]$Runtime = 'windows/out/runtime',
    [Parameter(Mandatory)][string]$WebView2Root,
    [Parameter(Mandatory)][string]$WebView2License,
    [Parameter(Mandatory)][string]$BaseUrl,
    [switch]$OfflineTest,
    [string]$Output = 'windows/out/release',
    [string]$LicenseOverrides,
    [string]$SourceCache,
    [string]$MsysSourceLock,
    [string]$WebView2Package,
    [string]$SigningKey,
    [string]$OpenSSL = 'openssl'
)

. "$PSScriptRoot/common.ps1"
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $python = (Get-Command python.exe -CommandType Application | Select-Object -First 1).Source
    $arguments = @('tools/windows-native/package-release.py', '--msys-root', $MsysRoot,
        '--binaries', $Binaries, '--runtime', $Runtime, '--webview2-root', $WebView2Root,
        '--webview2-license', $WebView2License, '--base-url', $BaseUrl, '--output', $Output)
    if ($OfflineTest) { $arguments += '--offline-test' }
    foreach ($target in $Arch) { $arguments += @('--arch', $target) }
    if ($LicenseOverrides) { $arguments += @('--license-overrides', $LicenseOverrides) }
    if ($SourceCache) { $arguments += @('--source-cache', $SourceCache) }
    if ($MsysSourceLock) { $arguments += @('--msys-source-lock', $MsysSourceLock) }
    if ($WebView2Package) { $arguments += @('--webview2-package', $WebView2Package) }
    if ($SigningKey) { $arguments += @('--signing-key', $SigningKey, '--openssl', $OpenSSL) }
    Invoke-Native $python $arguments
} finally {
    Pop-Location
}
