Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Invoke-Native {
    param([string]$Program, [string[]]$Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "$Program exited with code $LASTEXITCODE."
    }
}

function Get-FastraMetadata {
    $metadata = [xml](Get-Content -LiteralPath 'app/Info.plist' -Raw)
    $version = $metadata.SelectSingleNode('/plist/dict/key[.="CFBundleShortVersionString"]/following-sibling::*[1]').InnerText
    $date = $metadata.SelectSingleNode('/plist/dict/key[.="FastraVersionDate"]/following-sibling::*[1]').InnerText
    if ($version -cnotmatch '\A[0-9]+\.[0-9]+\.[0-9]+\z' -or $version.Length -gt 64 -or
        $date -cnotmatch '\A[0-9]{4}-[0-9]{2}-[0-9]{2}\z') {
        throw 'Invalid version or date in app/Info.plist.'
    }
    return @{ Version = $version; Date = $date }
}
