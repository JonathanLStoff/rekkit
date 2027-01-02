---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-3-2
---

# inrustrialcraft_2, railcraft: check that the flame and arrow show on screens using vanilla's furnace.png

inrustrialcraft_2/hooks/src/glue/furnaces.rs:16 and 258-267 (iron furnace) draws its flame and arrow from x 176 of minecraft:textures/gui/container/furnace.png; railcraft/hooks/src/glue/screens.rs:121 uses the same file, its gauges were not read. Vanilla moved these gauges to the sprites container/furnace/lit_progress and burn_progress (1.20.2, from memory; the asset was not opened), so they may draw nothing. forge_screen.rs in soul_shards shows the sprite version.
