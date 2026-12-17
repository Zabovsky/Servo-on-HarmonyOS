# Upstream sync

This fork tracks Servo upstream while adding a product layer under `browser/` and light shell integration.

## Remotes

| Remote | URL |
|--------|-----|
| `origin` | `https://github.com/Zabovsky/servo.git` |
| `upstream` | `https://github.com/servo/servo.git` |

## Branch model

1. Keep `main` close to `upstream/main` (fast-forward or merge; no force-push without explicit approval).
2. Cut `develop` from synced `main` for product work.
3. Feature branches only when work starts, for example:
   - `feat/engine-manager`
   - `feat/arkweb`
   - `feat/offline-translation`
   - `feat/local-ai`
   - `feat/harmony`
   - `feat/browser-ui`
4. **No push / force-push** to shared branches without permission.

## Sync procedure (sketch)

```powershell
git fetch upstream
git checkout main
git merge --ff-only upstream/main   # or merge commit if ff not possible
# resolve conflicts; prefer upstream for core Servo, keep browser/ and intentional shell diffs
git checkout develop
git merge main
```

Record non-trivial conflict resolutions and intentional divergences in this file or in DEVELOPMENT_STATUS when they happen.

## Conflict guidance

- **Prefer upstream** for `components/`, `ports/servo`, layout/script, etc.
- **Prefer ours** for `browser/`, `docs/browser/`, `AGENTS.md`, and deliberate product UI/resources under servoshell / `support/openharmony` when the change is product-owned.
- Re-test Windows `mach build` and Harmony sync after large upstream merges.

## Status

Update the “vs upstream” line in [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md) after each sync.
