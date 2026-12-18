# Multi-engine browser on Servo / Многодвижковый браузер на Servo

## English

This repository is a **[Servo](https://servo.org/) fork** with a product layer: lazy engines, per-tab switching, optional local AI, and offline translation. Upstream Servo remains the engine core; product code lives under [`browser/`](browser/), HarmonyOS HAP under [`support/openharmony`](support/openharmony).

**Engines:** Servo first; on HarmonyOS, ArkWeb as fallback. No Chromium/WebView2 product path.

| Doc | Link |
|-----|------|
| Product overview | [docs/browser/README.md](docs/browser/README.md) |
| Architecture / roadmap / status | [docs/browser/](docs/browser/) |
| Agent notes | [AGENTS.md](AGENTS.md) |
| Build (Phase 5) | [docs/browser/scripts/build.bat](docs/browser/scripts/build.bat) (`windows` / `ohos`) |

**Community files:** [Code of conduct](CODE_OF_CONDUCT.md) · [Contributing](CONTRIBUTING.md) · [License](LICENSE) (MPL-2.0) · [Security](SECURITY.md)

## Русский

Это **форк [Servo](https://servo.org/)** с продуктовым слоем: ленивые движки, переключение по вкладкам, опциональный локальный ИИ и офлайн-перевод. Ядро движка — upstream Servo; код продукта — [`browser/`](browser/), HarmonyOS HAP — [`support/openharmony`](support/openharmony).

**Движки:** сначала Servo; на HarmonyOS запасной путь — ArkWeb. Без Chromium/WebView2 в продукте.

| Документ | Ссылка |
|----------|--------|
| Обзор продукта | [docs/browser/README.md](docs/browser/README.md) |
| Архитектура / план / статус | [docs/browser/](docs/browser/) |
| Заметки для агентов | [AGENTS.md](AGENTS.md) |
| Сборка (фаза 5) | [docs/browser/scripts/build.bat](docs/browser/scripts/build.bat) (`windows` / `ohos`) |

**Сообщество:** [Кодекс поведения](CODE_OF_CONDUCT.md) · [Участие](CONTRIBUTING.md) · [Лицензия](LICENSE) (MPL-2.0) · [Безопасность](SECURITY.md)

---

# Upstream Servo (engine)

Servo is a prototype web browser engine written in
[Rust](https://github.com/rust-lang/rust). It is developed on 64-bit macOS,
64-bit Linux, 64-bit Windows, 64-bit OpenHarmony, and Android.

- [Servo Book](https://book.servo.org)
- [servo.org](https://servo.org/)
- [Servo Zulip](https://servo.zulipchat.com/)

## Getting started (upstream)

For detailed build instructions, see the Servo Book under [Getting the Code] and [Building Servo].

[Getting the Code]: https://book.servo.org/building/getting-the-code.html
[Building Servo]: https://book.servo.org/building/building.html

For **this fork’s** Windows / Harmony product builds, prefer
[docs/browser/BUILD_WINDOWS.md](docs/browser/BUILD_WINDOWS.md),
[docs/browser/BUILD_HARMONY.md](docs/browser/BUILD_HARMONY.md), and
[docs/browser/scripts/README.md](docs/browser/scripts/README.md).

### macOS

- Download and install [Xcode](https://developer.apple.com/xcode/) and [`brew`](https://brew.sh/).
- Install `uv`: `curl -LsSf https://astral.sh/uv/install.sh | sh`
- Install `rustup`: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- Restart your shell to make sure `cargo` is available
- Install the other dependencies: `./mach bootstrap`
- Build servoshell: `./mach build`

### Linux

- Install `curl`:
  - Arch: `sudo pacman -S --needed curl`
  - Debian, Ubuntu: `sudo apt install curl`
  - Fedora: `sudo dnf install curl`
  - Gentoo: `sudo emerge net-misc/curl`
- Install `uv`: `curl -LsSf https://astral.sh/uv/install.sh | sh`
- Install `rustup`: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- Restart your shell to make sure `cargo` is available
- Install the other dependencies: `./mach bootstrap`
- Build servoshell: `./mach build`

### Windows

- Download [`uv`](https://docs.astral.sh/uv/getting-started/installation/#standalone-installer), and [`rustup`](https://win.rustup.rs/)
  - Be sure to select *Quick install via the Visual Studio Community installer*
- Ensure that [`winget`](https://learn.microsoft.com/en-us/windows/package-manager/winget/) is available. It should be preinstalled on Windows 10 1809+ and Windows 11, otherwise can be [`manually installed`](https://github.com/microsoft/winget-cli#installing-the-client).
- In the Visual Studio Installer, ensure the following components are installed:
  - **Windows 10/11 SDK (anything >= 10.0.19041.0)** (`Microsoft.VisualStudio.Component.Windows{10, 11}SDK.{>=19041}`)
  - **MSVC v143 - VS 2022 C++ x64/x86 build tools (Latest)** (`Microsoft.VisualStudio.Component.VC.Tools.x86.x64`)
  - **C++ ATL for latest v143 build tools (x86 & x64)** (`Microsoft.VisualStudio.Component.VC.ATL`)
- Restart your shell to make sure `cargo` is available
- Install the other dependencies: `.\mach bootstrap`
- Build servoshell: `.\mach build`

### Android

- Ensure that the following environment variables are set:
  - `ANDROID_SDK_ROOT`
  - `ANDROID_NDK_ROOT`: `$ANDROID_SDK_ROOT/ndk/28.2.13676358/`
 `ANDROID_SDK_ROOT` can be any directory (such as `~/android-sdk`).
  All of the Android build dependencies will be installed there.
- Install the latest version of the [Android command-line
  tools](https://developer.android.com/studio#command-tools) to
  `$ANDROID_SDK_ROOT/cmdline-tools/latest`.
- Run the following command to install the necessary components:
  ```shell
  sudo $ANDROID_SDK_ROOT/cmdline-tools/latest/bin/sdkmanager --install \
   "build-tools;36.0.0" \
   "emulator" \
   "ndk;29.0.14206865" \
   "platform-tools" \
   "platforms;android-37.2" \
   "system-images;android-37;google_apis;x86_64"
  ```
- Follow the instructions above for the platform you are building on

### OpenHarmony

- Follow the instructions above for the platform you are building on to prepare the environment.
- Depending on the target distribution (e.g. `HarmonyOS NEXT` vs pure `OpenHarmony`) the build configuration will differ slightly.
- Ensure that the following environment variables are set
  - `DEVECO_SDK_HOME` (Required when targeting `HarmonyOS NEXT`)
  - `OHOS_BASE_SDK_HOME` (Required when targeting `OpenHarmony`)
  - `OHOS_SDK_NATIVE` (e.g. `${DEVECO_SDK_HOME}/default/openharmony/native` or `${OHOS_BASE_SDK_HOME}/${API_VERSION}/native`)
  - `SERVO_OHOS_SIGNING_CONFIG`: Path to json file containing a valid signing configuration for the demo app.
- Review the detailed instructions at [Building for OpenHarmony](https://book.servo.org/building/building.html).
- The target distribution can be modified by passing `--flavor=<default|harmonyos>` to `mach <build|package|install>`.
- For this fork’s Harmony product path, see [docs/browser/BUILD_HARMONY.md](docs/browser/BUILD_HARMONY.md).
