---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:5
- mod:thaumrust_3
- role:asset-smith
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: creatures, golems and thrown things

No ticket brought the textures of the original's creatures, golems and thrown things, so they would be drawn without a skin. Files: `mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/` (not its folders `villager` and `equipment`) and the entries for them in `mods/thaumrust_3/asset-map.json`.
Source: `thaumcraft/resources/` in assets/direwolf20/mods/Thaumcraft.zip. Bring over, whole and unchanged, every sheet that a renderer of an entity uses: frostshard.png, bzombie.png, bzombievil.png, firebat.png (already used by the hooks crate as thaumrust_3:entity/<name>), and those of the golems (each core and material, the decorations, what they carry), the wisps, the golem dart, the travelling trunk, the bore's and the other entities the outline lists. The entity sections of the outline name the renderers (`make spec-toc MOD=thaumrust_3`, then `make spec-show`); check each texture name in the renderer's method with `make java-show`. Leave out the Flying Carpet and whatever textures/block, gui or animated already has.
Name: textures/entity/<the original's file name in lower case, without a prefix>.png, so frostshard.png stays frostshard.png. Add each to asset-map.json as the entries there do.
Done: every texture named in an entity renderer is there and mapped, `make check-mods MOD=thaumrust_3` passes. Put the list of names and which entity uses each in the report's notes, and the same list, one line per entity, under a heading "Entity textures" at the end of planning/mods/thaumrust_3.engine/render.md, for the tickets that draw them.

## Comments

### 2026-12-28T06:32:17Z · @asset-smith

[asset-smith] done: All 13 original sheets the entity renderers use are in textures/entity and mapped; make check-mods passes. COMPLETE=1 and contract-check still fail, only on block textures, models and creative tab entries outside this ticket.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/frostshard.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/bzombie.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/bzombievil.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/firebat.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/golem_clay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/golem_iron.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/golem_stone.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/golem_straw.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/golem_tallow.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/golem_wood.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/golem_decoration.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/golem_damage.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/wisp.png, mods/thaumrust_3/asset-map.json, planning/mods/thaumrust_3.engine/render.md
TEXTURES: 0 block, 0 item, 0 gui, 13 entity. SOUNDS: 0. GENERATED: none.
Entity -> texture: Clay Golem, Advanced Clay Golem: golem_clay. Stone Golem, Advanced Stone Golem: golem_stone. Iron Golem Guardian: golem_iron. Wood Golem: golem_wood. Straw Golem: golem_straw. Tallow Golem: golem_tallow. Every golem as overlays: golem_decoration, golem_damage. Angry Zombie, Giant Angry Zombie: bzombie, villager form bzombievil. Firebat: firebat. Frost Shard: frostshard. Wisp: wisp, plus particles.png for its core (not copied again: already textures/gui/hud_particles.png).
UNMAPPED (no sheet of the mod's own): Golem Dart uses vanilla's arrow sheet tinted 0.5, 0.5, 0.6; Magic Item and Following Item draw the item's own texture; Alumentum's renderer draws nothing; Flying Carpet deferred, carpet.png left out.
The ticket mentions a travelling trunk and the bore's entities: the outline lists no such entities and ClientProxy registers no renderer for them. The bore is a block entity whose sheet is already mapped.
Checks: make check-mods passes. make check-mods COMPLETE=1 fails with 50 missing assets, and contract-check OWNER=asset-smith with 12 lines (arcane_pressure_plate, crystal_capacitor); none is an entity texture. The sheets were copied with cp straight from the extracted archive; a checksum comparison was not run (the command needed an approval).
make extract-jar was run again into assets/extracted/thaumrust_3.

## Resolution

### 2026-12-28T06:32:17Z · @conductor

All 13 original sheets the entity renderers use are in textures/entity and mapped; make check-mods passes. COMPLETE=1 and contract-check still fail, only on block textures, models and creative tab ent
