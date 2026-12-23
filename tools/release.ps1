# Build and release rules shared by build.ps1 and .github/workflows/build.yml.
#Requires -Version 7.0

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
        # A development build can come from a source archive without Git.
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

<#
.SYNOPSIS
Names an installer without its extension. An update package leaves out waku, the font, and the wallpapers.
#>
function Get-PackageName($Identity, [ValidateSet('full', 'update')][string]$Package = 'full') {
    $build = switch ($Identity.channel) {
        'dev' { 'aeos' }
        'nightly' {
            if ($Identity.display -cnotmatch '^Nightly (\d{4}\.\d\d\.\d\d) \(([0-9a-f]{7})\)$') { throw 'Invalid Nightly name' }
            "aeos-nightly-$($Matches[1])-$($Matches[2])"
        }
        default { "aeos-$($Identity.version)" }
    }
    if ($Package -eq 'update') { $build += '-update' }
    "$build-$($Identity.architecture)"
}

function Get-ReleaseTagName($Identity) {
    if ($Identity.channel -eq 'nightly') { 'nightly' } else { "v$($Identity.version)" }
}

# Every Nightly manifest has its own name, so publishing one never touches the manifest in use.
function Get-ManifestName($Identity) {
    if ($Identity.channel -eq 'nightly') { "update-$($Identity.commit.Substring(0, 7)).json" } else { 'update.json' }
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
        $names = 'full', 'update' | ForEach-Object { "$(Get-PackageName $expected $_).exe" }
        $installers = @(Get-ChildItem -LiteralPath $package -Filter *.exe)
        if ($installers.Count -ne 2 -or $installers.Name -cnotcontains $names[0] -or $installers.Name -cnotcontains $names[1] -or $installers.Length -contains 0) {
            throw "Unexpected $architecture packages: $($installers.Name -join ', ')"
        }
        foreach ($name in $names) { "$package/$name" }
    }
}

<#
.SYNOPSIS
Describes the installers under Folder for the updater. aeos-update in the Rust workspace reads this. An
update package lists the installed files it relies on.
#>
function Get-UpdateManifest([string]$Root, [string]$Folder, [string]$Type, [string]$Repository) {
    Get-VerifiedPackages $Root $Folder $Type | Out-Null
    $builds = foreach ($architecture in 'x64', 'arm64') { [IO.File]::ReadAllText("$Folder/aeos-$architecture/build.json") | ConvertFrom-Json }
    foreach ($field in 'waku', 'font', 'wallpapers') {
        if (!$builds[0].$field -or $builds[0].$field -cne $builds[1].$field) { throw "The builds don't agree on $field" }
    }
    $identity = $builds[0]
    $packages = foreach ($build in $builds) {
        foreach ($package in 'full', 'update') {
            $name = "$(Get-PackageName $build $package).exe"
            $file = Get-Item -LiteralPath "$Folder/aeos-$($build.architecture)/$name"
            $entry = [ordered]@{
                architecture = $build.architecture
                type = $package
                url = "https://github.com/$Repository/releases/download/$(Get-ReleaseTagName $build)/$name"
                size = $file.Length
                sha256 = (Get-FileHash -LiteralPath $file.FullName).Hash
            }
            if ($package -eq 'update') {
                $entry.requires = [ordered]@{ wakuPackage = $build.wakuPackage; font = $build.font; wallpapers = $build.wallpapers }
            }
            $entry
        }
    }
    [ordered]@{
        format = 1
        channel = $identity.channel
        version = $identity.version
        display = $identity.display
        commit = $identity.commit
        order = $identity.order
        waku = $identity.waku
        packages = $packages
    } | ConvertTo-Json -Depth 4
}

<#
.SYNOPSIS
Signs Manifest with the minisign key in UPDATE_SIGNING_KEY, then checks the signature against the public keys
Aeos trusts. The signature goes beside the manifest, with .sig added.
#>
function Add-ManifestSignature([string]$Manifest, [string]$TrustedKeys) {
    if (!$env:UPDATE_SIGNING_KEY) { throw 'UPDATE_SIGNING_KEY is empty. See Update Signing in AGENTS.md.' }
    $key = [IO.Path]::GetTempFileName()
    try {
        [IO.File]::WriteAllText($key, "$env:UPDATE_SIGNING_KEY`n")
        $null | minisign -S -W -s $key -m $Manifest -x "$Manifest.sig" -t 'Aeos update manifest' | Out-Null
        if ($LASTEXITCODE) { throw 'Could not sign the manifest' }
    } finally { [IO.File]::Delete($key) }
    foreach ($line in [IO.File]::ReadAllLines($TrustedKeys)) {
        $public = $line.Trim()
        if (!$public -or $public.StartsWith('#')) { continue }
        minisign -V -q -P $public -m $Manifest -x "$Manifest.sig" 2>$null | Out-Null
        if (!$LASTEXITCODE) { return }
    }
    [IO.File]::Delete("$Manifest.sig")
    throw "The signing key matches no key in $(Split-Path $TrustedKeys -Leaf)"
}

function Invoke-GitHub {
    $reply = gh @args
    if ($LASTEXITCODE) { throw "gh $($args[0..1] -join ' ') failed" }
    $reply | Out-String
}

<#
.SYNOPSIS
Finds the three checks this workflow ran for the same commit on main. Waits while they run. Returns success,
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
        $checks = @($jobs.jobs | Where-Object name -CIn 'Check shell', 'Check installer', 'Check agent')
        if ($checks.conclusion -ccontains 'failure') { return 'failure' }
        if ($checks.Count -eq 3 -and !($checks | Where-Object status -NE 'completed')) {
            if ($checks | Where-Object conclusion -NE 'success') { return 'none' }
            return 'success'
        }
        if ($run.status -eq 'completed') { return 'none' }
        Start-Sleep -Seconds 15
    }
    'none'
}

