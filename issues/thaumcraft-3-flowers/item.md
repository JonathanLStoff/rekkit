---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:bl-contract-misc-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Flowers, warded glass, totem and flux goo: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for shimmerleaf, cinderpearl, warded_glass, obsidian_totem, flux_goo from the Java: shape, facing, face sprites, gui null, energy null, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Flux goo has no original sideways spread to test; see its section. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~150k tokens.
Covers: shimmerleaf, cinderpearl, warded_glass, obsidian_totem, flux_goo
Read first: spec Shimmerleaf and Cinderpearl, Warded Glass, Obsidian Totem and Obsidian Tile, Flux Goo
Java: BlockCustomPlant:95-127, BlockCosmeticOpaque:104-139, BlockCosmeticSolid:20-51, BlockFluxGoo:29-182
Files: planning/mods/thaumrust_3.contract/shimmerleaf.json, planning/mods/thaumrust_3.contract/cinderpearl.json, planning/mods/thaumrust_3.contract/warded_glass.json, planning/mods/thaumrust_3.contract/obsidian_totem.json, planning/mods/thaumrust_3.contract/flux_goo.json

## Comments

### 2026-12-28T00:36:49Z · @test-smith

[test-smith] done: Contract A written for shimmerleaf, cinderpearl, warded_glass, obsidian_totem and flux_goo: 25 scenarios, every outlined attribute covered. contract-check lists only 'not in the port' for them. No scenario has been played: the port has none of these blocks yet.
Files: planning/mods/thaumrust_3.contract/shimmerleaf.json, planning/mods/thaumrust_3.contract/cinderpearl.json, planning/mods/thaumrust_3.contract/warded_glass.json, planning/mods/thaumrust_3.contract/obsidian_totem.json, planning/mods/thaumrust_3.contract/flux_goo.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 25 scenarios added (6 shimmerleaf, 6 cinderpearl, 6 warded_glass, 3 obsidian_totem, 4 flux_goo), none played yet, so none has been seen to fail or pass. cargo test passes (the crate has 1 test, not mine). test-gaps lists nothing for the five.
E2E: dry-run pass. e2e-gen added 3 stage 3 drafts (both flowers, warded glass); checked and unmarked.
UNTESTED: which of the four carvings (42-45) a totem side shows by side and position: wants a unit test of 42 + |(side + x%4 + y%4 + z%4) % 4|. Flux goo: light 4, fall distance scaling, instant fall with chunks unloaded, falling into fire, water or lava, and the surface height. Warded glass with wardedStone off (hardness 5, no drop). Shimmerleaf and cinderpearl dropping when light is under 8 with no sky. A second player's wand on owned glass: one client only, so the not-the-owner case is a glass placed by /setblock, whose owner is empty.
ASSUMPTIONS TO CHECK WHEN FIRST PLAYED: flux goo's state property is named layers=1..8 (the spec says 1 to 8 layers but names no property). The entity id is falling_flux_goo (from the outline). The walk_speed runway is taken to run +z from the player's start, and goo is filled there; if it runs elsewhere the scenario fails, it does not pass wrongly. The photo regions for the warded glass strips are computed for a 70 degree field of view at 16:9.
Warded glass scenarios end by taking the glass away with the owner's wand or a creative break, because /setblock air brings it back; a scenario that fails midway can leave glass on its patch.
I did not open the other contract folder.
The files come from target/fleet/tc3_flowers_gen.py (scratch).

## Resolution

### 2026-12-28T00:36:49Z · @conductor

Contract A written for shimmerleaf, cinderpearl, warded_glass, obsidian_totem and flux_goo: 25 scenarios, every outlined attribute covered. contract-check lists only 'not in the port' for them. No sce
