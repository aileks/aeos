# Build and release rules shared by build.ps1 and .github/workflows/build.yml. Runs in Windows
# PowerShell on developer PCs and PowerShell 7 on GitHub's runners.

function Get-AeosVersion([string]$Root) {
    $cargo = [IO.File]::ReadAllText("$Root/agent/Cargo.toml")
    if ($cargo -cnotmatch '(?m)^version = "(\d+\.\d+\.\d+(?:-beta\.[1-9]\d*|-rc)?)"\r?$') { throw 'Missing or invalid version in agent/Cargo.toml' }
    $Matches[1]
}

<#
.SYNOPSIS
Returns the text under a version's heading in CHANGELOG.md. Fails if any version heading is malformed.
#>
function Get-ReleaseNotes([string]$Root, [string]$Version) {
    $entries = @{}
    $current = $null
    foreach ($line in [IO.File]::ReadAllLines("$Root/CHANGELOG.md")) {
        if ($line -cmatch '^##(?!#)') {
            if ($line -cnotmatch '^## (\d+\.\d+\.\d+(?:-beta(?:\.[1-9]\d*)?|-rc)?)$') { throw "Unexpected heading in CHANGELOG.md: $line" }
            $current = $Matches[1]
            if ($entries.ContainsKey($current)) { throw "Duplicate changelog entry for $current" }
            $entries[$current] = [Collections.Generic.List[string]]::new()
        } elseif ($current) {
            $entries[$current].Add($line)
        }
    }
    if (!$entries.ContainsKey($Version)) { throw "Missing changelog entry for $Version" }
    $notes = ($entries[$Version] -join "`n").Trim()
    if (!($notes -replace '(?m)^#+ .*$', '').Trim()) { throw "Empty changelog entry for $Version" }
    $notes
}

<#
.SYNOPSIS
Describes the checked-out commit as a build. "order" counts first-parent commits, so it needs the full
history. Development builds have no order and never update.
#>
function Get-BuildIdentity([string]$Root, [string]$Type, [string]$Architecture) {
    $version = Get-AeosVersion $Root
    if ($Type -eq 'dev') {
        $commit = $null
        # Windows PowerShell turns git's stderr into a stopping error, as it does a missing git.
        try { $commit = git -C $Root rev-parse HEAD 2>$null } catch { }
        $display = if ($commit) { "Development $($commit.Substring(0, 7))" } else { 'Development' }
        return [ordered]@{ channel = 'dev'; version = $version; display = $display; commit = $commit; order = $null; architecture = $Architecture }
    }
    $shallow = git -C $Root rev-parse --is-shallow-repository
    if ($LASTEXITCODE -or $shallow -ne 'false') { throw 'Official builds need the complete Git history' }
    $changed = git -C $Root status --porcelain --untracked-files=no
    if ($LASTEXITCODE -or $changed) { throw 'Official builds need a clean checkout' }
    $commit = git -C $Root rev-parse HEAD
    if ($LASTEXITCODE) { throw 'Could not read the commit' }
    $order = [int](git -C $Root rev-list --count --first-parent HEAD)
    if ($LASTEXITCODE) { throw 'Could not count the commits' }
    if ($Type -eq 'nightly') {
        # The commit date, so separate architecture builds agree.
        $time = [DateTimeOffset]::FromUnixTimeSeconds([long](git -C $Root show -s --format=%ct HEAD))
        if ($LASTEXITCODE) { throw 'Could not read the commit date' }
        $date = $time.UtcDateTime.ToString('yyyy.MM.dd', [Globalization.CultureInfo]::InvariantCulture)
        $channel = 'nightly'
        $display = "Nightly $date ($($commit.Substring(0, 7)))"
    } else {
        $channel = if ($version -like '*-*') { 'beta' } else { 'stable' }
        $display = switch -Regex ($version) {
            '-beta\.(\d+)$' { "Beta $($Matches[1])" }
            '-rc$' { 'RC' }
            default { $version }
        }
    }
    [ordered]@{ channel = $channel; version = $version; display = $display; commit = $commit; order = $order; architecture = $Architecture }
}

function Get-PackageName($Identity) {
    $build = switch ($Identity.channel) {
        'dev' { 'aeos' }
        'nightly' {
            if ($Identity.display -cnotmatch '^Nightly (\d{4}\.\d\d\.\d\d) \(([0-9a-f]{7})\)$') { throw 'Invalid Nightly name' }
            "aeos-nightly-$($Matches[1])-$($Matches[2])"
        }
        default { "aeos-$($Identity.version)" }
    }
    "$build-$($Identity.architecture)"
}

<#
.SYNOPSIS
Checks that a tag names the workspace version, has release notes, and is on the first-parent history of main.
#>
function Assert-ReleaseTag([string]$Root, [string]$Tag) {
    $version = Get-AeosVersion $Root
    if ($Tag -cne "v$version") { throw "Tag $Tag does not match version $version in agent/Cargo.toml" }
    Get-ReleaseNotes $Root $version | Out-Null
    $commit = (Get-BuildIdentity $Root release x64).commit
    $history = git -C $Root rev-list --first-parent origin/main
    if ($LASTEXITCODE) { throw 'Could not read the history of main' }
    if ($commit -notin $history) { throw "Tag $Tag is not on the first-parent history of main" }
}

