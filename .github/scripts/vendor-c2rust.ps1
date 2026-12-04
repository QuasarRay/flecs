# Vendor the exact upstream C2Rust release tree; never rewrite generated Flecs Rust.
# Executed by GitHub Actions under PowerShell 7.x, not by a shell script.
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

if (Test-Path -LiteralPath (Join-Path $vendor 'Cargo.toml')) {
    if (-not (Test-Path -LiteralPath $provenance)) {
        throw 'Vendored source exists without pinned provenance; refusing to overwrite potential local patches'
    }
    $pin = Get-Content -LiteralPath $provenance -Raw | ConvertFrom-Json
    if ($pin.commit -ne $commit -or $pin.tag -ne $tag) {
        throw 'Vendored C2Rust provenance does not match the release pin'
    }
    Write-Host "Keeping vendored $tag including any translator bug fixes."
    exit 0
}

if (Test-Path -LiteralPath $vendor) {
    throw 'Incomplete vendor/c2rust directory exists; refusing to overwrite it'
}

if (Test-Path -LiteralPath $clone) {
    Remove-Item -LiteralPath $clone -Recurse -Force
}
if (Test-Path -LiteralPath $archive) {
    Remove-Item -LiteralPath $archive -Force
}
New-Item -Path $vendor -ItemType Directory -Force | Out-Null

& git clone --depth 1 --branch $tag --single-branch --no-recurse-submodules 'https://github.com/immunant/c2rust.git' $clone
if ($LASTEXITCODE -ne 0) { throw "Unable to clone C2Rust $tag" }
$actual = (& git -C $clone rev-parse HEAD).Trim()
if ($LASTEXITCODE -ne 0 -or $actual -ne $commit) {
    throw "C2Rust release commit mismatch; expected $commit, received $actual"
}

# Git archive contains tracked upstream release files, including its workspace
# members, tests, licenses and lockfile, but no .git history or submodule clones.
& git -C $clone archive --format=tar "--output=$archive" HEAD
if ($LASTEXITCODE -ne 0) { throw 'Unable to archive pinned C2Rust source' }
& tar -xf $archive -C $vendor
if ($LASTEXITCODE -ne 0) { throw 'Unable to extract C2Rust release into vendor/' }

# Store provenance outside the upstream tree so the initial copy stays exact.
[ordered]@{
    repository = 'https://github.com/immunant/c2rust'
    tag = $tag
    commit = $commit
    source = 'git archive HEAD; no submodule checkouts'
} | ConvertTo-Json | Set-Content -LiteralPath $provenance -Encoding utf8

& git config user.name 'github-actions[bot]'
& git config user.email '41898282+github-actions[bot]@users.noreply.github.com'
& git add -A -- vendor/c2rust/ vendor/c2rust-upstream.json
if ($LASTEXITCODE -ne 0) { throw 'git add of vendor directory failed' }
& git diff --cached --quiet
if ($LASTEXITCODE -eq 1) {
    & git commit -m 'vendor: pin original C2Rust v0.22.1 sources'
    if ($LASTEXITCODE -ne 0) { throw 'Unable to commit vendored C2Rust' }
    & git push origin 'HEAD:flecs-rs-dev'
    if ($LASTEXITCODE -ne 0) { throw 'Unable to push vendored C2Rust' }
} elseif ($LASTEXITCODE -ne 0) {
    throw "git diff --cached exited with $LASTEXITCODE"
}
Write-Host "Vendored C2Rust $tag at $commit (no generated Rust modified)."
