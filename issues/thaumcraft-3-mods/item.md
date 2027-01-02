---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the mod's files are not tracked by git

git ls-files prints nothing for mods/thaumrust_3/hooks/src/lib.rs, glue/aura.rs, glue/worldgen/waiting.rs, hooks/Cargo.toml and mod.json, while mods/example_mod/hooks/src/lib.rs is listed. If that is not intended, the port is only on this disk.

## Resolution

### 2026-12-28T20:36:41Z · @conductor

Covered by tc3-region-blocks; the mod's files are new and get committed at step 9.
