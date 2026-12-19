# Development status — multi-engine browser on Servo

Last updated: 2026-12-19 (Firefox-like chrome: square tabs, window-adaptive toolbar)

Living snapshot of environment, blockers, and phase progress. Architecture: [ARCHITECTURE.md](ARCHITECTURE.md). Plan: [ROADMAP.md](ROADMAP.md). Agent entry: [`AGENTS.md`](../../AGENTS.md).

## Fork / git

| Item | Value |
|------|-------|
| Path | `G:\Prodjekt\servo` |
| `origin` | `https://github.com/Zabovsky/servo.git` |
| `upstream` | `https://github.com/servo/servo.git` |
| Product crates (`browser/`) | `engine-api`, `engine-manager`, `engine-servo`, `engine-arkweb`, `compatibility`, `browser-storage`, `ai-translation`, `ai-core`, `ai-llama` |
| Docs | `docs/browser/*` + root `AGENTS.md` |

Sync policy: [UPSTREAM_SYNC.md](UPSTREAM_SYNC.md). Re-check HEAD and vs-`upstream/main` after syncs.

## Phase 0A — Windows baseline

**Status: done** (stock servoshell build + headless smoke)

### Toolchain (verified)

| Item | Value |
|------|-------|
| rustup | 1.29.4 |
| rustc / cargo | 1.99.1 (`rust-toolchain.toml`) |
| uv | 0.13.17 |
| CMake | 4.4.4 (`Kitware.CMake`, machine scope) |
| LLVM / clang / lld-link | 21.1.7 at `%USERPROFILE%\.local\llvm\bin` |
| Ninja | 1.13.1 (`%USERPROFILE%\.local\bin`) |
| MSVC | VS 2022 BuildTools 17.14 — `MSVC 14.44.35207` |
| Windows SDK | 10.0.26100.0 (+ 10.0.22621.0 present) |
| GStreamer | bootstrapped under `target/dependencies/gstreamer/1.0/msvc_X86_64` |
| crown | installed via `mach bootstrap` |

### Build / run

| Step | Result |
|------|--------|
| `mach.ps1 bootstrap -y` | OK (after LLVM PATH + GStreamer in `target/dependencies`) |
| `mach.ps1 build -j 2` | OK — `Succeeded in 0:41:55` |
| Binary | `target/debug/servoshell.exe` (~284 MB) |
| Smoke | headless `servoshell.exe --headless https://example.com` stayed up 15s |

Repo HEAD at verification: `974fbe63513`.

### Windows build notes (required env)

Clang 21 + **Visual Studio 2026 Insiders** STL fails with `STL1000` (expects Clang 22+). Always pin **VS 2022 BuildTools** for native C++:

```powershell
$vs = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207"
$sdk = "C:\Program Files (x86)\Windows Kits\10"
$sdkVer = "10.0.26100.0"
$env:LIBCLANG_PATH = "$env:USERPROFILE\.local\llvm\bin"
$env:VCToolsInstallDir = "$vs\"
$env:VCINSTALLDIR = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\"
$env:INCLUDE = "$vs\include;$sdk\Include\$sdkVer\ucrt;$sdk\Include\$sdkVer\um;$sdk\Include\$sdkVer\shared"
$env:LIB = "$vs\lib\x64;$sdk\Lib\$sdkVer\ucrt\x64;$sdk\Lib\$sdkVer\um\x64"
$env:Path = "$vs\bin\Hostx64\x64;$sdk\bin\$sdkVer\x64;$env:USERPROFILE\.local\llvm\bin;C:\Program Files\CMake\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\.local\bin;" + $env:Path
$env:CARGO_TARGET_DIR = "G:\Prodjekt\servo\target"   # avoid sandbox/cache redirects
```

Also set user `PATH` / `LIBCLANG_PATH` so new shells see LLVM without re-export.

`-j 2` recommended on ~32 GB RAM: full parallel debug compile of `script_bindings` previously aborted without a cargo error (likely OOM). Link (`lld-link`) peaked ~14+ GB.

Do **not** enter VS 2026 Developer PowerShell for Servo builds.

More: [BUILD_WINDOWS.md](BUILD_WINDOWS.md).

### Known gaps / follow-ups

- Winget `Ninja-build.Ninja` / user-scope packages fail under elevated admin; ninja already available via uv local bin.
- WiX not required for debug stock run.
- GUI (`mach.ps1 run`) not separately timed; headless smoke only.
- Fresh agent shells may not see `rustc` until cargo/LLVM PATH is loaded.

## Phase 0B — Harmony shell prep

