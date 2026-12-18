# OHOS / HarmonyOS signing prep

Secrets stay **out of git**. Materials under this directory (`*.cer` / `*.p7b` / `*.p12` / `signing-configs.json`) are gitignored.

## MatePad / product `harmonyos`

1. Open **only** `support/openharmony` in DevEco Studio.
2. Select product **`harmonyos`** (only product in this tree).
3. Connect **HUAWEI MatePad Edge** (developer mode + USB debugging).
4. **File → Project Structure → Signing Configs** → enable **Automatically generate signature**.
5. Export for `mach package` / hvigor:

```powershell
cd G:\Prodjekt\servo\support\openharmony
.\signing\New-SigningConfigs.ps1 -RestoreBuildProfile
. .\Set-DevEcoEnv.ps1 -Persist
```

That writes `signing-configs.json` (renames DevEco's `default` config to **`hos`**), copies `*.cer`/`*.p7b`/`*.p12`, and copies the matching cipher dir (`dirname(storeFile)/material`, usually `~/.ohos/config/material`) → `signing/material`. Wrong/stale `material` vs encrypted passwords causes **00303242** (authenticate data failed). Secrets are stripped back out of `build-profile.json5`.

6. Ensure the user env points at the export:

```powershell
$env:SERVO_OHOS_SIGNING_CONFIG = "G:\Prodjekt\servo\support\openharmony\signing\signing-configs.json"
```

`Set-DevEcoEnv.ps1 -Persist` sets this when the file exists. `mach package --ohos` merges this JSON into the packaged `build-profile.json5` before hvigor runs (no custom hvigor plugins).

## Bootstrap without device-bound HarmonyOS certs

For Sync / tooling only (install on MatePad may still fail):

```powershell
.\signing\New-SigningConfigs.ps1 -UseOpenHarmonyDebug -RestoreBuildProfile
```

This reuses OpenHarmony debug materials under the `hos` name. Prefer real automatic signing before claiming device install.

## Template

See [signing-configs.example.json](signing-configs.example.json) for the expected shape (`default` = OpenHarmony, `hos` = HarmonyOS).
