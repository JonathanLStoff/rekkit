---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: spawn_angry_zombies and spawn_fire_bats must switch off natural spawns

The biome modifiers are static data and always add the spawns. src/config.rs reads both switches, but nothing in mods/thaumrust_3/hooks/src uses them; Config#initEntitySpawns:781-787 skips each spawn when its switch is off.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-java-config.
