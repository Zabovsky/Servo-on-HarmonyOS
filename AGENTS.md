# AGENTS.md — multi-engine AI browser on Servo

Guidance for coding agents working in this repository.

## What this repo is

- Servo fork (`origin`: Zabovsky/servo) with an intended **product layer** (multi-engine browser, optional local AI, offline translation).
- Upstream Servo remains the engine core; prefer **new crates under `browser/`** over invasive changes to `components/`.
- OHOS/Harmony shell already exists in-tree: `ports/servoshell/egl/ohos`, `support/openharmony`.

## Read first

| Doc | Use when |
|-----|----------|
| [docs/browser/README.md](docs/browser/README.md) | Short product blurb (EN + RU) |
| [docs/browser/ARCHITECTURE.md](docs/browser/ARCHITECTURE.md) | Overall design |
| [docs/browser/ROADMAP.md](docs/browser/ROADMAP.md) | What phase we are in |
| [docs/browser/DEVELOPMENT_STATUS.md](docs/browser/DEVELOPMENT_STATUS.md) | Machine facts, blockers, what works |
| [docs/browser/BUILD_WINDOWS.md](docs/browser/BUILD_WINDOWS.md) | Desktop toolchain / bat entry |
| [docs/browser/BUILD_HARMONY.md](docs/browser/BUILD_HARMONY.md) | DevEco / MatePad / bat entry |
| [docs/browser/scripts/README.md](docs/browser/scripts/README.md) | Phase 5 `build.bat` (windows / ohos) |
| [docs/browser/UPSTREAM_SYNC.md](docs/browser/UPSTREAM_SYNC.md) | Remotes and merge policy |
| [docs/browser/SECURITY.md](docs/browser/SECURITY.md) | TLS, sandbox, AI, signing |

## Working rules

1. **Do not claim MatePad / Harmony support** until install + smoke on device are recorded in DEVELOPMENT_STATUS.
2. **DevEco** opens only `support/openharmony` (product **`harmonyos`**). Never treat the Servo repo root as an OHOS project.
3. **Rust is required** for native `libservoshell.so` and desktop servoshell. DevEco Sync ≠ engine build.
4. **Builds only via bat (Phase 5).** During feature/docs work (phases 0–4), do **not** run `mach build` / `mach package` / `mach install` / `mach bootstrap`, `cargo build|test|run`, hvigor / DevEco **Build** / **Run**, or ad-hoc “smoke compile” checks. The only approved product build entry is [`docs/browser/scripts/build.bat`](docs/browser/scripts/build.bat) (`windows` / `ohos`) — a separate verification pass, not mixed into feature branches. Do not re-type the bat’s `mach`/`cargo`/`hvigor` steps by hand in chat.
5. **No force-push**, no rewriting shared history, no push without explicit user request.
6. **Do not disable** sandbox/TLS “to make demos work.”
7. Keep secrets and signing materials gitignored; use `SERVO_OHOS_SIGNING_CONFIG`.
8. Early non-goals: full UI redesign, shipping models/Chromium, unverified NPU claims, benchmark marketing vs Chrome/Firefox.

## Preferred change locations

- Product logic → `browser/*`: `engine-api`, `engine-manager`, `engine-servo`, `engine-arkweb`, `compatibility`, `browser-storage`, `ai-translation`, `ai-core`, `ai-llama`.
- Shell / chrome integration → minimal edits in `ports/servoshell` and resources.
- Harmony app → `support/openharmony` (ArkTS/HAP, ArkWeb fallback); native still via `mach --ohos` (bat only).

## Environment cheat sheet (this machine)

See DEVELOPMENT_STATUS for live status. Typical Harmony session:

```powershell
cd G:\Prodjekt\servo
. .\support\openharmony\Set-DevEcoEnv.ps1 -Persist
```

Prefer space-free `DEVECO_SDK_HOME` / `OHOS_SDK_NATIVE` junctions as documented in BUILD_HARMONY. Do not use `%LOCALAPPDATA%\Huawei\Sdk` as SDK home on this install.
