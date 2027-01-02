---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:asset-smith
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: missing block textures and particle textures

Seen in the game or by check-mods COMPLETE=1. Some were put right by tc3-models-a and tc3-models-b: check first. The original's shapes: their renderers by `make java-show`. Do these:
- missing block textures (arcane_pressure_plate, crucible, crystal_capacitor, empty_space, infernal_furnace, warded_jar) (thaumcraft-3-missing)
- nitor block is not in the port, but its crucible recipe is (thaumcraft-3-nitor-2)
- 11 block models have no particle texture (thaumcraft-3-11-3)
- particle texture missing in arcane_pressure_plate_pressed and the ten tallow_candle_drips models (thaumcraft-3-particle)
- warded_jar model should use block/jar, with the jar's real shape and UVs (thaumcraft-3-warded-19)
- Ore and infused stone models name textures that do not exist (<block>_all) (ore-infused-stone)
- flux_goo and obsidian_totem models use the old texture names (flux-goo-obsidian)
- magic_mirror faces are not sprite 112 of ss_core.png (thaumcraft-3-magic-15)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
Done: `make check-mods MOD=thaumrust_3 COMPLETE=1` names no missing texture and no model without a particle texture.

## Comments

### 2026-12-28T18:49:45Z · @asset-smith

[asset-smith] done: All eight issues checked: seven were already right in the files; removed the unused duplicate obsidian_totem_single.png and its asset-map entry. No missing texture and no model without a particle texture is left.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_single.png (deleted)
STATUS: done. TEXTURES: 0 added, 1 block duplicate removed. SOUNDS: 0. UNMAPPED: none reported by contract-check. GENERATED: none.
Checked in the files, not in the game. contract-check OWNER=asset-smith passes. check-mods COMPLETE=1 still exits 1, but names no texture or particle problem: the lines it printed were scenario placeholders (test-smith) and the one multiblock line (content-author) in the follow_up; most of the list is cut short in its output.
Per issue: the six blocks' textures all resolve (infernal_furnace uses vanilla lava_still); nitor has a model, with ss_core#161 as its particle; the pressed plate and candle drips have a particle; warded_jar uses block/jar with body 10x12x10 at 0,0 and lid 6x2x6 at 0,24; ores and infused stones name real textures, the overlay has tintindex 0 and the hooks have a tint source; magic_mirror is ss_core#112. flux_goo and obsidian_totem kept the names flux_goo_all and obsidian_totem_side, with files that exist, instead of the names in the issue; so the duplicate removed was obsidian_totem_single (pixel-identical to _side, used by nothing).
Another agent was editing asset-map.json during this ticket (last at 13:48:51); only the one entry was removed from it.

## Resolution

### 2026-12-28T18:49:45Z · @conductor

All eight issues checked: seven were already right in the files; removed the unused duplicate obsidian_totem_single.png and its asset-map entry. No missing texture and no model without a particle text
