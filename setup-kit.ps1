<#
	Sets up a new workstation from the starter kit, the same way the app's "Set up a new one" does.

	  pwsh -NoProfile -File setup-kit.ps1 -Destination D:/WORKSTATION

	Copies every file from kit/ under its real name (dot-agents/ -> .agents/, AGENTS.kit.md -> AGENTS.md) plus
	docs/workstation-file.md as _meta/docs/workstation-file.md. Never overwrites a file that's already there, so it's safe to run on a folder that has content. Requires PowerShell 7.
#>
param(
	[Parameter(Mandatory)][string]$Destination
)

$ErrorActionPreference = "Stop"

$kit = Join-Path $PSScriptRoot "kit"
$Destination = [IO.Path]::GetFullPath($Destination)
function Assert-PlainDestination([string]$path) {
    $entry = Get-Item -LiteralPath $path -Force -ErrorAction SilentlyContinue
    if ($entry -and ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Choose a destination without links: $path"
    }
}

function Assert-KitTarget([string]$relative) {
    Assert-PlainDestination $Destination
    $path = $Destination
    foreach ($part in $relative.Split('/')) {
        if ($part -in @('', '.', '..') -or $part.Contains(':')) { throw "Invalid kit name $relative" }
        $path = Join-Path $path $part
        Assert-PlainDestination $path
    }
}

Assert-KitTarget '.workstation'
$marker = Join-Path $Destination '.workstation'
if (Test-Path -LiteralPath $marker) {
    $record = [System.Text.Json.JsonDocument]::Parse([IO.File]::ReadAllText($marker), [System.Text.Json.JsonDocumentOptions]::new())
    try {
        $fields = @($record.RootElement.EnumerateObject())
        if ($fields.Count -ne 1 -or $fields[0].Name -cne 'version' -or $fields[0].Value.GetRawText() -cne '1') {
            throw 'This folder has a project record or an invalid workstation marker. Choose another folder.'
        }
    } finally { $record.Dispose() }
}

# The real name of a stored kit path: dot-agents/rules -> .agents/rules, AGENTS.kit.md -> AGENTS.md
function Get-RealName([string]$stored) {
	($stored -split "/" | ForEach-Object {
		if ($_ -eq "AGENTS.kit.md") { "AGENTS.md" }
		elseif ($_.StartsWith("dot-")) { "." + $_.Substring(4) }
		else { $_ }
	}) -join "/"
}

$files = @(Get-ChildItem -LiteralPath $kit -Recurse -File | ForEach-Object {
	[pscustomobject]@{ Source = $_.FullName; Rel = Get-RealName ($_.FullName.Substring($kit.Length + 1) -replace "\\", "/") }
})
$files += [pscustomobject]@{ Source = Join-Path $PSScriptRoot "docs/workstation-file.md"; Rel = "_meta/docs/workstation-file.md" }

foreach ($file in $files) { Assert-KitTarget $file.Rel }
$written = 0; $skipped = @()
foreach ($file in $files) {
	$target = Join-Path $Destination $file.Rel
	if (Test-Path -LiteralPath $target) { $skipped += $file.Rel; continue }
	New-Item -ItemType Directory -Force -Path (Split-Path $target -Parent) | Out-Null
	Assert-KitTarget $file.Rel
	[IO.File]::Copy($file.Source, $target, $false)
	$written++
}

Write-Host "Wrote $written file(s) in $Destination."
if ($skipped) { Write-Host "Kept $($skipped.Count) file(s) that were already there: $($skipped -join ', ')" }
Write-Host "Next: open $Destination\README.md and follow 'First steps'."
