# The large files an update installer leaves out. build.ps1 describes them in build.json, and prepare.ps1
# checks that the installed ones still match before a small update relies on them.

function Get-FolderHash([string[]]$Folders) {
    $lines = foreach ($folder in $Folders) {
        foreach ($file in Get-ChildItem -LiteralPath $folder -Recurse -File -Force) {
            "$($file.FullName.Substring($folder.Length + 1).Replace('\', '/')) $((Get-FileHash -LiteralPath $file.FullName).Hash)"
        }
    }
    [Array]::Sort($lines, [StringComparer]::Ordinal)
    $stream = [IO.MemoryStream]::new([Text.Encoding]::UTF8.GetBytes($lines -join "`n"))
    (Get-FileHash -InputStream $stream).Hash
}

<#
.SYNOPSIS
Whether the installation in App already has every file Build needs. A missing or unreadable file counts as no.
#>
function Test-InstalledAssets([string]$App, $Build) {
    try {
        # An update installer replaces only these folders, so files in any other would stay behind.
        if (Get-ChildItem -LiteralPath "$App\shell" -Directory -Force | Where-Object Name -NotIn 'modules', 'wallpapers') { return $false }
        (Get-FileHash -LiteralPath "$App\waku.msix").Hash -eq $Build.wakuPackage -and
            (Get-FileHash -LiteralPath "$App\IosevkaNerdFont-Regular.ttf").Hash -eq $Build.font -and
            (Get-FolderHash "$App\shell\wallpapers") -eq $Build.wallpapers
    } catch {
        $false
    }
}
