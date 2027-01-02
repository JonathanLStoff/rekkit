---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
labels: [horizon]
---

# horizon: a display entity is drawn without its transformation for its first tick

A display entity is drawn for its first tick on the client as if it had no `transformation`: without its translation, so a block shown around its middle appears half a block up and to the side, then jumps into place.

Seen without any mod's part in it: `/tick rate 2`, then
`/summon minecraft:block_display 0.5 101.5 4.5 {block_state:{Name:"minecraft:gold_block"},transformation:{translation:[-0.5f,-0.5f,-0.5f],scale:[1f,1f,1f],left_rotation:[0f,0f,0f,1f],right_rotation:[0f,0f,0f,1f]}}`
and photos one after the other: the first two show it moved, those after the next tick show it in place. At 20 ticks a second it lasts about 50 ms.

It shows in gravrust_gun at every pick-up, pull and throw of a block (`gravrust_gun:block` is shown by a block_display). Found in the photo kick_supercharged_use of the run ghd3. The data is sent whole with the summon, so the mod cannot send it earlier.
