# Build — Windows (desktop servoshell)

Phase 0A baseline: toolchain + stock Servo before product crates. Live status: [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md).

## Bat-only rule (Phase 5)

Product verification builds go **only** through:

```bat
docs\browser\scripts\build.bat windows
```

(or `build-windows.bat` / `Build-Windows.ps1`). Agents must not run `mach` / `cargo` ad-hoc during phases 0–4 to “check compile.” Details: [scripts/README.md](scripts/README.md).

## Prerequisites

| Component | Notes |
|-----------|--------|
| rustup / rustc / cargo | Pin to Servo’s `rust-toolchain.toml` (verified **1.99.1** on this machine). |
| Visual Studio | **VS 2022 BuildTools** MSVC + Windows SDK. Do **not** use VS 2026 Insiders Developer shells with Clang 21 (`STL1000`). |
| LLVM / clang / lld-link | Needed for Servo’s Windows clang build (verified 21.1.7 under `%USERPROFILE%\.local\llvm\bin`). |
| uv | Python env for `mach` |
| CMake, Ninja | Required by native deps |
| GStreamer | `mach bootstrap` places it under `target/dependencies/gstreamer/...` |

Export `LIBCLANG_PATH`, MSVC `INCLUDE`/`LIB`, and put LLVM + cargo on `PATH` before build. Full snippet: DEVELOPMENT_STATUS → “Windows build notes”.

## Bootstrap and build (inside the bat)

`Build-Windows.ps1` applies the env block, then (unless `-SkipBootstrap`):

```powershell
.\mach.ps1 bootstrap -y
.\mach.ps1 build -j 2
```

Headless smoke (default, disable with `-NoSmoke`):

```powershell
.\target\debug\servoshell.exe --headless https://example.com
```

On ~32 GB RAM, prefer `-j 2` for debug builds (full parallelism previously OOM’d on `script_bindings`). The bat sets `CARGO_TARGET_DIR` to the repo `target` folder.

Stock binary: `target/debug/servoshell.exe`. Prefer `mach.ps1` over bare `mach` on Windows. Upstream details: [Servo book — Windows](https://book.servo.org/building/windows.html).

## Product crates

Workspace members live under `browser/` (not in `default-members`). Compile/test them only as part of the Phase 5 bat pass (or a dedicated follow-up), not during feature-phase “smoke compile.”

- Compatibility DB path: `ProfilePaths::default_profile()?.compatibility_db()`.
- Fallback engine on product is **ArkWeb** (Harmony), not WebView2.

## Harmony note

Windows desktop build does **not** produce `libservoshell.so`. For MatePad / HAP see [BUILD_HARMONY.md](BUILD_HARMONY.md).
