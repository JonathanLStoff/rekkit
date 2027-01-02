---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks spec: trophy tile entity saves its kind as trophyIndex (ordinal), not trophy

planning/mods/openblocks.md section trophy says 'Tile entity state: trophy (synced enum, default PigZombie)'. The Java names the synced field trophyIndex (TileEntityTrophy.java line 21) and SyncObjectScanner saves a synced field under its field name, the enum ordinal as an int (SyncableEnum.writeToNBT line 35). A port that saves a name under trophy would not match the original's NBT.

## Resolution

### 2026-12-30T01:59:50Z · @conductor

Corrected in 35b64488: the outline says trophyIndex, an int, the kind's place in the list (TileEntityTrophy.java line 21).
