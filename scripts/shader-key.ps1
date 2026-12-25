# SPDX-License-Identifier: GPL-3.0-or-later
# What an engine keeps its translated shaders and its pipelines under, told from its source: the engine names a
# translation by the content of its translator (shader_cache.rs), so the same files give the same names. With other files
# none of the shaders a player has may serve, and making them takes half an hour.
#   scripts\shader-key.ps1 -Commit <commit of the engine>
# `shaders`: the translator and the replacement shaders. `pipelines`: the code that makes the pipelines from them.
param([Parameter(Mandatory)][string]$Commit)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
function Get-Key([string[]]$Paths) {
    $ids = foreach ($path in $Paths) {
        $id = & git -C $repo rev-parse --verify --quiet "${Commit}:$path"
        if ($LASTEXITCODE) { throw "$path is not in $Commit" }
        "$path $id"
    }
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($ids -join "`n"))).ToLowerInvariant()
}
[pscustomobject]@{
    shaders = Get-Key 'engine/crates/suspect-shader', 'engine/crates/suspect-gpu/src/shader_cache.rs', 'engine/shaders/replace'
    pipelines = Get-Key 'engine/crates/suspect-gpu', 'engine/crates/suspect-pipeline', 'engine/Cargo.lock'
}
