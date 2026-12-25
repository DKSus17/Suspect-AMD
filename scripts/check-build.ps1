# SPDX-License-Identifier: GPL-3.0-or-later
# Two questions about what is already built. It builds no program and publishes nothing.
#
# Whether a build (its build-info.json, from build-engine.ps1 or build-launcher.ps1) holds the given commits: made from
# a clean tree whose commit has each one as an ancestor.
#   scripts\check-build.ps1 -BuildInfo build\engine\<folder>\build-info.json -Needs 856aa73,b213cc5
#
# Whether a package, and the launcher that goes with it, can be given to players: every file has a reason to be there and
# none is NVIDIA's, nothing of this PC in the programs, their icon and version, no name of the earlier programs left, and
# the launcher itself takes the package (its own test, -LauncherTest). Ends with 3 when only runtime files are missing.
#   scripts\check-build.ps1 -Package dist\engine\v<version>\package -Launcher dist\launcher\v<version> -LauncherTest
[CmdletBinding(DefaultParameterSetName = 'Package')]
param(
    [Parameter(Mandatory, ParameterSetName = 'Commits')][string]$BuildInfo,
    [Parameter(Mandatory, ParameterSetName = 'Commits')][string[]]$Needs,
    [Parameter(Mandatory, ParameterSetName = 'Package')][string]$Package,
    [Parameter(ParameterSetName = 'Package')][string]$Launcher,
    [Parameter(ParameterSetName = 'Package')][switch]$LauncherTest,
    # Cargo's folder: it must not be named in the programs, and the test is built in it. And see run-cargo.ps1.
    [Parameter(ParameterSetName = 'Package')][string]$TargetDirectory,
    [Parameter(ParameterSetName = 'Package')][string]$Helper,
    [Parameter(ParameterSetName = 'Package')][string]$Lane
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$ok = $true
if ($PSCmdlet.ParameterSetName -eq 'Commits') {
    $info = Get-Content -LiteralPath $BuildInfo -Raw | ConvertFrom-Json
    "build: $($info.project) $($info.version), commit $($info.commit), dirty $($info.dirty)"
    if ($info.dirty) {
        'NOT CLEAN: made with uncommitted changes, so what it holds is not only its commit.'
        $ok = $false
    }
    foreach ($need in $Needs) {
        & git -C $repo merge-base --is-ancestor $need $info.commit 2>$null
        $has = $LASTEXITCODE -eq 0
        $subject = (& git -C $repo log -1 --format=%s $need 2>$null)
        '{0} {1} {2}' -f ($(if ($has) { 'has    ' } else { 'MISSING' })), $need, $subject
        if (-not $has) { $ok = $false }
    }
    if (-not $ok) { exit 1 }
    exit 0
}

$Package = (Resolve-Path -LiteralPath $Package).ProviderPath
$look = @('--package', $Package)
$folders = @($Package)
if ($Launcher) { $Launcher = (Resolve-Path -LiteralPath $Launcher).ProviderPath; $look += '--launcher', $Launcher; $folders += $Launcher }
if ($TargetDirectory) { $look += '--private', $TargetDirectory }
& python -I (Join-Path $PSScriptRoot 'check-package.py') @look
$files = $LASTEXITCODE
if ($files -notin 0, 3) { $ok = $false }

# The launcher carries VISE's programs and the radio's, which are other people's, as they made them.
"names of the earlier programs:"
& python -I (Join-Path $repo 'mantenimiento\comprobar_restos.py') @folders --inside (Join-Path $repo 'shared\payload') --inside (Join-Path $repo 'launcher\src-tauri\src\community\radio-suspect.dat')
if ($LASTEXITCODE) { $ok = $false }

# --version and cpu-variant need no game, no graphics card and no window.
$start = [Diagnostics.ProcessStartInfo]::new((Join-Path $Package 'victory-suspect.exe'), '--version')
$start.WorkingDirectory = $Package
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardOutput = $true
$start.RedirectStandardError = $true
$p = [Diagnostics.Process]::Start($start)
$log = $p.StandardError.ReadToEndAsync()
$said = $p.StandardOutput.ReadToEnd().Trim()
$p.WaitForExit()
[void]$log.Result
$version = (Get-Content -LiteralPath (Join-Path $Package 'build-info.json') -Raw | ConvertFrom-Json).version
$right = !$p.ExitCode -and $said -match "(^| )$([regex]::Escape($version))$"
"$(if ($right) { 'ok     ' } else { 'WRONG  ' })victory-suspect.exe --version says '$said'"
if (!$right) { $ok = $false }

if ($LauncherTest) {
    'the launcher adds the package as a player does:'
    $target = if ($TargetDirectory) { $TargetDirectory } else { Join-Path $repo 'target\launcher' }
    # Its copies of the package go to cargo's drive and are deleted at the end.
    $temporary = Join-Path $target 'tmp'
    New-Item -ItemType Directory -Force $temporary | Out-Null
    $log = Join-Path $temporary "package-test-$PID.log"
    $saved = $env:SUSPECT_TEST_PACKAGE, $env:TMP, $env:TEMP
    try {
        & (Join-Path $PSScriptRoot 'run-cargo.ps1') -Test -Folder (Join-Path $repo 'launcher\src-tauri') -TargetDirectory $target -Log $log -Words 'test', '--locked', '--lib', '--no-run' -Offline -Helper $Helper -Lane $Lane
        $tests = [regex]::Match([IO.File]::ReadAllText($log), 'Executable .*\((.+\.exe)\)').Groups[1].Value
        if (!$tests) { throw 'cargo did not say where its test program is' }
        $env:SUSPECT_TEST_PACKAGE, $env:TMP, $env:TEMP = $Package, $temporary, $temporary
        if (![IO.Path]::IsPathRooted($tests)) { $tests = Join-Path $repo "launcher\src-tauri\$tests" }
        $answer = @(& $tests 'update::tests::the_launcher_takes_the_package' --ignored --exact --nocapture 2>&1 | ForEach-Object { "$_" })
        $answer | Where-Object { $_.Trim() } | ForEach-Object { "  $_" }
        # It is as content when no test has that name.
        if ($LASTEXITCODE -or !($answer -match 'test result: ok\. 1 passed')) { throw 'the launcher does not take the package' }
        'ok     the launcher takes it'
    } catch { "WRONG  $($_.Exception.Message)"; $ok = $false }
    finally {
        $env:SUSPECT_TEST_PACKAGE, $env:TMP, $env:TEMP = $saved
        if (Test-Path -LiteralPath $log) { Remove-Item -LiteralPath $log }
    }
}
if (!$ok) { 'CHECK=wrong'; exit 1 }
if ($files) { 'CHECK=incomplete'; exit 3 }
'CHECK=right'
