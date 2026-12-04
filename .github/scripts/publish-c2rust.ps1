# Commit only the raw C2Rust output. Never rewrite its contents.
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
Set-Location -LiteralPath $repo
$output = Join-Path $repo 'flecs-rs'
if (-not (Test-Path -LiteralPath $output)) {
    Write-Host 'No C2Rust output directory exists; nothing to publish.'
    exit 0
}

$generated = @(Get-ChildItem -LiteralPath $output -Recurse -File)
if ($generated.Count -eq 0) {
    Write-Host 'C2Rust output directory is empty; nothing to publish.'
    exit 0
}

& git config user.name 'github-actions[bot]'
& git config user.email '41898282+github-actions[bot]@users.noreply.github.com'
& git add -A -- flecs-rs/
if ($LASTEXITCODE -ne 0) { throw 'git add failed' }
& git diff --cached --quiet
if ($LASTEXITCODE -eq 0) {
    Write-Host 'Raw C2Rust output is already committed.'
    exit 0
}
if ($LASTEXITCODE -ne 1) { throw "git diff --cached failed ($LASTEXITCODE)" }

& git commit -m 'chore(c2rust): preserve raw transpiler output from Flecs v4.2.0'
if ($LASTEXITCODE -ne 0) { throw "git commit failed ($LASTEXITCODE)" }
& git push origin 'HEAD:flecs-rs-dev'
if ($LASTEXITCODE -ne 0) { throw "git push failed ($LASTEXITCODE)" }
Write-Host 'Published unmodified generated files to flecs-rs-dev.'
