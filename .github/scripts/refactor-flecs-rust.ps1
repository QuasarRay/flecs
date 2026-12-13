# The C2Rust engine is the only program allowed to edit Rust source in this candidate.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$Root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$Raw = Join-Path $Root 'flecs-rs'
$Candidate = Join-Path $env:RUNNER_TEMP 'flecs-refactored'
$C2Rust = Join-Path $env:RUNNER_TEMP 'c2rust-vendor-target/release/c2rust'
$Target = Join-Path $env:RUNNER_TEMP 'flecs-refactor-target'
$Report = Join-Path $Root '.c2rust-run'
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
    try {
        foreach ($Pass in @('make_pure_helpers_safe', 'fix_unused_unsafe', 'fix_redundant_casts', 'add_scalar_field_readers')) {
            $Scratch = Join-Path $env:RUNNER_TEMP "flecs-stable-refactor-$Pass"
            New-Item -ItemType Directory -ErrorAction Stop $Scratch | Out-Null
            & $C2Rust refactor-stable $Pass $Candidate $Scratch *>> "$Report/refactor-engine.log"
        }
    } catch {
        if (Test-Path -LiteralPath "$Report/refactor-engine.log") {
            Get-Content -LiteralPath "$Report/refactor-engine.log" -Tail 120 | Write-Host
        }
        throw
    }
    if ($LockHash -ne (Get-FileHash -LiteralPath $CandidateLock -Algorithm SHA256).Hash) {
        throw 'The refactoring engine changed the locked dependency graph'
    }
    $After = Get-RustManifest $Candidate
    $After | Set-Content -LiteralPath "$Report/refactor-output.sha256"
    $Changes = @(Compare-Object $Before $After)
    $Changes | Out-String -Width 4000 | Set-Content -LiteralPath "$Report/refactor-delta.txt"
    if (-not $Changes) { throw 'The refactoring engine produced no Rust source changes' }
    cargo +stable build --locked --manifest-path "$Candidate/Cargo.toml" --target-dir $Target

    # Compile a Rust client outside the generated crate. Reuse its exact
    # dependency lock and extend it only with the external test package.
    $Consumer = Join-Path $env:RUNNER_TEMP 'flecs-safe-api-check'
    New-Item -ItemType Directory -ErrorAction Stop (Join-Path $Consumer 'tests') | Out-Null
    $CandidatePath = ConvertTo-Json -Compress $Candidate
    @"
[package]
name = "flecs_safe_api_check"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
flecs_rs = { path = $CandidatePath }
"@ | Set-Content -LiteralPath "$Consumer/Cargo.toml" -Encoding utf8NoBOM
    Copy-Item -LiteralPath $CandidateLock -Destination "$Consumer/Cargo.lock"
    @'

[[package]]
name = "flecs_safe_api_check"
version = "0.0.0"
dependencies = ["flecs_rs"]
'@ | Add-Content -LiteralPath "$Consumer/Cargo.lock" -Encoding utf8NoBOM
    Copy-Item -LiteralPath "$PSScriptRoot/test-flecs-safe-api.rs" -Destination "$Consumer/tests/safe_api.rs"
    try {
        cargo +stable test --locked --manifest-path "$Consumer/Cargo.toml" --target-dir $Target --test safe_api 1> "$Report/safe-api-tests.log" 2> "$Report/safe-api-build.log"
    } catch {
        foreach ($Log in @('safe-api-build.log', 'safe-api-tests.log')) {
            if (Test-Path -LiteralPath "$Report/$Log") {
                Get-Content -LiteralPath "$Report/$Log" -Tail 80 | Write-Host
            }
        }
        throw
    }
    Get-Content -LiteralPath "$Report/safe-api-tests.log" -Tail 12 | Write-Host
    if (Compare-Object $After (Get-RustManifest $Candidate)) {
        throw 'Candidate Rust changed during build or consumer test'
    }
    if ($LockHash -ne (Get-FileHash -LiteralPath $CandidateLock -Algorithm SHA256).Hash) {
        throw 'Candidate lock changed during build or consumer test'
    }
} finally {
    if (Compare-Object $Before (Get-RustManifest $Raw)) {
        throw 'Raw transpiler output was changed'
    }
}
