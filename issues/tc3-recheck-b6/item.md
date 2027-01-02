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

# thaumrust_3: recheck: block models, altar glow, special items, tooltips, inventory rows

# thaumrust_3: recheck: block models, altar glow, special items, tooltips, inventory rows

A review only: change no file of the port. Write each finding to target/fleet/progress/<this ticket>.md when you make it.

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



Area: what tc3-recheck-b4 left: alembic, table and research table models against ModelAlembic, ModelTable, ModelResearchTable and their renderers' turns; BlockInfusionWorkbenchRenderer:23-33; RenderSpecialItem:18-79 and RenderFollowingItem; RenderGolemBase:80-103; GUITicker:285-407; tooltips; player inventory rows of the altar, research table and golem screens; advanced stone golem slots.

Acceptance
- [ ] The report lists what was compared and what was not.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T09:01:42Z · @test-smith

[test-smith] done: Recheck of block models, altar glow, special items, golem loads, HUD, tooltips and inventory rows: 7 small visual differences, none of them in behaviour. The largest: golem and firebat shadows are twice as wide as the original's, and the alembic's icon is seen from the wrong side.
STATUS: done
TESTS: 0 added (review only); see the final message for the run of the suite
E2E: e2e-gen added nothing new; dry-run pass
UNTESTED: nothing was looked at in the running game; every finding is from reading both sources.

FINDINGS, ranked (Java paths under assets/decompiled/Thaumcraft/thaumcraft)
1. Golem shadows too wide. Java client/renderers/entity/RenderGolemBase.java:19 gives 0.25. Ours: the eight content/data/thaumrust_3/horizon/entity_type/*golem*.json living types have template minecraft:zombie and no shadow_radius, so they inherit 0.5 (horizon/crates/horizon-client/src/shadows.rs:13-18, 37-41). Every golem stands on a blob twice as wide as it should. Sure.
2. Firebat shadow too wide. Java RenderFireBat.java:13 gives 0.25. Ours: entity_type/firebat.json:2 has template minecraft:blaze and no shadow_radius, so 0.5. Sure.
3. Alembic icon seen from the other side. Java client/renderers/block/BlockCrucibleRenderer.java:18-22 turns by 90 (which undoes the game's own -90), shifts by (-0.3,-0.75,-0.5) instead of half a block, and draws the unturned model: worked out by hand, the pipe and filter point to the back left and the whole sits lower. Ours: items/arcane_alembic.json:4 uses the block model with block/block's display (models/block/arcane_alembic.json:2), where the pipe points to the front right. Fairly sure: derived from the 1.4.7 item transform from memory, not from a picture.
4. Magic and following items have no shadow. Java RenderSpecialItem.java:14-15 and RenderFollowingItem.java:15-16: radius 0.15, strength 0.75. Ours: entity_type/magic_item.json and following_item.json are snowball types, and the engine lists no such casters (horizon/crates/horizon-client/src/game/interface/entity_shadows.rs:20-73; shadow_radius is for living types only). Sure; needs the engine.
5. Rays with Fast graphics. Java RenderSpecialItem.java:23 draws 5 rays with Fast graphics, 10 with Fancy. Ours: hooks/src/glue/entities/special_items.rs:840,970 always 10. Sure, minor.
6. Glow on the inside of the altar. Java BlockRenderer.java:115-139, called with allsides=false from BlockInfusionWorkbenchRenderer.java:28, draws an inward face only where the neighbour hides that side. Ours: models/block/infusion_altar_2.json:185 on (glow_inside_*) draws all six always. The difference in rule is sure; whether it can be seen behind the front glow is not.
7. Sparkle behind the Wand of Equal Trade's block. Java GUITicker.java:303 blends it additively (770, 1). Ours: draw_picked in hooks/src/glue/items/world_wands.rs draws a plain sprite. A slightly duller sparkle. Moderately sure; the engine's sprite blending was not read.

COMPARED, NO DIFFERENCE
- ModelAlembic, ModelTable, ModelResearchTable: every box; every face's part of the sheet for alembic, table and research table, except the turn of the filter's underside. Turns of TileAlembicRenderer, TileTableRenderer, TileResearchTableRenderer; the parchment's and ink bottle's places and turns; the alembic's facing from BlockCrucibleItem.
- Altar: glow colour, brightness (180 is block light 11), size 0.02 to 0.98, side pictures of parts 1 and 2.
- RenderSpecialItem: bob, ray turns, sizes and colours. RenderFollowingItem.
- RenderGolemBase:76-122: holds of block, flat item and jar, not shown while dying.
- GUITicker:32-83, 135-173 and 285-326 (places, conditions), 364-407 (Shift and option, places, GUI scale 1).
- Tooltips of all twelve classes that add lines, their colours, and item rarities.
- Player inventory rows: altar 8,106; research table 40,160; all golem screens 8,84. Slot places of altar, research table, plain and advanced golems; pickers, buttons, texts and colour cycle of the advanced stone golem.

NOT COMPARED
- Rod of the Nine Hells HUD (GUITicker:329-362): left out by the person's decision.
- Side pictures of altar parts 3 and 4; the filter's underside; the height and colour numbers of the alembic's essentia (tc::render::essentia); whether the alembic's core is drawn see-through (Java ModelAlembic:52-55 blends it).
- UtilsFX.drawTag against AspectIcon; ItemJarFilledRenderer and HandheldItemRenderer (jar, notes and thaumometer in a golem's arms).
- Shift-click order in the research table and golem screens (the engine's own) and in the altar (wand_table).
- Stacks drawn as several copies: ours has five steps (special_items.rs:906); the game's own RenderItem is not in the decompiled folder.

## Resolution

### 2026-12-29T09:01:42Z · @conductor

Recheck of block models, altar glow, special items, golem loads, HUD, tooltips and inventory rows: 7 small visual differences, none of them in behaviour. The largest: golem and firebat shadows are twi
