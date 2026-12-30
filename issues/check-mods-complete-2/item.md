---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# check-mods COMPLETE=1 does not report missing textures named by some block models

The models of arcane_stone_block, magic_mirror and infusion_altar name textures that are not on disk (for example block/arcane_stone_block_all), but the check lists none of them, while it does list warded_jar_all.png for jar_of_essentia. Cause not looked into.
