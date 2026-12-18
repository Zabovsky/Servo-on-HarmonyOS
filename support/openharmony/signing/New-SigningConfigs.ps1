#Requires -Version 5.1
<#
.SYNOPSIS
  Build gitignored signing\signing-configs.json for SERVO_OHOS_SIGNING_CONFIG.

.DESCRIPTION
  MatePad-only product "harmonyos" expects signingConfig name "hos".

  Preferred flow (MatePad / HarmonyOS 7):
    1. Open support/openharmony in DevEco Studio
    2. Select product harmonyos
    3. File > Project Structure > Signing Configs
    4. Enable Automatically generate signature (device connected)
    5. Re-run this script — it copies signingConfigs out of build-profile.json5
       into signing-configs.json and strips secrets back out of build-profile.

  Fallback: -UseOpenHarmonyDebug emits a hos entry from ~/.ohos OpenHarmony
  debug materials so Sync/package can proceed; install on MatePad still needs
  real HarmonyOS automatic signing.
#>
[CmdletBinding()]
param(
    [switch]$UseOpenHarmonyDebug,
    [switch]$RestoreBuildProfile
)

$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path $PSScriptRoot -Parent
$buildProfile = Join-Path $projectRoot 'build-profile.json5'
$outJson = Join-Path $PSScriptRoot 'signing-configs.json'
$ohosConfig = Join-Path $env:USERPROFILE '.ohos\config'

function Get-Json5SigningArray([string]$Path) {
    $raw = Get-Content -Raw -Path $Path
    if ($raw -notmatch '"signingConfigs"\s*:') { return $null }
    # Strip // comments and trailing commas enough for our generated profiles.
    $jsonish = $raw -replace '//[^\r\n]*', ''
    $jsonish = $jsonish -replace ',(\s*[}\]])', '$1'
    $obj = $jsonish | ConvertFrom-Json
    return @($obj.app.signingConfigs)
}

function New-ConfigFromStem([string]$Name, [string]$Type, [string]$Stem, [string]$KeyPassword, [string]$StorePassword) {
    $base = Join-Path $ohosConfig $Stem
    foreach ($ext in @('.cer', '.p7b', '.p12')) {
        if (-not (Test-Path ($base + $ext))) {
            throw "Missing signing material: $($base + $ext)"
        }
    }
    # Servo hvigorfile resolves paths relative to the JSON file location.
    $relCer = '../' # placeholder replaced below with absolute; we copy materials
    return [ordered]@{
        name = $Name
        type = $Type
        material = [ordered]@{
            certpath      = "$Stem.cer"
            storePassword = $StorePassword
            keyAlias      = 'debugKey'
            keyPassword   = $KeyPassword
            profile       = "$Stem.p7b"
            signAlg       = 'SHA256withECDSA'
            storeFile     = "$Stem.p12"
        }
        _stem = $Stem
    }
}

function Copy-Materials([string]$Stem) {
    foreach ($ext in @('.cer', '.p7b', '.p12')) {
        $src = Join-Path $ohosConfig ($Stem + $ext)
        $dst = Join-Path $PSScriptRoot ($Stem + $ext)
        Copy-Item -Force -Path $src -Destination $dst
    }
}

function Copy-CipherMaterial([string]$StoreFileHint) {
    # hvigor DecipherUtil.decryptPwd(dirname(storeFile), …) needs fd/ac/ce under material/.
    # DevEco may keep cipher next to ~/.ohos/config/*.p12 or under ~/.ohos/config/openharmony/.
    $candidates = @()
    if ($StoreFileHint) {
        $parent = Split-Path -Parent $StoreFileHint
        if ($parent) { $candidates += (Join-Path $parent 'material') }
    }
    $candidates += @(
        (Join-Path $ohosConfig 'material'),
        (Join-Path $ohosConfig 'openharmony\material')
    )
    $src = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $src) {
        throw "Missing DevEco cipher material (tried: $($candidates -join ', ')). Enable Automatic Signing in DevEco."
    }
    $dst = Join-Path $PSScriptRoot 'material'
    if (Test-Path $dst) {
        Remove-Item -Recurse -Force $dst
    }
    Copy-Item -Recurse -Force $src $dst
    Write-Host "Copied cipher material from $src -> $dst"
}

function Write-SigningJson($Configs) {
    $export = @()
    $storeHint = $null
    foreach ($c in $Configs) {
        Copy-Materials $c._stem
        if (-not $storeHint) {
            if ($c['_storeFileHint']) {
                $storeHint = [string]$c['_storeFileHint']
            } else {
                $storeHint = Join-Path $ohosConfig ($c._stem + '.p12')
            }
        }
        $export += [ordered]@{
            name = $c.name
            type = $c.type
            material = $c.material
        }
    }
    Copy-CipherMaterial $storeHint
    # Windows PowerShell 5.1 unwraps a 1-element array into a bare object —
    # hvigor/mach expect a JSON array. Force brackets when needed.
    $json = ConvertTo-Json -InputObject @($export) -Depth 6
    if ($json.TrimStart().StartsWith('{')) {
        $json = '[' + $json + ']'
    }
    $utf8NoBom = New-Object System.Text.UTF8Encoding $false
    [System.IO.File]::WriteAllText($outJson, $json + "`n", $utf8NoBom)
    Write-Host "Wrote $outJson"
}

