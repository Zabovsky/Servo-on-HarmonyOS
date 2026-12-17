#Requires -Version 5.1
<#
.SYNOPSIS
  Approved Phase-5 entry: Windows stock servoshell bootstrap/build/smoke.

.DESCRIPTION
  Agents must not re-run mach/cargo ad-hoc during feature phases — invoke this
  script (via build.bat windows) instead. Records nothing itself; update
  DEVELOPMENT_STATUS.md after a successful run.

.EXAMPLE
  .\docs\browser\scripts\Build-Windows.ps1
  .\docs\browser\scripts\Build-Windows.ps1 -SkipBootstrap -Jobs 2
#>
[CmdletBinding()]
param(
    [switch]$SkipBootstrap,
    [int]$Jobs = 2,
    [switch]$NoSmoke,
    [string]$SmokeUrl = 'https://example.com',
    [int]$SmokeSeconds = 15
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
Set-Location $repoRoot

Write-Host '=== Servo product Phase 5: Windows stock (bat-only) ==='
Write-Host "Repo: $repoRoot"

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

if (-not $SkipBootstrap) {
    Invoke-Mach @('bootstrap', '-y')
}

$buildArgs = @('build')
if ($Jobs -gt 0) {
    $buildArgs += @('-j', "$Jobs")
}
Invoke-Mach $buildArgs

$binary = Join-Path $repoRoot 'target\debug\servoshell.exe'
if (-not (Test-Path $binary)) {
    throw "Expected binary missing: $binary"
}
Write-Host "Binary OK: $binary"

if (-not $NoSmoke) {
    Write-Host "Smoke: headless $SmokeUrl (${SmokeSeconds}s)…"
    $proc = Start-Process -FilePath $binary -ArgumentList @('--headless', $SmokeUrl) -PassThru -WindowStyle Hidden
    Start-Sleep -Seconds $SmokeSeconds
    if ($proc.HasExited) {
        throw "Headless smoke exited early (code $($proc.ExitCode))."
    }
    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    Write-Host "Smoke OK (process stayed up ${SmokeSeconds}s)."
}

Write-Host '=== Windows stock build finished ==='
Write-Host 'Record results in docs/browser/DEVELOPMENT_STATUS.md if this was a verification run.'
exit 0
