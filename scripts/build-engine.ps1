# SPDX-License-Identifier: GPL-3.0-or-later
# Builds victory-suspect.exe (the `dist` profile: fat LTO, one code unit) into
# build\engine\<version>-<commit>-<time>\ with its SHA-256, the build-info.json the launcher checks and the
# shader-replace folder it needs beside it. build-package.ps1 does this and the whole package in one go.
param(
    # x86-64-v3 (AVX2, BMI2, FMA): every Ryzen, and Intel since Haswell.
    # A processor's own name (znver3, znver5) makes a program for that processor only, not for players.
    [ValidatePattern('^[a-z0-9-]+$')][string]$CpuTarget = 'x86-64-v3',
    # release: several code units, less time, for trying things out. dist is what goes to players.
    [ValidateSet('dist', 'release')][string]$CargoProfile = 'dist',
    # 0: as many as cargo takes by itself (or as -Helper says).
    [ValidateRange(0, 64)][int]$Jobs = 0,
    [switch]$AllowDirty,
    # For build-engine-pgo.ps1: more rustc flags, Cargo features of the `suspect` app, and a word for the folder name.
    [string[]]$ExtraRustFlags = @(),
    [string]$Features = '',
    [string]$Tag = '',
    # Where the folder of this build goes, and cargo's own: gigabytes, so another drive may be wanted.
    [string]$OutDirectory,
    [string]$TargetDirectory,
    # See run-cargo.ps1.
    [string]$Helper,
    [string]$Lane,
    [switch]$Offline
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$engine = Join-Path $repo 'engine'
$version = ([regex]::Match([IO.File]::ReadAllText((Join-Path $engine 'Cargo.toml')), '(?ms)^\[workspace\.package\].*?^version = "([^"]+)"')).Groups[1].Value
if (!$version) { throw 'No version in engine\Cargo.toml' }
$commit = (& git -C $repo rev-parse --short=8 HEAD).Trim()
$dirty = [bool]@(& git -C $repo status --porcelain -- engine scripts launcher/branding).Count
if ($dirty -and !$AllowDirty) { throw 'engine\ has uncommitted changes: commit them, or use -AllowDirty for a test build.' }
# Told before the long part: package-release.ps1 stops at it.
if ($CargoProfile -eq 'dist') { try { & (Join-Path $PSScriptRoot 'check-share-table.ps1') } catch { Write-Warning $_.Exception.Message } }
$suffix = if ($Tag) { "-$Tag" } else { '' }
if (!$OutDirectory) { $OutDirectory = Join-Path $repo 'build\engine' }
$out = Join-Path $OutDirectory "$version-$commit$suffix-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
New-Item -ItemType Directory -Force $out | Out-Null
$target = if ($TargetDirectory) { $TargetDirectory } else { Join-Path $repo 'target\engine-release' }
# The program says which build it is, and only this one says this: an older one left in cargo's folder is not taken for it.
$buildId = "$((& git -C $repo rev-parse --short=12 HEAD).Trim())-$([DateTime]::UtcNow.ToString('yyyyMMddHHmmss'))"
# The engine's build script puts the replacement shaders here. Made afresh, so that none of an earlier source goes along.
$replacements = Join-Path $engine 'target\shader-replace'
if (Test-Path -LiteralPath $replacements) { Remove-Item -LiteralPath $replacements -Recurse -Force }
# Named, so that the flags are the program's only: build scripts are neither tuned for a CPU nor counted by PGO.
$triple = 'x86_64-pc-windows-msvc'
$words = @('build', '--profile', $CargoProfile, '--locked', '--target', $triple, '-p', 'suspect')
if ($Jobs) { $words += @('-j', $Jobs) }
if ($Features) { $words += @('--features', $Features) }
& (Join-Path $PSScriptRoot 'run-cargo.ps1') -Folder $engine -TargetDirectory $target -Words $words -Log (Join-Path $out 'build.log') `
    -RustFlags (@('-C', "target-cpu=$CpuTarget", '-C', 'link-arg=/PDBALTPATH:victory-suspect.pdb') + $ExtraRustFlags) `
    -Environment @{ SUSPECT_BUILD_ID = $buildId } -Helper $Helper -Lane $Lane -Offline:$Offline
$exe = Join-Path $out 'victory-suspect.exe'
Copy-Item -LiteralPath (Join-Path $target "$triple\$CargoProfile\victory-suspect.exe") -Destination $exe
$ids = @([regex]::Matches([Text.Encoding]::Latin1.GetString([IO.File]::ReadAllBytes($exe)), 'SUSPECT-BUILD-ID:([0-9A-Za-z-]+);') | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique)
if ($ids.Count -ne 1 -or $ids[0] -ne $buildId) { throw "The program is of build '$($ids -join ', ')', not of this one ($buildId)" }
$pdb = Join-Path $target "$triple\$CargoProfile\victory_suspect.pdb"
if (Test-Path -LiteralPath $pdb) { Copy-Item -LiteralPath $pdb -Destination (Join-Path $out 'victory-suspect.pdb') }
# One of each source, or the game is drawn wrong where the one that lacks goes.
$lack = @(Get-ChildItem -LiteralPath (Join-Path $engine 'shaders\replace') -File | Where-Object Extension -in '.hlsl', '.views', '.interface' |
    ForEach-Object { $_.Name -replace '\.hlsl$', '.dxil' } | Where-Object { !(Test-Path -LiteralPath (Join-Path $replacements $_) -PathType Leaf) })
if ($lack) { throw "Missing in ${replacements}: $($lack -join ', ')" }
New-Item -ItemType Directory -Force (Join-Path $out 'shader-replace') | Out-Null
Get-ChildItem -LiteralPath $replacements -File | Where-Object Extension -in '.dxil', '.views', '.interface' | Copy-Item -Destination (Join-Path $out 'shader-replace')
$sha = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$info = [ordered]@{ project = 'Suspect-AMD'; version = $version; commit = $commit; dirty = $dirty; cpuTarget = $CpuTarget; profile = $CargoProfile; buildId = $buildId; sha256 = $sha; built = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ') }
if ($Tag) { $info['tag'] = $Tag }
[IO.File]::WriteAllText((Join-Path $out 'build-info.json'), ($info | ConvertTo-Json))
Write-Output "BUILT=$out"
Write-Output "SHA256=$sha"
