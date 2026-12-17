# Security

Product-layer constraints for the multi-engine browser. Upstream Servo sandbox/process model remains the baseline for the Servo engine.

## Hard rules (product)

- **Do not** disable TLS verification or ship “ignore certificate errors” as a default.
- **Do not** disable or weaken the Servo sandbox for convenience builds that might be redistributed.
- **Cookies / storage** are isolated per engine at the start; do not silently merge jars across Servo ↔ ArkWeb.
- **AI:** default to localhost backends only (`ai-core` `allow_remote: false`); no silent upload of page content to remote LLMs. In-process models stay under the profile `ai/models/` path ([AI_CORE.md](AI_CORE.md)).
- **Translation:** offline Bergamot/Marian only; language packs install from local directories (no silent remote fetch of page text or models) ([TRANSLATION.md](TRANSLATION.md)).
- **Signing (Harmony):** keep certs/profiles out of git; use `SERVO_OHOS_SIGNING_CONFIG` and gitignored signing materials ([BUILD_HARMONY.md](BUILD_HARMONY.md)).

## Engine boundaries

- ArkWeb brings its own security model; treat it as a separate trust domain from Servo.
- Compatibility prefs that force an engine for a site are user-visible configuration, not a bypass of HTTPS or site isolation inside that engine.

## Secrets

- Never commit `.env`, signing keys, `local.properties` with machine-only paths that embed secrets, or `signing-configs.json` with real certs.
- Document required env vars in build docs; leave values on the machine.
