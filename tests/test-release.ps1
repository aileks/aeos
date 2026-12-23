$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\..\tools\release.ps1"

function Assert-Equal($Actual, $Expected, [string]$Message) {
    if ("$Actual" -cne "$Expected") { throw "$Message. Expected $Expected. Got $Actual." }
}
function Assert-Fails([scriptblock]$Action, [string]$Pattern) {
    [string]$message = try { & $Action | Out-Null } catch { $_.Exception.Message }
    if ($message -notmatch $Pattern) { throw "Expected an error matching $Pattern. Got $message." }
}

$project = Split-Path $PSScriptRoot
$root = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
$repository = "$root\repository"
$packages = "$root\packages"
New-Item -ItemType Directory -Path "$repository\agent", $packages | Out-Null

function Set-Version([string]$Version) { [IO.File]::WriteAllText("$repository\agent\Cargo.toml", "[workspace.package]`nversion = `"$Version`"`n") }
function Set-Changelog([string]$Text) { [IO.File]::WriteAllText("$repository\CHANGELOG.md", $Text) }
function Invoke-Git {
    git -C $repository -c user.name=test -c user.email=test@example.invalid -c commit.gpgsign=false -c core.autocrlf=false @args
    if ($LASTEXITCODE) { throw "git $args failed" }
}
function Add-Commit([string]$Message) {
    Invoke-Git add -A
    Invoke-Git commit -q --allow-empty -m $Message
    Invoke-Git rev-parse HEAD
}

try {
    foreach ($version in '1.0.0-beta', '1.0.0-beta.2', '1.0.0-beta.3', '1.0.0-beta.4', '1.0.0-beta.5', '1.0.0-beta.6', '1.0.0-beta.7', '1.0.0-beta.8', '1.0.0-rc') {
        Get-ReleaseNotes $project $version | Out-Null
    }
    $valid = "# Changelog`r`n`r`n## 1.0.0-rc`r`n`r`nSummary.`r`n`r`n### Fixes`r`n`r`n- One`r`n`r`n## 1.0.0-beta.10`r`n`r`nTen`r`n`r`n## 1.0.0-beta.1`r`n`r`nOne`r`n"
    Set-Changelog $valid
    Assert-Equal (Get-ReleaseNotes $repository '1.0.0-rc') "Summary.`n`n### Fixes`n`n- One" 'Expected the whole entry'
    Assert-Equal (Get-ReleaseNotes $repository '1.0.0-beta.1') 'One' 'Expected an exact version match'
    Assert-Fails { Get-ReleaseNotes $repository '1.0.0' } 'Missing changelog entry'
    foreach ($case in @(
        @("## 1.0.0`n`nOne`n`n## 1.0.0`n`nTwo", 'Duplicate'),
        @("## 1.0.0`n`n## 1.0.0-rc`n`nTwo", 'Empty'),
        @("## 1.0.0`n`n### Fixes`n", 'Empty'),
        @("## 1.0.0`n`nOne`n`n## Fixes`n`n- Two", 'Unexpected heading'),
        @("## 1.0.0`n`nOne`n`n## v1.0.0-rc`n`nTwo", 'Unexpected heading')
    )) {
        Set-Changelog $case[0]
        Assert-Fails { Get-ReleaseNotes $repository '1.0.0' } $case[1]
    }
    'Changelog checks passed.'

    Invoke-Git init -q -b main
    Set-Changelog $valid
    Set-Version '1.0.0-beta.10'
    $env:GIT_COMMITTER_DATE = '2026-12-22T23:30:00-05:00'
    $first = Add-Commit 'first'
    Invoke-Git switch -q -c dev
    $side = Add-Commit 'side'
    Invoke-Git switch -q main
    Invoke-Git merge -q --no-ff -m 'promote' dev
    $merge = Invoke-Git rev-parse HEAD
    Invoke-Git update-ref refs/remotes/origin/main HEAD

    $nightly = Get-BuildIdentity $repository nightly x64
    Assert-Equal $nightly.order 2 'Expected only first-parent commits to count'
    Assert-Equal $nightly.commit $merge 'Expected the full commit'
    Assert-Equal $nightly.display "Nightly 2026.12.23 ($($merge.Substring(0, 7)))" 'Expected the UTC commit date'
    Assert-Equal (Get-PackageName $nightly) "aeos-nightly-2026.12.23-$($merge.Substring(0, 7))-x64" 'Unexpected Nightly file name'
    Assert-Equal (Get-PackageName $nightly update) "aeos-nightly-2026.12.23-$($merge.Substring(0, 7))-update-x64" 'Unexpected Nightly update name'
    $beta = Get-BuildIdentity $repository release arm64
    Assert-Equal "$($beta.channel) $($beta.display) $(Get-PackageName $beta)" 'beta Beta 10 aeos-1.0.0-beta.10-arm64' 'Unexpected beta identity'
    $dev = Get-BuildIdentity $repository dev x64
    Assert-Equal "$($dev.display) $($dev.order) $(Get-PackageName $dev)" "Development $($merge.Substring(0, 7))  aeos-x64" 'Unexpected development identity'

    Assert-ReleaseTag $repository 'v1.0.0-beta.10'
    Assert-Fails { Assert-ReleaseTag $repository 'v1.0.0-beta.1' } 'does not match'
    Invoke-Git checkout -q $side
    Assert-Fails { Assert-ReleaseTag $repository 'v1.0.0-beta.10' } 'first-parent history'
    Invoke-Git switch -q main

    foreach ($case in @(@('1.0.0-rc', 'beta RC'), @('1.0.0', 'stable 1.0.0'))) {
        Set-Version $case[0]
        Assert-Fails { Get-BuildIdentity $repository release x64 } 'clean checkout'
        Add-Commit $case[0] | Out-Null
        $identity = Get-BuildIdentity $repository release x64
        Assert-Equal "$($identity.channel) $($identity.display)" $case[1] 'Unexpected release identity'
    }
    Assert-Fails { Assert-ReleaseTag $repository 'v1.0.0' } 'Missing changelog entry'
    Set-Version '1.0'
    Assert-Fails { Get-BuildIdentity $repository dev x64 } 'invalid version'
    Invoke-Git reset -q --hard
    git clone -q --depth 1 "file:///$($repository.Replace('\', '/'))" "$root\shallow"
    Assert-Fails { Get-BuildIdentity "$root\shallow" nightly x64 } 'complete Git history'

    function Set-Packages([string]$Type) {
        foreach ($architecture in 'x64', 'arm64') {
            $folder = "$packages\aeos-$architecture"
            if (Test-Path -LiteralPath $folder) { [IO.Directory]::Delete($folder, $true) }
            [IO.Directory]::CreateDirectory($folder) | Out-Null
            $identity = Get-BuildIdentity $repository $Type $architecture
            $identity += [ordered]@{ waku = '0.13.4'; wakuPackage = "$architecture package"; font = 'font'; wallpapers = 'wallpapers' }
            [IO.File]::WriteAllText("$folder\build.json", ($identity | ConvertTo-Json))
            foreach ($package in 'full', 'update') { [IO.File]::WriteAllText("$folder\$(Get-PackageName $identity $package).exe", "$architecture $package") }
        }
    }
    foreach ($type in 'nightly', 'release') {
        Set-Packages $type
        Assert-Equal @(Get-VerifiedPackages $repository $packages $type).Count 4 'Expected every package'
    }
    [IO.File]::WriteAllText("$packages\aeos-x64\aeos-stale-x64.exe", 'old')
    Assert-Fails { Get-VerifiedPackages $repository $packages release } 'Unexpected x64 packages'
    Set-Packages release
    [IO.File]::WriteAllText("$packages\aeos-arm64\build.json", [IO.File]::ReadAllText("$packages\aeos-x64\build.json"))
    Assert-Fails { Get-VerifiedPackages $repository $packages release } 'Unexpected architecture'
    Set-Packages release
    [IO.File]::Delete("$packages\aeos-arm64\$(Get-PackageName (Get-BuildIdentity $repository release arm64) update).exe")
    Assert-Fails { Get-VerifiedPackages $repository $packages release } 'Unexpected arm64 packages'

    Set-Packages release
    $json = Get-UpdateManifest $repository $packages release test/aeos
    $example = "$project\agent\crates\aeos-update\tests\update.json"
    $json | jq.exe -e -s 'length == 2 and (.[0] | [paths]) == (.[1] | [paths])' $example - | Out-Null
    if ($LASTEXITCODE) { throw 'Expected the fields the updater reads' }
    $manifest = $json | ConvertFrom-Json
    Assert-Equal (($manifest.packages | ForEach-Object { "$($_.architecture) $($_.type)" }) -join ', ') 'x64 full, x64 update, arm64 full, arm64 update' 'Unexpected packages'
    $entry = $manifest.packages[3]
    $file = "$packages\aeos-arm64\$(Split-Path $entry.url -Leaf)"
    Assert-Equal "$($entry.size) $($entry.sha256) $($entry.requires.wakuPackage)" "$((Get-Item $file).Length) $((Get-FileHash $file).Hash) arm64 package" 'Unexpected package details'
    Assert-Equal $entry.url "https://github.com/test/aeos/releases/download/v$($manifest.version)/$(Split-Path $file -Leaf)" 'Unexpected download link'
    $build = "$packages\aeos-arm64\build.json"
    [IO.File]::WriteAllText($build, [IO.File]::ReadAllText($build).Replace('"font"', '"other"'))
    Assert-Fails { Get-UpdateManifest $repository $packages release test/aeos } "don't agree on font"
    Set-Packages release
    Add-Commit 'next' | Out-Null
    Assert-Fails { Get-VerifiedPackages $repository $packages release } 'Unexpected commit'
    'Build identity checks passed.'

    # Stands in for minisign. Its signatures are the key that made them.
    function minisign {
        $options = @{}
        for ($i = 0; $i -lt $args.Count; $i++) { if ($args[$i] -cin '-s', '-x', '-P') { $options["$($args[$i])"] = $args[$i + 1] } }
        $global:LASTEXITCODE = 0
        if ($args -ccontains '-S') { [IO.File]::WriteAllText($options['-x'], [IO.File]::ReadAllText($options['-s']).Trim()) }
        elseif ([IO.File]::ReadAllText($options['-x']) -cne $options['-P']) { $global:LASTEXITCODE = 1 }
    }
    $signed = "$root\signed.json"
    [IO.File]::WriteAllText($signed, '{}')
    [IO.File]::WriteAllText("$root\keys.txt", "# In use`r`nfirst`r`n`r`n# Backup`r`nsecond`r`n")
    $savedKey = $env:UPDATE_SIGNING_KEY
    try {
        foreach ($key in 'first', 'second') {
            $env:UPDATE_SIGNING_KEY = $key
            Add-ManifestSignature $signed "$root\keys.txt"
            Assert-Equal ([IO.File]::ReadAllText("$signed.sig")) $key 'Expected a signature from a trusted key'
        }
        $env:UPDATE_SIGNING_KEY = 'unknown'
        Assert-Fails { Add-ManifestSignature $signed "$root\keys.txt" } 'matches no key in keys.txt'
        if (Test-Path "$signed.sig") { throw 'Expected an untrusted signature to go' }
        $env:UPDATE_SIGNING_KEY = ''
        Assert-Fails { Add-ManifestSignature $signed "$root\keys.txt" } 'UPDATE_SIGNING_KEY is empty'
    } finally {
        $env:UPDATE_SIGNING_KEY = $savedKey
        Remove-Item function:minisign
    }
    'Manifest signing checks passed.'

    # Stands in for the GitHub CLI.
    $calls = [Collections.Generic.List[string]]::new()
    $replies = [Collections.Queue]::new()
    function gh {
        $calls.Add($args -join ' ')
        $script:LASTEXITCODE = 0
        $reply = $replies.Dequeue()
        if ($reply -eq 'fail') { $script:LASTEXITCODE = 1; return }
        $reply
    }
    function Start-Sleep { $script:waits++ }
    function Get-Run([string]$Status = 'completed', [string]$Branch = 'main') { "{`"workflow_runs`":[{`"id`":5,`"head_sha`":`"abc`",`"head_branch`":`"$Branch`",`"event`":`"push`",`"status`":`"$Status`"}]}" }
    function Get-Job([string]$Status, [string]$Conclusion, [string[]]$Finished = @('shell', 'installer')) {
        $jobs = @(@{name = 'Build x64'; status = 'completed'; conclusion = 'success'}, @{name = 'Check agent'; status = $Status; conclusion = $Conclusion})
        foreach ($part in $Finished) { $jobs += @{name = "Check $part"; status = 'completed'; conclusion = 'success'} }
        @{jobs = $jobs} | ConvertTo-Json -Depth 3 -Compress
    }
    foreach ($case in @(
        @('success', 0, (Get-Run), (Get-Job completed success)),
        @('success', 2, (Get-Run in_progress), '{"jobs":[]}', (Get-Run in_progress), (Get-Job in_progress), (Get-Run in_progress), (Get-Job completed success)),
        @('failure', 0, (Get-Run), (Get-Job completed failure)),
        @('failure', 0, (Get-Run in_progress), (Get-Job completed failure @())),
        @('none', 0, (Get-Run), (Get-Job completed cancelled)),
        @('none', 0, (Get-Run), (Get-Job completed success @('shell'))),
        @('none', 0, (Get-Run), '{"jobs":[]}'),
        @('none', 0, '{"workflow_runs":[]}'),
        @('none', 0, (Get-Run completed v1.0.0)),
        @('none', 0, 'fail'),
        @('none', 0, (Get-Run), 'fail')
    )) {
        $replies.Clear()
        foreach ($reply in $case[2..($case.Count - 1)]) { $replies.Enqueue($reply) }
        $waits = 0
        Assert-Equal "$(Get-ChecksResult test/aeos abc) $waits $($replies.Count)" "$($case[0]) $($case[1]) 0" 'Unexpected result for earlier checks'
    }
    Assert-Equal (Get-ChecksResult test/aeos abc ([TimeSpan]::Zero)) 'none' 'Expected a timeout to run the checks'
    'Checks reuse passed.'

    function Get-Release([string[]]$Current, [string]$State = 'uploaded', [bool]$Draft = $false, [string]$Tag = 'nightly') {
        $assets = @(@{name = 'aeos-old-x64.exe'; state = 'uploaded'; digest = 'sha256:0'}, @{name = 'update-0ldc0de.json.sig'; state = 'uploaded'; digest = 'sha256:0'}, @{name = 'update-0ldc0de.json'; state = 'uploaded'; digest = 'sha256:0'})
        foreach ($file in $Current) { $assets += @{name = (Split-Path $file -Leaf); state = $State; digest = "sha256:$((Get-FileHash -LiteralPath $file).Hash.ToLower())"} }
        @{id = 7; tag_name = $Tag; draft = $Draft; assets = $assets} | ConvertTo-Json -Depth 4 -Compress
    }
    function Get-Files([string]$Type, $Identity) {
        $path = "$packages\$(Get-ManifestName $Identity)"
        [IO.File]::WriteAllText($path, 'manifest')
        [IO.File]::WriteAllText("$path.sig", 'signature')
        @(Get-VerifiedPackages $repository $packages $Type) + "$path.sig" + $path
    }
    function Invoke-Publish([scriptblock]$Publish, [string[]]$Answers) {
        $calls.Clear()
        $replies.Clear()
        foreach ($answer in $Answers) { $replies.Enqueue($answer) }
        try { & $Publish } catch { $_.Exception.Message }
        if ($replies.Count) { throw "Expected every reply to be used. Calls: $($calls -join '; ')" }
    }
    function Get-Changes { ($calls | Where-Object { $_ -notmatch '^api repos' } | ForEach-Object { ($_ -split ' ')[0..1] -join ' ' }) -join ', ' }
    function Get-Uploads { @($calls | Where-Object { $_ -match '^release upload' } | ForEach-Object { Split-Path ($_ -split ' ')[3] -Leaf }) }

    Set-Packages release
    $identity = Get-BuildIdentity $repository release x64
    $files = Get-Files release $identity
    $tag = "v$($identity.version)"
    $draft = { Publish-Draft $repository test/aeos $files $identity }
    [IO.File]::WriteAllText("$repository\CHANGELOG.md", "## $($identity.version)`n`nNotes`n")
    Invoke-Publish $draft '[]', '' | Out-Null
    if ($calls[-1] -notmatch "^release create $tag .*update\.json.*--draft --verify-tag --title Aeos $([regex]::Escape($identity.display)) --notes Notes$") { throw "Unexpected draft: $($calls[-1])" }
    Set-Changelog "## $($beta.version)`n`nNotes`n"
    Invoke-Publish { Publish-Draft $repository test/aeos $files $beta } '[]', '' | Out-Null
    if ($calls[-1] -notmatch ' --notes Notes --prerelease$') { throw "Unexpected prerelease: $($calls[-1])" }
    # An interrupted draft can hold installers from an earlier build. The manifest has to match all of them.
    $partial = Get-Release $files[0..2] uploaded $true $tag
    [IO.File]::WriteAllText($files[0], 'rebuilt')
    Invoke-Publish $draft "[$partial]", '', '', '', '', (Get-Release $files uploaded $true $tag) | Out-Null
    Assert-Equal ((Get-Uploads) -join ' ') (($files[0, 3, 4, 5] | Split-Path -Leaf) -join ' ') 'Expected a retry to replace what differs'
    if ((Invoke-Publish $draft "[$(Get-Release $files uploaded $false $tag)]") -notmatch 'already published' -or (Get-Changes)) { throw 'Expected a published release to stay' }
    Invoke-Git checkout -q -- CHANGELOG.md
    'Release draft checks passed.'

    Set-Packages nightly
    $identity = Get-BuildIdentity $repository nightly x64
    $files = Get-Files nightly $identity
    $commit = $identity.commit
    $nightly = { Publish-Nightly $repository test/aeos $files $identity }
    function Get-Ref([string]$Sha) { "[{`"ref`":`"refs/tags/nightly-old`",`"object`":{`"sha`":`"0`"}},{`"ref`":`"refs/tags/nightly`",`"object`":{`"sha`":`"$Sha`"}}]" }
    Invoke-Git update-ref refs/tags/v1.0.0-beta.1 $first
    Invoke-Git update-ref refs/tags/nightly HEAD
    Invoke-Publish $nightly '[]', '' | Out-Null
    Assert-Equal (Get-Changes) 'release create' 'Expected the first Nightly to create the release'
    $link = '--notes \*\*Full Changelog\*\*: https://github\.com/test/aeos/compare/v1\.0\.0-beta\.1\.\.\.nightly$'
    if ($calls[-1] -notmatch $link) { throw "Unexpected Nightly description: $($calls[-1])" }

    $ready = Get-Release $files[0..4]
    $uploads = '', '', '', '', ''
    Invoke-Publish $nightly (@((Get-Ref $first), (Get-Release)) + $uploads + $ready + '' + (Get-Release $files) + '', '', '', '', '') | Out-Null
    Assert-Equal ((Get-Uploads) -join ' ') (($files | Split-Path -Leaf) -join ' ') 'Expected the manifest to go up last'
    $steps = @($calls | Select-Object -Last 5)
    if ($steps[0] -notmatch 'PATCH' -or $steps[1] -notmatch "^release edit .*$link") { throw 'Expected a new tag, then the description' }
    $deleted = $steps[2..4] | ForEach-Object { ($_ -split ' ')[3] }
    Assert-Equal $deleted[0] 'update-0ldc0de.json' 'Expected the old manifest to go first'
    Assert-Equal (($deleted | Sort-Object) -join ' ') 'aeos-old-x64.exe update-0ldc0de.json update-0ldc0de.json.sig' 'Expected the whole old build to go'

    # Stops before, during, and after the uploads.
    foreach ($answers in @('fail'), @((Get-Ref $first), 'fail'), @((Get-Ref $first), (Get-Release), 'fail'),
        (@((Get-Ref $first), (Get-Release)) + $uploads + (Get-Release $files[0..3])),
        (@((Get-Ref $first), (Get-Release)) + $uploads + (Get-Release $files[0..4] starter)),
        (@((Get-Ref $first), (Get-Release)) + $uploads + $ready + 'fail')) {
        [string]$message = Invoke-Publish $nightly $answers
        if ($message -notmatch 'failed|did not confirm' -or (Get-Changes) -match 'edit|--method|delete') { throw "Expected the old Nightly to stay. Got $message." }
        $sent = Get-Uploads
        if ($message -match 'did not confirm' -and $sent -ccontains (Get-ManifestName $identity)) { throw 'Expected no manifest before its installers' }
    }
    # The tag moved, but the job stopped before removing the old build.
    Invoke-Publish $nightly (Get-Ref $commit), (Get-Release $files), '', '', '', '' | Out-Null
    Assert-Equal (Get-Changes) 'release edit, release delete-asset, release delete-asset, release delete-asset' 'Expected a retry to finish the cleanup'
    # The manifest in use describes the first build of this commit, so another one can't replace its installers.
    $live = Get-Release $files
    [IO.File]::WriteAllText($files[0], 'rebuilt')
    Invoke-Publish $nightly (Get-Ref $commit), $live, '', '', '', '' | Out-Null
    Assert-Equal (Get-Uploads).Count 0 'Expected a rebuild to leave the published installers alone'
    $complete = $files
    $files = $files[0..3]
    if ((Invoke-Publish $nightly @(Get-Ref $first)) -notmatch 'signature is missing') { throw 'Expected an unsigned build to stop' }
    $files = $complete

    $newer = Add-Commit 'newer'
    Assert-Equal ((Invoke-Publish $nightly (Get-Ref $newer)) -match 'newer build') 'True' 'Expected a late job to stop'
    Assert-Equal (Get-Changes) '' 'Expected a late job to change nothing'
    'Nightly publication checks passed.'
} finally {
    Remove-Item Env:\GIT_COMMITTER_DATE -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $root -Recurse -Force
}
