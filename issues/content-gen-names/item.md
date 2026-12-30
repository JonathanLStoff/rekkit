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

# content-gen names block textures <name>_all when the asset map's file is <name>.png

The generated rusty_nether_ores ore models pointed to textures that do not exist, and check-mods passed with them. Corrected by hand here; may share the source_jar cause (not tested).

## Resolution

### 2026-12-28T01:17:54Z · @conductor

content-gen names a one-texture block <name>, unless <name>_all.png exists; check-mods COMPLETE=1 reports a missing one.
