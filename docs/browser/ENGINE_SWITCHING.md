# Engine switching

How tabs choose and change engines. Policy is owned by `engine-manager` + `compatibility` prefs.

## Rules (v1)

1. **Default engine is Servo** for new tabs.
2. **Manual switch:** toolbar engine badge cycles Servo ↔ ArkWeb (`UserInterfaceCommand::CycleEngine` on desktop; Harmony chrome badge in `Index.ets`). `engine-arkweb` is registered; desktop still shows an egui stub (no system Web). Harmony toggles Servo `XComponent` ↔ ArkWeb `Web`.
3. **Compatibility prefs:** `compatibility` SQLite DB — site host → preferred engine (hints only in Milestone 1; expand later).
4. **One engine per tab** at a time; switching tears down the previous instance and creates the new one (no dual-live paint in v1).
5. **Cookies are not migrated** across engines in v1 (isolated jars).

## Compatibility DB

- Crate `compatibility` + profile paths from `browser-storage`.
- SQLite file: `<profile>/compatibility.sqlite` — host → preferred `EngineKind` (`user` or `hint`).
- Milestone 1: hints for chrome / manual switch; not yet automatic speculative preload.

## Harmony: ArkWeb

- Product fallback on HarmonyOS / OpenHarmony via HAP (`Web` + `@kit.ArkWeb`) and NAPI (`notifyEngineKind`, `notifyProductPaths`).
- Per-tab sessions in `ArkWebSession`; cookies stay isolated from Servo.
- HAP chrome applies host hints from `CompatibilityHints.ets` (YouTube, Twitch, Netflix, …) and opens those sites in ArkWeb unless the user locked Servo with the engine badge.
- Only the active engine surface is mounted per tab, so a hidden ArkWeb `Web` or Servo `XComponent` does not keep painting.
- No WebView2 / Chromium path.

## Switch sequence (sketch)

1. Snapshot URL (and later scroll/history if feasible).
2. Detach/destroy current engine for the tab.
3. Create target engine with that URL and current content rect.
4. Update tab chrome (engine badge / status).
5. Persist preference if the switch came from a compatibility rule or user “always use … for this site”.

## Out of scope early

- Seamless session restore across engines
- Shared cookie jar
- Automatic multi-engine speculative preload
- WebView2 / Chromium fallback
