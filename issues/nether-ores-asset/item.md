---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-3-2
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: asset-map.json must use source_archives, not source_jar

mods/rusty_nether_ores/asset-map.json line 3 has "source_jar": "<jar>"; contract-check reads "source_archives": ["<jar>"], as the other mods have. Until it changes, contract-check reports 192 missing face textures and nether-ores-block-34 cannot meet its done condition. Tested in a scratch copy: with this change alone it is clean.

## Resolution

### 2026-12-28T01:49:39Z · @conductor

asset-map.json has source_archives; contract-check is clean.
