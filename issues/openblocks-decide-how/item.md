---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks: decide how a villager becomes a music merchant

OpenBlocks.java 364 only registers the id; Forge then gave it out at random to spawned villagers. The port uses the jukebox as its job block, so that it also gets new stock. This means unemployed villagers claim jukeboxes.

## Resolution

### 2026-12-30T02:49:02Z · @conductor

Decided: the jukebox stays its job block (Forge's random gift of professions no longer exists); told to the person as a difference.
