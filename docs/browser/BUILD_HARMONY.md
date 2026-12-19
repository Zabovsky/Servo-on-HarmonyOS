# Build — HarmonyOS / OpenHarmony (Windows + DevEco)

## Bat-only rule (Phase 5)

Native `.so`, HAP package, and MatePad install go **only** through:

```bat
docs\browser\scripts\build.bat ohos
```

(or `build-ohos.bat` / `Build-Ohos.ps1`). Do **not** run DevEco Build/Run or ad-hoc `mach`/`hvigor` package from feature work (phases 0–4). Details: [scripts/README.md](scripts/README.md).

## Open in DevEco

Open **only** `support/openharmony` (not the Servo repo root).

Product / flavor for packaging: **`harmonyos`** (MatePad Edge / HarmonyOS NEXT, **arm64-v8a**). `build-profile.json5` also keeps a product named **`default`** because hvigor `validateContainsDefault` fails with **00303040** without it; that stub mirrors `harmonyos` and is not the ship flavor. Keep the root profile JSON-compatible (no `//` comments / trailing commas) so `mach package` can inject signing via stdlib `json`. Entry `nativeLib.filter` must use current schema keys (`excludes` / `select`, not legacy `enable`/`include`/`exclude`). Phone `deviceTypes`, ohosTest, and x86_64 libs stay out of this tree.

## Chrome UI target (MatePad Edge)

HAP chrome is sized for **HUAWEI MatePad Edge (QXS-W00)**: 14.2″ OLED, **3120×2080**, 264 PPI, 3:2, P3.

- Layout tokens: `entry/src/main/ets/common/ChromeMetrics.ets` (tablet / compact / narrow; tabs shrink with the window)
- Colors / floats: `entry/src/main/resources/base/element/color.json`, `float.json` (dark Firefox-like OLED chrome, square tabs)
- System bars tinted to match chrome in `EntryAbility.onWindowStageCreate`

Do not claim device support until install + smoke are recorded in [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md).

## Environment (fixed for this machine)

Prefer space-free paths so `cargo-ohos` / `cc-rs` work:

| Variable | Value |
|----------|--------|
| `DEVECO_SDK_HOME` | `C:\deveco-sdk` (junction → `C:\Program Files\Huawei\DevEco Studio\sdk`) |
| `OHOS_SDK_NATIVE` | `C:\ohos-sdk\native` (real copy of DevEco `default\openharmony\native`) |
| `SERVO_OHOS_SIGNING_CONFIG` | `support/openharmony/signing/signing-configs.json` (gitignored) |

Do **not** use `%LOCALAPPDATA%\Huawei\Sdk` as `DEVECO_SDK_HOME` on this install (nearly empty).

Session setup:

```powershell
cd G:\Prodjekt\servo
. .\support\openharmony\Set-DevEcoEnv.ps1 -Persist
```

PATH prepended: DevEco `hvigor\bin`, SDK `toolchains` (hdc), `tools\node`, `tools\ohpm\bin`.

## Sync (no native `.so` required)

```powershell
. .\support\openharmony\Set-DevEcoEnv.ps1
cd .\support\openharmony
ohpm install
hvigorw --sync -p product=harmonyos --no-daemon
```

In DevEco: **Sync** after opening the project; active product **harmonyos**.

## Signing (MatePad)

Product `harmonyos` references signing config name **`hos`**. Full checklist: [`signing/README.md`](../../support/openharmony/signing/README.md).

1. Connect **HUAWEI MatePad Edge** (developer mode + USB debugging).
2. DevEco → **File → Project Structure → Signing Configs**.
3. Select product **harmonyos**, enable **Automatically generate signature**.
4. Export for `mach package`:

```powershell
cd G:\Prodjekt\servo\support\openharmony
.\signing\New-SigningConfigs.ps1 -RestoreBuildProfile
. .\Set-DevEcoEnv.ps1 -Persist
```

That writes `signing/signing-configs.json` (and local material copies) and keeps secrets out of the committed `build-profile.json5`. `mach package --ohos` injects signing into the *packaged* copy of `build-profile.json5` from `SERVO_OHOS_SIGNING_CONFIG` (stock hvigorfiles — no `getNode` / custom plugins).

Template: `signing/signing-configs.example.json`.

## Product chrome (Phase 4 code)

| Piece | Role |
|-------|------|
| Toolbar engine badge | Cycles Servo ↔ ArkWeb per tab |
| Servo | `XComponent` + `libservoshell.so` |
| ArkWeb | System `Web` / `WebviewController` (`@kit.ArkWeb`) |
| NAPI | `notifyEngineKind`, `notifyProductPaths` (+ existing load/nav). Release ArkGuard must `-keep-property-name` every `libservoshell.so` export and `InitOpts` field (`entry/obfuscation-rules.txt`) |
| On-device layout | `filesDir/ServoBrowser/{engines,ai,translation}/` — models/packs not in HAP |
| New tab | Lightweight `servo:newtab` with search + bookmark groups (Частые / Работа / Медиа) |
| Settings | Toolbar ☰ writes Local AI prefs to `ServoBrowser/ai/config.json` |

## Native engine (inside the bat)

DevEco does **not** build `libservoshell.so`. `Build-Ohos.ps1` loads `Set-DevEcoEnv.ps1` + Windows host toolchain, then runs:

1. `mach.ps1 bootstrap --ohos -y` only if you pass `-Bootstrap` (not every rebuild)
2. `mach.ps1 build --ohos --release --flavor=harmonyos`
3. `mach.ps1 package --ohos --release --flavor=harmonyos` (needs `SERVO_OHOS_SIGNING_CONFIG`)
4. `mach.ps1 install --ohos --release --flavor=harmonyos` (skip with `-SkipInstall`)

Release is the tablet default: a debug `libservoshell.so` keeps MatePad cores busy and spins the fans.

On Windows, re-package first deletes `target/openharmony/<triple>/<mode>`. hvigor’s ArkTS compiler cache writes paths longer than MAX_PATH (260); `mach package` removes that tree through `\\?\` extended paths. If cleanup still fails, confirm the leftover cache under `entry/build/harmonyos/cache`.

## Device note

Target: HUAWEI MatePad Edge, HarmonyOS 7.0.x — newer than DevEco SDK **6.1.1 / API 24**. If Sync/package fails on API mismatch, update the SDK in DevEco and raise `compatibleSdkVersion` / `targetSdkVersion` for the `harmonyos` product in `build-profile.json5`. Do not claim MatePad support until install + smoke succeed on device.
