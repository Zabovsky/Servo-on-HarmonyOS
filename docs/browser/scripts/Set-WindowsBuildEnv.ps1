#Requires -Version 5.1
<#
.SYNOPSIS
  Pin MSVC / LLVM / cargo PATH for desktop Servo builds on this machine.

.DESCRIPTION
  Mirrors docs/browser/DEVELOPMENT_STATUS.md "Windows build notes".
  Dot-source or call from Build-Windows.ps1. Do not use VS 2026 Developer shells.
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'

$vsRoot = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools'
$vs = Join-Path $vsRoot 'VC\Tools\MSVC\14.44.35207'
$sdk = 'C:\Program Files (x86)\Windows Kits\10'
$sdkVer = '10.0.26100.0'
$llvmBin = Join-Path $env:USERPROFILE '.local\llvm\bin'
$ninjaBin = Join-Path $env:USERPROFILE '.local\bin'
$cmakeBin = 'C:\Program Files\CMake\bin'
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'

foreach ($required in @(
        (Join-Path $vs 'include'),
        (Join-Path $sdk "Include\$sdkVer\ucrt"),
        (Join-Path $llvmBin 'clang.exe'),
        (Join-Path $cargoBin 'cargo.exe')
    )) {
    if (-not (Test-Path $required)) {
        throw "Missing build prerequisite: $required. See docs/browser/BUILD_WINDOWS.md and DEVELOPMENT_STATUS.md."
    }
}

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path

$env:LIBCLANG_PATH = $llvmBin
$env:VCToolsInstallDir = "$vs\"
$env:VCINSTALLDIR = (Join-Path $vsRoot 'VC\')
$env:INCLUDE = "$vs\include;$sdk\Include\$sdkVer\ucrt;$sdk\Include\$sdkVer\um;$sdk\Include\$sdkVer\shared"
$env:LIB = "$vs\lib\x64;$sdk\Lib\$sdkVer\ucrt\x64;$sdk\Lib\$sdkVer\um\x64"
$env:CARGO_TARGET_DIR = Join-Path $repoRoot 'target'

$prepend = @(
    (Join-Path $vs 'bin\Hostx64\x64'),
    (Join-Path $sdk "bin\$sdkVer\x64"),
    $llvmBin,
    $cmakeBin,
    $cargoBin,
    $ninjaBin
) | Where-Object { $_ -and (Test-Path $_) }

$pathParts = $env:Path -split ';' | Where-Object { $_ }
foreach ($p in $prepend) {
    $pathParts = @($p) + ($pathParts | Where-Object { $_ -ne $p })
}
$env:Path = $pathParts -join ';'

Write-Host "Windows build env ready (VS 2022 BuildTools + LLVM)."
Write-Host "CARGO_TARGET_DIR=$env:CARGO_TARGET_DIR"
Write-Host "LIBCLANG_PATH=$env:LIBCLANG_PATH"