| Item | Status | Notes |
|------|--------|--------|
| DevEco Studio | OK | `C:\Program Files\Huawei\DevEco Studio` |
| HarmonyOS SDK | OK | `...\sdk\default` — **6.1.1 / API 24** |
| `DEVECO_SDK_HOME` | OK | Prefer `C:\deveco-sdk` junction (space-free) → DevEco `sdk` |
| `OHOS_SDK_NATIVE` | OK | Prefer `C:\ohos-sdk\native` copy (space-free; required for cargo-ohos) |
| `%LOCALAPPDATA%\Huawei\Sdk` | Do not use | Nearly empty (productConfig only) — **not** `DEVECO_SDK_HOME` |
| PATH (hvigor / hdc / node / ohpm) | OK | Via `support/openharmony/Set-DevEcoEnv.ps1 -Persist` |
| `local.properties` `sdk.dir` | OK | Written by Set-DevEcoEnv → DevEco SDK |
| ohpm install | OK | `hypium` removed from `oh-package.json5`; no `cmc.centralrepo.rnd.huawei.com` lock URL |
| Sync `product=harmonyos` | OK | `hvigorw --sync -p product=harmonyos` exit 0 (2026-12-18) |
| HAP products | MatePad ship = `harmonyos` | `build-profile.json5` has **`default`** (hvigor 00303040 / `validateContainsDefault` stub) + **`harmonyos`** (package/install flavor). Stock hvigorfiles; signing injected by `mach package` from `SERVO_OHOS_SIGNING_CONFIG`. Do not keep `@ohos/hvigor*` under `support/openharmony/node_modules` (DevEco 00302013) |
| Signing `hos` for MatePad | Bootstrap | `signing-configs.json` has `hos` + `signing/material` cipher dir (copied from `~/.ohos/config/material` for SignHap decrypt). Currently OpenHarmony debug materials — re-run DevEco Automatic Signing on MatePad, then `signing/New-SigningConfigs.ps1 -RestoreBuildProfile` for device-bound HarmonyOS certs |
| `SERVO_OHOS_SIGNING_CONFIG` | OK | User env → `support/openharmony/signing/signing-configs.json` |
| Native `libservoshell.so` | Present under `entry/libs/arm64-v8a/` | Re-package via `Build-Ohos.ps1` (no `-Bootstrap` by default). Full MatePad smoke still pending |
| HAP package | OK (2026-12-18) | `servoshell-default-signed.hap` via `product=harmonyos` / SignHap |
| MatePad `hdc install` | OK (2026-12-18) | Device `5XK0226719000074` — `install bundle successfully` for signed HAP |
| MatePad UI smoke | Partial (2026-12-19) | Release HAP launches. Omnibox loads `example.com` and `google.com`. `+` opens a second `servo:newtab`. Device HAP is still the pre-overlay-fix install (`updateTime` unchanged). Code now: one surface per tab; NTP has bookmark groups; Firefox-like chrome with square tabs and window-adaptive toolbar; toolbar ☰ saves Local AI settings. Re-package with `-SkipBuild`. **no support claim** |

See [BUILD_HARMONY.md](BUILD_HARMONY.md).

## Machine facts

- **Device:** HUAWEI MatePad Edge, HarmonyOS 7.0.0.130 SP8 (QXS-W00) — 14.2″ OLED **3120×2080**, 264 PPI, 3:2, P3
- **DevEco SDK:** 6.1.1 / API 24 under `sdk\default` (device OS newer — watch `compatibleSdkVersion` / `targetSdkVersion` if Sync/package fails)
- **Open in DevEco:** only `G:\Prodjekt\servo\support\openharmony`
- **Product / flavor:** package/install **`harmonyos`** (arm64-v8a / tablet); `default` product kept only for hvigor 00303040
- **OpenPencil:** not local; reference from GitHub when implementing ArkWeb
- **LM Studio / mistral:** available nearby under `g:\Prodjekt` — target for `ai-core` LM Studio backend

### Harmony PowerShell (reference)

Prefer `Set-DevEcoEnv.ps1`. Raw DevEco paths if junctions are unavailable:

```powershell
$env:DEVECO_SDK_HOME = "C:\Program Files\Huawei\DevEco Studio\sdk"
$env:OHOS_SDK_NATIVE = "C:\Program Files\Huawei\DevEco Studio\sdk\default\openharmony\native"
$env:Path = "C:\Program Files\Huawei\DevEco Studio\tools\hvigor\bin;C:\Program Files\Huawei\DevEco Studio\sdk\default\openharmony\toolchains;C:\Program Files\Huawei\DevEco Studio\tools\node;" + $env:Path
```

```powershell
cd G:\Prodjekt\servo
. .\support\openharmony\Set-DevEcoEnv.ps1 -Persist
```

## Phase 1 — Engine manager (in progress)

| Item | Status |
|------|--------|
| `browser/engine-api` | Done — traits / kinds / placeholder |
| `browser/engine-servo` | Done — logical Servo adapter + factory |
| `browser/engine-manager` | Done — per-tab switch; Servo + ArkWeb factories |
| `browser/engine-arkweb` | Done — logical ArkWeb adapter (live Web in HAP) |
| servoshell manual switch | Done — toolbar badge cycles Servo ↔ ArkWeb (desktop stub panel) |
| `engine-webview2` | **Removed** — not needed (Harmony / ArkWeb only) |
| `browser-storage` | Done — profile paths + per-engine user-data dirs |
| `compatibility` prefs DB | Done — SQLite host → `EngineKind` (`user` / `hint`) |