<#
.SYNOPSIS
Uploads the files a release lacks or has a different copy of, then waits for GitHub to confirm them all.
#>
function Send-Assets([string]$Repository, $Release, [string[]]$Files) {
    $hashes = [ordered]@{}
    foreach ($file in $Files) { $hashes[$file] = "sha256:$((Get-FileHash -LiteralPath $file).Hash.ToLowerInvariant())" }
    $isUploaded = { param($Assets, $File) $Assets | Where-Object { $_.name -ceq (Split-Path $File -Leaf) -and $_.state -eq 'uploaded' -and $_.digest -eq $hashes[$File] } }
    foreach ($file in $Files) {
        if (!(& $isUploaded $Release.assets $file)) {
            Invoke-GitHub release upload $Release.tag_name $file --clobber --repo $Repository | Out-Null
        }
    }
    $current = Invoke-GitHub api "repos/$Repository/releases/$($Release.id)" | ConvertFrom-Json
    foreach ($file in $Files) {
        if (!(& $isUploaded $current.assets $file)) { throw "GitHub did not confirm $(Split-Path $file -Leaf)" }
    }
}

<#
.SYNOPSIS
Drafts the release for a version tag. Running it again replaces what differs in the draft. A published
release never changes.
#>
function Publish-Draft([string]$Root, [string]$Repository, [string[]]$Files, $Identity) {
    $tag = Get-ReleaseTagName $Identity
    $releases = Invoke-GitHub api "repos/$Repository/releases?per_page=100" | ConvertFrom-Json
    $release = $releases | Where-Object tag_name -CEQ $tag
    if (!$release) {
        $options = @(if ($Identity.channel -eq 'beta') { '--prerelease' })
        Invoke-GitHub release create $tag @Files --repo $Repository --draft --verify-tag --title "Aeos $($Identity.display)" --notes (Get-ReleaseNotes $Root $Identity.version) @options | Out-Null
        return
    }
    if (@($release).Count -ne 1) { throw "Found more than one release for $tag" }
    if (!$release.draft) { throw "$tag is already published" }
    Send-Assets $Repository $release $Files
}

<#
.SYNOPSIS
Replaces the build in the rolling Nightly release. Files lists the installers, the manifest, and its
signature. The previous build stays complete until GitHub confirms the new one and the tag has moved.
Running it again finishes an interrupted publication.
#>
function Publish-Nightly([string]$Root, [string]$Repository, [string[]]$Files, $Identity) {
    $commit = $Identity.commit
    $latest = git -C $Root describe --tags --abbrev=0 --first-parent --match 'v*' $commit
    if ($LASTEXITCODE) { throw 'Could not find the release before this Nightly' }
    $notes = "**Full Changelog**: https://github.com/$Repository/compare/$latest...nightly"
    # An empty list means the tag is missing. Any other failure stops here.
    $refs = Invoke-GitHub api "repos/$Repository/git/matching-refs/tags/nightly" | ConvertFrom-Json
    $published = ($refs | Where-Object ref -CEQ 'refs/tags/nightly').object.sha
    if (!$published) {
        Invoke-GitHub release create nightly @Files --repo $Repository --target $commit --prerelease --latest=false --title 'Aeos Nightly' --notes $notes | Out-Null
        return
    }
    $publishedOrder = [int](git -C $Root rev-list --count --first-parent $published)
    if ($LASTEXITCODE) { throw 'Could not find the published Nightly commit' }
    if ($publishedOrder -gt $Identity.order) { return "Nightly already has the newer build $published" }
    if ($publishedOrder -eq $Identity.order -and $published -ne $commit) { throw "Nightly was built from another history: $published" }

    $manifest = $Files | Where-Object { (Split-Path $_ -Leaf) -ceq (Get-ManifestName $Identity) }
    $signature = "$manifest.sig"
    if (!$manifest -or $Files -notcontains $signature) { throw 'The manifest or its signature is missing' }
    $release = Invoke-GitHub api "repos/$Repository/releases/tags/nightly" | ConvertFrom-Json
    # Once a manifest is up, updaters rely on its installers. A rebuild of the same commit has different
    # bytes, so it must not replace them.
    $isAdvertised = $release.assets | Where-Object { $_.name -ceq (Split-Path $manifest -Leaf) -and $_.state -eq 'uploaded' }
    if (!$isAdvertised) {
        Send-Assets $Repository $release @($Files | Where-Object { $_ -ne $manifest })
        Send-Assets $Repository $release $manifest
    }
    if ($published -ne $commit) {
        Invoke-GitHub api --method PATCH "repos/$Repository/git/refs/tags/nightly" -f "sha=$commit" -F force=true | Out-Null
    }
    # After the tag moves, so GitHub dates the release by its new commit and lists it first.
    Invoke-GitHub release edit nightly --repo $Repository --title 'Aeos Nightly' --notes $notes | Out-Null
    $names = $Files | Split-Path -Leaf
    # Old manifests go first, so none is left pointing at an installer that's gone.
    foreach ($asset in $release.assets | Where-Object name -CNotIn $names | Sort-Object { $_.name -notlike '*.json' }) {
        Invoke-GitHub release delete-asset nightly $asset.name --yes --repo $Repository | Out-Null
    }
}
