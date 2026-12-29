<#
	Lists the projects in the workstation and checks each one's .workstation file.

	  (no options)          Read metadata only
      -GitStatus          Check direct and nested repositories without printing remote URLs
      -Details            Inspect home maps, nested repositories and sandbox ages
	  -Category games       Only one top-level folder (games, mods, emulators, apps, tools, frameworks, assets, ideas, research,
	                        external, sandbox, archive)
	  -Root D:/Old         Inventory of another tree instead: repos up to five levels deep, no
	                        .workstation check (to see a folder before moving it in)
	  -Json                 Print the result as JSON

	A project is found by its place: games/<engine>/<game>/, mods/<game>/, emulators/<game>/, apps/<type>/<name>/, tools/<name>/,
	frameworks/<name>/ (a suite when it isn't a repo itself), assets/packs/<name>/, ideas/<name>/,
	research/<name>/, external/<owner>/<repo>/, sandbox/<name>/, and the same shapes under archive/.

	Each project's .workstation (in its main folder) is read and checked; sandbox experiments get none, and archived
	folders aren't flagged for having none.

	With -Details it also checks that each game home, mod home, emulator home and suite lists, in its AGENTS.md, every
	folder below it that has its own agent files (.agents/rules/instructions.md), since those don't load from there.
#>
param(
	[string]$Root,
	[string]$Category,
	[switch]$Json,
    [switch]$GitStatus,
    [switch]$Details
)

$ErrorActionPreference = "Stop"

$workspace = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$inventory = [bool]$Root
if ($inventory -and $Category) { throw "Use either -Root or -Category." }
if ($Category -and $Category -notin @("apps","tools","games","emulators","mods","frameworks","assets","ideas","external","sandbox","archive","research")) {
    throw "Unknown category. Use a top-level category and filter tags or engines in JSON."
}
if (-not $Root) { $Root = $workspace }
$Root = [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath($Root))

if (-not (Test-Path -LiteralPath $Root -PathType Container) -or (Get-Item -LiteralPath $Root -Force).LinkType) {
    throw "Choose an accessible root folder without links."
}
$repositoryStatus = [Collections.Generic.Dictionary[string,object]]::new([StringComparer]::Ordinal)
$skipped = [Collections.Generic.HashSet[string]]::new()
$skipNames = @("node_modules", ".venv", "venv", "__pycache__", ".godot", "target", ".git", "Library", "Temp", "obj", "_dump")
$results = [System.Collections.Generic.List[object]]::new()

#%%%%%%%%%%%%%%%%%%%% Helpers

# The path from the scanned root, with forward slashes and a trailing slash
function Get-Relative([string]$path) { ([IO.Path]::GetRelativePath($Root, $path) -replace "\\", "/") + "/" }

function Test-Repo([string]$path) { Test-Path -LiteralPath (Join-Path $path ".git") }

# The visible sub-folders of a folder, or nothing when it doesn't exist
function Get-Children([string]$path) {
	if (-not (Test-Path -LiteralPath $path -PathType Container)) { return @() }
    if ((Get-Item -LiteralPath $path -Force).LinkType) { [void]$skipped.Add((Get-Relative $path)); return @() }
	@(Get-ChildItem -LiteralPath $path -Directory -Force | Where-Object { if ($_.LinkType) { [void]$skipped.Add((Get-Relative $_.FullName)); return $false }; $_.Name -notmatch "^[_.]" -and $skipNames -notcontains $_.Name })
}

# Git repos under a folder (not inside other repos), up to a depth
function Find-Repos([string]$path, [int]$depth) {
	if ($depth -lt 0) { return }
	try { $folders = Get-ChildItem -LiteralPath $path -Directory -Force -ErrorAction Stop }
    catch { [void]$skipped.Add((Get-Relative $path)); return }
    foreach ($dir in $folders) {
        if ($dir.LinkType) { [void]$skipped.Add((Get-Relative $dir.FullName)); continue }
		if ($dir.Name.StartsWith("_") -or $skipNames -contains $dir.Name) { continue }
		if (Test-Repo $dir.FullName) { $dir.FullName; continue }
		Find-Repos $dir.FullName ($depth - 1)
	}
}

# The newest file change in a folder, skipping dependency folders
function Get-LastChange([string]$path) {
    $newest = (Get-Item -LiteralPath $path).LastWriteTime
    $pending = [Collections.Generic.Stack[string]]::new()
    $pending.Push($path)
    while ($pending.Count) {
        foreach ($entry in Get-ChildItem -LiteralPath $pending.Pop() -Force -ErrorAction SilentlyContinue) {
            if ($entry.LinkType -or $skipNames -contains $entry.Name) { continue }
            if ($entry.PSIsContainer) { $pending.Push($entry.FullName) }
            elseif ($entry.LastWriteTime -gt $newest) { $newest = $entry.LastWriteTime }
        }
    }
    return $newest
}

# Folders below a home or suite with their own instructions, in the .agents/ layout
function Find-InstructionFolders([string]$path, [int]$depth) {
	if ($depth -lt 0) { return }
	try { $folders = Get-ChildItem -LiteralPath $path -Directory -Force -ErrorAction Stop }
    catch { [void]$skipped.Add((Get-Relative $path)); return }
    foreach ($dir in $folders) {
        if ($dir.LinkType) { [void]$skipped.Add((Get-Relative $dir.FullName)); continue }
		if ($dir.Name.StartsWith("_") -or $skipNames -contains $dir.Name -or @(".agents", ".github", ".vscode", ".idea") -contains $dir.Name) { continue }
		$own = @("AGENTS.md", ".agents\rules", ".agents\skills", ".agents\knowledge") |
			Where-Object { Test-Path -LiteralPath (Join-Path $dir.FullName $_) }
		if ($own) { $dir.FullName }
		Find-InstructionFolders $dir.FullName ($depth - 1)
	}
}

function Get-RepositoryStatus([string]$path) {
    $relative = Get-Relative $path
    if ($repositoryStatus.ContainsKey($relative)) { return $repositoryStatus[$relative] }
    $item = [pscustomobject]@{ Path=$relative; Branch=""; Dirty=$null; Unpushed=$null; GitIssue="" }
    $repositoryStatus.Add($relative, $item)
    try {
        $marker = Get-Item -LiteralPath (Join-Path $path '.git') -Force
        if ($marker.LinkType -or -not $marker.PSIsContainer) {
            $item.GitIssue = 'Linked repository metadata needs separate review'
            return $item
        }
        $status = @(git --no-optional-locks -c core.fsmonitor=false -C $path status --porcelain=v2 --branch 2>$null)
        if ($LASTEXITCODE) { throw 'status failed' }
        $item.Dirty = 0
        foreach ($line in $status) {
            if ($line -match '^# branch.head (.+)') { $item.Branch = $Matches[1] }
            elseif ($line -match '^# branch.ab \+(\d+) ') { $item.Unpushed = [int]$Matches[1] }
            elseif (-not $line.StartsWith('# ')) { $item.Dirty++ }
        }
    } catch { $item.GitIssue = "Git status unavailable"; $item.Dirty = $null; $item.Unpushed = $null }
    return $item
}

function Add-Project([string]$path, [string]$kind, [string]$shape) {
    $branch = ""; $dirty = $null; $unpushed = $null; $issue = ""
    $inner = @()
    if ($GitStatus -or $Details) {
        if (Test-Repo $path) {
            if ($GitStatus) {
                $info = Get-RepositoryStatus $path
                $branch = $info.Branch; $dirty = $info.Dirty; $unpushed = $info.Unpushed; $issue = $info.GitIssue
            }
        } elseif ($Details -or $shape -in @("game home","mod home","emulator home","suite")) {
            $inner = @(foreach ($repo in Find-Repos $path 2) {
                Get-Relative $repo
                if ($GitStatus) { [void](Get-RepositoryStatus $repo) }
            })
        }
    }
	$changed = if ($Details -and $kind -eq "sandbox") { (Get-LastChange $path).ToString("yyyy-MM-dd") } else { "" }
	$results.Add([pscustomobject]@{
		Path       = Get-Relative $path
		Name        = ""
		Kind       = $kind
		Status      = ""
		Description = ""
		Tags        = ""
		Shape      = $shape
		Branch     = $branch
		Dirty      = $dirty
		Unpushed   = $unpushed
		Owner      = $null
		Changed    = $changed
		GitIssue   = $issue
		Repos      = $inner -join ", "
	})
}

# Applies the workspace's project shapes under a base folder (the root, or archive/)
function Find-Projects([string]$base, [bool]$archived) {
	$prefix = if ($archived) { "archived " } else { "" }
	$wanted = { param($top) $archived -or -not $Category -or $Category -eq $top }
	if (& $wanted "games") {
		foreach ($engine in Get-Children (Join-Path $base "games")) {
			foreach ($game in Get-Children $engine.FullName) { Add-Project $game.FullName "${prefix}game" "game home" }
		}
	}
	if (& $wanted "mods") {
		foreach ($modHome in Get-Children (Join-Path $base "mods")) { Add-Project $modHome.FullName "${prefix}mod" "mod home" }
	}
	if (& $wanted "emulators") {
		foreach ($emuHome in Get-Children (Join-Path $base "emulators")) { Add-Project $emuHome.FullName "${prefix}emulator" "emulator home" }
	}
	if (& $wanted "apps") {
		foreach ($type in Get-Children (Join-Path $base "apps")) {
			foreach ($app in Get-Children $type.FullName) { Add-Project $app.FullName "${prefix}app" "repo" }
		}
	}
	if (& $wanted "tools") {
		foreach ($tool in Get-Children (Join-Path $base "tools")) { Add-Project $tool.FullName "${prefix}tool" "repo" }
	}
	if (& $wanted "frameworks") {
		foreach ($framework in Get-Children (Join-Path $base "frameworks")) {
			if (Test-Repo $framework.FullName) { Add-Project $framework.FullName "${prefix}framework" "repo"; continue }
			Add-Project $framework.FullName "${prefix}suite" "suite"
			foreach ($repo in Find-Repos $framework.FullName 1) { Add-Project $repo "${prefix}framework" "repo" }
		}
	}
	if ((& $wanted "assets") -and (Test-Path -LiteralPath (Join-Path $base assets)) -and -not (Get-Item -LiteralPath (Join-Path $base assets) -Force).LinkType) {
		foreach ($pack in Get-Children (Join-Path $base "assets\packs")) { Add-Project $pack.FullName "${prefix}asset-pack" "plain" }
	}
	if (& $wanted "ideas") {
		foreach ($idea in Get-Children (Join-Path $base "ideas")) { Add-Project $idea.FullName "${prefix}idea" "plain" }
	}
	if (& $wanted "research") {
		foreach ($study in Get-Children (Join-Path $base "research")) { Add-Project $study.FullName "${prefix}research" "plain" }
	}
	if (& $wanted "external") {
		foreach ($owner in Get-Children (Join-Path $base "external")) {
			foreach ($repo in Get-Children $owner.FullName) { Add-Project $repo.FullName "${prefix}external" "repo" }
		}
	}
}

#%%%%%%%%%%%%%%%%%%%% Scan

if ($inventory) {
	foreach ($repo in Find-Repos $Root 4) { Add-Project $repo "repo" "repo" }
}
else {
	Find-Projects $Root $false
	$archive = Join-Path $Root "archive"
    if ((-not $Category -or $Category -eq "archive") -and (Test-Path -LiteralPath $archive) -and -not (Get-Item -LiteralPath $archive -Force).LinkType) {
        Find-Projects $archive $true
    }
	if (-not $Category -or $Category -eq "sandbox") {
		foreach ($experiment in Get-Children (Join-Path $Root "sandbox")) { Add-Project $experiment.FullName "sandbox" "plain" }
	}
}

#%%%%%%%%%%%%%%%%%%%% The .workstation format

# What's wrong with a project's file, each problem with its place. The Workstation app says the same about the same files.
$kinds = @("game", "mod", "emulator", "app", "tool", "framework", "suite", "asset-pack", "research", "idea", "external")
$statuses = @("concept", "planning", "researching", "prototyping", "in-development", "released", "maintained", "complete", "on-hold")

function Test-Text($value) { $value -is [string] -and $value.Trim().Length -gt 0 }

function Test-Field($object, [string]$key) { @($object.PSObject.Properties.Name) -ccontains $key }

function Get-TextProblems($object, [string]$at, [string]$key, [switch]$Optional) {
	if (-not (Test-Field $object $key)) { if (-not $Optional) { "$at`"$key`" is missing" } }
	elseif (-not (Test-Text $object.$key)) { "$at`"$key`" must be text, and not empty" }
}

function Get-ChoiceProblems($object, [string]$key, [string[]]$allowed) {
	$wrong = @(Get-TextProblems $object "" $key)
	if ($wrong.Count) { $wrong } elseif ($allowed -cnotcontains $object.$key) { "`"$key`" can't be `"$($object.$key)`"" }
}

function Get-TextsProblems($object, [string]$key) {
	if (-not (Test-Field $object $key)) { "`"$key`" is missing" }
	elseif ($object.$key -isnot [array] -or @($object.$key | Where-Object { -not (Test-Text $_) }).Count) { "`"$key`" must be a list of texts" }
}

function Get-DoneProblems($object, [string]$at) {
	if (-not (Test-Field $object "done")) { "$at`"done`" is missing" }
	elseif ($object.done -isnot [bool]) { "$at`"done`" must be true or false" }
}

function Get-UnknownProblems($object, [string]$at, [string[]]$known) {
	foreach ($key in $object.PSObject.Properties.Name) { if ($known -cnotcontains $key) { "$at`"$key`" isn't a known field" } }
}

# The tracks of a file, the milestones of a track or the steps of a milestone; $what is one of them.
function Get-ListProblems($object, [string]$at, [string]$key, [string]$what) {
	if (-not (Test-Field $object $key)) { "$at`"$key`" is missing"; return }
	if ($object.$key -isnot [array] -or -not $object.$key.Count) { "$at`"$key`" must be a list with at least one $what"; return }
	$names = [Collections.Generic.HashSet[string]]::new()
	$around = $at -replace ': $', ', '
	$i = 0
	foreach ($item in $object.$key) {
		$i++
		if ($item -isnot [pscustomobject]) { "$at$what $i must be an object"; continue }
		$named = (Test-Field $item "name") -and (Test-Text $item.name)
		if ($named -and -not $names.Add($item.name)) { "${at}two ${what}s are named `"$($item.name)`"" }
		$here = $around + $(if ($named) { $item.name } else { "$what $i" }) + ": "
		Get-TextProblems $item $here "name"
		Get-TextProblems $item $here "description" -Optional:($what -ne "track")
		switch ($what) {
			"track" {
				Get-ListProblems $item $here "milestones" "milestone"
				Get-UnknownProblems $item $here @("name", "description", "milestones")
			}
			"milestone" {
				$done, $steps = (Test-Field $item "done"), (Test-Field $item "steps")
				if ($done -and $steps) { "${here}has both `"done`" and `"steps`"" }
				elseif ($steps) { Get-ListProblems $item $here "steps" "step" }
				elseif ($done) { Get-DoneProblems $item $here }
				else { "${here}needs `"done`" or `"steps`"" }
				Get-UnknownProblems $item $here @("name", "description", "done", "steps")
			}
			"step" {
				Get-DoneProblems $item $here
				Get-UnknownProblems $item $here @("name", "description", "done")
			}
		}
	}
}

function Get-FileProblems($file) {
	Get-TextProblems $file "" "name"
	Get-ChoiceProblems $file "kind" $kinds
	Get-TextsProblems $file "stack"
	if (-not (Test-Field $file "owner")) { "`"owner`" is missing" }
	elseif ($null -ne $file.owner -and ($file.owner -isnot [string] -or $file.owner -notmatch '\A[a-z0-9][a-z0-9-]*\z')) {
		"`"owner`" must be a GitHub name, `"local`" or null"
	}
	Get-ChoiceProblems $file "status" $statuses
	Get-TextProblems $file "" "description"
	$wrong = @(Get-TextsProblems $file "tags")
	if ($wrong.Count) { $wrong }
	else {
		foreach ($tag in $file.tags) {
			if ($tag -cnotmatch '\A[a-z0-9]+(-[a-z0-9]+)*\z') { "the tag `"$tag`" may only have lowercase letters, digits and dashes" }
		}
	}
	Get-TextProblems $file "" "notes" -Optional
	if (Test-Field $file "tracks") { Get-ListProblems $file "" "tracks" "track" }
	Get-UnknownProblems $file "" @("name", "kind", "stack", "owner", "status", "description", "tags", "notes", "tracks")
}

#%%%%%%%%%%%%%%%%%%%% .workstation files

# Each project's .workstation: format in _meta/docs/workstation-file.md
$files = 0
$invalid = @()
$unregistered = @()
$stale = @()
if (-not $inventory) {
	try {
        $marker = Get-Item -LiteralPath (Join-Path $Root ".workstation") -Force
        if ($marker.LinkType) { throw "linked marker" }
        $version = Get-Content -Raw -LiteralPath $marker.FullName | ConvertFrom-Json -NoEnumerate
        if ($version -isnot [pscustomobject] -or @($version.PSObject.Properties).Count -ne 1 -or
            $version.PSObject.Properties.Name -cne 'version' -or $version.version -isnot [long] -or $version.version -ne 1) { throw "invalid version" }
    } catch { $invalid += '.workstation: expected a plain version 1 workstation marker' }
	foreach ($project in $results | Where-Object { $_.Kind -ne "sandbox" }) {
		$label = "$($project.Path).workstation"
		$file = Join-Path $Root $label
		if (-not (Test-Path -LiteralPath $file)) {
			# Archived folders are never flagged: archive/ also holds leftovers that were never projects
			if ($project.Kind -notlike "archived *") { $unregistered += $project.Path }
			continue
		}
		$files++
        if ((Get-Item -LiteralPath $file -Force).LinkType) { $invalid += "$label linked metadata"; continue }
        try {
            $entry = Get-Content -LiteralPath $file -Raw -Encoding utf8 | ConvertFrom-Json -NoEnumerate -ErrorAction Stop
            if ($entry -isnot [pscustomobject]) { throw "expected an object" }
        } catch { $invalid += "$label expected a valid JSON object"; continue }
		foreach ($problem in Get-FileProblems $entry) { $invalid += "${label}: $problem" }
		if ($kinds -ccontains $entry.kind -and $entry.kind -cne ($project.Kind -replace '^archived ','')) { $invalid += "${label}: `"kind`" disagrees with its place" }
		$project.Owner = $entry.owner
		$project.Name = "$($entry.name)"
		$project.Status = "$($entry.status)"
		$project.Description = "$($entry.description)"
		$project.Tags = @($entry.tags) -join ", "
	}
	$stale = @($results | Where-Object { $Details -and $_.Kind -eq "sandbox" -and ((Get-Date) - [datetime]$_.Changed).Days -ge 60 })
}

#%%%%%%%%%%%%%%%%%%%% Instructions

# Each home or suite's AGENTS.md must name, in backticks, every folder below it with its own instructions
$unlisted = @()
$legacy = @()
if ($Details -and -not $inventory) {
	$homes = $results | Where-Object { @("game home", "mod home", "emulator home", "suite") -contains $_.Shape -and $_.Kind -notlike "archived *" }
	foreach ($project in $homes) {
		$homePath = [IO.Path]::GetFullPath((Join-Path $Root $project.Path)).TrimEnd("\","/")
        $map = Join-Path $homePath 'AGENTS.md'
        $text = ""
        if ((Test-Path -LiteralPath $map -PathType Leaf) -and -not (Get-Item -LiteralPath $map -Force).LinkType) {
            $text = [string](Get-Content -LiteralPath $map -Raw)
        }
        # A local wrapper may still carry part of the map. Report it separately for manual migration.
        $extra = Get-ChildItem -LiteralPath $homePath -File -Filter '*.md' |
            Where-Object { -not $_.LinkType -and $_.Name -cmatch '^[A-Z]+\.md$' -and $_.Name -ne 'AGENTS.md' } |
            Where-Object { (Get-Content -LiteralPath $_.FullName -TotalCount 1) -eq '@AGENTS.md' } |
            ForEach-Object { Get-Content -LiteralPath $_.FullName -Raw } | Out-String
		foreach ($folder in Find-InstructionFolders $homePath 3) {
			$relative = ($folder.Substring($homePath.Length).TrimStart("\","/") -replace "\\", "/") + "/"
			if ($text.Contains("``$relative``")) { continue }
            if ($extra.Contains("``$relative``")) { $legacy += "$($project.Path)$relative" }
            else { $unlisted += "$($project.Path)$relative" }
		}
	}
}

#%%%%%%%%%%%%%%%%%%%% Report

if ($Json) {
	[pscustomobject]@{
		Root         = $Root
		Projects     = $results
		Invalid      = $invalid
		NoFile       = $unregistered
		Stale        = @($stale | ForEach-Object { $_.Path })
		Unlisted     = $unlisted
        LocalOnly    = $legacy
        GitRequested = [bool]$GitStatus
        DetailsRequested = [bool]$Details
        Repositories = @($repositoryStatus.Values | Sort-Object Path)
        Skipped      = @($skipped | Sort-Object)
	} | ConvertTo-Json -Depth 4
	return
}

foreach ($path in $skipped) { Write-Host "  skipped  $path" }
if ($GitStatus -and $repositoryStatus.Count) {
    $repositoryStatus.Values | Sort-Object Path | Format-Table Path, Branch, Dirty, Unpushed, GitIssue -AutoSize |
        Out-String -Width 400 | Write-Host
    Write-Host "Blank counts mean unknown. Status uses local tracking refs only."
}
if ($results.Count -eq 0) { Write-Host "No projects found under $Root." }
else {
	$results | Format-Table Path, Name, Kind, Status, Shape, Branch, Dirty, Unpushed, Owner, Changed, GitIssue, Repos -AutoSize |
		Out-String -Width 400 | Write-Host
}

if (-not $inventory) {
	Write-Host "Registry: $files .workstation file$(if ($files -ne 1) { 's' })"
	foreach ($problem in $invalid) { Write-Host "  invalid          $problem" }
	foreach ($path in $unregistered) { Write-Host "  no .workstation  $path" }
	foreach ($project in $stale) { Write-Host "  stale sandbox  $($project.Path) (last change $($project.Changed))" }
	foreach ($project in $results | Where-Object { $_.Dirty -gt 0 }) { Write-Host "  uncommitted    $($project.Path) ($($project.Dirty) change(s))" }
	foreach ($project in $results | Where-Object { $_.Unpushed -gt 0 }) { Write-Host "  unpushed       $($project.Path) ($($project.Unpushed) commit(s))" }
	if (-not ($invalid -or $unregistered -or $stale)) { Write-Host "  no registry errors among checked records" }
	if (-not $Details) { return }
	Write-Host "Instructions: rules below each home or suite, listed in its AGENTS.md"
	foreach ($path in $unlisted) { Write-Host "  not listed     $path" }
	foreach ($path in $legacy) { Write-Host "  local map only  $path" }
    if (-not ($legacy -or $unlisted)) { Write-Host "  no gaps in the checked instruction maps" }
}
