# AI core

Optional local AI for the browser product. Loaded lazily; never required to browse.

## Goals

- Talk to local backends the developer already runs (Ollama, LM Studio).
- Optional in-process `ai-llama` (llama.cpp) path — Phase 3 stub/prep (GGUF validate; no FFI yet).
- Models are **not** shipped in the installer; user downloads or points at existing files.

## Crates

| Crate | Role |
|-------|------|
| `browser/ai-core` | Lazy [`AiCore`], config, localhost policy, Ollama + LM Studio HTTP backends |
| `browser/ai-llama` | `LlamaModelConfig`, GGUF validation, stub `LlamaCppBackend` |

Profile layout (via `browser-storage`): `ai/models/` for GGUF, `ai/config.json` for settings.

## Client settings UI

Desktop servoshell: toolbar **☰** opens an egui **Settings** window with a **Local AI** section. Harmony HAP: the same **☰** in the ArkTS toolbar writes `filesDir/ServoBrowser/ai/config.json`.

- Enable local AI
- Backend: Ollama / LM Studio / llama.cpp
- Ollama and LM Studio base URLs
- Default model id
- GGUF path (when llama.cpp is selected)
- Allow non-localhost endpoints (off by default)

**Save** writes [`ProductAiSettings`](../../browser/ai-core/src/settings.rs) to the profile `ai/config.json`. **Reload** re-reads that file. Missing file → safe defaults (`enabled: false`).

## Backends

| Backend | Role | Status |
|---------|------|--------|
| Ollama | HTTP `/api/tags`, `/api/chat` (default `http://127.0.0.1:11434`) | Implemented |
| LM Studio | OpenAI-compatible `/v1/models`, `/v1/chat/completions` (default `http://127.0.0.1:1234`) | Implemented |
| llama.cpp (`ai-llama`) | In-process GGUF; stub until FFI | Prep only — `BackendUnavailable` on chat/probe |

## Principles

- **Lazy:** `AiCore::lazy_default()` / `open_profile` do not connect; call `connect(Ollama|LmStudio)` or `set_backend` when a feature needs AI.
- **Fail soft:** missing backend → clear error (`NotInitialized` / `BackendUnavailable` / HTTP); browsing and engines keep working.
- **No cloud by default:** `allow_remote: false` rejects non-loopback hosts ([SECURITY.md](SECURITY.md)).
- **Separate from translation:** page translation uses Bergamot/Marian ([TRANSLATION.md](TRANSLATION.md)), not large LLMs.

## Usage sketch

```rust
use ai_core::{AiCore, AiConfig, BackendKind, ChatMessage, ChatRequest};
use ai_llama::{LlamaCppBackend, LlamaModelConfig};

// HTTP daemon (Ollama or LM Studio)
let mut core = AiCore::lazy_default();
core.connect(BackendKind::LmStudio)?;
let reply = core.chat(&ChatRequest::new(
    "local-model",
    vec![ChatMessage::user("Summarize this page")],
))?;

// In-process stub (no inference yet)
let llama = LlamaCppBackend::open(LlamaModelConfig::new("ai/models/toy.gguf"))?;
core.set_backend(std::sync::Arc::new(llama));
```

## Security / privacy

- Do not send page content to a remote host unless the user explicitly sets `allow_remote` and configures a non-loopback URL.
- Prefer localhost-only URLs for Ollama / LM Studio.
- See [SECURITY.md](SECURITY.md).

## Status

**Code landed** under `browser/ai-core` and `browser/ai-llama`, plus desktop Settings UI for Local AI. Chat side-panel and llama.cpp FFI are follow-ups. See [ROADMAP.md](ROADMAP.md) Phase 3 / [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md).
