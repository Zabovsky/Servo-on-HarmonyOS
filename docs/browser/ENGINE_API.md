# Engine API

Shared contract between the UI / engine-manager and concrete engines. Implemented under `browser/engine-api`.

## Crates

| Crate | Role |
|-------|------|
| `browser/engine-api` | `EngineKind`, `BrowserEngine`, `EngineFactory`, `HostWindowHandle`, `PlaceholderEngine`, errors |
| `browser/engine-servo` | `ServoEngine` + `ServoEngineFactory` (logical adapter; live `WebView` stays in servoshell) |
| `browser/engine-arkweb` | `ArkWebEngine` + `ArkWebEngineFactory` (logical adapter; live system Web stays in Harmony HAP) |
| `browser/engine-manager` | Per-tab lifecycle, lazy factories, manual switch (+ placeholder when create fails) |
| `browser/browser-storage` | Profile root + per-engine user-data paths |
| `browser/compatibility` | SQLite site host → preferred `EngineKind` |

## Concepts

| Concept | Meaning |
|---------|---------|
| `EngineKind` | `Servo` \| `ArkWeb` |
| `EngineId` | Live engine instance id |
| `TabId` | Manager-side tab id (servoshell maps `WebViewId` → `TabId`) |
| `ContentRect` | Pixel rect where the engine paints or overlays |
| `HostWindowHandle` | Parent window / surface for native overlays (adapter-defined) |
| `LoadState` | `Idle` / `Loading` / `Committed` / `Failed` |
| `EngineCapabilities` | Navigation, history, JS, isolated cookies |

## `BrowserEngine` operations

- **Lifecycle:** create via factory, destroy via manager `close_tab`, `set_visible`
- **Navigation:** `load`, `stop`, `reload`, `go_back` / `go_forward`, history flags
- **Viewport:** `set_content_rect`, `set_scale_factor`
- **Placeholder:** `is_placeholder` / `placeholder_message` for stub engines when an adapter cannot create

`EngineCreateConfig` includes optional `profile_dir` and `host_window` (for native overlays such as ArkWeb).

## Platform notes

- **Servo:** `engine-servo` mirrors state; servoshell owns `servo::WebView` and applies loads on switch-back.
- **ArkWeb:** `engine-arkweb` mirrors state; Harmony HAP owns the system `Web` / `WebviewController` and toggles it vs the Servo `XComponent`. Desktop shows a stub panel (no system Web).

## Related

- [ARCHITECTURE.md](ARCHITECTURE.md)
- [ENGINE_SWITCHING.md](ENGINE_SWITCHING.md)
