---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon-hooks skill describes an outdated API

It names horizon-client/src/game/native_hooks.rs, which no longer exists, and native_* API levels; mods now implement mod_api::Hooks and Parts. Each hook-engineer brief that quotes it misleads.
