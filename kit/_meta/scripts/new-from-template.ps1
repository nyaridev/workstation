<#
	Copies one or more templates from _meta/templates into a destination, in order: a later template overwrites an
	earlier one file by file. Placeholders are filled in text files and in file and folder names.

	  -Template game-home,game-godot,godot-project   Template folder names, applied in order
	  -Destination games/godot/mining-game            Target folder (absolute, or relative to the workstation)
	  -Name mining-game                               kebab-case slug: {{Name}}; {{Module}} is its snake_case form
	  -Title "Mining Game"                            Display name: {{Title}} (default: the name in Title Case)
	  -Owner my-user                                  GitHub owner: {{Owner}} (default: local)
	  -Engine "Godot 4.7"                             Engine and version: {{Engine}} (default: empty)
	  -Merge                                          Write only files that don't exist yet (for a folder that has content)
	  -DryRun                                         Print what would be written and change nothing

	Without -Merge it refuses a destination that exists and isn't empty. {{Date}} is today (yyyy-MM-dd).
#>
param(
	[Parameter(Mandatory)][string[]]$Template,
	[Parameter(Mandatory)][string]$Destination,
	[Parameter(Mandatory)][string]$Name,
	[string]$Title,
	[string]$Owner = "local",
	[string]$Engine = "",
	[switch]$Merge,
	[switch]$DryRun
)

$ErrorActionPreference = "Stop"

$workspace = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$templates = Join-Path $workspace "_meta\templates"

# "-Template a,b" from a shell can arrive as one string
$Template = @($Template | ForEach-Object { $_ -split "," } | ForEach-Object { $_.Trim() } | Where-Object { $_ })

if ($Name -cnotmatch '^[a-z0-9]+(-[a-z0-9]+)*$') { throw "The name must be kebab-case (lowercase words joined by '-'), got '$Name'" }
if (-not $Title) { $Title = ($Name -split "-" | ForEach-Object { $_.Substring(0, 1).ToUpper() + $_.Substring(1) }) -join " " }

$values = [ordered]@{
	"{{Name}}"   = $Name
	"{{Title}}"  = $Title
	"{{Module}}" = $Name.Replace("-", "_")
	"{{Owner}}"  = $Owner
	"{{Engine}}" = $Engine
	"{{Date}}"   = (Get-Date -Format "yyyy-MM-dd")
}

# Match tokens once. Quoted formats need escaped string contents.
function Format-Placeholders([string]$text, [string]$extension = "") {
    return [regex]::Replace($text, '\{\{(?:Name|Title|Module|Owner|Engine|Date)\}\}', {
        param($match)
        $value = [string]$values[$match.Value]
        if ($extension -in ".json",".workstation",".py",".godot",".tscn",".toml") {
            $quoted = ConvertTo-Json -InputObject $value -Compress
            return $quoted.Substring(1, $quoted.Length - 2)
        }
        return $value
    })
}
foreach ($value in $values.Values) {
    if ($value -match '[\x00-\x1f]') { throw "Use single-line template values" }
}
function Assert-PlainPath([string]$path) {
    $relative = [IO.Path]::GetRelativePath($workspace, $path)
    if ($relative -eq '.' -or $relative -match '^\.\.([\\/]|$)' -or [IO.Path]::IsPathRooted($relative)) {
        throw "Choose a destination inside this workstation"
    }
    $here = $workspace
    foreach ($part in $relative -split '[\\/]') {
        $here = Join-Path $here $part
        $entry = Get-Item -LiteralPath $here -Force -ErrorAction SilentlyContinue
        if ($entry -and ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw "Refusing link at $here"
        }
    }
}
$Destination = [IO.Path]::GetFullPath($Destination, $workspace)
Assert-PlainPath $Destination
if ((Test-Path -LiteralPath $Destination) -and -not $Merge) {
    if (Get-ChildItem -LiteralPath $Destination -Force | Select-Object -First 1) {
        throw "$Destination exists and isn't empty (pass -Merge to add missing files)"
    }
}

# Files with these extensions get their placeholders filled; anything else is copied byte for byte
$textExtensions = @("", ".md", ".txt", ".json", ".yaml", ".yml", ".toml", ".py", ".bat", ".cmd", ".ps1", ".godot", ".tscn",
	".gd", ".cfg", ".svg", ".gitignore", ".gitattributes", ".gitkeep", ".gdignore", ".workstation", ".lua", ".luau", ".ts", ".html", ".css")

# Plan every write first, so a missing template fails before anything changes
$plan = [ordered]@{}
foreach ($templateName in $Template) {
	if ($templateName -cnotmatch '^[a-z0-9]+(-[a-z0-9]+)*$') { throw "Invalid template name" }
    $source = Join-Path $templates $templateName
    Assert-PlainPath $source
	if (-not (Test-Path -LiteralPath $source)) { throw "There's no template '$templateName' in $templates" }
	foreach ($item in Get-ChildItem -LiteralPath $source -Recurse -Force) {
		if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Linked template entry" }
        $relative = $item.FullName.Substring($source.Length + 1)
        if ($relative -match '\{\{(?!Name\}\}|Module\}\})') { throw "Only slug tokens can appear in paths" }
        $relative = Format-Placeholders $relative
        Assert-PlainPath (Join-Path $Destination $relative)
		$plan[(Join-Path $Destination $relative)] = $item
	}
}

$written = 0
$kept = 0
foreach ($target in $plan.Keys) {
	$item = $plan[$target]
	if ($item.PSIsContainer) {
		if (-not $DryRun) { New-Item -ItemType Directory -Force -Path $target | Out-Null }
		continue
	}
	if ($Merge -and (Test-Path -LiteralPath $target)) {
		$kept++
		Write-Host "  keep   $target"
		continue
	}
	$written++
	Write-Host "  write  $target"
	if ($DryRun) { continue }
	New-Item -ItemType Directory -Force -Path (Split-Path $target -Parent) | Out-Null
    if ($textExtensions -contains $item.Extension.ToLower()) {
        $text = Format-Placeholders ([IO.File]::ReadAllText($item.FullName)) $item.Extension
        $bytes = [Text.Encoding]::UTF8.GetBytes($text)
    } else {
        $bytes = [IO.File]::ReadAllBytes($item.FullName)
    }
    $stream = [IO.File]::Open($target, 'CreateNew', 'Write', 'None')
    try { $stream.Write($bytes, 0, $bytes.Length) } finally { $stream.Dispose() }
}

$verb = if ($DryRun) { "Would write" } else { "Wrote" }
$keptNote = if ($kept) { ", kept $kept existing" } else { "" }
Write-Host "$verb $written file(s)$keptNote in $Destination (templates: $($Template -join ', '))"
