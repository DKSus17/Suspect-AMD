# SPDX-License-Identifier: GPL-3.0-or-later
# Runs cargo for build-engine.ps1, build-launcher.ps1 and check-build.ps1: below normal priority, in the console it is
# started from, and with no folder of this PC in what it builds.
param(
    [Parameter(Mandatory)][string]$Folder,
    [Parameter(Mandatory)][string]$TargetDirectory,
    # Without a --: a -Helper script would not get it.
    [Parameter(Mandatory)][string[]]$Words,
    [string[]]$RustFlags = @(),
    # Variables of this build only, such as SUSPECT_BUILD_ID.
    [hashtable]$Environment = @{},
    # What cargo says is kept here too.
    [string]$Log,
    # A PC that builds several things in turns gives its own script for it: it is called with -Lane <lane> -Dir <folder>
    # and cargo's words, sets the target folder itself (the same as -TargetDirectory), and ends with 75 for "no turn yet".
    [string]$Helper,
    [string]$Lane,
    # Nothing from the network: a crate that is not on this PC yet ends it.
    [switch]$Offline,
    # A test program stays on this PC: with cargo's own flags, so that what is already built for tests serves.
    [switch]$Test
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$home_ = [Environment]::GetFolderPath('UserProfile')
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $home_ '.cargo' }
$rustHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $home_ '.rustup' }
# The last one that fits is the one used: the narrow folders go after the wide ones.
$flags = @("--remap-path-prefix=$repo=/source", "--remap-path-prefix=$(Join-Path $repo 'engine')=/source/victory-suspect",
    "--remap-path-prefix=$TargetDirectory=/target", "--remap-path-prefix=$cargoHome=/cargo", "--remap-path-prefix=$rustHome=/rustup") + $RustFlags
$set = @{ CARGO_TARGET_DIR = $TargetDirectory; CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f; RUSTFLAGS = $null } + $Environment
if ($Test) { $set.Remove('CARGO_ENCODED_RUSTFLAGS'); $set.Remove('RUSTFLAGS') }
$saved = @{}
$self = Get-Process -Id $PID
$priority = $self.PriorityClass
Push-Location $Folder
try {
    foreach ($name in $set.Keys) { $saved[$name] = [Environment]::GetEnvironmentVariable($name); [Environment]::SetEnvironmentVariable($name, $set[$name]) }
    # What a process below normal starts is below normal too.
    $self.PriorityClass = 'BelowNormal'
    $all = $Words
    if ($Offline) { $all += '--offline' }
    do {
        $program, $first = if ($Helper) { 'pwsh', @('-NoProfile', '-NonInteractive', '-File', $Helper, '-Lane', $Lane, '-Dir', $Folder) } else { 'cargo', @() }
        & $program @first @all 2>&1 | ForEach-Object { "$_"; if ($Log) { [IO.File]::AppendAllText($Log, "$_`n") } } | Out-Host
        $code = $LASTEXITCODE
    } while ($Helper -and $code -eq 75)
} finally {
    $self.PriorityClass = $priority
    foreach ($name in $saved.Keys) { [Environment]::SetEnvironmentVariable($name, $saved[$name]) }
    Pop-Location
}
if ($code) { throw "cargo $($Words[0]) failed ($code)" }
