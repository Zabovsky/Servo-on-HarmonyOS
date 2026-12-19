# Architecture — multi-engine AI browser

Product layer on top of Servo: lazy engines, per-tab switching, optional local AI and offline translation. Prefer new crates under `browser/` over deep Servo internals changes.

## High-level

```mermaid
flowchart TB
  subgraph ui [servoshell UI]
    Chrome[egui chrome]
    TabHost[Tab content host]
  end
  subgraph product [browser product layer]
    EM[engine-manager]
    API[engine-api]
    Compat[compatibility]
    AI[ai-core lazy]
    TR[ai-translation]
  end
  subgraph engines [lazy engines]
    ServoAd[engine-servo]
    Ark[engine-arkweb]
  end
  Chrome --> EM
  TabHost --> EM
  EM --> API
  API --> ServoAd
  API --> Ark
  EM --> Compat
  Chrome --> AI
  AI --> TR
```

## Layers

| Layer | Role |
|-------|------|
| servoshell UI | egui chrome (tab strip + toolbar), address bar, square tabs; hosts content rect |
| engine-manager | Per-tab engine selection, lifecycle, switch orchestration |
| engine-api | Shared traits / messages for navigate, paint/embed, input, cookies |
| engine adapters | `engine-servo`, `engine-arkweb` (Harmony HAP hosts live Web) |
| compatibility | Site prefs / engine hints for fallback |
| ai-core / ai-translation | Optional; loaded lazily |

## Engine policy

- **Primary:** Servo (always preferred when it works).
- **Harmony fallback:** ArkWeb via the existing HAP/NAPI path.
- **No WebView2 / Chromium fallback** — product target is HarmonyOS; Windows is for Servo shell / tooling only.
- Engines are **lazy**; cookies stay **isolated per engine** at the start (no shared jar across engines).

## Workspace layout

Cargo members under `browser/` (present):

- `engine-api`, `engine-manager`, `engine-servo`, `engine-arkweb`
- `compatibility` (SQLite site → engine prefs)
- `browser-storage` (profile paths)
- `ai-translation` (Bergamot/Marian offline page translate: packs, cache, DOM units)
- `ai-core` (lazy Ollama / LM Studio; localhost-only by default)
- `ai-llama` (llama.cpp GGUF prep/stub until FFI)

Harmony HAP (`support/openharmony`): Servo `XComponent` + ArkWeb `Web` fallback, per-tab engine badge, on-device `ServoBrowser/` layout for AI/translation (no models in the HAP).

Planned next:

- Bergamot native/WASM FFI behind `BergamotBackend`
- llama.cpp FFI behind `LlamaCppBackend`
- Chrome UI for AI / translation (desktop + richer Harmony settings)

Embed surface today: crate `servo` + [`ffi/capi`](../../ffi/capi). OHOS shell: [`ports/servoshell/egl/ohos`](../../ports/servoshell/egl/ohos), HAP under [`support/openharmony`](../../support/openharmony).

## Related docs

- [ENGINE_API.md](ENGINE_API.md) — trait surface
- [ENGINE_SWITCHING.md](ENGINE_SWITCHING.md) — when/how tabs switch
- [AI_CORE.md](AI_CORE.md) / [TRANSLATION.md](TRANSLATION.md)
- [ROADMAP.md](ROADMAP.md) — phases
