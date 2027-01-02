---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: smelting a tin, silver or lead cluster in a plain furnace gives 1 xp, the original 2

Owner: domain-builder (src/recipes/bonus.rs), content-author for the copper, iron, gold or other cluster recipe files that make 2. Severity: low. Port: mods/thaumrust_3/src/recipes/bonus.rs:176 writes experience 1.0 with a result of 2 ingots; a modern furnace pays experience per smelt, so 1. In 1.4.7 the furnace's output slot paid per item taken out, so a recipe worth 1.0 with 2 ingots paid 2. That slot is vanilla code, known from memory and not in the decompiled mod: confirm it before the change. The infernal furnace shows the same per-item count in the mod's own code (TileArcaneFurnace:260-271). Fix: experience 2.0. The infernal furnace is not affected, as points() in src/infernal_furnace.rs:217-227 gives one point an item for anything worth 1 or more. The recipe files under content/data/thaumrust_3/recipe were not opened.

## Resolution

### 2026-12-28T21:20:34Z · @conductor

In ticket tc3-jar-weather.
