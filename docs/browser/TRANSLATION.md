# Offline translation

Phase 2 feature: on-device page translation without large LLMs.

## Approach

- **Engine:** Bergamot / Marian (Mozilla-style offline MT), not Ollama/LLM prompts.
- **DOM-preserving:** replace text nodes where possible; skip `script` / `style` / `code` / `pre` / `noscript` / `textarea` so layout and behavior stay intact.
- **Cache:** translated strings keyed by `(language-pair, SHA-256 content hash)` in SQLite.
- **Pack manager:** install/list/remove language packs on demand; packs stay out of the base installer.

## Crate: `browser/ai-translation`

| Piece | Role |
|-------|------|
| `TranslationService` | Packs + cache + backend orchestration |
| `LanguagePackManager` | Install from a prepared model directory under `translation/packs/<pair>/` |
| `TranslationCache` | SQLite string cache |
| `TextUnit` / HTML helpers | Engine-supplied nodes or lightweight HTML extract/apply |
| `BergamotBackend` | Validates pack files; native/WASM FFI **not linked yet** (returns `BackendUnavailable`) |
| `DictionaryBackend` / `IdentityBackend` | Test / wiring helpers (not for shipping quality) |

Profile paths (via `browser-storage`):

- `translation/packs/` — Bergamot model dirs (`manifest.json` + model/vocab/lex files)
- `translation/cache.sqlite` — string cache

Expected pack artifacts (Firefox Bergamot-inspired names): `model.*.intgemm.alphas.bin`, `vocab.*.spm`, `lex.*.s2t.bin`.

## Integration points

- UI action (translate this page / choose target language).
- Prefer engine-supplied `TextUnit`s; HTML extract/apply is a fallback for tests and simple documents.
- `ai-core` may host shared download/progress UI later; translation still uses MT models, not chat LLMs.
- Network download of packs is **out of band** — install from a local prepared directory so privacy policy stays explicit.

## Non-goals (early)

- Perfect fidelity on highly dynamic SPAs
- Claiming quality parity with cloud translators
- Bundling all language packs by default
- Linking `bergamot-translator` FFI in this phase (layout + API only)

## Status

**Code landed** under `browser/ai-translation` (no product build/run required for this phase). Native Bergamot inference and chrome UI wiring are follow-ups. See [ROADMAP.md](ROADMAP.md) Phase 2 / [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md).
