# Product builds (Phase 5 — bat only)

Approved entry points for Windows stock servoshell and OHOS/Harmony package+install.

**Agents and feature work (phases 0–4) must not** run `mach` / `cargo` / `hvigor` / DevEco Build·Run to “check that it compiles.” Use these scripts only as a separate Phase 5 verification, after code/docs are ready.

## Entry

From the repo root (or any cwd — scripts resolve the root):

```bat
docs\browser\scripts\build.bat windows
docs\browser\scripts\build.bat ohos
```

Shortcuts: `build-windows.bat`, `build-ohos.bat` (prefer these for Explorer double-click).

`build.bat` with **no** target shows a menu and keeps the window open (double-click used to flash usage and close). Set `SERVO_BUILD_NO_PAUSE=1` to skip the end pause in automation.

PowerShell directly:

```powershell
.\docs\browser\scripts\Build-Windows.ps1
.\docs\browser\scripts\Build-Ohos.ps1
```

## What each target runs

| Target | Steps |
|--------|--------|
| `windows` | VS2022+LLVM env → optional `mach bootstrap -y` → `mach build -j 2` → headless smoke |
| `ohos` | `Set-DevEcoEnv` + Windows host env → `build` / `package` / `install` `--ohos --release --flavor=harmonyos` (pass `-Bootstrap` only after SDK/toolchain changes) |

OHOS requires `SERVO_OHOS_SIGNING_CONFIG` (see `support/openharmony/signing/README.md`). MatePad support must not be claimed until install + smoke are written into [DEVELOPMENT_STATUS.md](../DEVELOPMENT_STATUS.md).

## After a run

Update [DEVELOPMENT_STATUS.md](../DEVELOPMENT_STATUS.md) with exit status, binary/HAP paths, and smoke notes. Details: [BUILD_WINDOWS.md](../BUILD_WINDOWS.md), [BUILD_HARMONY.md](../BUILD_HARMONY.md).
