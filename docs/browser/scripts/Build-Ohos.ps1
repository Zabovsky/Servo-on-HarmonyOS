#Requires -Version 5.1
<#
.SYNOPSIS
  Approved Phase-5 entry: OHOS/Harmony native .so + HAP package + MatePad install.

.DESCRIPTION
  Chain: DevEco env → optional bootstrap --ohos → build → package → install.
  Product/flavor defaults to harmonyos (MatePad). Do not claim device support
  until install + smoke are recorded in DEVELOPMENT_STATUS.md.

.EXAMPLE
  .\docs\browser\scripts\Build-Ohos.ps1
  .\docs\browser\scripts\Build-Ohos.ps1 -Bootstrap
  .\docs\browser\scripts\Build-Ohos.ps1 -SkipBuild
  .\docs\browser\scripts\Build-Ohos.ps1 -SkipInstall
#>
[CmdletBinding()]
param(
    # Opt-in: cargo-ohos / SDK bootstrap is slow; skip unless toolchain changed.
    [switch]$Bootstrap,
    [switch]$SkipBootstrap,
    [switch]$SkipBuild,
    [switch]$SkipPackage,
    [switch]$SkipInstall,
    [string]$Flavor = 'harmonyos',
    [string]$SigningConfigPath
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
Set-Location $repoRoot

Write-Host '=== Servo product Phase 5: OHOS / Harmony (bat-only) ==='
Write-Host "Repo: $repoRoot"
Write-Host "Flavor: $Flavor"

$devEcoEnv = Join-Path $repoRoot 'support\openharmony\Set-DevEcoEnv.ps1'
if (-not (Test-Path $devEcoEnv)) {
    throw "Missing $devEcoEnv"
}
. $devEcoEnv -SigningConfigPath $SigningConfigPath

if (-not $env:SERVO_OHOS_SIGNING_CONFIG -or -not (Test-Path $env:SERVO_OHOS_SIGNING_CONFIG)) {
    throw @"
SERVO_OHOS_SIGNING_CONFIG is missing or not a file.
Run DevEco Automatic Signing (product=$Flavor), then:
  support\openharmony\signing\New-SigningConfigs.ps1 -RestoreBuildProfile
See support/openharmony/signing/README.md.
"@
}

# cargo-ohos / cc-rs need the Windows MSVC+LLVM env as well for host tools.
. (Join-Path $PSScriptRoot 'Set-WindowsBuildEnv.ps1')

$mach = Join-Path $repoRoot 'mach.ps1'
if (-not (Test-Path $mach)) {
    throw "mach.ps1 not found at $mach"
}

function Invoke-Mach([string[]]$MachArgs) {
    Write-Host ("→ .\mach.ps1 " + ($MachArgs -join ' '))
    & $mach @MachArgs
    if ($LASTEXITCODE -ne 0) {
        throw "mach failed (exit $LASTEXITCODE): $($MachArgs -join ' ')"
    }
}

$flavorArg = "--flavor=$Flavor"

# Default: no bootstrap (slow). Pass -Bootstrap after SDK/toolchain changes.
# -SkipBootstrap is accepted for older call sites and forces skip even with -Bootstrap.
if ($Bootstrap -and -not $SkipBootstrap) {
    Invoke-Mach @('bootstrap', '--ohos', '-y')
}

# Release native code: debug Servo on MatePad saturates the CPU and spins fans.
if (-not $SkipBuild) {
    Invoke-Mach @('build', '--ohos', '--release', $flavorArg)
}

if (-not $SkipPackage) {
    Invoke-Mach @('package', '--ohos', '--release', $flavorArg)
}

if (-not $SkipInstall) {
    Write-Host 'Checking hdc device list…'
    $hdc = Get-Command hdc -ErrorAction SilentlyContinue
    if (-not $hdc) {
        throw 'hdc not on PATH. Re-run Set-DevEcoEnv.ps1 or install DevEco toolchains.'
    }
    & hdc list targets
    if ($LASTEXITCODE -ne 0) {
        Write-Warning "hdc list targets returned $LASTEXITCODE — install may still work if one device is connected."
    }
    Invoke-Mach @('install', '--ohos', '--release', $flavorArg)
}

Write-Host '=== OHOS package/install chain finished ==='
Write-Host 'Smoke the app on MatePad, then record results in docs/browser/DEVELOPMENT_STATUS.md.'
Write-Host 'Do not claim MatePad support until that smoke is recorded.'
exit 0
