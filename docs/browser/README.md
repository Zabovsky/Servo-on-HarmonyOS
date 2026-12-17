# Multi-engine browser on Servo / Многодвижковый браузер на Servo

## English

Product layer on a [Servo](https://servo.org/) fork (`origin`: Zabovsky/servo): lazy engines, per-tab switching, optional local AI, and offline translation. Upstream Servo stays the engine core; product code lives under `browser/`, with a HarmonyOS HAP in `support/openharmony`.

**Engines:** Servo first; on HarmonyOS, ArkWeb as fallback. No Chromium/WebView2 product path.

**Start here:** [ARCHITECTURE.md](ARCHITECTURE.md) · [ROADMAP.md](ROADMAP.md) · [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md) · [AGENTS.md](../../AGENTS.md)

**Build entry (Phase 5):** [scripts/build.bat](scripts/build.bat) — `windows` or `ohos`. See [scripts/README.md](scripts/README.md).

## Русский

Продуктовый слой поверх форка [Servo](https://servo.org/) (`origin`: Zabovsky/servo): ленивые движки, переключение по вкладкам, опциональный локальный ИИ и офлайн-перевод. Ядро движка — upstream Servo; код продукта — в `browser/`, HarmonyOS HAP — в `support/openharmony`.

**Движки:** сначала Servo; на HarmonyOS запасной путь — ArkWeb. Без Chromium/WebView2 в продукте.

**С чего начать:** [ARCHITECTURE.md](ARCHITECTURE.md) · [ROADMAP.md](ROADMAP.md) · [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md) · [AGENTS.md](../../AGENTS.md)

**Сборка (фаза 5):** [scripts/build.bat](scripts/build.bat) — `windows` или `ohos`. См. [scripts/README.md](scripts/README.md).
