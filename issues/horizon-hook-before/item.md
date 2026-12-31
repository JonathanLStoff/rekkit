---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: a hook before a region writes its part of a save

level_save is not fired for a region (save_level_pass_inner: `!region`), and world_save_start runs before the regions are asked. A mod with world data of its own cannot write it together with a region's chunks; thaumrust_3's mirror errands use a 5 s window after each save instead (REGIONS_SAVE in magic_mirror_errands_file.rs).
