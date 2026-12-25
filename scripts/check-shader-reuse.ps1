# SPDX-License-Identifier: GPL-3.0-or-later
# Tries an engine on a copy of a cache that another one made, as a player's update does, and says how many of the game's
# shaders it still finds there.
#   scripts\check-shader-reuse.ps1 -Engine <folder of the new engine> -Cache <cache of the last version> -Game <the game's folder>
# Without starting the game: the engine's own `prepare-shaders` reads the shaders out of the game's files and looks for each
# one in the cache, some minutes of work when they are there. Ends with 1 when it had to translate any.
# Only the translations: whether the graphics driver makes its pipelines again is not told.
param(
    [Parameter(Mandatory)][string]$Engine,
    # Only read: the engine works on a copy, which goes at the end.
    [Parameter(Mandatory)][string]$Cache,
    # Only read. The folder with MicrosoftGame.config.
    [Parameter(Mandatory)][string]$Game,
    # The player's data, for the settings that change shaders (a copy is used). Without it, the engine's defaults.
    [string]$Data,
    [ValidateRange(1, 240)][int]$Minutes = 40,
    # Where the copy goes: 3 GB for a cache with everything in it.
    [string]$Work = ([IO.Path]::GetTempPath())
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$exe = Join-Path (Resolve-Path -LiteralPath $Engine).ProviderPath 'victory-suspect.exe'
$from = (Resolve-Path -LiteralPath $Cache).ProviderPath
$title = (Resolve-Path -LiteralPath $Game).ProviderPath
foreach ($f in $exe, "$from\shaders\shaders.data", "$title\MicrosoftGame.config") { if (!(Test-Path -LiteralPath $f -PathType Leaf)) { throw "Not found: $f" } }
if (Get-Process victory-suspect -ErrorAction SilentlyContinue) { throw 'The engine is running: close it first.' }
$copy = Join-Path $Work "suspect-reuse-$([guid]::NewGuid())"
try {
    New-Item -ItemType Directory -Force "$copy\data", "$copy\cache" | Out-Null
    $parts = @(, @("$from\shaders", "$copy\cache\shaders"))
    if ($Data) { $parts += , @((Resolve-Path -LiteralPath $Data).ProviderPath, "$copy\data") }
    foreach ($part in $parts) {
        & robocopy $part[0] $part[1] /E /MT:8 /R:1 /W:1 /NFL /NDL /NJH /NJS /NP | Out-Null
        if ($LASTEXITCODE -ge 8) { throw "robocopy failed ($LASTEXITCODE)" }
    }
    $start = [Diagnostics.ProcessStartInfo]::new($exe)
    foreach ($a in 'prepare-shaders', $title) { $start.ArgumentList.Add($a) }
    $start.WorkingDirectory = $copy
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    foreach ($k in @($start.Environment.Keys)) { if ($k -match '^(SUSPECT|VICTORY)_') { [void]$start.Environment.Remove($k) } }
    $start.Environment['SUSPECT_DATA_DIR'] = "$copy\data"
    $start.Environment['SUSPECT_CACHE_DIR'] = "$copy\cache"
    $p = [Diagnostics.Process]::Start($start)
    $out, $err = $p.StandardOutput.ReadToEndAsync(), $p.StandardError.ReadToEndAsync()
    # An engine that has to make them all needs much longer: that is an answer too.
    if (!$p.WaitForExit($Minutes * 60000)) { $p.Kill($true); $p.WaitForExit(); Write-Output "It did not finish in $Minutes minutes"; Write-Output 'REUSE=no'; exit 1 }
    if ($p.ExitCode) { throw "The engine failed ($($p.ExitCode)): $($err.Result)" }
    $said = [regex]::Match($out.Result, 'prepared +(\d+)/(\d+) shaders \((\d+) cached, (\d+) newly translated, (\d+) skipped\)')
    if (!$said.Success) { throw "The engine did not say what it found: $($out.Result.Trim() -split "`n" | Select-Object -Last 1)" }
    $hits, $misses = [int]$said.Groups[3].Value, [int]$said.Groups[4].Value
    Write-Output "SHADERS_FOUND=$hits"
    Write-Output "SHADERS_TRANSLATED=$misses"
    if ($hits -and !$misses) { Write-Output 'REUSE=yes'; exit 0 }
    Write-Output 'REUSE=no'
    exit 1
} finally {
    if (Test-Path -LiteralPath $copy) { Remove-Item -LiteralPath $copy -Recurse -Force }
}
