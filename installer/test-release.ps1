$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\release.ps1"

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
    foreach ($version in '1.0.0-beta', '1.0.0-beta.2', '1.0.0-beta.3', '1.0.0-beta.4', '1.0.0-beta.5', '1.0.0-beta.6', '1.0.0-beta.7') {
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
            [IO.File]::WriteAllText("$folder\build.json", ($identity | ConvertTo-Json))
            [IO.File]::WriteAllText("$folder\$(Get-PackageName $identity).exe", $architecture)
        }
    }
    foreach ($type in 'nightly', 'release') {
        Set-Packages $type
        Assert-Equal @(Get-VerifiedPackages $repository $packages $type).Count 2 'Expected both packages'
    }
    [IO.File]::WriteAllText("$packages\aeos-x64\aeos-stale-x64.exe", 'old')
    Assert-Fails { Get-VerifiedPackages $repository $packages release } 'Unexpected x64 packages'
    Set-Packages release
    [IO.File]::WriteAllText("$packages\aeos-arm64\build.json", [IO.File]::ReadAllText("$packages\aeos-x64\build.json"))
    Assert-Fails { Get-VerifiedPackages $repository $packages release } 'Unexpected architecture'
    Set-Packages release
    Add-Commit 'next' | Out-Null
    Assert-Fails { Get-VerifiedPackages $repository $packages release } 'Unexpected commit'
    'Build identity checks passed.'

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
    function Get-Job([string]$Status, [string]$Conclusion) { "{`"jobs`":[{`"name`":`"Build x64`",`"status`":`"completed`",`"conclusion`":`"success`"},{`"name`":`"Checks`",`"status`":`"$Status`",`"conclusion`":`"$Conclusion`"}]}" }
    foreach ($case in @(
        @('success', 0, (Get-Run), (Get-Job completed success)),
        @('success', 2, (Get-Run in_progress), '{"jobs":[]}', (Get-Run in_progress), (Get-Job in_progress), (Get-Run in_progress), (Get-Job completed success)),
        @('failure', 0, (Get-Run), (Get-Job completed failure)),
        @('none', 0, (Get-Run), (Get-Job completed cancelled)),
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

    Set-Packages nightly
    $files = @(Get-VerifiedPackages $repository $packages nightly)
    $identity = Get-BuildIdentity $repository nightly x64
    $names = $files | Split-Path -Leaf
    $commit = $identity.commit
    function Get-Ref([string]$Sha) { "[{`"ref`":`"refs/tags/nightly-old`",`"object`":{`"sha`":`"0`"}},{`"ref`":`"refs/tags/nightly`",`"object`":{`"sha`":`"$Sha`"}}]" }
    function Get-Assets([string[]]$Current, [string]$State = 'uploaded') {
        $assets = @(@{name = 'aeos-old-x64.exe'; state = 'uploaded'; digest = 'sha256:0'})
        foreach ($file in $Current) { $assets += @{name = (Split-Path $file -Leaf); state = $State; digest = "sha256:$((Get-FileHash -LiteralPath $file).Hash.ToLower())"} }
        @{assets = $assets} | ConvertTo-Json -Depth 4 -Compress
    }
    function Invoke-Publish([string[]]$Answers) {
        $calls.Clear()
        $replies.Clear()
        foreach ($answer in $Answers) { $replies.Enqueue($answer) }
        try { Publish-Nightly $repository test/aeos $files $identity } catch { $_.Exception.Message }
        if ($replies.Count) { throw "Expected every reply to be used. Calls: $($calls -join '; ')" }
    }
    function Get-Changes { ($calls | Where-Object { $_ -notmatch '^api repos' } | ForEach-Object { ($_ -split ' ')[0..1] -join ' ' }) -join ', ' }

    Invoke-Publish '[]', '' | Out-Null
    Assert-Equal (Get-Changes) 'release create' 'Expected the first Nightly to create the release'
    Invoke-Publish (Get-Ref $first), (Get-Assets), '', '', (Get-Assets $files), '', '', '' | Out-Null
    Assert-Equal (Get-Changes) 'release upload, release upload, release edit, api --method, release delete-asset' 'Expected old installers to go last'
    if ($calls -join "`n" -notmatch "compare/$first\.\.\.$commit") { throw 'Expected a link to the changes' }
    if ($calls[-1] -notmatch 'delete-asset nightly aeos-old-x64\.exe') { throw 'Expected only the old installer to go' }

    foreach ($answers in @('fail'), @((Get-Ref $first), (Get-Assets), 'fail'), @((Get-Ref $first), (Get-Assets), '', '', (Get-Assets $files[0])),
        @((Get-Ref $first), (Get-Assets), '', '', (Get-Assets $files 'starter'))) {
        [string]$message = Invoke-Publish $answers
        if ($message -notmatch 'failed|did not confirm' -or (Get-Changes) -match 'edit|--method|delete') { throw "Expected the old Nightly to stay. Got $message." }
    }
    # The tag moved, but the job stopped before removing the old installer.
    Invoke-Publish (Get-Ref $commit), (Get-Assets $files), (Get-Assets $files), '' | Out-Null
    Assert-Equal (Get-Changes) 'release delete-asset' 'Expected a retry to finish the cleanup'

    $newer = Add-Commit 'newer'
    Assert-Equal ((Invoke-Publish (Get-Ref $newer)) -match 'newer build') 'True' 'Expected a late job to stop'
    Assert-Equal (Get-Changes) '' 'Expected a late job to change nothing'
    Assert-Equal ($names.Count) 2 'Expected two installers'
    'Nightly publication checks passed.'
} finally {
    Remove-Item Env:\GIT_COMMITTER_DATE -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $root -Recurse -Force
}
