---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: grunts drop the wrong loot

Java: dropCrystal true (default) drops only the demon crystal; false (portal hoard, dagger of sacrifice) drops only life or soul shard, 50/50, count = looting+1 rolls at 0.6. Port: demon_placer::died drops a crystal and loot_table/entities/minor_demon_grunt*.json rolls a shard as well for every grunt; village hoards never call forgo_crystal (only sacrifice.rs does); looting ignored
