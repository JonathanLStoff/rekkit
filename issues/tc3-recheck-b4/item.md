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
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: recheck: the renderers left (jar, alembic, crucible, bellows, chest, table, goo, starfield, lightning, carried items)

# thaumrust_3: recheck: the renderers left (jar, alembic, crucible, bellows, chest, table, goo, starfield, lightning, carried items)

A review only: change no file of the port. Write each finding to target/fleet/progress/<this ticket>.md when you make it. One context holds about ten classes: compare those a player meets first.

Recheck mode, over one part of the finished port (not a diff). Everything here has unit tests and has passed its contract scenarios in the

game, so do not repeat those: look for what a scenario would not notice. For each feature in the area take the original's method

(`make java-outline CLASS=`, `java-show MEMBER=`; never whole classes) and hold our Rust beside it, line by line for constants, order,

conditions and random ranges. Known kinds of fault found late in this port:

- something right on the server but wrong on the player's screen (a client's copy that moves, turns or is lit differently; an old picture name);

- an effect across dimensions or in unloaded chunks;

- a value lost on /summon or on a save and reload;

- behaviour nobody wrote a scenario for: other mobs than the player using it, dispensers, creative mode, survival costs, sounds, particles, tooltips,

  config options, what happens when a block is replaced or its chunk unloads.



Left out by the person's decision, not findings: Flying Carpet, Rod of the Nine Hells, own art. Deferred features are named in the spec.

Never report a difference you did not see in both sources: give both places (Java method:line, our file:line), what a player would notice, and how sure

you are. Report at most the 15 that matter most; rank them.



Area: the renderers and screens tc3-recheck-b3 did not reach: jars, alembic, crucible, bellows, hungry chest, table, flux goo, starfields of hole and mirror, lightning, aura_render, villager_look, golem render_extras and carried items, altar glow and motes; slot places of the altar, research table and all golem screens; aspect icons and tooltips. Crystal clusters are being mended (tc3-fix-crystals). Its notes: target/fleet/progress/tc3-recheck-b3.md.

Acceptance
- [ ] The report lists what was compared and what was not.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T08:46:08Z · @test-smith

[test-smith] partial: Two differences found (aspect icons in the world never shrink; Wand of Lightning bolts end slightly early). Lightning, starfields, aura nodes, altar wand and motes, carried items and the mod's own slot places match. The still block models (alembic, table, research table), the altar glow and the magic item's rays were not compared.
STATUS: partial (review only, no port file changed)
TESTS: 0 added; cargo test on the mod crate passes (1063 in the largest suite, 0 failed, 1 ignored)
E2E: e2e-gen added nothing new; dry run pass. No scenario was played in the game: all findings are from reading both sources.

FINDINGS, ranked
1. Aspect icons over a jar, alembic or crucible (goggles) and over a block found by the Pickaxe of the Core. Java: RenderEventHandler.renderLast:142-144 takes 0.005 from tagscale every frame, whatever is looked at; growth is at :37-38, :49-50, :58-59, :72-73. By calculation it rests near 0.26 and is back to 0 about 52 frames after looking away, so the icons grow in anew. Ours: hooks/src/glue/items/worn_draw.rs:47-52 and 82-87 only grow; size reaches 0.30 or more (pickaxe tends to 0.31) and stays there until the pickaxe resets it. A player sees icons about 15% larger, columns about 30% further apart (spacing goes with the size squared), and no growing in after the first time. Sure: java-find shows no other writer of tagscale but ItemElementalPickaxe:110. The unit test it_grows_by_the_originals_steps_and_stops_past_the_limit (worn_draw.rs:316) holds the growth without the shrinking and must change with the fix.
2. Wand of Lightning bolts. Java: ItemWandLightning:44 passes duration 6, so FXLightningBoltCommon:74 gives an end age of 3 to 8. Ours: hooks/src/glue/items/wand_draw.rs:387 uses Bolt::new, whose end age is 2 to 4 (src/render/lightning.rs:131). At 5 a tick this is at most about one tick less and a faster fade. Sure of the numbers; hardly noticed in play. node_sparks.rs already counts its own age for this reason.

COMPARED, EQUAL
- Bolt shape, branches, widths, growth, colours of types 0 and 2, sight (FXLightningBolt:91-190, FXLightningBoltCommon:31-200). Type 5's colours were not read in the Java.
- Star field: layer constants of the up faces (TileHoleRenderer:20-98, TileMirrorRenderer:21-100), which walls are drawn (TileHoleRenderer:555-584), linked and unlinked glass (TileMirrorRenderer:562-614). The other faces' matrices and the shader were not read.
- Aura nodes (RenderEventHandler:251-342), node sparks (GUITicker:87-129).
- Conditions of the goggles and vis HUD layers; not their numbers.
- Altar's floating wand (TileInfusionWorkbenchRenderer:14-37) and motes (TileInfusionWorkbench:30-45).
- Carried items: RenderGolemBase:104-187.
- The mod's own slots of altar, research table and Clay, Stone, Tallow, Wood and Iron golem screens. The player inventory rows on those screens were not compared.
- Golem item tooltip words, order and colours (ItemGolemPlacer:64-112), from our unit test's expected values.
- Already equal in tc3-recheck-b3, not repeated: jars, crucible water, bellows, hungry chest, flux goo.

