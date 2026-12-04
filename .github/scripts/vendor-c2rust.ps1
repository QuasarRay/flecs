# Vendor the exact upstream C2Rust release tree; never rewrite generated Flecs Rust.
# Executed by GitHub Actions under PowerShell 7.x, not by Bash.
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
Set-Location -LiteralPath $repo

$tag = 'v0.22.1'
$commit = 'e9ccd715597f7d63e8635629f4450e040a230118'
$vendor = Join-Path $repo 'vendor/c2rust'
$provenance = Join-Path $repo 'vendor/c2rust-upstream.json'
$tempBase = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$clone = Join-Path $tempBase 'flecs-c2rust-upstream'
$archive = Join-Path $tempBase 'flecs-c2rust-upstream.tar'
$extracted = Join-Path $tempBase 'flecs-c2rust-upstream-extracted'

$vendorExists = Test-Path -LiteralPath (Join-Path $vendor 'Cargo.toml')
if ($vendorExists) {
    if (-not (Test-Path -LiteralPath $provenance)) {
        throw 'Vendored source exists without pinned provenance; refusing to overwrite potential local patches'
    }
    $pin = Get-Content -LiteralPath $provenance -Raw | ConvertFrom-Json
    if ($pin.commit -ne $commit -or $pin.tag -ne $tag) {
        throw 'Vendored C2Rust provenance does not match the release pin'
    }
} elseif (Test-Path -LiteralPath $vendor) {
    throw 'Incomplete vendor/c2rust directory exists; refusing to overwrite it'
}

foreach ($path in @($clone, $archive, $extracted)) {
    if (Test-Path -LiteralPath $path) {
        Remove-Item -LiteralPath $path -Recurse -Force
    }
}
New-Item -Path $extracted -ItemType Directory -Force | Out-Null

& git clone --depth 1 --branch $tag --single-branch --no-recurse-submodules 'https://github.com/immunant/c2rust.git' $clone
if ($LASTEXITCODE -ne 0) { throw "Unable to clone C2Rust $tag" }
$actual = (& git -C $clone rev-parse HEAD).Trim()
if ($LASTEXITCODE -ne 0 -or $actual -ne $commit) {
    throw "C2Rust release commit mismatch; expected $commit, received $actual"
}

# Git archive contains all tracked upstream release files, including hidden
# config files. Submodules are not materialized.
& git -C $clone archive --format=tar "--output=$archive" HEAD
if ($LASTEXITCODE -ne 0) { throw 'Unable to archive pinned C2Rust source' }
& tar -xf $archive -C $extracted
if ($LASTEXITCODE -ne 0) { throw 'Unable to extract C2Rust release' }

if (-not $vendorExists) {
    New-Item -Path $vendor -ItemType Directory -Force | Out-Null
}
$added = 0
foreach ($file in Get-ChildItem -LiteralPath $extracted -Recurse -Force -File) {
    $relative = [IO.Path]::GetRelativePath($extracted, $file.FullName)
    $destination = Join-Path $vendor $relative
    if (-not (Test-Path -LiteralPath $destination)) {
        $parent = Split-Path -Parent $destination
        if (-not (Test-Path -LiteralPath $parent)) {
            New-Item -Path $parent -ItemType Directory -Force | Out-Null
        }
        Copy-Item -LiteralPath $file.FullName -Destination $destination -Force
        $added++
    }
}

# Keep upstream provenance separate: never replace patched vendored source.
if (-not (Test-Path -LiteralPath $provenance)) {
    [ordered]@{
        repository = 'https://github.com/immunant/c2rust'
        tag = $tag
        commit = $commit
        source = 'git archive HEAD; no submodule checkouts'
    } | ConvertTo-Json | Set-Content -LiteralPath $provenance -Encoding utf8
}

& git config user.name 'github-actions[bot]'
& git config user.email '41898282+github-actions[bot]@users.noreply.github.com'
# -f is essential: the original Flecs .gitignore ignores dotfiles and some
# upstream file names. Git must track the complete upstream release snapshot.
& git add -f -A -- vendor/c2rust/ vendor/c2rust-upstream.json
if ($LASTEXITCODE -ne 0) { throw 'git add of vendor directory failed' }
& git diff --cached --quiet
if ($LASTEXITCODE -eq 1) {
    & git commit -m 'vendor: preserve complete pinned C2Rust v0.22.1 source tree'
    if ($LASTEXITCODE -ne 0) { throw 'Unable to commit vendored C2Rust' }
    & git push origin 'HEAD:flecs-rs-dev'
    if ($LASTEXITCODE -ne 0) { throw 'Unable to push vendored C2Rust' }
} elseif ($LASTEXITCODE -ne 0) {
    throw "git diff --cached exited with $LASTEXITCODE"
}
Write-Host "Vendored C2Rust $tag at $commit; $added upstream files added without overwriting local fixes."