<#
.SYNOPSIS
Returns the installers under Folder after comparing each build.json with the checked-out commit.
#>
function Get-VerifiedPackages([string]$Root, [string]$Folder, [string]$Type) {
    foreach ($architecture in 'x64', 'arm64') {
        $expected = Get-BuildIdentity $Root $Type $architecture
        $package = "$Folder/aeos-$architecture"
        $built = [IO.File]::ReadAllText("$package/build.json") | ConvertFrom-Json
        foreach ($field in $expected.Keys) {
            if ($built.$field -cne $expected[$field]) { throw "Unexpected $field in the $architecture build: $($built.$field)" }
        }
        $installers = @(Get-ChildItem -LiteralPath $package -Filter *.exe)
        if ($installers.Count -ne 1 -or $installers[0].Name -cne "$(Get-PackageName $expected).exe" -or !$installers[0].Length) {
            throw "Unexpected $architecture packages: $($installers.Name -join ', ')"
        }
        $installers[0].FullName
    }
}

function Invoke-GitHub {
    $reply = gh @args
    if ($LASTEXITCODE) { throw "gh $($args[0..1] -join ' ') failed" }
    $reply | Out-String
}

<#
.SYNOPSIS
Finds the Checks job this workflow ran for the same commit on main. Waits while it runs. Returns success,
failure, or none when the result says nothing about the commit.
#>
function Get-ChecksResult([string]$Repository, [string]$Commit, [TimeSpan]$Timeout = [TimeSpan]::FromMinutes(15)) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($clock.Elapsed -lt $Timeout) {
        try {
            $found = Invoke-GitHub api "repos/$Repository/actions/workflows/build.yml/runs?event=push&branch=main&head_sha=$Commit" | ConvertFrom-Json
            $run = $found.workflow_runs | Where-Object {
                $_.head_sha -eq $Commit -and $_.head_branch -eq 'main' -and $_.event -eq 'push'
            } | Sort-Object id -Descending | Select-Object -First 1
            if (!$run) { return 'none' }
            $jobs = Invoke-GitHub api "repos/$Repository/actions/runs/$($run.id)/jobs?filter=latest&per_page=100" | ConvertFrom-Json
        } catch {
            return 'none'
        }
        $checks = $jobs.jobs | Where-Object name -CEQ 'Checks' | Select-Object -First 1
        if ($checks.status -eq 'completed') {
            if ($checks.conclusion -in 'success', 'failure') { return $checks.conclusion }
            return 'none'
        }
        if ($run.status -eq 'completed') { return 'none' }
        Start-Sleep -Seconds 15
    }
    'none'
}

<#
.SYNOPSIS
Replaces the build in the rolling Nightly release. The previous installers stay until GitHub confirms the
new ones and the tag has moved. Running it again finishes an interrupted publication.
#>
function Publish-Nightly([string]$Root, [string]$Repository, [string[]]$Files, $Identity) {
    $commit = $Identity.commit
    $page = "https://github.com/$Repository"
    # An empty list means the tag is missing. Any other failure stops here.
    $refs = Invoke-GitHub api "repos/$Repository/git/matching-refs/tags/nightly" | ConvertFrom-Json
    $published = ($refs | Where-Object ref -CEQ 'refs/tags/nightly').object.sha
    if (!$published) {
        Invoke-GitHub release create nightly @Files --repo $Repository --target $commit --prerelease --latest=false --title 'Aeos Nightly' --notes "[Commits in this build]($page/commits/$commit)" | Out-Null
        return
    }
    $publishedOrder = [int](git -C $Root rev-list --count --first-parent $published)
    if ($LASTEXITCODE) { throw 'Could not find the published Nightly commit' }
    if ($publishedOrder -gt $Identity.order) { return "Nightly already has the newer build $published" }
    if ($publishedOrder -eq $Identity.order -and $published -ne $commit) { throw "Nightly was built from another history: $published" }

    $hashes = @{}
    foreach ($file in $Files) { $hashes[(Split-Path $file -Leaf)] = "sha256:$((Get-FileHash -LiteralPath $file).Hash.ToLowerInvariant())" }
    $assets = (Invoke-GitHub api "repos/$Repository/releases/tags/nightly" | ConvertFrom-Json).assets
    foreach ($file in $Files) {
        $name = Split-Path $file -Leaf
        if (!($assets | Where-Object { $_.name -ceq $name -and $_.digest -eq $hashes[$name] })) {
            Invoke-GitHub release upload nightly $file --clobber --repo $Repository | Out-Null
        }
    }
    $assets = (Invoke-GitHub api "repos/$Repository/releases/tags/nightly" | ConvertFrom-Json).assets
    foreach ($name in $hashes.Keys) {
        if (!($assets | Where-Object { $_.name -ceq $name -and $_.state -eq 'uploaded' -and $_.digest -eq $hashes[$name] })) {
            throw "GitHub did not confirm $name"
        }
    }
    if ($published -ne $commit) {
        # Before the tag moves, because a retry needs the old commit for the link.
        Invoke-GitHub release edit nightly --repo $Repository --title 'Aeos Nightly' --notes "[Changes since the previous Nightly]($page/compare/$published...$commit)" | Out-Null
        Invoke-GitHub api --method PATCH "repos/$Repository/git/refs/tags/nightly" -f "sha=$commit" -F force=true | Out-Null
    }
    foreach ($asset in $assets | Where-Object { !$hashes.ContainsKey($_.name) }) {
        Invoke-GitHub release delete-asset nightly $asset.name --yes --repo $Repository | Out-Null
    }
}
