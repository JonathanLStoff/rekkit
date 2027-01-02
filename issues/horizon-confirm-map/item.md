---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: confirm map custom data size for a 16 KB height map record

The port stores two 4096-byte layers per map in level_set_map_custom_data; the size limit is not checked.

## Resolution

### 2026-12-29T22:53:30Z · @issuectl

Not needed: the height map record is the mod's own saved data by map id, sent in pieces (openblocks.parts/maps.md, conductor's answers).
