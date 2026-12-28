[CmdletBinding()]
param([Parameter(Mandatory)][string]$Bundle)

# In einer normalen interaktiven Windows-Sitzung ausführen. Die erste
# sichtbare Registerkarte prüfen, bevor ein späterer Tabwechsel sie ersetzt.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$root = (Resolve-Path -LiteralPath $Bundle).Path
if (!(Test-Path -LiteralPath "$root\.portable" -PathType Leaf)) { throw 'Portable bundle required.' }
$session = (Get-Process -Id $PID).SessionId
if (!$session) { throw 'Interactive session required.' }
$work = Join-Path ([IO.Path]::GetTempPath()) ("fastra-open-" + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $work
$exe = Join-Path $root 'fastra-app.exe'
try {
    foreach ($program in 'Fastra.exe', 'fastra-app.exe') {
        $leaf = "Grüße $program.txt"
        $file = Join-Path $work $leaf
        [IO.File]::WriteAllText($file, "Test tastatur")
        $info = [Diagnostics.ProcessStartInfo]::new((Join-Path $root $program), ('"' + $file + '"'))
        $info.UseShellExecute = $false
        $info.WorkingDirectory = $work
        $info.EnvironmentVariables['PATH'] = "$env:SystemRoot\System32;$env:SystemRoot"
        $namespace = [guid]::NewGuid().ToString('N')
        $info.EnvironmentVariables['FASTRA_WINDOWS_TEST_NAMESPACE'] = $namespace
        $info.EnvironmentVariables['FASTRA_WINDOWS_TEST_FIRST_TAB'] = $leaf
        foreach ($kind in 'CONFIG', 'DATA', 'CACHE', 'STATE') {
            $info.EnvironmentVariables["XDG_$($kind)_HOME"] = Join-Path $work "$kind-$program"
        }
        $firstTab = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::ManualReset, "Local\FastraFirstTab-$namespace")
        try { $start = [Diagnostics.Process]::Start($info) } catch { $firstTab.Dispose(); throw }
        $app = $null
        try {
            if ($program -eq 'fastra-app.exe') {
                $app = $start
            } else {
                if (!$start.WaitForExit(15000) -or $start.ExitCode -ne 0) { throw 'Launcher failed.' }
                # Auch bei gleichzeitig laufenden Sitzungen nur das eigene Kind schließen.
                $child = Get-CimInstance Win32_Process -Filter "ParentProcessId=$($start.Id) AND Name='fastra-app.exe'" |
                    Where-Object { $_.SessionId -eq $session -and $_.ExecutablePath -eq $exe -and $_.CommandLine.Contains($file) }
                if (@($child).Count -ne 1) { throw 'No unique editor process.' }
                $app = Get-Process -Id $child.ProcessId
            }
            # Get-Process liefert beim Launcher ein fremdes Kind. Den Handle
            # vor dem Schließen halten, damit der Exitcode danach lesbar bleibt.
            $null = $app.Handle
            $deadline = [DateTime]::UtcNow.AddSeconds(60)
            $seen = 0
            do {
                Start-Sleep -Milliseconds 150
                $app.Refresh()
                if ($app.HasExited) { throw "Editor exited: $($app.ExitCode)" }
                if ($app.MainWindowHandle -eq [IntPtr]::Zero -or $app.MainWindowTitle -ne 'Fastra') { continue }
                $window = [Windows.Automation.AutomationElement]::FromHandle($app.MainWindowHandle)
                $elements = $window.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
                $names = @($elements | ForEach-Object { $_.Current.Name })
                if ($names -contains 'Unbenannt' -or $names -contains 'Untitled') { throw "Unexpected empty tab: $program" }
                if ($names -contains $leaf) { $seen++ }
            } until ($seen -ge 2 -or [DateTime]::UtcNow -gt $deadline)
            if ($seen -lt 2) { throw "Missing document tab: $leaf" }
            if (!$firstTab.WaitOne(0)) { throw "Wrong active tab on first display: $program" }
            if ([IO.File]::ReadAllText($file) -cne 'Test tastatur') { throw 'File changed.' }
        } finally {
            $firstTab.Dispose()
            if ($app -and !$app.HasExited) {
                if (!$app.CloseMainWindow() -or !$app.WaitForExit(15000)) { throw "Could not close $program" }
            }
        }
        try {
            if ($app.ExitCode -ne 0) { throw "Editor failed: $program ($($app.ExitCode))" }
        } finally {
            if ($app -and $app -ne $start) { $app.Dispose() }
            $start.Dispose()
        }
        Write-Output "PASS $program - $leaf"
    }
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force
}
