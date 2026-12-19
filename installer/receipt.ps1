function Get-Receipt {
    $retry = 'Restore %LOCALAPPDATA%\aeos\installation.json from a backup of this installation and retry.'
    $installed = $null
    try {
        if (Test-Path -LiteralPath $receipt) {
            $installed = Get-Content -LiteralPath $receipt -Raw | ConvertFrom-Json
        }
    } catch {
        throw "Cannot read installation.json. $retry"
    }
    # The first installer saved the id with those file properties, as an object holding value.
    $id = if ($installed.id -is [string]) { $installed.id } else { $installed.id.value }
    if ($id -isnot [string] -or !$id -or $id -ne $installId) {
        # A new install can fail before saving its first receipt.
        if ($Rollback) { return $null }
        throw "Missing or mismatched installation.json. $retry"
    }
    if ($installed.shell -isnot [bool] -or $installed.startup -isnot [bool] -or $installed.font -isnot [bool] -or
        !$installed.PSObject.Properties['package'] -or ($null -ne $installed.package -and $installed.package -isnot [string])) {
        throw "Invalid installation.json. $retry"
    }
    $installed
}
