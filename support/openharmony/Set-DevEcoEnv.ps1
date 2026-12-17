#Requires -Version 5.1
<#
.SYNOPSIS
  Sets DevEco / OpenHarmony env for Servo HAP sync, package, and mach --ohos.

.DESCRIPTION
  Prefer space-free SDK paths when available:
    C:\deveco-sdk  -> junction to DevEco Studio\sdk
    C:\ohos-sdk\native -> real copy of native (cargo-ohos cannot use paths with spaces)

  Dot-source into the current session:
    . .\support\openharmony\Set-DevEcoEnv.ps1

  Persist for the user account (optional):
    . .\support\openharmony\Set-DevEcoEnv.ps1 -Persist

  Then Sync / package with product harmonyos:
    cd support\openharmony
    ohpm install
    hvigorw --sync -p product=harmonyos --no-daemon
#>
[CmdletBinding()]
param(
    [switch]$Persist,
    [switch]$SkipPath,
    [string]$SigningConfigPath
)

$ErrorActionPreference = 'Stop'

function Resolve-DevEcoSdkHome {
    if ($env:DEVECO_SDK_HOME -and (Test-Path (Join-Path $env:DEVECO_SDK_HOME 'default'))) {
        return (Resolve-Path $env:DEVECO_SDK_HOME).Path
    }
    foreach ($candidate in @(
            'C:\deveco-sdk',
            'C:\Program Files\Huawei\DevEco Studio\sdk'
        )) {
        if (Test-Path (Join-Path $candidate 'default')) {
            return $candidate
        }
    }
    throw 'DevEco SDK not found. Install DevEco Studio or create C:\deveco-sdk junction.'
}

function Resolve-OhosSdkNative([string]$DevEcoSdkHome) {
    # Prefer a space-free copy: cargo-ohos / cc-rs break on "Program Files".
    foreach ($candidate in @(
            'C:\ohos-sdk\native',
            (Join-Path $DevEcoSdkHome 'default\openharmony\native')
        )) {
        if (Test-Path (Join-Path $candidate 'llvm')) {
            return $candidate
        }
    }
    throw 'OHOS native SDK not found. Expected C:\ohos-sdk\native or <DEVECO_SDK_HOME>\default\openharmony\native.'
}

function Resolve-SigningConfig([string]$Explicit) {
    if ($Explicit) { return $Explicit }
    if ($env:SERVO_OHOS_SIGNING_CONFIG -and (Test-Path $env:SERVO_OHOS_SIGNING_CONFIG)) {
        return $env:SERVO_OHOS_SIGNING_CONFIG
    }
    $here = $PSScriptRoot
    $local = Join-Path $here 'signing\signing-configs.json'
    if (Test-Path $local) { return $local }
    return $null
}

$deveco = Resolve-DevEcoSdkHome
$native = Resolve-OhosSdkNative $deveco
$toolchains = Join-Path $deveco 'default\openharmony\toolchains'
$hvigorBin = 'C:\Program Files\Huawei\DevEco Studio\tools\hvigor\bin'
$nodeBin = 'C:\Program Files\Huawei\DevEco Studio\tools\node'
$ohpmBin = 'C:\Program Files\Huawei\DevEco Studio\tools\ohpm\bin'

$env:DEVECO_SDK_HOME = $deveco
$env:OHOS_SDK_NATIVE = $native
# Harmony product uses DevEco SDK; do not point at empty %LOCALAPPDATA%\Huawei\Sdk.
Remove-Item Env:OHOS_BASE_SDK_HOME -ErrorAction SilentlyContinue

$signing = Resolve-SigningConfig $SigningConfigPath
if ($signing) {
    $env:SERVO_OHOS_SIGNING_CONFIG = (Resolve-Path $signing).Path
} else {
    Write-Warning "SERVO_OHOS_SIGNING_CONFIG not set. Run signing\New-SigningConfigs.ps1 after DevEco Automatic Signing (product=harmonyos / MatePad)."
}

if (-not $SkipPath) {
    $prepend = @(
        $hvigorBin,
        $toolchains,
        $nodeBin,
        $ohpmBin
    ) | Where-Object { $_ -and (Test-Path $_) }
    foreach ($p in $prepend) {
        $parts = $env:Path -split ';' | Where-Object { $_ -and ($_ -ne $p) }
        $env:Path = (@($p) + $parts) -join ';'
    }
}