function Restore-UpstreamBuildProfile {
    # MatePad ship product is harmonyos; "default" is required by hvigor 00303040.
    # Drop local signingConfigs so secrets stay in SERVO_OHOS_SIGNING_CONFIG.
    $upstream = @'
{
  "app": {
    "products": [
      {
        "name": "default",
        "signingConfig": "hos",
        "compatibleSdkVersion": "6.1.0(23)",
        "targetSdkVersion": "6.1.0(23)",
        "runtimeOS": "HarmonyOS"
      },
      {
        "name": "harmonyos",
        "signingConfig": "hos",
        "compatibleSdkVersion": "6.1.0(23)",
        "targetSdkVersion": "6.1.0(23)",
        "runtimeOS": "HarmonyOS"
      }
    ],
    "buildModeSet": [
      {
        "name": "debug"
      },
      {
        "name": "release"
      }
    ]
  },
  "modules": [
    {
      "name": "servoshell",
      "srcPath": "./entry",
      "targets": [
        {
          "name": "default",
          "applyToProducts": [
            "default",
            "harmonyos"
          ]
        }
      ]
    }
  ]
}
'@
    $utf8NoBom = New-Object System.Text.UTF8Encoding $false
    [System.IO.File]::WriteAllText($buildProfile, $upstream.TrimEnd() + "`n", $utf8NoBom)
    Write-Host "Restored $buildProfile without embedded signingConfigs."
}

$fromProfile = Get-Json5SigningArray $buildProfile
$configs = @()

if ($fromProfile) {
    foreach ($sc in $fromProfile) {
        $cer = [string]$sc.material.certpath
        $stem = [IO.Path]::GetFileNameWithoutExtension($cer)
        $type = [string]$sc.type
        $name = [string]$sc.name
        # DevEco Automatic Signing often names the only config "default"; product uses "hos".
        if ($name -eq 'default') { $name = 'hos' }
        if ($type -notin @('HarmonyOS', 'OpenHarmony')) {
            $type = if ($name -in @('hos', 'harmonyos')) { 'HarmonyOS' } else { 'OpenHarmony' }
        }
        $cfg = New-ConfigFromStem $name $type $stem $sc.material.keyPassword $sc.material.storePassword
        # Prefer cipher next to the profile's real storeFile (absolute DevEco path).
        $cfg['_storeFileHint'] = [string]$sc.material.storeFile
        $configs += $cfg
    }
}

$hasHos = $configs | Where-Object { $_.name -eq 'hos' }

if (-not $hasHos) {
    if (-not $UseOpenHarmonyDebug) {
        Write-Warning @"
No 'hos' signing config found in build-profile.json5.

Connect HUAWEI MatePad Edge, open this project in DevEco (product=harmonyos),
enable File > Project Structure > Signing Configs > Automatically generate signature,
then re-run:
  .\signing\New-SigningConfigs.ps1 -RestoreBuildProfile

Or for Sync-only fallback:
  .\signing\New-SigningConfigs.ps1 -UseOpenHarmonyDebug -RestoreBuildProfile
"@
        exit 2
    }

    # Fallback / bootstrap: reuse OpenHarmony debug materials under name hos.
    $ohStem = Get-ChildItem (Join-Path $ohosConfig 'default_openharmony_*.p12') |
        Select-Object -First 1 -ExpandProperty BaseName
    if (-not $ohStem) { throw 'No default_openharmony_*.p12 under ~/.ohos/config' }

    if (-not $fromProfile -or $configs.Count -lt 1) {
        throw "Cannot invent DevEco-encrypted passwords. Enable Automatic Signing in DevEco or keep a prior signing-configs.json."
    }

    $proto = $configs[0]
    Write-Warning "Adding hos entry from OpenHarmony debug materials (MatePad install may require real HarmonyOS auto-sign)."
    $cfg = New-ConfigFromStem 'hos' 'HarmonyOS' $ohStem $proto.material.keyPassword $proto.material.storePassword
    if ($proto['_storeFileHint']) { $cfg['_storeFileHint'] = $proto['_storeFileHint'] }
    $configs = @($cfg)
} else {
    # Keep only hos — MatePad / product=harmonyos.
    $hos = $hasHos | Select-Object -First 1
    $hos.type = 'HarmonyOS'
    $configs = @($hos)
}

Write-SigningJson $configs

if ($RestoreBuildProfile -or $UseOpenHarmonyDebug) {
    Restore-UpstreamBuildProfile
}

$env:SERVO_OHOS_SIGNING_CONFIG = $outJson
Write-Host "SERVO_OHOS_SIGNING_CONFIG=$outJson"
