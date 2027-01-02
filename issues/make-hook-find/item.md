---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: obsidian-pressure-plates-6
---

# make hook-find does not list schedule_block_tick

The brief and the docs of level_block_tick name schedule_block_tick, but hook-find and hook-show do not know it: it is a method of the level host trait (horizon-mod-vocab/src/world/types.rs), not of an indexed backend. Its signature had to come from compiler errors. The same holds for the other methods of the level host traits, such as face_sturdy.
