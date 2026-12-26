[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Bundle,
    [Parameter(Mandatory)][ValidateSet('arm64', 'x64')][string]$Arch,
    [string]$Version,
    [string]$Python = 'python.exe'
)

. "$PSScriptRoot/common.ps1"
$root = (Resolve-Path -LiteralPath $Bundle).Path
$pythonExe = (Get-Command $Python -CommandType Application | Select-Object -First 1).Source
$launcher = Join-Path $root 'Fastra.exe'
$runtime = $root
if (!(Test-Path -LiteralPath (Join-Path $root '.portable') -PathType Leaf)) {
    $active = [IO.File]::ReadAllText((Join-Path $root 'current-version.txt')).TrimEnd([char[]]"`r`n")
    if ($active.Length -gt 64 -or $active -cnotmatch '\A[0-9]+\.[0-9]+\.[0-9]+\z') {
        throw 'Invalid current-version.txt.'
    }
    $runtime = Join-Path $root "versions/$active"
}
if (!$Version) {
    $Version = (Get-Content -LiteralPath (Join-Path $runtime 'bundle.json') -Raw | ConvertFrom-Json).version
}
if ($Version -cnotmatch '\A[0-9]+\.[0-9]+\.[0-9]+\z') { throw 'Invalid expected version.' }

$cleanPath = "$env:SystemRoot\System32;$env:SystemRoot"
$originalPath = $env:Path
try {
    $env:Path = $cleanPath
    Invoke-Native $pythonExe @("$PSScriptRoot/../tools/windows-native/collect-runtime.py",
        '--verify-only', '--arch', $Arch, '--output', $runtime, '--launcher', $launcher)
    foreach ($program in @((Join-Path $runtime 'fastra-app.exe'), $launcher)) {
        # Das Arbeitsverzeichnis bleibt absichtlich ausserhalb des Bundles.
        # Der Launcher muss seine Ressourcen relativ zur EXE finden.
        $info = [Diagnostics.ProcessStartInfo]::new($program, '--version')
        $info.WorkingDirectory = (Get-Location).ProviderPath
        $info.UseShellExecute = $false
        $info.CreateNoWindow = $true
        $info.RedirectStandardInput = $true
        $info.RedirectStandardOutput = $true
        $info.RedirectStandardError = $true
        foreach ($name in @('GTK_PATH', 'GTK_MODULES', 'GDK_PIXBUF_MODULE_FILE', 'GDK_PIXBUF_MODULEDIR',
                'GSETTINGS_SCHEMA_DIR', 'GIO_EXTRA_MODULES', 'PYTHONPATH', 'FASTRA_NATIVE_RUNTIME',
                'FASTRA_NATIVE_SHADOW_MANIFEST', 'XDG_DATA_DIRS')) {
            $null = $info.EnvironmentVariables.Remove($name)
        }
        $info.EnvironmentVariables['PATH'] = $cleanPath
        $process = [Diagnostics.Process]::Start($info)
        try {
            $process.StandardInput.Close()
            $stdout = $process.StandardOutput.ReadToEndAsync()
            $stderr = $process.StandardError.ReadToEndAsync()
            if (!$process.WaitForExit(30000)) {
                $process.Kill()
                throw "$program --version timed out."
            }
            if (!$stdout.Wait(5000) -or !$stderr.Wait(5000)) { throw "Output pipe did not close: $program" }
            $code = $process.ExitCode
            if ($code -ne 0 -or $stdout.Result.Trim() -cne "Fastra $Version") {
                $status = '0x{0:X8}' -f $code
                throw "$program --version failed ($status). Output: $($stdout.Result) $($stderr.Result)"
            }
            Write-Output "$program --version => Fastra $Version (exit 0)"
        } finally {
            $process.Dispose()
        }
    }
} finally {
    $env:Path = $originalPath
}
