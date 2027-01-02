---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks bigbutton: the spec's 'pressed state saves' is confirmed, the inventory key is not

The save is the sync map (SyncedTileEntity.writeToNBT), so the flag is written; no contract step can name its NBT key yet, so only the slot contents are tested for L5.

## Resolution

### 2026-12-30T00:42:35Z · @conductor

The save's key names are the port's own choice: expect_data reads the names the builder gives; planning/mods/openblocks.steps.md (Data of a block entity) says which to use.
