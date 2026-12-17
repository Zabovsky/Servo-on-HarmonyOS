# Performance

Guidelines for the product layer. No public benchmark claims vs Chrome/Firefox until we have a defined harness and published methodology.

## Engines

- **Lazy load:** do not initialize ArkWeb / AI until a tab or feature needs them.
- **One live engine per tab (v1):** avoid keeping a hidden second engine warm unless profiling shows a clear win and memory budget allows it.
- **Native overlay cost (Harmony):** ArkWeb surface resize/move should track the content rect without per-frame full recreation.

## AI / translation

- Translation models (Bergamot/Marian) and LLM backends stay optional and off the critical path for page load.
- Cache translations ([TRANSLATION.md](TRANSLATION.md)); do not re-translate unchanged nodes.
- Prefer streaming / cancellable jobs so tab close aborts work.

## Harmony / device

- MatePad Edge (HarmonyOS 7) may differ from DevEco SDK 6.1.1; measure install size, cold start, and scroll FPS on device before any performance statements.
- GPU/NPU acceleration for AI is **out of scope** until verified on hardware.

## What not to claim early

- “Faster than Chrome/Firefox”
- Guaranteed NPU offload
- Memory parity with single-engine browsers while multiple engines are installed
