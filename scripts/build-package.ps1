# SPDX-License-Identifier: GPL-3.0-or-later
# From the source to a package that was looked at, in one go: build-engine.ps1, package-engine.ps1 and check-build.ps1,
# and the launcher too with -WithLauncher. One build after the other, below normal priority and without a window.
#   scripts\build-package.ps1 -OutDirectory E:\package -TargetDirectory E:\target -RuntimeDlls <folder with D3D12\, fsr\ ...>
# leaves in -OutDirectory: builds\ (each engine built, with its symbols), engine\ (the package's folder, its ZIP and
# SHA256SUMS.txt) and launcher\. It publishes nothing and downloads nothing: cargo's crates have to be on this PC (cargo
# fetch), and a runtime file that is not in -RuntimeDlls is named, the package is INCOMPLETE, and it ends with 3.
param(
    [string]$OutDirectory,
    [string]$TargetDirectory,
    # See package-engine.ps1.
    [string[]]$RuntimeDlls = @(),
    # A folder of build-engine.ps1, to package that one instead of building.
    [string]$Artifact,
    [switch]$WithLauncher,
    # Also the launcher's own test on the package.
    [switch]$LauncherTest,
    [switch]$AllowDirty,
    # What package-engine.ps1 asks for when players have to make their shaders again.
    [switch]$NewShaders,
    # See run-cargo.ps1.
    [string]$Helper,
    [string]$Lane
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
if (!$OutDirectory) { $OutDirectory = Join-Path $repo 'dist\package' }
if (!$TargetDirectory) { $TargetDirectory = Join-Path $repo 'target\package' }
$turn = @{ Helper = $Helper; Lane = $Lane; TargetDirectory = $TargetDirectory }
if (!$Artifact) {
    $built = @(& (Join-Path $PSScriptRoot 'build-engine.ps1') -OutDirectory (Join-Path $OutDirectory 'builds') -AllowDirty:$AllowDirty -Offline @turn)
    $built
    $Artifact = @($built -match '^BUILT=')[-1] -replace '^BUILT='
}
& (Join-Path $PSScriptRoot 'package-engine.ps1') -Artifact $Artifact -RuntimeDlls $RuntimeDlls -OutDirectory (Join-Path $OutDirectory 'engine') -NewShaders:$NewShaders -Force
$check = @{ Package = Join-Path $OutDirectory 'engine\package'; LauncherTest = $LauncherTest }
if ($WithLauncher) {
    $check.Launcher = Join-Path $OutDirectory 'launcher'
    & (Join-Path $PSScriptRoot 'build-launcher.ps1') -OutDirectory $check.Launcher -Offline @turn
}
& (Join-Path $PSScriptRoot 'check-build.ps1') @check @turn
exit $LASTEXITCODE
