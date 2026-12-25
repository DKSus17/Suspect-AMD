# SPDX-License-Identifier: GPL-3.0-or-later
# Makes VIctory-Suspect-Engine-<version>.zip and SHA256SUMS.txt from a build-engine.ps1 folder, into
# dist\engine\v<version>\ (or -Folder: an earlier package of the same version stays; or -OutDirectory, any
# other folder). The runtime files of other makers are taken from -RuntimeDlls and are those of
# engine\packaging\runtimes.json, by their SHA-256. Without one of them the package is INCOMPLETE: each one is named, here
# and in the package's INCOMPLETE.txt, there is no ZIP, and it ends with 3.
# The mod menu is not in it: the launcher brings VISE's (shared\payload). Builds nothing, downloads nothing, publishes nothing.
param(
    [Parameter(Mandatory)][string]$Artifact,
    # The same engine built with -CpuTarget znver5: it goes along as victory-suspect-znver5.exe, and the launcher
    # plays it on AMD's Zen 5 (Ryzen 9000).
    [string]$ArtifactZen5,
    # Folders with D3D12\D3D12Core.dll, SDL3.dll, fsr\ and xess\, or some of them. Only read.
    [string[]]$RuntimeDlls = @(),
    [ValidatePattern('^[A-Za-z0-9.-]+$')][string]$Folder,
    # Where the package goes instead of dist\engine\<folder>, such as a test folder outside the repository.
    [string]$OutDirectory,
    # The cache of a PC that played the engine published last, and the game's folder (see "The shaders players have" below).
    [string]$LastCache,
    [string]$Game,
    # Meant: players make their shaders again with this engine.
    [switch]$NewShaders,
    # So many shaders at most may be made again where rules for single programs changed: seconds at the first start,
    # not the half hour that the launcher warns of. The translator itself has to be the same.
    [ValidateRange(0, 200)][int]$FewShaders = 0,
    [switch]$Force
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Add-Type -AssemblyName System.IO.Compression.FileSystem
$repo = Split-Path -Parent $PSScriptRoot
$engine = Join-Path $repo 'engine'
$runtimes = @((Get-Content -LiteralPath (Join-Path $engine 'packaging\runtimes.json') -Raw | ConvertFrom-Json).files)
function Get-Sha256([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant() }

$info = Get-Content -LiteralPath (Join-Path $Artifact 'build-info.json') -Raw | ConvertFrom-Json
$exe = Join-Path $Artifact 'victory-suspect.exe'
if ($info.project -ne 'Suspect-AMD') { throw 'Not a build of the AMD edition of VIctory Suspect' }
if ($info.sha256 -ne (Get-Sha256 $exe)) { throw 'victory-suspect.exe does not match its build-info.json' }
if ($info.dirty) {
    if ($info.version -notmatch '-') { throw 'A release is not packaged from a tree with uncommitted changes.' }
    Write-Warning 'Built from a tree with uncommitted changes.'
}

$zen5 = $null
if ($ArtifactZen5) {
    $zen5 = Get-Content -LiteralPath (Join-Path $ArtifactZen5 'build-info.json') -Raw | ConvertFrom-Json
    $zen5Exe = Join-Path $ArtifactZen5 'victory-suspect.exe'
    if ($zen5.sha256 -ne (Get-Sha256 $zen5Exe)) { throw 'The program for Zen 5 does not match its build-info.json' }
    if ($zen5.cpuTarget -ne 'znver5' -or $info.cpuTarget -ne 'x86-64-v3') { throw "-Artifact is for x86-64-v3 and -ArtifactZen5 for znver5, not $($info.cpuTarget) and $($zen5.cpuTarget)" }
    foreach ($k in 'project', 'version', 'commit', 'dirty', 'profile') { if ($zen5.$k -ne $info.$k) { throw "The two programs are not the same engine: $k is $($info.$k) and $($zen5.$k)" } }
}

if ($OutDirectory -and $Folder) { throw '-Folder and -OutDirectory both name the folder: give one' }
$out = if ($OutDirectory) { $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDirectory) } else { Join-Path $repo "dist\engine\$(if ($Folder) { $Folder } else { "v$($info.version)" })" }
$package = Join-Path $out 'package'
if (Test-Path -LiteralPath $package) {
    if (!$Force) { throw "$package exists (-Force makes it again)" }
    Remove-Item -LiteralPath $package -Recurse -Force
}
New-Item -ItemType Directory -Force $package | Out-Null
Copy-Item -LiteralPath $exe, (Join-Path $Artifact 'build-info.json') -Destination $package
if ($zen5) { Copy-Item -LiteralPath $zen5Exe -Destination (Join-Path $package 'victory-suspect-znver5.exe') }
# The engine does not start without this folder. Its shaders are made by build-engine.ps1 from engine\shaders\replace.
$replacements = Join-Path $Artifact 'shader-replace'
if (!(Test-Path -LiteralPath $replacements -PathType Container)) { throw "Missing: $replacements (build-engine.ps1 makes it)" }
Copy-Item -Recurse -LiteralPath $replacements -Destination $package
$missing = @(foreach ($r in $runtimes) {
    $rel = $r.file.Replace('/', '\')
    $there = @($RuntimeDlls | ForEach-Object { Join-Path $_ $rel } | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf })
    $from = $there | Where-Object { (Get-Sha256 $_) -eq $r.sha256 } | Select-Object -First 1
    if (!$from) {
        Write-Warning "MISSING $rel ($($r.product) $($r.version), $($r.size) bytes, $($r.source)): $($r.without)."
        foreach ($t in $there) { Write-Warning "  $t is another file: SHA-256 $(Get-Sha256 $t), not $($r.sha256)" }
        $r
        continue
    }
    $to = Join-Path $package $rel
    New-Item -ItemType Directory -Force (Split-Path -Parent $to) | Out-Null
    Copy-Item -LiteralPath $from -Destination $to
})
if ($missing) {
    [IO.File]::WriteAllText((Join-Path $package 'INCOMPLETE.txt'), "This package is INCOMPLETE and not for players. Missing:`r`nEste paquete está INCOMPLETO y no es para jugadores. Falta:`r`n`r`n" +
        (($missing | ForEach-Object { "$($_.file)`r`n  $($_.product) $($_.version), $($_.size) bytes`r`n  $($_.source)`r`n  SHA-256 $($_.sha256)`r`n" }) -join "`r`n"))
}
Copy-Item -LiteralPath (Join-Path $engine 'LICENSE'), (Join-Path $engine 'NOTICE.md') -Destination $package
Copy-Item -Recurse -LiteralPath (Join-Path $engine 'packaging\licenses') -Destination $package
# The credits of the programs this engine comes from (NOTICE.md names them), without the parts that are only about NVIDIA:
# each says at its top what was cut. And the licences of the sources of others that are inside the program.
foreach ($pair in @(
        @('docs\upstream\README.md', 'VODKA-RDNA-README.md'), @('docs\upstream\CHANGELOG.md', 'VODKA-RDNA-CHANGELOG.md'),
        @('docs\upstream\CREDITS.md', 'UPSTREAM-CREDITS.md'), @('docs\upstream\NOTICE-first-amd-engine.md', 'FIRST-AMD-ENGINE-NOTICE.md'),
        @('docs\upstream\NOTICE-previous-engine.md', 'PREVIOUS-ENGINE-NOTICE.md'),
        @('crates\suspect-gpu\d3d12ma\NOTICES.txt', 'D3D12MemoryAllocator-NOTICES.txt'), @('crates\suspect-ultrawide\CREDITS.txt', 'VI-Ultrawide-CREDITS.txt'))) {
    Copy-Item -LiteralPath (Join-Path $engine $pair[0]) -Destination (Join-Path $package "licenses\$($pair[1])")
}
$thirdParty = Join-Path $package 'licenses\THIRD-PARTY.txt'
# GPL-3.0, section 6: where the source of exactly this program is.
[IO.File]::WriteAllText((Join-Path $package 'SOURCE.txt'), @"
VIctory Suspect $($info.version), commit $($info.commit)$(if ($info.dirty) { ' (with local changes: a test build, not for distribution)' })
Licence: GPL-3.0-or-later (LICENSE, NOTICE.md).
Source: the engine folder of the VIctory Suspect repository at that commit. Whoever gives you this
program has to give you that source as well (GPL-3.0, section 6).
"@)
# The shaders players have. Before an update the launcher tells them whether theirs serve on, by a word: an engine
# that goes on with the shaders of the one published before it has the same word, any other a new one.
# scripts\shader-words.json has the engines published, the last one at the end. The source tells it when nothing of the
# translator nor of the pipelines changed (shader-key.ps1), and when the translator did; for the rest the new engine is
# tried on the cache of the last one (check-shader-reuse.ps1).
$last = @(Get-Content -LiteralPath (Join-Path $PSScriptRoot 'shader-words.json') -Raw | ConvertFrom-Json -AsHashtable) | Where-Object { $_ -and $_.version -ne $info.version } | Select-Object -Last 1
$key = & (Join-Path $PSScriptRoot 'shader-key.ps1') -Commit $info.commit
# Local changes are in no commit: a test build is its own.
$made = if ($info.dirty) { $info.sha256 } else { "$($key.shaders) $($key.pipelines)" }
$own = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes("$($info.version) $made"))).ToLowerInvariant()
if (!$last) { $word, $shaders = $own, 'the first engine with a word' }
elseif (!$info.dirty -and $key.shaders -eq $last.key -and $key.pipelines -eq $last.pipelines) { $word, $shaders = $last.shaders, "players of $($last.version) keep theirs: the same source" }
else {
    $tried, $few = $null, $false
    if ($key.shaders -ne $last.key) { $why = 'its translator is another' }
    elseif (!$LastCache -or !$Game) { $why = "-LastCache and -Game were not given: the cache of a PC that played $($last.version) and the game's folder, to try it with" }
    else {
        $tried = @(& (Join-Path $PSScriptRoot 'check-shader-reuse.ps1') -Engine $package -Cache $LastCache -Game $Game)
        $tried | ForEach-Object { Write-Host "  $_" }
        $again = @($tried | Select-String -Pattern '^SHADERS_TRANSLATED=(\d+)$' | ForEach-Object { [int]$_.Matches[0].Groups[1].Value })
        $few = $FewShaders -and $again.Count -eq 1 -and $again[0] -le $FewShaders
        $why = "tried with $LastCache, it could not use all of it"
    }
    if ($tried -and $tried[-1] -eq 'REUSE=yes') { $word, $shaders = $last.shaders, "tried: players of $($last.version) keep theirs" }
    elseif ($few) { $word, $shaders = $last.shaders, "tried: players of $($last.version) keep theirs but for $($again[0]) shaders" }
    elseif ($NewShaders) { $word, $shaders = $own, "players of $($last.version) make theirs again: $why" }
    else { throw "With this engine the players of $($last.version) would make their shaders again, half an hour or more ($why). If that is meant, -NewShaders." }
}
$infoFile = Join-Path $package 'build-info.json'
$all = Get-Content -LiteralPath $infoFile -Raw | ConvertFrom-Json -AsHashtable -DateKind String
$all['shaders'] = $word
if ($zen5) { $all['znver5_sha256'] = $zen5.sha256 }
[IO.File]::WriteAllText($infoFile, ($all | ConvertTo-Json))
$files = @(Get-ChildItem -LiteralPath $package -Recurse -File)
$banned = $files | Where-Object { $_.Name -match '^(_?nvngx|sl\.|nvapi|d3d12SDKLayers|game_)|aftermath|reflex|dlss|streamline|mfgunlocker|\.(pdb|log|dmp|rpf|ps1|cmd)$' }
if ($banned) { throw "Must not ship: $($banned.Name -join ', ')" }
# The engine loads every .asi and .dll of its mods folder: the package brings none.
if (Test-Path -LiteralPath (Join-Path $package 'mods')) { throw 'Must not ship: a mods folder' }
$thirdPartyText = [IO.File]::ReadAllText($thirdParty)
foreach ($m in [regex]::Matches($thirdPartyText, '[A-Za-z0-9.-]+-(?:LICENSE|license|NOTICES?|CREDITS|README|CHANGELOG|files)\.(?:txt|md)')) {
    if (!(Test-Path -LiteralPath (Join-Path $package "licenses\$($m.Value)") -PathType Leaf)) { throw "THIRD-PARTY.txt names $($m.Value), not in the package" }
}
$zip = Join-Path $out "VIctory-Suspect-Engine-$($info.version).zip"
foreach ($f in $zip, (Join-Path $out 'SHA256SUMS.txt')) { if (Test-Path -LiteralPath $f) { Remove-Item -LiteralPath $f -Force } }
Write-Output "PACKAGE=$package"
Write-Output "FILES=$($files.Count)"
Write-Output "SHADER_REPLACE=$(@($files | Where-Object { $_.Extension -eq '.dxil' }).Count)"
if ($missing) {
    # Not for players: nothing that looks like a release is left beside it.
    Write-Output "INCOMPLETE=$(($missing | ForEach-Object { $_.file }) -join ', ')"
    exit 3
}
[IO.Compression.ZipFile]::CreateFromDirectory($package, $zip, [IO.Compression.CompressionLevel]::Optimal, $false)
$sha = Get-Sha256 $zip
$sums = "$sha  $(Split-Path -Leaf $zip)`n$($info.sha256)  victory-suspect.exe`n"
if ($zen5) { $sums += "$($zen5.sha256)  victory-suspect-znver5.exe`n" }
[IO.File]::WriteAllText((Join-Path $out 'SHA256SUMS.txt'), $sums)
Write-Output "ZIP=$zip"
Write-Output "SIZE=$((Get-Item -LiteralPath $zip).Length)"
Write-Output "SHA256=$sha"
# `shaders` of the engine's entry in engine-release.json and in the signed manifest; once it is published, the
# line goes at the end of scripts\shader-words.json.
Write-Output "SHADERS=$word ($shaders)"
Write-Output "SHADER_WORDS=$([ordered]@{ version = $info.version; shaders = $word; key = $key.shaders; pipelines = $key.pipelines } | ConvertTo-Json -Compress)"
