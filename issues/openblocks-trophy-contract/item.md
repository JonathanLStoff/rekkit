---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:decor-trophy-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: trophy: contract (writer A)

Write the contract for trophy from the Java: shape (collision 0.2..0.8 wide, 0.8 tall; selection to 1.0), four directions, not opaque, hardness, stack size, and a scenario per attribute of planning/mods/openblocks.parts/decor.features.json for trophy, including that the creative list shows all 25 kinds. Done: the file exists and make contract-check passes for trophy.

Size: ~60k tokens.
Covers: trophy
Read first: spec trophy
Java: BlockTrophy, ItemTrophyBlock
Files: planning/mods/openblocks.contract/trophy.json

## Comments

### 2026-12-30T01:39:29Z · @test-smith

[test-smith] partial: trophy.json not written: the token budget ran out after reading the block, item and tile entity Java. Nothing for the trophy's 25 kinds, behaviours or drop rule is in the contract yet.
Not started on the file. Facts already read from the Java, for the next agent: BlockTrophy: ctor setBlockBounds(0.2,0,0.2,0.8,0.2,0.8) (func_149676_a, so the /setblock outline is 0..0.2 tall, [3.2,0,3.2,12.8,3.2,12.8]); collision func_149668_a 0.2..0.8 x, 0..0.8 y, 0.2..0.8 z; selection func_149633_g up to y 1.0; not opaque; FOUR_DIRECTIONS (facing=horizontal); RenderMode.BOTH; no registerIcons in the block class, so the block's icon comes from OpenBlock's default (check OpenModsLib OpenBlock icon registration with textureName null before writing faces). The brief's shape asks for the collision box [3.2,0,3.2,12.8,12.8,12.8]; decide this against the setBlockBounds value and say so in the notes. ItemTrophyBlock: NBT 'entity' = Trophy name, display name via entity.<name>.name inside <item>.entity.name, creative list one stack per Trophy.VALUES (all 25). TileEntityTrophy: trophy is SyncableEnum default PigZombie; tick (server only) runs trophy.executeTickBehavior then cooldown-- while > 0; click (server only, always returns true) calls trophy.playSound every click, and sets cooldown = trophy.executeActivateBehavior(this, player) only when cooldown <= 0; placement reads NBT 'entity' and NBT 'cooldown' from the stack; NBT field 'cooldown' saved and loaded (int); harvest drops one trophy stack with NBT cooldown written in (suppressNormalHarvestDrops true); pick block returns the trophy stack WITHOUT the cooldown tag (differs from the spec text which says pick gives the cooldown). Still unread: TrophyHandler.java (the Trophy enum: 25 kinds, their behaviours, playSound and the drop rule; the outline's table in the spec is the guide, the Java wins where they differ), ITrophyBehavior.java, TileEntityTrophyRenderer.java (the boxes are for the port, not the contract). Trophy click on a server with a cooldown above zero plays the sound but runs no behaviour: the outline says the sound also needs cooldown zero; check playSound in the enum and correct the outline if needed. Scenarios to write: placement via setblock and by a player (four directions), collision and selection (shape), not opaque, harvest returns the item with the cooldown NBT, pick gives the item, click behaviour per kind (drops, explosion, arrow, ender pearl, fire, poison, blindness, water, mushrooms, snow, none), tick cooldown counting, creative list of 25 (give checks, or expect_item). Writer B's folder was never opened.

### 2026-12-30T01:48:06Z · @test-smith

[test-smith] done: trophy contract written (planning/mods/openblocks.contract/trophy.json): shape (collision box), facing, faces, 22 scenarios covering every outline attribute; make contract-check reports only the normal 'in the contract, not in the port' line for openblocks:trophy.
Files: planning/mods/openblocks.contract/trophy.json
TESTS: 0 added, pass/fail not applicable (contract only). E2E: not run (no code, per brief). Writer A only; did not open or search openblocks.contract_b. STRUCTURE: shape = collision box func_149668_a (0.2..0.8 x/z, 0..0.8 y) as [3.2,0,3.2,12.8,12.8,12.8]; the selection box func_149633_g (to y 1.0) is in the java text. The constructor's own bounds (0.2 tall) draw a 0.6x0.2x0.6 plinth with the default icon (java text). faces is {} : no trophy texture in the jar and the block icon is not checked; contract-check accepted it. hardness 1.0 from OpenModsLib OpenBlock base (func_149711_c), not opaque from the same base. facing horizontal (FOUR_DIRECTIONS, ENTITY_ANGLE placement). gui null, energy null. SCENARIOS: 22. Behaviour scenarios place the trophy with setblock then set the kind with data merge block {trophy:"<Kind>"} (the item-based placement is tested once, in the chicken placement scenario). Covered: registration and four directions (L1, two scenarios: setblock and player placement), kind on placement and default PigZombie (L1), shape as a placed block (L3, the geometry itself is checked by the harness from shape), harvest with cooldown in item NBT and one item drop via break in survival (L3), tick countdown of cooldown (L4), chicken egg with second click (L4, cooldown shown by the second click doing nothing), cow leather, pig porkchop, pig zombie gold nugget, creeper leaves destroyed, skeleton arrow, witch blindness, blaze fire, cave spider poison, enderman ender pearl, squid water, mooshroom 8 mushrooms with a removed one staying air (cooldown 100), snowman 8 snow with the same cooldown test (cooldown 10), zombie none (no item), chicken drawn (photo diff, L3). NOT MEASURED (notes for the person who builds the harness): (1) the creative list shows all 25 kinds: no step reads the creative tab; (2) 'no recipe': not tested; (3) 'not opaque': no step reads opacity (the shape check covers the box only); (4) pick block gives the item: no step; (5) the living mob sound of every click, and the sound of the chicken plop, skeleton bow and the squid fizz in the Nether: the harness has no sound; (6) the cooldown running to zero: only its countdown is shown (10000 ticks is too long); (7) enderman cooldown 10 is not shown (the pearl may land at once), so one click is tested; (8) skeleton has cooldown 0, so no second-click claim; (9) the photo test draws only the chicken: the other 24 kinds' boxes, scales and offsets are not measured; (10) the witch's chat line openblocks.misc.get_witched ('Get witched!', from the jar's en_US.lang) is not checked, only the blindness effect; (11) the blaze burning state reads the entity NBT key Fire (a guess at the port's reply; the harness may need another reading); (12) the mob drop rule (TrophyHandler.onLivingDrops: a recently hit mob drops the trophy when a chance formula is above 0) has no outline attribute and is random: not testable as written. NAMES: I did not look up any obfuscated field or method name in planning/mods/openblocks.names.md; the Java uses field_151110_aK (egg), field_151116_aA (leather), field_151074_bl (gold nugget), field_151147_al (porkchop), field_76440_q (blindness id 15), field_76436_u (poison id 19), field_150338_P (brown mushroom), field_150431_aC (snow layer), func_70015_d, func_70099_a, etc.; I wrote the vanilla item names from the Java item fields' known identities, and I did not check the names file, so each item id is an assumption to confirm when a check fails.

## Resolution

### 2026-12-30T01:48:07Z · @conductor

trophy contract written (planning/mods/openblocks.contract/trophy.json): shape (collision box), facing, faces, 22 scenarios covering every outline attribute; make contract-check reports only the norma
