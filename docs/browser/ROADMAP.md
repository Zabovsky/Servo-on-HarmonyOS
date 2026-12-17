# Roadmap

Phased delivery for the multi-engine AI browser on this Servo fork. Status snapshot: [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md).

## Phase 0A — Windows baseline (blocker #1)

1. rustup (pin ~1.99.1), VS MSVC + Windows SDK, uv.
2. `mach.ps1 bootstrap` → `mach.ps1 build` → run stock servoshell.
3. Record results in DEVELOPMENT_STATUS.

## Phase 0B — Harmony shell prep (parallel, no native `.so`)

1. Env vars + PATH (see [BUILD_HARMONY.md](BUILD_HARMONY.md)).
2. DevEco: open `support/openharmony`, product **harmonyos**, signing for MatePad.
3. Sync without ohpm errors.
4. `SERVO_OHOS_SIGNING_CONFIG` for `mach package`.
5. Full OHOS native build only after Rust + `mach bootstrap --ohos`.

## Phase 1 — Milestone 1 (engine layer)

Servo + manual per-tab switch stub (ArkWeb placeholder) + local compatibility prefs. No WebView2.

Crates: `engine-api`, `engine-manager`, `engine-servo`, `compatibility`, `browser-storage`.

## Phase 2 — Offline translation

`ai-translation` (Bergamot/Marian): DOM-preserving translate, cache, language-pack manager. Not large LLMs.

**Status:** product-layer crate landed (`browser/ai-translation`); Bergamot FFI + chrome wiring still open.

## Phase 3 — Local AI

`ai-core` + Ollama / LM Studio backends; stub/prep `ai-llama`. Models stay out of the installer.

**Status:** product-layer crates landed (`browser/ai-core`, `browser/ai-llama`); chrome wiring + llama.cpp FFI still open.

## Phase 4 — Harmony product

**Code / configs:** extend HAP/NAPI; ArkWeb fallback (`engine-arkweb` + ArkTS `Web`); on-device `ServoBrowser/` AI + translation layout; signing prep under `support/openharmony/signing/`.

**Still blocked on bat run:** native `libservoshell.so`, package, MatePad Edge smoke (HarmonyOS 7). No support claim before install + smoke.

## Phase 5 — Builds only via bat

Separate verification pass — not mixed into feature work:

1. Entry: [`docs/browser/scripts/build.bat`](scripts/build.bat) (`windows` / `ohos`).
2. User (or a dedicated command) runs the bat after phases 0–4; agents do not re-type `mach`/`cargo`/`hvigor` steps in chat during feature phases.
3. Record desktop / MatePad results in [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md).

## Early non-goals

- Full chrome redesign
- Bundling models or Chromium
- GPU/NPU AI claims without measurement
- Disabling sandbox / TLS
- Benchmark claims vs Chrome/Firefox
- Declaring MatePad support before device smoke
- Intermediate builds / “check that it compiles” in phases 0–4
