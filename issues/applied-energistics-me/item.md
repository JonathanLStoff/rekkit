---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
---

# applied_energistics: the ME chest's window may have no background

`mods/applied_energistics/hooks/src/glue/layout.rs:74` hands `minecraft:textures/gui/container/generic_54.png` to the drawing code. The engine's `draw.sprite` knows GUI atlas names only (`minecraft:gui/container/generic_54`) and draws nothing for others: thaumrust_3's hungry chest had no background for this reason (2026-12-29). Look at the ME chest's window in a game. `inrustrialcraft_2/hooks/src/glue/furnaces.rs:16` and `railcraft/hooks/src/glue/screens.rs:121` hold the same kind of path; check whether they go through the same call.
