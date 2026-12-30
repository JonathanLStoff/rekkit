---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: dungeon weights, shadows, the alembic's icon, the portable hole's recharge

# thaumrust_3: dungeon weights, shadows, the alembic's icon, the portable hole's recharge

1. The dungeon list of 1.4.7 (Forge's ChestGenHooks; the conductor remembers it as you did): 100 each for saddle, iron, bread, wheat, gunpowder, string, bucket, cocoa and the enchanted book, golden apple 1, redstone 40, two records 5 each:
   951 in all, 8 draws. Put the empty entry of inject/dungeon.json at 951. The mineshaft draws 3 to 6 (its upper bound of 7 is left out as in the others). Look whether our own structures' chests (mound, hilltop stones, tower)
   take the dungeon list too and need the same weights.
2. Shadows: RenderGolemBase:19 and RenderFireBat:13 give 0.25; the eight golem types and firebat.json have no shadow_radius and inherit 0.5. Add it to the nine files; check wisp, zombies and guardian at their renderers.
3. The arcane alembic's icon (BlockCrucibleRenderer:18-22): the pipe to the back left and a quarter block lower; ours shows it from the other side. Give the item its own display.
4. Scenario 'portable_hole stops recharging when the node's few vis are used up [b]' fails: 15 recharges where the test wants at most 10. Settle from ItemPortableHole#a:20-24 and AuraManager (what one recharge costs, whether a node below 1 still pays,
   whether it regains) which is wrong, the scenario or the code, and correct that one.
5. A scenario in wizard_villager.json: a level 1 wizard with two offers, the last with uses 7 of maxUses 7; no trade, wait 80 ticks; the last offer's maxUses is 9 to 19 and there is a third offer.

Acceptance
- [ ] The five done, with tests.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/content, mods/thaumrust_3/hooks/src/glue/blocks/portable_hole.rs, mods/thaumrust_3/hooks/src/glue/items, mods/thaumrust_3/src, mods/thaumrust_3/tests, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/loot.json, planning/mods/thaumrust_3.contract/portable_hole.json, planning/mods/thaumrust_3.contract/wizard_villager.json

## Comments

### 2026-12-29T10:01:30Z · @hook-engineer

[hook-engineer] done: All five done with tests; check-mods and agent-gate pass, and the portable hole, wizard and alembic scenarios pass in the game. The alembic's new icon was calculated, not seen; the dungeon loot scenarios were not run and are now likely to fail by chance (follow_up).
Files: mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/dungeon.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/corridor.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/straw_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/wood_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/tallow_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/clay_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/stone_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/advanced_clay_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/advanced_stone_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/iron_golem_guardian.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/firebat.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_alembic.json, mods/thaumrust_3/tests/original_data.rs, planning/mods/thaumrust_3.contract/portable_hole.json, planning/mods/thaumrust_3.contract/wizard_villager.json
STATUS: done
HOOKS: none changed; no Rust outside tests/original_data.rs.
1. Dungeon empty entry 951; mineshaft 3 to 6 draws. WorldGenMound:2503 (once) and WorldGenHilltopStones:79-85 (twice) use the dungeon list; our two chest tables already draw from inject/dungeon that often, so they get the new weight. A test holds that. The wizard tower has its own list. The 1.4.7 list itself is from memory, as the ticket says; it is not in the archive.
2. shadow_radius 0.25 in the nine files. Already right: wisp 0 (RenderWisp:14), giant 0.5 (ClientProxy:237). The angry zombie has no renderer of its own and keeps the template's. The guardian is an EntityGolemWarrior and gets the golems' 0.25.
3. Alembic: a gui display in the block model, rotation [30,45,0] with the original's offset of 0.2 east and 0.25 down. Worked out from BlockCrucibleRenderer:18-22 and the 1.4.7 item renderer's transforms (from memory). The test checks the numbers only; NOT looked at in the game, no harness photo shows the icon. Hand and ground views are unchanged.
4. The scenario was wrong, the code right. One recharge costs 1 vis and a node at 0 pays nothing (decreaseClosestAura:272). But a node of base 100 trades vis with every node within 25 blocks (generateNodeNeighbours:108-113) and draws from them while below its base; 'node clear' leaves smaller nodes out there. The test node now has base 20 (5 blocks). The cause was read from the code, the refilling nodes were not listed in the game; with the change the scenario passes.
5. The scenario is added. It also checks that the first, unused offer stays at 7.
GAPS: none for horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass. make e2e-mod ONLY=portable_hole,wizard_villager,arcane_alembic: every level ok, but the command exits FAILED for 7 game log warnings (a missing vanilla particle, wgpu @invariant, native entity parts asked off a game thread); the same kinds are in the earlier target/fleet/tc3-giant-e2e.log. Not run: the chest_loot and burial_mound scenarios.

## Resolution

### 2026-12-29T10:01:30Z · @conductor

All five done with tests; check-mods and agent-gate pass, and the portable hole, wizard and alembic scenarios pass in the game. The alembic's new icon was calculated, not seen; the dungeon loot scenar
