# Requires PowerShell 7.x. Run only from .github/workflows/flecs-c2rust.yml.
# Intentionally never patches, formats, or edits C2Rust-generated files.
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
Set-Location -LiteralPath $repo
$rawDir = Join-Path $repo 'flecs-rs'
$reportDir = Join-Path $repo '.c2rust-run'
$runnerTemp = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$cmakeDir = Join-Path $runnerTemp 'flecs-c2rust-cmake'
$compileDir = Join-Path $runnerTemp 'flecs-c2rust-compile'
$targetDir = Join-Path $runnerTemp 'flecs-c2rust-target'
$baseline = '6566d4b7bdc597d0b74d5e0a4104d4ae6ac49402'

New-Item -Path $reportDir -ItemType Directory -Force | Out-Null
$report = [ordered]@{
    baseline_tag = 'v4.2.0'
    baseline_sha = $baseline
    translator = 'c2rust 0.22.1'
    shell = 'pwsh'
    translation = 'not-run'
    compilation = 'not-run'
    c_source_files = 0
    compilation_commands = 0
    generated_rs_files = 0
    generated_files_unchanged = $null
    failure_stage = $null
    error = $null
}

$stage = 'baseline-check'
$failed = $false

try {
    & git merge-base --is-ancestor $baseline HEAD
    if ($LASTEXITCODE -ne 0) { throw 'HEAD does not descend from Flecs v4.2.0' }

    $stage = 'cmake-configure'
    if (Test-Path -LiteralPath $rawDir) {
        Remove-Item -LiteralPath $rawDir -Recurse -Force
    }
    foreach ($path in @($cmakeDir, $compileDir, $targetDir)) {
        if (Test-Path -LiteralPath $path) {
            Remove-Item -LiteralPath $path -Recurse -Force
        }
    }

    & cmake -S $repo -B $cmakeDir -G Ninja '-DCMAKE_EXPORT_COMPILE_COMMANDS=ON' '-DFLECS_STATIC=ON' '-DFLECS_SHARED=OFF' '-DFLECS_TESTS=OFF' "-DCMAKE_C_COMPILER=$env:CLANG_PATH"
    if ($LASTEXITCODE -ne 0) { throw "CMake configure failed ($LASTEXITCODE)" }

    $stage = 'cmake-build'
    & cmake --build $cmakeDir --parallel 2
    if ($LASTEXITCODE -ne 0) { throw "Flecs C baseline build failed ($LASTEXITCODE)" }

    $stage = 'compilation-database'
    $dbPath = Join-Path $cmakeDir 'compile_commands.json'
    if (-not (Test-Path -LiteralPath $dbPath)) { throw 'CMake did not emit compile_commands.json' }
    $database = @(Get-Content -LiteralPath $dbPath -Raw | ConvertFrom-Json)
    $sourceFiles = @(Get-ChildItem -LiteralPath (Join-Path $repo 'src') -Filter '*.c' -Recurse -File)
    $commandFiles = @($database | ForEach-Object { [IO.Path]::GetFullPath($_.file) } | Sort-Object -Unique)
    $report.c_source_files = $sourceFiles.Count
    $report.compilation_commands = $commandFiles.Count
    if ($sourceFiles.Count -ne $commandFiles.Count) {
        throw "Compilation database covers $($commandFiles.Count) of $($sourceFiles.Count) C files"
    }

    $stage = 'c2rust-transpile'
    $report.translation = 'running'
    & c2rust transpile --fail-on-error --emit-build-files --output-dir $rawDir $dbPath
    $transpileExitCode = $LASTEXITCODE
    if ($transpileExitCode -ne 0) { throw "C2Rust transpilation failed ($transpileExitCode)" }

    $manifestPath = Join-Path $rawDir 'Cargo.toml'
    if (-not (Test-Path -LiteralPath $manifestPath)) { throw 'C2Rust did not emit a Cargo.toml' }
    $rustFiles = @(Get-ChildItem -LiteralPath (Join-Path $rawDir 'src') -Filter '*.rs' -Recurse -File)
    $report.generated_rs_files = $rustFiles.Count
    if ($rustFiles.Count -lt $sourceFiles.Count) {
        throw "C2Rust emitted $($rustFiles.Count) Rust files for $($sourceFiles.Count) C files"
    }
    $report.translation = 'succeeded'

    # Cargo receives a byte-for-byte copy; the published translator output remains untouched.
    $stage = 'cargo-build'
    Copy-Item -LiteralPath $rawDir -Destination $compileDir -Recurse -Force
    $sourceHashes = @{}
    foreach ($file in @(Get-ChildItem -LiteralPath $rawDir -Recurse -File)) {
        $relative = [IO.Path]::GetRelativePath($rawDir, $file.FullName)
        $sourceHashes[$relative] = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash
    }
    # Pin both validation builds to the same dependency versions as refactor discovery.
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'flecs-validation.Cargo.lock') -Destination (Join-Path $compileDir 'Cargo.lock')
    # C2Rust emits its own rust-toolchain.toml. Cargo's manifest-path argument
    # does not select that toolchain when the current directory is elsewhere.
    $toolchainFile = Join-Path $rawDir 'rust-toolchain.toml'
    if (-not (Test-Path -LiteralPath $toolchainFile)) {
        throw 'C2Rust did not emit its required Rust toolchain specification'
    }
    $toolchainText = Get-Content -LiteralPath $toolchainFile -Raw
    if ($toolchainText -notmatch '(?m)^\s*channel\s*=\s*"([^"]+)"') {
        throw 'Generated rust-toolchain.toml has no channel declaration'
    }
    $toolchain = $Matches[1]
    & rustup toolchain install $toolchain --profile minimal
    if ($LASTEXITCODE -ne 0) { throw "Required Rust toolchain $toolchain could not be installed ($LASTEXITCODE)" }

    $report.compilation = 'running'
    & cargo "+$toolchain" build --locked --manifest-path (Join-Path $compileDir 'Cargo.toml') --target-dir $targetDir
    $compileExitCode = $LASTEXITCODE

    $altered = @()
    foreach ($relative in $sourceHashes.Keys) {
        $path = Join-Path $rawDir $relative
        if (-not (Test-Path -LiteralPath $path)) {
            $altered += $relative
        } elseif ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $sourceHashes[$relative]) {
            $altered += $relative
        }
    }
    $report.generated_files_unchanged = ($altered.Count -eq 0)
    if ($altered.Count -gt 0) { throw "Generated files unexpectedly changed: $($altered -join ', ')" }
    if ($compileExitCode -ne 0) { throw "Unmodified Rust does not compile (cargo exit $compileExitCode)" }
    $report.compilation = 'succeeded'
}
catch {
    $failed = $true
    $report.failure_stage = $stage
    $report.error = $_.Exception.Message
    if ($stage -eq 'c2rust-transpile' -or ($stage -eq 'cargo-build' -and $report.translation -ne 'succeeded')) {
        $report.translation = 'failed'
    }
    if ($stage -eq 'cargo-build') { $report.compilation = 'failed' }
    Write-Error -ErrorAction Continue "Flecs C2Rust pipeline failed at $($stage): $($report.error)"
}
finally {
    if (Test-Path -LiteralPath $rawDir) {
        $report.generated_rs_files = @(Get-ChildItem -LiteralPath $rawDir -Recurse -File -Filter '*.rs').Count
    }
    $reportFile = Join-Path $reportDir 'result.json'
    $report | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $reportFile -Encoding utf8

    $summary = @(
        '## Flecs v4.2.0 → C2Rust 0.22.1 (unmodified)',
        '',
        "- Source C files: $($report.c_source_files)",
        "- Compilation database entries: $($report.compilation_commands)",
        "- Generated Rust files: $($report.generated_rs_files)",
        "- Translation: $($report.translation)",
        "- Compilation: $($report.compilation)",
        "- Raw files unchanged: $($report.generated_files_unchanged)",
        "- Failure stage: $($report.failure_stage)",
        "- Error: $($report.error)",
        '',
        'The original C2Rust output is preserved separately from the refactoring candidate.'
    )
    if ($env:GITHUB_STEP_SUMMARY) {
        Add-Content -LiteralPath $env:GITHUB_STEP_SUMMARY -Value ($summary -join "`n")
    }
    $summary | ForEach-Object { Write-Host $_ }
}

if ($failed) { exit 1 }
exit 0
