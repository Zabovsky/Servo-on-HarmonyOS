# nightTab (vendored)

Servo’s `servo:newtab` start page is **based on**
[zombieFox/nightTab](https://github.com/zombieFox/nightTab) (v7.6.0).
Credit the original author (zombieFox); this is not a claim that Servo created nightTab.

This directory contains a production web build of that project.

License: GNU GPL v3 — see `LICENSE`.

Upstream: https://github.com/zombieFox/nightTab  
Demo: https://zombiefox.github.io/nightTab/

## Servo patches

Upstream disables in-app language packs. This build re-enables full
localisation (including **Русский**) and defaults new profiles to `ru`.

Patched sources used for the rebuild are in `patches/`:

- `message.index.js` — all locale packs + language switcher API
- `languageSetting.index.js` — Language menu select control
- `state.index.js` — default `language: 'ru'`
- `search.index.js` — localised search placeholder
- `ru.messages.json` — Russian strings (+ Showcase + search placeholders)

## Rebuild

```bash
git clone https://github.com/zombieFox/nightTab.git
cd nightTab
npm install
# apply files from patches/ over src/...
npm run build
# copy dist/web/* into this folder; update index.html hashes
```

Backup / restore JSON files from the official extension are compatible
via Menu → Data (Import from file / Export Data).

Language: Menu → Language → choose **Русский — RU** (or System).
