---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: demon.rs must use demon_placer::owner_of so a demon does not attack its owner and follows the owner

The Java EntityDemon is an EntityTameable with the owner set by DemonPlacer.spawnCreature (func_152115_b); the port keeps the owner as a tag. owner_of(host, entity) is ready; remove the #[allow(dead_code)] on it when used.
