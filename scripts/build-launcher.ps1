# SPDX-License-Identifier: GPL-3.0-or-later
# Builds VIctory-Suspect-Launcher.exe into dist\launcher\v<version>\ with SHA256SUMS.txt. Needs only
# cargo (the window's files are plain HTML, CSS and JavaScript, built into the program). -Label names
# another folder than the version's, so that a released one stays as it is. build-info.json says which
# commit it is. The mod menu inside it is VISE's (shared\payload).
param(
    [ValidatePattern('^[A-Za-z0-9.-]*$')][string]$Label,
    # Any other folder for the program instead of dist\launcher\<label>, and for what cargo keeps.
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
$src = Join-Path $repo 'launcher\src-tauri'
$version = ([regex]::Match([IO.File]::ReadAllText((Join-Path $src 'Cargo.toml')), '(?m)^version = "([^"]+)"')).Groups[1].Value
$commit = (& git -C $repo rev-parse --short=8 HEAD).Trim()
$dirty = [bool]@(& git -C $repo status --porcelain -- launcher scripts shared engine/crates/suspect-settings-core).Count
# What the program carries inside (the mod menu, the radio, the window) is read from here. An antivirus may take a file of
# those off the disk at any moment: each one missing is named, and nothing is built without it.
$gone = @(& git -C $repo ls-files --deleted -- launcher shared)
if ($gone) { throw "Missing from the source, so no launcher is built: $($gone -join ', ')" }
$target = if ($TargetDirectory) { $TargetDirectory } else { Join-Path $repo 'target\launcher' }
# `custom-protocol` is what `tauri build` adds: the window's files from inside the program.
# NDEBUG: the C libraries (liblzma) without their asserts, whose texts hold the full path of the source on this PC.
& (Join-Path $PSScriptRoot 'run-cargo.ps1') -Folder $src -TargetDirectory $target -Words 'build', '--release', '--locked', '--features', 'tauri/custom-protocol' `
    -Environment @{ CFLAGS = '-DNDEBUG' } -Helper $Helper -Lane $Lane -Offline:$Offline
$out = if ($OutDirectory) { $OutDirectory } else { Join-Path $repo "dist\launcher\$(if ($Label) { $Label } else { "v$version" })" }
New-Item -ItemType Directory -Force $out | Out-Null
$exe = Join-Path $out 'VIctory-Suspect-Launcher.exe'
Copy-Item -LiteralPath (Join-Path $target 'release\victory-suspect-launcher.exe') -Destination $exe -Force
$sha = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText((Join-Path $out 'SHA256SUMS.txt'), "$sha  VIctory-Suspect-Launcher.exe`n")
$info = [ordered]@{ project = 'victory-suspect-launcher'; version = $version; commit = $commit; dirty = $dirty; sha256 = $sha; built = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ') }
[IO.File]::WriteAllText((Join-Path $out 'build-info.json'), ($info | ConvertTo-Json))
Write-Output "LAUNCHER=$exe"
Write-Output "SHA256=$sha"
