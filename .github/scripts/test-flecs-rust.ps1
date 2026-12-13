# Execute Flecs v4.2.0's original six C/C++ CTest groups against a Rust staticlib.
# Never recompile or link original Flecs C implementations into the tested binary.
[CmdletBinding()]
param([string] $RustArchive, [string] $CtestDirectory)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
Set-Location -LiteralPath $repo
$temp = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$archive = if ($RustArchive) { $RustArchive } else { Join-Path $temp 'flecs-c2rust-target/debug/libflecs_rs.a' }
$buildDir = if ($CtestDirectory) { $CtestDirectory } else { Join-Path $temp 'flecs-rust-ctest' }
$bakeDir = Join-Path $repo 'bake'

if (-not (Test-Path -LiteralPath $archive)) {
    throw "No Rust static library at $archive; cannot claim Flecs tests have run"
}
if (-not (Test-Path -LiteralPath $bakeDir)) {
    & git clone --depth 1 'https://github.com/SanderMertens/bake.git' $bakeDir
    if ($LASTEXITCODE -ne 0) { throw 'Unable to clone Bake (required by original Flecs CMake test suite)' }
}

& cmake -S (Join-Path $repo '.github/cmake/flecs-rust-validation') -B $buildDir -G Ninja "-DFLECS_ROOT=$repo" "-DFLECS_RUST_STATICLIB=$archive" '-DBAKE_DIRECTORY=bake'
if ($LASTEXITCODE -ne 0) { throw "CMake configure failed ($LASTEXITCODE)" }

& cmake --build $buildDir --parallel 2
if ($LASTEXITCODE -ne 0) { throw "Flecs test binary linking against translated Rust failed ($LASTEXITCODE)" }

& ctest --test-dir $buildDir --output-on-failure --timeout 1200
if ($LASTEXITCODE -ne 0) { throw "Flecs original tests against translated Rust failed ($LASTEXITCODE)" }
