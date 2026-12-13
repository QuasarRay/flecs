# The C2Rust engine is the only program allowed to edit Rust source in this candidate.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$Root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$Raw = Join-Path $Root 'flecs-rs'
$Candidate = Join-Path $env:RUNNER_TEMP 'flecs-refactored'
$Build = Join-Path $env:RUNNER_TEMP 'c2rust-refactor-target'
$Target = Join-Path $env:RUNNER_TEMP 'flecs-refactor-target'
$Report = Join-Path $Root '.c2rust-run'
$Vendor = Join-Path $Root 'vendor/c2rust'
$Nightly = 'nightly-2022-08-08'
New-Item -ItemType Directory -Force $Report | Out-Null
if (Test-Path -LiteralPath $Candidate) { throw 'Refactoring candidate must be a fresh copy' }
function Get-RustManifest([string] $Directory) {
    @(Get-ChildItem -LiteralPath $Directory -Recurse -File -Filter '*.rs' | Sort-Object FullName | ForEach-Object {
        "$([IO.Path]::GetRelativePath($Directory, $_.FullName)) $((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash)"
    })
}
$Before = Get-RustManifest $Raw
if ($Before.Count -eq 0) { throw 'No generated Rust source available' }
$Before | Set-Content -LiteralPath "$Report/refactor-input.sha256"
Copy-Item -LiteralPath $Raw -Destination $Candidate -Recurse
$ValidationLock = Join-Path $PSScriptRoot 'flecs-validation.Cargo.lock'
$CandidateLock = Join-Path $Candidate 'Cargo.lock'
Copy-Item -LiteralPath $ValidationLock -Destination $CandidateLock
$LockHash = (Get-FileHash -LiteralPath $ValidationLock -Algorithm SHA256).Hash
try {
    rustup toolchain install $Nightly --profile minimal --component rustc-dev --component rust-src
    cargo "+$Nightly" build --locked --manifest-path "$Vendor/Cargo.toml" --target-dir $Build -p c2rust-refactor
    $Sysroot = (rustc "+$Nightly" --print sysroot).Trim()
    $env:LD_LIBRARY_PATH = "$Sysroot/lib" + [IO.Path]::PathSeparator + $env:LD_LIBRARY_PATH
    $env:RUSTUP_TOOLCHAIN = $Nightly
    $Refactor = Join-Path $Build 'debug/c2rust-refactor'
    $Passes = @('remove_redundant_casts', ';', 'fix_unused_unsafe')
    Push-Location -LiteralPath $Candidate
    try {
        $env:CARGO_TARGET_DIR = "$env:RUNNER_TEMP/flecs-refactor-discovery"
        # Run Cargo directly first: the engine's embedded Cargo suppresses compiler details.
        cargo "+$Nightly" check --locked --manifest-path "$Candidate/Cargo.toml"
        try {
            & $Refactor --cargo --rewrite-mode inplace @Passes *> "$Report/refactor-engine.log"
        } catch {
            if (Test-Path -LiteralPath "$Report/refactor-engine.log") {
                Get-Content -LiteralPath "$Report/refactor-engine.log" -Tail 120 | Write-Host
            }
            throw
        }
        if ($LockHash -ne (Get-FileHash -LiteralPath $CandidateLock -Algorithm SHA256).Hash) {
            throw 'The refactoring engine changed the locked dependency graph'
        }
    } finally { Pop-Location }
    $After = Get-RustManifest $Candidate
    $After | Set-Content -LiteralPath "$Report/refactor-output.sha256"
    $Changes = @(Compare-Object $Before $After)
    $Changes | Out-String -Width 4000 | Set-Content -LiteralPath "$Report/refactor-delta.txt"
    if (-not $Changes) { throw 'The refactoring engine produced no Rust source changes' }
    $ToolchainFile = Get-Content -Raw -LiteralPath "$Candidate/rust-toolchain.toml"
    if ($ToolchainFile -notmatch '(?m)^\s*channel\s*=\s*"([^"]+)"') { throw 'Missing generated toolchain' }
    $GeneratedToolchain = $Matches[1]
    cargo "+$GeneratedToolchain" build --locked --manifest-path "$Candidate/Cargo.toml" --target-dir $Target
    if (Compare-Object $After (Get-RustManifest $Candidate)) {
        throw 'Candidate Rust changed during build'
    }
} finally {
    if (Compare-Object $Before (Get-RustManifest $Raw)) {
        throw 'Raw transpiler output was changed'
    }
}
