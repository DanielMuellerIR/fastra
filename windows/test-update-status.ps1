[CmdletBinding()]
param([Parameter(Mandatory)][int]$EditorProcessId)

# In der aktuellen Installation den Update-Dialog frisch öffnen. Die erste
# Abfrage vor dem Klick ist wichtig: AccessKit kann diesen leeren Namen behalten.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$editor = Get-Process -Id $EditorProcessId
if ($editor.ProcessName -ne 'fastra-app' -or $editor.SessionId -ne (Get-Process -Id $PID).SessionId) {
    throw 'Fastra in der aktuellen Sitzung erforderlich.'
}
$auto = [Windows.Automation.AutomationElement]
# Der modale GTK-Dialog ist in UI Automation nicht zuverlässig ein direktes
# Kind des Desktops. Das Fenster nativ suchen und nur seinen Inhalt auslesen.
if (!('Fastra.UpdateWindow' -as [type])) {
    Add-Type -Namespace Fastra -Name UpdateWindow -MemberDefinition @'
    [System.Runtime.InteropServices.DllImport("user32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode)]
    public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr previous, IntPtr cls, string title);
'@
}
$dialog = @(
    foreach ($title in 'Fastra-Updates', 'Fastra updates') {
        $handle = [IntPtr]::Zero
        while (($handle = [Fastra.UpdateWindow]::FindWindowEx([IntPtr]::Zero, $handle, [IntPtr]::Zero, $title)) -ne [IntPtr]::Zero) {
            $window = $auto::FromHandle($handle)
            if ($window.Current.ProcessId -eq $EditorProcessId) { $window }
        }
    }
)
if ($dialog.Count -ne 1) { throw 'Genau einen Fastra-Update-Dialog öffnen.' }

function Read-Dialog {
    $dialog[0].FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
}

$elements = @(Read-Dialog)
$check = @($elements | Where-Object {
    $_.Current.ControlType -eq [Windows.Automation.ControlType]::Button -and
    $_.Current.Name -in 'Jetzt prüfen', 'Check now'
})
if ($check.Count -ne 1 -or !$check[0].Current.IsEnabled) { throw 'Prüfschaltfläche nicht verfügbar.' }
$expected = @('Diese Version ist aktuell.', 'This version is up to date.')
if ($elements.Current.Name | Where-Object { $_ -in $expected }) { throw 'Dialog vor dem Test neu öffnen.' }
$check[0].GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
$deadline = [DateTime]::UtcNow.AddSeconds(60)
do {
    Start-Sleep -Milliseconds 250
    $names = @((Read-Dialog) | ForEach-Object { $_.Current.Name })
    if ($names | Where-Object { $_ -in $expected }) {
        Write-Output 'PASS: Windows UI Automation meldet die aktuelle Version.'
        return
    }
    if ($names -match '^(Updateprüfung fehlgeschlagen|Update check failed|Neue Version verfügbar|New version available)') {
        throw 'Für diesen Test muss die installierte Version aktuell und der Update-Kanal erreichbar sein.'
    }
} until ([DateTime]::UtcNow -gt $deadline)
throw 'Windows UI Automation meldet auch nach 60 Sekunden keinen aktuellen Versionsstand.'
