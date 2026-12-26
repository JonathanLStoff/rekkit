---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: MjReceiver for the wood pipe store

The wooden pipe must accept MJ from engines through rekkit_hooks::power::MjReceiver, which needs a rekkit_hooks dependency in mods/buildrust/Cargo.toml (not present). Store accessors are ready: store.stored, capacity 1000, min_in 2, max_in 1000 from crate::power::config, and WoodPipe::takes() for the overheat gate.

## Comments

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
