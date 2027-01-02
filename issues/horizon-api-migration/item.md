---
created: 2026-11-19
updated: 2026-11-19
type: epic
status: open
priority: high
---

# Migrate Rekkit to Horizon mod API 0.2

## Description

Horizon replaced native_hooks.rs (NATIVE_HOOKS_API 40) with mod_api::Hooks, a flat single-package .hmod and horizon-mod.toml; no native/ folder, no horizon-native.json, no .hnmod. Our pin (441f49d, 2026-11-13) is 19.5k commits behind. Docs: horizon/docs/modding/src, horizon/docs/mod-api/agent-rules.md. Domain code under mods/*/src is reusable; the glue is not.