UNTESTED (not compared)
- Alembic, table and research table models and turns, with parchment and quill: only the Java was read, not our JSON.
- Glow of the formed altar (BlockInfusionWorkbenchRenderer:23-33): only the Java was read.
- Rays and hover of the magic item (RenderSpecialItem:18-79): our drawing half was not read. Following item likewise.
- RenderGolemBase:80-103, the start of the carried item's pose.
- Wizard: only our file was read; it relies on a stored hash of the skin.
- Aspect icon drawing (UtilsFX.drawTag), the aspect row's numbers, Wand of Equal Trade HUD, and all other tooltips.
- Slots of the advanced stone golem: only the Java was read; b3 covers the advanced clay golem.
Reason: context budget.

### 2026-12-29T08:50:57Z · @test-smith

[test-smith] done: Four differences found. The largest: the essentia inside an arcane alembic is never drawn, so a full one looks empty. The others are small: aspect icons in the world never shrink, Wand of Lightning bolts end slightly early, the magic item's rays blend differently. The other renderers and slot places compared match; what was not compared is listed.
STATUS: done (review only, no port file changed)
TESTS: 0 added; cargo test on the mod crate passes (1063 in the largest suite, 0 failed, 1 ignored)
E2E: e2e-gen added nothing new; dry-run pass. No scenario was played in the game: every finding is from reading both sources.

FINDINGS, ranked
1. The essentia in an arcane alembic is not drawn. Java: BlockCrucibleRenderer:46-59 draws, for an alembic with amount > 0, a box from (0.275, 0.25, 0.275) to (0.725, 0.25 + amount/16*0.5625, 0.725) in the aspect's colour, brightness 200, texture 18 of ss_world.png (capacity 16: TileAlembic:16). Ours: hooks/src/glue/blocks/render_essentia.rs:29-42 registers looks for the crucible, warded jar and brain jar only; no other file in hooks/src or src draws the alembic's contents, and its blockstate has only the four facings. The contents do reach the client (hooks/src/glue/blocks/alembic.rs:182-188, 'for what draws the contents'). A player sees an empty alembic however full it is; only goggles tell. The glass is see-through in both, so it would show. Very sure from the code; not looked at in the game. Not in the spec's Deferred section.
2. Aspect icons over a jar, alembic or crucible (goggles) and over a block found by the Pickaxe of the Core. Java: RenderEventHandler:142-144 takes 0.005 from tagscale every frame; growth is at :37-38, :49-50, :58-59, :72-73. Ours: hooks/src/glue/items/worn_draw.rs:47-52 and 82-87 only grow. By calculation a player sees icons about 15% larger, and no growing in after the first time. Sure. The unit test at worn_draw.rs:316 holds the growth without the shrinking and must change with the fix. (Found by the earlier agent on this ticket; not re-read now.)
3. Wand of Lightning bolts. Java: ItemWandLightning:44 passes duration 6, so FXLightningBoltCommon:74 gives an end age of 3 to 8. Ours: hooks/src/glue/items/wand_draw.rs:387 uses Bolt::new, end age 2 to 4 (src/render/lightning.rs:131). About one tick less at most; hardly noticed. (Also from the earlier agent.)
4. Rays of the magic item. Java: RenderSpecialItem:33 adds their light to what is behind (blend 770, 1), and :23 draws 5 instead of 10 without fancy graphics. Ours: hooks/src/glue/client/ray_texture.rs:61 uses entity_translucent, and special_items.rs:840 always draws 10. Rays may look flatter where they overlap. Sure of the code; how much it shows was not looked at.

COMPARED, EQUAL (this session)
- Aspect icon drawing: UtilsFX:411-487 against client/aspect_icon.rs. Not matched: the original skips its halving at GUI scale 1; the engine's own scaling was not checked.
- Magic item: hover, ray sizes, turns and colours (RenderSpecialItem:18-59). Following item: the item without rays (RenderFollowingItem:20-31).
- Start of the carried item's pose (RenderGolemBase:78-102).
- Wand of Equal Trade HUD: places, sparkle cell, when it shows (GUITicker:58-68, 285-326). Its sparkle adds light in the original; our sprite call names no blend.
- Glow of the formed altar: colour, brightness, inner and outer box (BlockInfusionWorkbenchRenderer:23-33), on part 1's model only.
- Models of alembic, table and research table with inkwell, parchment and ink bottle: boxes, the texture places checked, turns of the research table (ModelAlembic, ModelTable, ModelResearchTable and their renderers). The engine makes the alembic's glass translucent by itself (horizon-client-render models/catalog.rs:276).
- Advanced stone golem's six slots (ContainerGolemStoneAdvanced:11-16).

COMPARED, EQUAL (earlier agent)
- Lightning shape, branches, growth, colours of types 0 and 2; star field layers of the up faces, walls and mirror glass; aura nodes and node sparks; conditions of the goggles and vis HUD layers; altar's floating wand and motes; carried items (RenderGolemBase:104-187); the mod's own slots of altar, research table and Clay, Stone, Tallow, Wood and Iron golem screens; golem item tooltip.
- Equal already in tc3-recheck-b3, not repeated: jars, crucible water, bellows, hungry chest, flux goo, advanced clay golem screen.

UNTESTED (not compared)
- Which way a placed alembic turns: the metadata was not traced through BlockCrucibleItem.
- Glow on altar parts 2 to 4; item forms of the alembic and tables.
- Player inventory rows on the golem, altar and research table screens.
- Star field: matrices of the other faces and the shader; lightning colours of type 5.
- Numbers of the goggles and vis HUD and of the aspect row; all tooltips except the golem item's.
- villager_look: only our file was read; it relies on a stored hash of the skin.
Reason: a review of about ten classes per context; these are what a player meets least.

## Resolution

### 2026-12-29T08:50:57Z · @conductor

Four differences found. The largest: the essentia inside an arcane alembic is never drawn, so a full one looks empty. The others are small: aspect icons in the world never shrink, Wand of Lightning bo