## Phase 2 — Offline translation

| Item | Status |
|------|--------|
| `browser/ai-translation` | Done — `TranslationService`, pack manager, SQLite cache, DOM text units / HTML helpers |
| Bergamot pack layout | Done — validate model/vocab/lex; `manifest.json`; profile under `translation/` |
| Bergamot native FFI | Not linked — `BergamotBackend` returns `BackendUnavailable` until bridge lands |
| Chrome / engine bridge UI | Not started |
| Build / run verification | Skipped this phase (code only; bat later) |

## Phase 3 — Local AI

| Item | Status |
|------|--------|
| `browser/ai-core` | Done — lazy `AiCore`, localhost policy, Ollama + LM Studio HTTP backends |
| `browser/ai-llama` | Done — GGUF validate + stub `LlamaCppBackend` (`BackendUnavailable` until FFI) |
| Profile `ai/` layout | Done — `browser-storage` `ensure_ai_layout` (`models/`, `config.json`) |
| `ProductAiSettings` persist | Done — load/save `ai/config.json` |
| Client settings UI (egui) | Done — toolbar ☰ → Settings → Local AI (Save/Reload) |
| AI chat / side-panel UI | Not started |
| llama.cpp native FFI | Not linked |
| Build / run verification | Skipped this phase (code only; bat later) |

## Later phases

| Phase | Status |
|-------|--------|
| 1 Engine Manager + Servo + ArkWeb stub switch | Done (`engine-arkweb` registered; desktop stub) |
| 2 Offline translation (Bergamot/Marian) | **Code done** — crate + docs; FFI + UI pending; no build/run in this phase |
| 3 Local AI (Ollama / LM Studio / llama stub) | **Code done** — crates + docs; FFI + UI pending; no build/run in this phase |
| 4 Harmony product (HAP/NAPI/ArkWeb + signing prep) | **Code done** — ArkWeb chrome, product paths, signing README; MatePad smoke still blocked on native `.so` + bat |

## Phase 4 — Harmony product (code only)

| Item | Status |
|------|--------|
| `browser/engine-arkweb` | Done — registered in `engine-manager` |
| HAP engine badge + ArkWeb `Web` | Done — `Index.ets` / `ArkWebSession` |
| NAPI `notifyEngineKind` / `notifyProductPaths` | Done — `ports/servoshell/egl/ohos` + `index.d.ts` |
| On-device `ServoBrowser/` AI + translation dirs | Done — `ProductPaths.ets` from `EntryAbility` |
| Signing prep docs | Done — `support/openharmony/signing/README.md` |
| `deviceTypes` | Updated — `default` / `phone` / `tablet` / `2in1` |
| MatePad Edge chrome UI (3120×2080) | Done — Firefox-like tab strip + toolbar; square tabs with 5vp radius; `ChromeMetrics.ets` scales with window; system bars match chrome |
| Native `.so` / HAP package / MatePad smoke | Debug HAP installed 2026-12-18; 2026-12-19 smoke: Servo loads example.com/google.com, NTP and YouTube blank. Release native build succeeded 2026-12-19 (0:33:37); HAP package still pending after Windows MAX_PATH cleanup fix. No support claim |

## Phase 5 — Builds via bat only

**Scripts ready** (2026-12-18). Agents must not run `mach`/`cargo`/`hvigor`/DevEco Build ad-hoc during phases 0–4; use these entry points for a separate verification pass.

| Entry | Path |
|-------|------|
| Dispatcher | `docs/browser/scripts/build.bat` (`windows` \| `ohos`) |
| Windows | `build-windows.bat` → `Build-Windows.ps1` (env + bootstrap + build `-j 2` + headless smoke) |
| OHOS / Harmony | `build-ohos.bat` → `Build-Ohos.ps1` (`Set-DevEcoEnv` + bootstrap `--ohos` + build/package/install `--flavor=harmonyos`) |
| Notes | [scripts/README.md](scripts/README.md) |

| Verification | Status |
|--------------|--------|
| Windows stock via bat | Not re-run this phase — Phase 0A already recorded headless smoke on `servoshell.exe` |
| OHOS `.so` + package + MatePad install via bat | 2026-12-19: `mach build --ohos --release --flavor=harmonyos` succeeded in 0:33:37. `package` failed while cleaning `target/openharmony/.../release` — hvigor ArkTS cache files exceed Windows MAX_PATH (264 chars, WinError 3). `servo.util.delete` now uses `\\?\` paths. Re-run `docs\browser\scripts\build.bat ohos -SkipBuild`. Device still has the 2026-12-18 debug install; no MatePad support claim |
