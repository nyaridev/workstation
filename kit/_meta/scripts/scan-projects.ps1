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

#%%%%%%%%%%%%%%%%%%%% .workstation files

# Each project's .workstation: format in _meta/docs/workstation-file.md
$kinds = @("game", "mod", "emulator", "app", "tool", "framework", "suite", "asset-pack", "research", "idea", "external")
$statuses = @("concept", "planning", "researching", "prototyping", "in-development", "released", "maintained", "complete", "on-hold")
$required = @("name", "kind", "stack", "owner", "status", "description", "tags")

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
        $names = @($entry.PSObject.Properties.Name)
        foreach ($field in $required | Where-Object { $names -cnotcontains $_ }) { $invalid += "$label missing '$field'" }
        if ($names -contains "path") { $invalid += "$label remove the path field" }
        foreach ($field in "name","kind","status","description") {
            if ($entry.$field -isnot [string] -or -not "$($entry.$field)".Trim()) { $invalid += "$label expected nonempty $field" }
        }
        foreach ($field in "stack","tags") {
            if ($entry.$field -isnot [array] -or @($entry.$field | Where-Object { $_ -isnot [string] }).Count) {
                $invalid += "$label $field must be an array of strings"
            }
        }
        if ($null -ne $entry.owner -and ($entry.owner -isnot [string] -or $entry.owner -notmatch '^[a-z0-9][a-z0-9-]*$')) {
            $invalid += "$label invalid owner"
        }
        if ($kinds -cnotcontains $entry.kind -or $entry.kind -cne ($project.Kind -replace '^archived ','')) { $invalid += "$label kind disagrees with location" }
        if ($statuses -cnotcontains $entry.status) { $invalid += "$label unknown status" }
        $project.Owner = $entry.owner
		foreach ($tag in @($entry.tags) | Where-Object { $_ -cnotmatch '^[a-z0-9]+(-[a-z0-9]+)*$' }) { $invalid += "${label}: tag '$tag' isn't kebab-case" }
		if ($names -contains "milestones") {
			$i = 0
            if ($entry.milestones -isnot [array]) { $invalid += "$label milestones must be an array" }
            $seen = @{}
            foreach ($milestone in @($entry.milestones)) {
				$i++
				if (-not ($milestone -is [pscustomobject]) -or -not "$($milestone.name)".Trim()) { $invalid += "${label}: milestone $i has no name"; continue }
				$id = "$($milestone.track)|$($milestone.name)"
                if ($seen.ContainsKey($id)) { $invalid += "$label duplicate milestone in track" }
                $seen[$id] = $true
                foreach ($optional in "track","description") {
                    if ($milestone.PSObject.Properties[$optional] -and $milestone.$optional -isnot [string]) {
                        $invalid += "$label milestone $i expects text for $optional"
                    }
                }
                if ($milestone.name -isnot [string]) { $invalid += "$label milestone name must be text" }
                if ($milestone.PSObject.Properties["done"] -and $milestone.done -isnot [bool]) { $invalid += "${label}: milestone '$($milestone.name)': 'done' must be true or false" }
                if (-not $milestone.PSObject.Properties["steps"]) { continue }
                if ($milestone.steps -isnot [array]) { $invalid += "${label}: milestone '$($milestone.name)': steps must be an array"; continue }
                $stepSeen = @{}
                foreach ($step in $milestone.steps) {
                    $where = "${label}: milestone '$($milestone.name)'"
                    if (-not ($step -is [pscustomobject]) -or $step.name -isnot [string] -or -not $step.name.Trim()) { $invalid += "$where has a step without a name"; continue }
                    if ($stepSeen.ContainsKey($step.name)) { $invalid += "$where has two steps named '$($step.name)'" }
                    $stepSeen[$step.name] = $true
                    if ($step.PSObject.Properties["done"] -and $step.done -isnot [bool]) { $invalid += "${where}: step '$($step.name)': 'done' must be true or false" }
                    if ($step.PSObject.Properties["description"] -and $step.description -isnot [string]) { $invalid += "${where}: step '$($step.name)' expects text for description" }
                    if ($step.PSObject.Properties["steps"]) { $invalid += "${where}: step '$($step.name)' can't have steps of its own" }
                }
                $allDone = @($milestone.steps | Where-Object { $_.done -ne $true }).Count -eq 0
                if ($milestone.steps.Count -and ($milestone.done -eq $true) -ne $allDone) { $invalid += "${label}: milestone '$($milestone.name)': 'done' disagrees with its steps" }
			}
		}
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