# IDE/TS resolution for hvigorfile.ts: junction DevEco-bundled plugins into project node_modules.
# (hvigorw does the same under its wrapper cache; Cursor needs them next to the project files.)
function Ensure-Junction([string]$Link, [string]$Target) {
    if (-not (Test-Path -LiteralPath $Target)) { return $false }
    if (Test-Path -LiteralPath $Link) {
        $item = Get-Item -LiteralPath $Link -Force
        $current = if ($item.LinkType) { $item.Target } else { $null }
        $currentPath = if ($current -is [array]) { $current[0] } else { $current }
        if ($currentPath -and ((Resolve-Path -LiteralPath $currentPath).Path -eq (Resolve-Path -LiteralPath $Target).Path)) {
            return $true
        }
        Remove-Item -LiteralPath $Link -Force -Recurse
    }
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Link) | Out-Null
    New-Item -ItemType Junction -Path $Link -Target $Target | Out-Null
    return $true
}

$hvigorTools = 'C:\Program Files\Huawei\DevEco Studio\tools\hvigor'
$ohosNm = Join-Path $PSScriptRoot 'node_modules\@ohos'
$linked = $false
if (Test-Path (Join-Path $hvigorTools 'hvigor-ohos-plugin\package.json')) {
    foreach ($pkg in @('hvigor', 'hvigor-ohos-plugin')) {
        if (Ensure-Junction (Join-Path $ohosNm $pkg) (Join-Path $hvigorTools $pkg)) { $linked = $true }
    }
    $typesNode = Join-Path $hvigorTools 'hvigor\node_modules\@types\node'
    Ensure-Junction (Join-Path $PSScriptRoot 'node_modules\@types\node') $typesNode | Out-Null
}
if ($linked) {
    Write-Host "Linked @ohos/hvigor(+-ohos-plugin) and @types/node for hvigorfile.ts IDE resolve"
}

# Keep local.properties aligned for hvigor Sync (HarmonyOS reads DEVECO_SDK_HOME; sdk.dir still required).
$localProps = Join-Path $PSScriptRoot 'local.properties'
$sdkDirForProps = $deveco -replace '\\', '/'
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
$localText = @(
    '# Generated by Set-DevEcoEnv.ps1 — do not commit.',
    '# Open only support/openharmony in DevEco; product/flavor = harmonyos.',
    "sdk.dir=$sdkDirForProps"
) -join "`n"
[System.IO.File]::WriteAllText($localProps, $localText + "`n", $utf8NoBom)

Write-Host "DEVECO_SDK_HOME=$env:DEVECO_SDK_HOME"
Write-Host "OHOS_SDK_NATIVE=$env:OHOS_SDK_NATIVE"
if ($env:SERVO_OHOS_SIGNING_CONFIG) {
    Write-Host "SERVO_OHOS_SIGNING_CONFIG=$env:SERVO_OHOS_SIGNING_CONFIG"
}
Write-Host "local.properties sdk.dir=$sdkDirForProps"
Write-Host "MatePad target: use product=harmonyos (not default/OpenHarmony)."

if ($Persist) {
    [Environment]::SetEnvironmentVariable('DEVECO_SDK_HOME', $env:DEVECO_SDK_HOME, 'User')
    [Environment]::SetEnvironmentVariable('OHOS_SDK_NATIVE', $env:OHOS_SDK_NATIVE, 'User')
    if ($env:SERVO_OHOS_SIGNING_CONFIG) {
        [Environment]::SetEnvironmentVariable('SERVO_OHOS_SIGNING_CONFIG', $env:SERVO_OHOS_SIGNING_CONFIG, 'User')
    }
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $userPath) { $userPath = '' }
    $userParts = $userPath -split ';' | Where-Object { $_ }
    foreach ($p in @($hvigorBin, $toolchains, $nodeBin, $ohpmBin)) {
        if ((Test-Path $p) -and ($userParts -notcontains $p)) {
            $userParts = @($p) + $userParts
        }
    }
    [Environment]::SetEnvironmentVariable('Path', ($userParts -join ';'), 'User')
    Write-Host 'Persisted DEVECO_SDK_HOME, OHOS_SDK_NATIVE, SERVO_OHOS_SIGNING_CONFIG (if set), and PATH entries for this user.'
}
